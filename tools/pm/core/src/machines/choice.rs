//! Which machine a waiting run takes: the emptiest which is not full.

use super::records::Open;
use super::{Ask, DRAIN, MINUTE, Machines, Report, Sample, Waiting, delivery_of, name_of};
use crate::{Result, bad};
use pm_api::{Code, Refusal};
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap, HashSet};

/// The three answers to a script.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum Turn {
    Machine {
        machine: String,
        reason: String,
    },
    Place {
        place: usize,
        reason: String,
    },
    /// The script goes its own way, as without the service.
    NotKnown {
        not_known: String,
    },
}

/// Everything at one moment.
pub(super) struct Look {
    pub now: i64,
    pub report: Report,
    pub runs: Vec<Open>,
    pub reserved: Vec<(String, String)>,
    pub tests: HashSet<String>,
    /// Runs on each machine, with those which were given it a moment ago.
    pub on: HashMap<String, usize>,
}

impl Look {
    pub fn drained(&self, id: &str) -> bool {
        self.reserved.iter().any(|(m, n)| m == id && n == DRAIN)
    }

    pub fn held_for(&self, id: &str) -> Option<&str> {
        self.reserved
            .iter()
            .find(|(m, n)| m == id && n != DRAIN)
            .map(|(_, n)| n.as_str())
    }
}

/// `1 machine`, `2 machines`
pub(super) fn machines(n: usize) -> String {
    format!("{n} machine{}", if n == 1 { "" } else { "s" })
}

impl Machines {
    pub(super) fn starting(&self, m: &Sample, now: i64) -> bool {
        m.state != "running" || !m.seeded && now - m.since < self.limits.starting * MINUTE
    }

    /// Seconds until its hours are over.
    pub(super) fn left(&self, m: &Sample, now: i64) -> i64 {
        m.since + self.limits.life * MINUTE - now
    }

    /// 1 is full: the larger of runs / places and load / (3 x cores), as `pool-run.sh` counts it.
    pub(super) fn full(&self, m: &Sample, runs: usize) -> f64 {
        let places = runs as f64 / self.limits.size(m.size).places as f64;
        places.max(m.load.unwrap_or(0.0) / (3 * m.size.max(1)) as f64)
    }

    pub(super) fn look(&self, report: Report, now: i64) -> Result<Look> {
        let runs = self.open_runs()?;
        let mut on = HashMap::new();
        let begun = runs
            .iter()
            .filter(|r| r.kind != "delivery" && r.began.is_some());
        for machine in begun.filter_map(|r| r.machine.clone()) {
            *on.entry(machine).or_insert(0) += 1;
        }
        for (machine, at) in self.waiting.values().filter_map(|w| w.given.as_ref()) {
            if now - at <= self.limits.given * MINUTE {
                *on.entry(machine.clone()).or_insert(0) += 1;
            }
        }
        Ok(Look {
            now,
            tests: self.full_tests(&runs, now),
            reserved: self.reserved(),
            report,
            runs,
            on,
        })
    }

    /// The last report, when it says what is so now.
    fn known(&self, now: i64) -> std::result::Result<Report, String> {
        let Some(report) = self.last_report() else {
            return Err("there is no report of the machines".into());
        };
        let age = now - report.at;
        if age > self.limits.report_old * MINUTE {
            return Err(format!("the last report is {} minutes old", age / MINUTE));
        }
        if !report.machines.iter().any(|m| m.answers) {
            return Err("no machine answered in the last report".into());
        }
        Ok(report)
    }

    /// Why a machine is not for this run; None when it is.
    fn left_out(
        &self,
        look: &Look,
        m: &Sample,
        waiting: &Waiting,
        expected: i64,
    ) -> Option<String> {
        let name = name_of(&waiting.ask.worktree);
        let held = look.held_for(&m.id).filter(|h| !name.starts_with(h));
        let runs = look.on.get(&m.id).copied().unwrap_or(0);
        Some(if self.starting(m, look.now) {
            "starting".into()
        } else if !m.answers {
            "without an answer".into()
        } else if look.drained(&m.id) {
            "drained".into()
        } else if look.tests.contains(&m.id) {
            "under a full test".into()
        } else if let Some(held) = held {
            format!("held for {held}")
        } else if m.disk_free_gb.is_some_and(|d| d < self.limits.disk_free_gb) {
            "with a full disk".into()
        } else if self.left(m, look.now) < expected + self.limits.spare * MINUTE {
            format!(
                "ending too soon for a run of {} minutes",
                (expected + MINUTE - 1) / MINUTE
            )
        } else if waiting
            .out
            .get(&m.id)
            .is_some_and(|until| *until > look.now)
        {
            "without a free place".into()
        } else if self.full(m, runs) >= 1.0 {
            "full".into()
        } else {
            return None;
        })
    }

    /// The machine and why, or why none.
    pub(super) fn pick(
        &self,
        look: &Look,
        waiting: &Waiting,
    ) -> std::result::Result<(String, String), String> {
        let expected = self.expected(&waiting.ask.command);
        let (mut fits, mut out) = (Vec::new(), BTreeMap::<String, usize>::new());
        for m in &look.report.machines {
            match self.left_out(look, m, waiting, expected) {
                Some(why) => *out.entry(why).or_default() += 1,
                None => fits.push((self.full(m, look.on.get(&m.id).copied().unwrap_or(0)), m)),
            }
        }
        let name = name_of(&waiting.ask.worktree);
        let words = |m: &Sample| {
            format!(
                "load {:.0} of {}, {} runs",
                m.load.unwrap_or(0.0),
                3 * m.size,
                look.on.get(&m.id).copied().unwrap_or(0)
            )
        };
        let own = |id: &str| look.held_for(id).is_some_and(|h| name.starts_with(h));
        if let Some((_, m)) = fits
            .iter()
            .filter(|(_, m)| own(&m.id))
            .min_by(|a, b| a.0.total_cmp(&b.0))
        {
            return Ok((m.id.clone(), format!("held for it: {}", words(m))));
        }
        let half = |id: Option<&str>| {
            fits.iter()
                .find(|(full, m)| Some(m.id.as_str()) == id && *full <= 0.5)
        };
        if let Some((_, m)) = half(waiting.ask.wish.as_deref()) {
            return Ok((
                m.id.clone(),
                format!("asked for, and at most half full: {}", words(m)),
            ));
        }
        if let Some((_, m)) = half(self.last_machine(name).as_deref()) {
            return Ok((
                m.id.clone(),
                format!(
                    "it ran there last, and it is at most half full: {}",
                    words(m)
                ),
            ));
        }
        // Of two which are equally full the larger one, then by the id: always the same answer.
        let order = |a: &&(f64, &Sample), b: &&(f64, &Sample)| {
            a.0.total_cmp(&b.0)
                .then(b.1.size.cmp(&a.1.size))
                .then(a.1.id.cmp(&b.1.id))
        };
        match fits.iter().min_by(order) {
            Some((_, m)) => Ok((
                m.id.clone(),
                format!("emptiest of {}: {}", fits.len(), words(m)),
            )),
            None if out.is_empty() => Err("there is no machine".into()),
            None => Err(out
                .iter()
                .map(|(why, n)| format!("{} {why}", machines(*n)))
                .collect::<Vec<_>>()
                .join(", ")),
        }
    }

    /// Those which wait: the deliveries first, then by the time they were asked.
    fn order(&self) -> Vec<&Waiting> {
        let mut all: Vec<_> = self.waiting.values().collect();
        all.sort_by_key(|w| {
            (
                delivery_of(name_of(&w.ask.worktree)).is_none(),
                w.since,
                w.ask.request.clone(),
            )
        });
        all
    }

    /// A script asks for a machine; again with the same number it is the same request.
    pub fn ask(&mut self, ask: Ask, now: i64) -> Result<Turn> {
        if ask.request.is_empty() || ask.worktree.is_empty() {
            return Err(bad("A request has a number and a worktree."));
        }
        self.look_again(now)?;
        let request = ask.request.clone();
        let wish = ask.wish.clone().filter(|w| w != "any");
        self.waiting.entry(request.clone()).or_insert(Waiting {
            ask: Ask { wish, ..ask },
            since: now,
            polled: now,
            given: None,
            out: BTreeMap::new(),
        });
        self.number += 1;
        self.turn(&request, None, now)
    }

    /// Is it its turn? `full`: the machine it was given has no free place.
    pub fn turn(&mut self, request: &str, full: Option<&str>, now: i64) -> Result<Turn> {
        self.look_again(now)?;
        let given = self.limits.given * MINUTE;
        let Some(me) = self.waiting.get_mut(request) else {
            return Err(Refusal::new(
                Code::NotFound,
                format!("Nobody waits as {request}."),
            ));
        };
        me.polled = now;
        if let Some(full) = full {
            me.out.insert(full.to_owned(), now + MINUTE);
            me.given = None;
        }
        // The answer was lost, or it asks once more: the same machine.
        if let Some((machine, at)) = me.given.clone().filter(|g| now - g.1 <= given) {
            return Ok(Turn::Machine {
                machine,
                reason: format!("given {} seconds ago", now - at),
            });
        }
        me.given = None;
        let mut look = match self.known(now) {
            Ok(report) => self.look(report, now)?,
            Err(not_known) => {
                self.waiting.remove(request);
                return Ok(Turn::NotKnown { not_known });
            }
        };
        let mut before = Vec::new();
        for w in self.order() {
            if w.given.as_ref().is_some_and(|g| now - g.1 <= given) {
                continue;
            }
            let picked = self.pick(&look, w);
            if w.ask.request != request {
                // Whoever stands before gets its machine, when it asks in a moment.
                if let Ok((machine, _)) = picked {
                    *look.on.entry(machine).or_insert(0) += 1;
                }
                before.push(name_of(&w.ask.worktree).to_owned());
                continue;
            }
            return Ok(match picked {
                Ok((machine, reason)) => {
                    if let Some(me) = self.waiting.get_mut(request) {
                        me.given = Some((machine.clone(), now));
                    }
                    self.number += 1;
                    Turn::Machine { machine, reason }
                }
                Err(why) => Turn::Place {
                    place: before.len() + 1,
                    reason: if before.is_empty() {
                        why
                    } else {
                        format!("{why}; before it: {}", before.join(", "))
                    },
                },
            });
        }
        Err(crate::internal("a request which waits is not in the order"))
    }

    /// The queue as it is shown: nobody is given anything.
    pub(super) fn queue(&self, now: i64) -> Result<Vec<Value>> {
        let look = self
            .known(now)
            .ok()
            .map(|r| self.look(r, now))
            .transpose()?;
        let waiting = self.order().into_iter().filter(|w| w.given.is_none());
        Ok(waiting
            .enumerate()
            .map(|(n, w)| {
                let reason = match look.as_ref().map(|l| self.pick(l, w)) {
                    None => "the machines are not known".into(),
                    Some(Ok((machine, _))) => format!("{machine} is free for it"),
                    Some(Err(why)) => why,
                };
                json!({ "place": n + 1, "request": w.ask.request, "name": name_of(&w.ask.worktree), "command": w.ask.command, "asked": w.since, "reason": reason })
            })
            .collect())
    }

    /// The machines as they are shown.
    pub(super) fn shown(&self, now: i64) -> Result<Vec<Value>> {
        let Some(report) = self.last_report() else {
            return Ok(Vec::new());
        };
        let look = self.look(report, now)?;
        let show = |m: &Sample| {
            let runs = look.on.get(&m.id).copied().unwrap_or(0);
            let own = look
                .runs
                .iter()
                .filter(|r| r.machine.as_deref() == Some(&m.id) && r.began.is_some());
            let own: Vec<_> = own.map(|r| json!({ "request": r.request, "kind": r.kind, "name": r.name, "command": r.command, "began": r.began })).collect();
            let mut shown = json!(m);
            shown["full"] = json!((self.full(m, runs) * 100.0).round());
            shown["places"] = json!(self.limits.size(m.size).places);
            shown["left"] = json!(self.left(m, now) / MINUTE);
            shown["runs"] = json!(own);
            shown["starting"] = json!(self.starting(m, now));
            shown["drained"] = json!(look.drained(&m.id));
            shown["held_for"] = json!(look.held_for(&m.id));
            shown["full_test"] = json!(look.tests.contains(&m.id));
            shown
        };
        Ok(look.report.machines.iter().map(show).collect())
    }

    /// Runs of the last day, the newest first; `state`: waiting, running or over.
    pub fn tests(&mut self, state: Option<&str>, now: i64) -> Result<Value> {
        self.look_again(now)?;
        let which = match state {
            None => "",
            Some("waiting") => "AND began IS NULL AND ended IS NULL AND gone IS NULL",
            Some("running") => "AND began IS NOT NULL AND ended IS NULL AND gone IS NULL",
            Some("over") => "AND (ended IS NOT NULL OR gone IS NOT NULL)",
            Some(other) => {
                return Err(bad(format!(
                    "{other} is no state of a test: waiting, running, over."
                )));
            }
        };
        let sql = format!(
            "SELECT * FROM test_run WHERE asked > ?1 {which} ORDER BY asked DESC LIMIT 200"
        );
        let queue = self.queue(now)?;
        Ok(json!({ "queue": queue, "tests": self.rows(&sql, &[&(now - 24 * 60 * MINUTE)])? }))
    }
}
