//! The addresses about the test machines (DESIGN.md, 6.3, 7.1).

use crate::{Answered, Refused, Service, bad, body, question, send, server, stopped};
use actix_web::web::{self, Bytes, Data, Path};
use actix_web::{HttpRequest, HttpResponse};
use pm_api::{Actor, Code, MachineAct, Refusal, Request};
use pm_core::machines::{Ask, Machines, Report, Turn};
use pm_core::{Reader, Result};
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::{MutexGuard, PoisonError};
use std::time::{Duration, Instant};

/// Nobody waits longer for an answer.
const LONGEST_WAIT: u64 = 60;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TurnQuestion {
    #[serde(default)]
    wait: u64,
    full: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TestsQuestion {
    state: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct StateQuestion {
    since: Option<i64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ProblemsQuestion {
    #[serde(rename = "for")]
    owner: Option<String>,
    #[serde(default)]
    wait: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Act {
    delivery: Option<String>,
    size: Option<i64>,
    problem: Option<i64>,
    why: Option<String>,
}

impl Service {
    pub(crate) fn machines(&self) -> MutexGuard<'_, Machines> {
        self.machines.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn now(&self) -> i64 {
        // Not the clock of the store: that can be busy for seconds, and a script waits only two.
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs() as i64)
    }

    /// The reporter and the scripts have a token of their own, in a file which only this account reads.
    fn is_pool(&self, http: &HttpRequest) -> Result<()> {
        let given = http
            .headers()
            .get("Authorization")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.strip_prefix("Bearer "));
        if given == Some(self.pool_token.as_ref()) {
            return Ok(());
        }
        Err(Refusal::new(
            Code::NoUser,
            "Only the reporter and the scripts of the pool send this: their token stands in pool.token.",
        ))
    }

    pub(crate) async fn at_machines<T: Send + 'static>(
        &self,
        what: impl FnOnce(&mut Machines, i64) -> Result<T> + Send + 'static,
    ) -> std::result::Result<T, Refused> {
        let service = self.clone();
        let done = web::block(move || {
            let now = service.now();
            what(&mut service.machines(), now)
        });
        Ok(done.await.map_err(stopped)??)
    }

    /// Looks what is wrong, and frees the machines which a delivery does not need any more.
    pub fn look_at_the_machines(&self) -> Result<()> {
        let outside = Reader::open(&self.path)?.for_machines()?;
        let now = self.now();
        let free = {
            let mut machines = self.machines();
            machines.look_for_problems(&outside, now)?;
            machines.to_free(&outside, now)?
        };
        for (machine, why) in free {
            self.act(
                &server(),
                None,
                MachineAct::Free,
                Some(machine),
                Act {
                    delivery: None,
                    size: None,
                    problem: None,
                    why: Some(why),
                },
            )?;
        }
        Ok(())
    }

    /// Old measurements and report files go.
    pub fn tidy_the_measurements(&self) -> Result<()> {
        let now = self.now();
        self.machines().tidy_up(now)
    }

    /// Lines of `pm wake`: what the PM has to do about machines.
    pub(crate) fn machine_lines(&self) -> Result<Vec<String>> {
        let reader = Reader::open(&self.path)?;
        let (outside, now) = (reader.for_machines()?, self.now());
        let mut machines = self.machines();
        let mut lines = Vec::new();
        for p in machines.problems(Some("pm"), now)? {
            let tried = p["taken_by"]
                .as_str()
                .map(|u| format!(" ({u} did something about it, and it still stands)"))
                .unwrap_or_default();
            lines.push(format!(
                "{}: {}{tried}: {}",
                p["number"],
                words(&p, "words"),
                words(&p, "action")
            ));
        }
        for a in reader
            .machine_actions(200)?
            .as_array()
            .into_iter()
            .flatten()
            .filter(|a| a["action"] == "propose")
        {
            if let Some(number) = a["problem"]
                .as_i64()
                .filter(|n| machines.stands(*n).unwrap_or(false))
            {
                let size = a["size"].as_i64().unwrap_or(32);
                lines.push(format!(
                    "{number}: {} proposes ~/.cobaltite/ec2/pool.sh up {size}: {}",
                    words(a, "user"),
                    machines.one_more(size, now)
                ));
            }
        }
        if !outside.mirror && machines.unwatched(now) >= 600 {
            lines.push(format!(
                "the dispatcher has not looked for {} minutes: pm resume dispatcher",
                machines.unwatched(now) / 60
            ));
        }
        Ok(lines)
    }

    fn act(
        &self,
        who: &Actor,
        key: Option<&str>,
        act: MachineAct,
        machine: Option<String>,
        more: Act,
    ) -> Result<Value> {
        let Act {
            delivery,
            size,
            problem,
            why,
        } = more;
        let delivery = delivery.map(|d| d.to_lowercase());
        {
            let machines = self.machines();
            if let Some(id) = &machine {
                let there = machines.knows(id)
                    || matches!(act, MachineAct::Free | MachineAct::Undrain)
                        && machines.reserved().iter().any(|r| r.0 == *id);
                if !there {
                    return Err(Refusal::new(
                        Code::NotFound,
                        format!("There is no machine {id} in the last report."),
                    ));
                }
            }
            if let Some(number) = problem.filter(|n| !machines.stands(*n).unwrap_or(false)) {
                return Err(Refusal::new(
                    Code::NotFound,
                    format!("There is no problem {number}, or it is over."),
                ));
            }
        }
        let request = Request::Machine {
            act,
            machine: machine.clone(),
            delivery: delivery.clone(),
            size,
            problem,
            why,
        };
        let mut answer = json!(send(&self.store, who, key, &request)?);
        let now = self.now();
        let mut machines = self.machines();
        let id = machine.unwrap_or_default();
        match act {
            MachineAct::Hold => {
                machines.reserve(&id, delivery.as_deref().unwrap_or_default(), true, now)?
            }
            MachineAct::Free => machines.reserve(&id, "", false, now)?,
            MachineAct::Drain => machines.reserve(&id, "drain", true, now)?,
            MachineAct::Undrain => machines.reserve(&id, "drain", false, now)?,
            MachineAct::Propose => {
                answer["limits"] = json!(machines.one_more(size.unwrap_or(32), now))
            }
            MachineAct::Tidy => {
                let program = self.tidy.clone();
                std::thread::spawn(move || {
                    let mut command = std::process::Command::new(program.as_ref());
                    if let Err(e) =
                        pm_core::programs::output(command.arg(&id), b"", Duration::from_secs(600))
                    {
                        eprintln!("pm-server: tidy {id}: {e}");
                    }
                });
            }
            MachineAct::Take => {}
        }
        if let Some(number) = problem {
            machines.take(number, &who.user, now)?;
        }
        Ok(answer)
    }
}

fn words<'v>(value: &'v Value, name: &str) -> &'v str {
    value[name].as_str().unwrap_or_default()
}

async fn samples(service: Data<Service>, http: HttpRequest, bytes: Bytes) -> Answered {
    service.is_pool(&http)?;
    let report: Report = body(&bytes)?;
    service
        .at_machines(move |m, now| m.report(&report, now))
        .await?;
    Ok(HttpResponse::Ok().json(json!({})))
}

async fn ask(service: Data<Service>, http: HttpRequest, bytes: Bytes) -> Answered {
    service.is_pool(&http)?;
    let ask: Ask = body(&bytes)?;
    let turn = service.at_machines(move |m, now| m.ask(ask, now)).await?;
    Ok(HttpResponse::Ok().json(turn))
}

async fn turn(service: Data<Service>, http: HttpRequest, request: Path<String>) -> Answered {
    service.is_pool(&http)?;
    let TurnQuestion { wait, mut full } = question(&http)?;
    let (request, begun) = (request.into_inner(), Instant::now());
    loop {
        let (request, full) = (request.clone(), full.take());
        let turn = service
            .at_machines(move |m, now| m.turn(&request, full.as_deref(), now))
            .await?;
        if !matches!(turn, Turn::Place { .. })
            || begun.elapsed() >= Duration::from_secs(wait.min(LONGEST_WAIT))
        {
            return Ok(HttpResponse::Ok().json(turn));
        }
        actix_web::rt::time::sleep(Duration::from_secs(1)).await;
    }
}

async fn tests(service: Data<Service>, http: HttpRequest) -> Answered {
    let state = question::<TestsQuestion>(&http)?.state;
    Ok(HttpResponse::Ok().json(
        service
            .at_machines(move |m, now| m.tests(state.as_deref(), now))
            .await?,
    ))
}

async fn state(service: Data<Service>, http: HttpRequest) -> Answered {
    let since = question::<StateQuestion>(&http)?.since;
    let state = service.at_machines(move |m, now| {
        m.look_again(now)?;
        m.state(since, now)
    });
    let mut state = state.await?;
    if state.get("machines").is_some() {
        let path = service.path.clone();
        let done = web::block(move || Reader::open(&path)?.machine_actions(40))
            .await
            .map_err(stopped)??;
        state["actions"] = done;
    }
    Ok(HttpResponse::Ok().json(state))
}

async fn problems(service: Data<Service>, http: HttpRequest) -> Answered {
    let ProblemsQuestion { owner, wait } = question(&http)?;
    let begun = Instant::now();
    loop {
        let owner = owner.clone();
        let found = service
            .at_machines(move |m, now| m.problems(owner.as_deref(), now))
            .await?;
        if !found.is_empty() || begun.elapsed() >= Duration::from_secs(wait.min(LONGEST_WAIT)) {
            return Ok(HttpResponse::Ok().json(json!({ "problems": found })));
        }
        actix_web::rt::time::sleep(Duration::from_secs(1)).await;
    }
}

async fn acting(
    service: Data<Service>,
    http: HttpRequest,
    act: &str,
    machine: Option<String>,
    more: Act,
) -> Answered {
    let who = service.who(&http)?;
    let act: MachineAct = serde_json::from_value(json!(act))
        .map_err(|_| bad(format!("{act} is nothing that is done about a machine.")))?;
    let key = http
        .headers()
        .get("Idempotency-Key")
        .and_then(|k| k.to_str().ok())
        .map(str::to_owned);
    let of = service.clone();
    let answer = web::block(move || of.act(&who, key.as_deref(), act, machine, more))
        .await
        .map_err(stopped)??;
    Ok(HttpResponse::Ok().json(answer))
}

async fn machine_act(
    service: Data<Service>,
    http: HttpRequest,
    path: Path<(String, String)>,
    bytes: Bytes,
) -> Answered {
    let (machine, act) = path.into_inner();
    acting(service, http, &act, Some(machine), body(&bytes)?).await
}

async fn propose(service: Data<Service>, http: HttpRequest, bytes: Bytes) -> Answered {
    acting(service, http, "propose", None, body(&bytes)?).await
}

async fn take(service: Data<Service>, http: HttpRequest, number: Path<i64>) -> Answered {
    let more = Act {
        delivery: None,
        size: None,
        problem: Some(number.into_inner()),
        why: None,
    };
    acting(service, http, "take", None, more).await
}

pub(crate) fn routes(config: &mut web::ServiceConfig) {
    config
        .route("/machines/samples", web::post().to(samples))
        .route("/machines/state", web::get().to(state))
        .route("/machines/problems", web::get().to(problems))
        .route("/machines/propose", web::post().to(propose))
        .route("/machines/{id}/{act}", web::post().to(machine_act))
        .route("/problems/{number}/take", web::post().to(take))
        .route("/tests", web::post().to(ask))
        .route("/tests", web::get().to(tests))
        .route("/tests/{request}/turn", web::get().to(turn));
}
