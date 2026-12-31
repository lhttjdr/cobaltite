//! The HTTP side (DESIGN.md, section 7). It translates requests and answers; what they mean is in `pm-core`.

mod load;

use actix_web::dev::{ServiceRequest, ServiceResponse};
use actix_web::http::StatusCode;
use actix_web::middleware::{Next, from_fn};
use actix_web::web::{self, Bytes, Data, Path};
use actix_web::{HttpRequest, HttpResponse, ResponseError};
use pm_api::{Actor, Code, DependKind, Refusal, Request, TaskState};
use pm_core::{Agents, Config, ItemFilter, Places, Reader, Store, send};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

const NO_USER: &str = "No user: give your token (pm -t …). Without it you can only read. The token of an ended run is void; ask the PM.";
/// Long texts are whole requests; the largest of the old ledger has less than 1 MB.
const LARGEST: usize = 8 << 20;

#[derive(Clone)]
pub struct Service {
    store: Arc<Mutex<Store>>,
    path: Arc<PathBuf>,
    config: Arc<Config>,
}

/// Where the service finds its files.
#[derive(Clone, Debug)]
pub struct Paths {
    pub database: PathBuf,
    /// The main checkout: templates, roles and words as they are committed on `main`, and the ledger folder.
    pub repository: PathBuf,
    /// `~/.claude/projects`
    pub transcripts: PathBuf,
}

impl Service {
    pub fn open(paths: Paths) -> pm_core::Result<Service> {
        let places = Places {
            ledger: paths.repository.join(".claude/ledger"),
            repository: paths.repository,
        };
        let config = Config {
            places,
            agents: Agents(paths.transcripts),
        };
        let store = Store::open(&paths.database)?.with(config.clone());
        Ok(Service {
            store: Arc::new(Mutex::new(store)),
            path: Arc::new(paths.database),
            config: Arc::new(config),
        })
    }

    fn lock(&self) -> MutexGuard<'_, Store> {
        self.store.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Takes up roles, words and templates from `main`; what is as before changes nothing. Gives what it could not take.
    pub fn load(&self, who: &Actor) -> pm_core::Result<Vec<String>> {
        load::from_main(&self.config.places.repository)?
            .iter()
            .map(|r| send(&self.store, who, None, r).map(|a| a.id))
            .collect()
    }

    /// Finds the agents of the runs which have none yet, by the token in their first message.
    pub fn link_agents(&self) -> pm_core::Result<usize> {
        let runs = self.lock().runs_without_agent()?;
        // Reading the transcripts takes its time: the store is free meanwhile.
        let found = self.config.agents.link(&runs);
        for (run, agent) in &found {
            let request = Request::LinkRun {
                run: run.clone(),
                agent: agent.clone(),
            };
            send(&self.store, &server(), None, &request)?;
        }
        Ok(found.len())
    }

    /// The user behind a request: by its token, or the human, when it comes from the page of this service.
    fn who(&self, http: &HttpRequest) -> pm_core::Result<Actor> {
        let header = |name: &str| http.headers().get(name).and_then(|v| v.to_str().ok());
        let refused = || Refusal::new(Code::NoUser, NO_USER);
        if http.headers().contains_key("Authorization") {
            let token = header("Authorization")
                .and_then(|v| v.strip_prefix("Bearer "))
                .ok_or_else(refused)?;
            return self.lock().identify(token.trim())?.ok_or_else(refused);
        }
        // Another page can send neither this header nor the origin of this one.
        let own = header("Host").map(|h| format!("http://{h}"));
        if header("X-PM-Request").is_some() && own.is_some() && header("Origin") == own.as_deref() {
            return Ok(Actor {
                user: "human".into(),
                run: None,
            });
        }
        Err(refused())
    }

    async fn read(
        &self,
        what: impl FnOnce(Reader) -> pm_core::Result<Value> + Send + 'static,
    ) -> Answered {
        let path = self.path.clone();
        let found = web::block(move || what(Reader::open(&path)?))
            .await
            .map_err(stopped)?;
        Ok(HttpResponse::Ok().json(found?))
    }

    async fn change(&self, http: &HttpRequest, status: StatusCode, request: Request) -> Answered {
        self.change_as(self.who(http)?, http, status, request).await
    }

    async fn change_as(
        &self,
        who: Actor,
        http: &HttpRequest,
        status: StatusCode,
        request: Request,
    ) -> Answered {
        let key = match http.headers().get("Idempotency-Key").map(|k| k.to_str()) {
            None => None,
            Some(Ok(key)) if (1..=200).contains(&key.len()) => Some(key.to_owned()),
            Some(_) => return Err(bad("Idempotency-Key is 1 to 200 plain characters.").into()),
        };
        let store = self.store.clone();
        let done = web::block(move || send(&store, &who, key.as_deref(), &request))
            .await
            .map_err(stopped)?;
        Ok(HttpResponse::build(status).json(done?))
    }
}

/// The service itself, for what no person does.
pub fn server() -> Actor {
    Actor {
        user: "server".into(),
        run: None,
    }
}

/// A refusal as an answer.
#[derive(Debug)]
struct Refused(Refusal);

type Answered = Result<HttpResponse, Refused>;

impl From<Refusal> for Refused {
    fn from(refusal: Refusal) -> Refused {
        Refused(refusal)
    }
}

impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

impl ResponseError for Refused {
    fn status_code(&self) -> StatusCode {
        StatusCode::from_u16(self.0.error.status()).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR)
    }

    fn error_response(&self) -> HttpResponse {
        if self.0.error == Code::Internal {
            eprintln!("pm-server: {}", self.0.message);
        }
        HttpResponse::build(self.status_code()).json(&self.0)
    }
}

fn bad(message: impl Into<String>) -> Refusal {
    Refusal::new(Code::BadRequest, message)
}

fn stopped(_: actix_web::error::BlockingError) -> Refusal {
    Refusal::new(
        Code::Internal,
        "The service failed; ask for the item to see whether it was changed.",
    )
}

/// The body, whatever its content type says. The error names the field.
fn body<T: DeserializeOwned>(bytes: &Bytes) -> Result<T, Refusal> {
    let bytes: &[u8] = if bytes.is_empty() { b"{}" } else { bytes };
    serde_json::from_slice(bytes).map_err(|e| bad(format!("The request is not well formed: {e}")))
}

fn question<T: DeserializeOwned>(http: &HttpRequest) -> Result<T, Refusal> {
    Ok(web::Query::<T>::from_query(http.query_string())
        .map_err(|e| bad(format!("The request is not well formed: {e}")))?
        .into_inner())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ItemsQuestion {
    kind: Option<String>,
    state: Option<String>,
    parent: Option<String>,
    q: Option<String>,
    after: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ItemQuestion {
    #[serde(default)]
    with: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ChangesQuestion {
    item: Option<String>,
    user: Option<String>,
    #[serde(default)]
    since: i64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct UsersQuestion {
    role: Option<String>,
}

async fn health(service: Data<Service>) -> Answered {
    service
        .read(|r| Ok(json!({ "version": env!("CARGO_PKG_VERSION"), "change": r.last_change()? })))
        .await
}

async fn items(service: Data<Service>, http: HttpRequest) -> Answered {
    let ItemsQuestion {
        kind,
        state,
        parent,
        q,
        after,
    } = question(&http)?;
    service
        .read(move |r| {
            r.items(&ItemFilter {
                kind,
                state,
                parent,
                q,
                after,
            })
        })
        .await
}

async fn item(service: Data<Service>, http: HttpRequest, id: Path<String>) -> Answered {
    let with = question::<ItemQuestion>(&http)?.with;
    service
        .read(move |r| {
            r.item(
                &id,
                &with
                    .split(',')
                    .filter(|w| !w.is_empty())
                    .collect::<Vec<_>>(),
            )
        })
        .await
}

async fn changes(service: Data<Service>, http: HttpRequest) -> Answered {
    let ChangesQuestion { item, user, since } = question(&http)?;
    service
        .read(move |r| r.changes(item.as_deref(), user.as_deref(), since))
        .await
}

async fn users(service: Data<Service>, http: HttpRequest) -> Answered {
    let role = question::<UsersQuestion>(&http)?.role;
    let (seen, now) = {
        let store = service.lock();
        (store.seen(), store.now())
    };
    let config = service.config.clone();
    service
        .read(move |r| r.team(role.as_deref(), &seen, &config.agents, now))
        .await
}

/// Bodies which are a request without its item.
macro_rules! bodies {
    ($($name:ident { $($(#[$attribute:meta])* $field:ident: $type:ty),* $(,)? })*) => {
        $(#[derive(Deserialize)] #[serde(deny_unknown_fields)] struct $name { $($(#[$attribute])* $field: $type),* })*
    };
}

bodies! {
    Nothing {}
    Words { text: String }
    Why { why: String }
    What { what: String }
    Role { role: String }
    Points { points: String, fault: Option<String> }
    Withdrawn { user: Option<String>, why: Option<String> }
    State { to: TaskState, why: Option<String> }
    Depend { on: String, kind: DependKind }
    On { on: String }
    Pattern { pattern: String }
    Waiver { rule: Code, why: String }
    Agent { agent: String }
    Hello { #[serde(default)] take_over: bool }
    Resume { #[serde(default)] new: bool }
}

async fn hello(service: Data<Service>, http: HttpRequest, bytes: Bytes) -> Answered {
    let Hello { take_over } = body(&bytes)?;
    // The one request without a token: it asks for one.
    let pm = Actor {
        user: "pm".into(),
        run: None,
    };
    service
        .change_as(pm, &http, StatusCode::CREATED, Request::Hello { take_over })
        .await
}

async fn load_templates(service: Data<Service>, http: HttpRequest) -> Answered {
    let (who, of) = (service.who(&http)?, service.clone());
    let loaded = web::block(move || of.load(&who)).await.map_err(stopped)??;
    Ok(HttpResponse::Ok().json(json!({ "loaded": loaded })))
}

async fn new_user(service: Data<Service>, http: HttpRequest, bytes: Bytes) -> Answered {
    let Role { role } = body(&bytes)?;
    service
        .change(&http, StatusCode::CREATED, Request::NewUser { role })
        .await
}

async fn user_verb(
    service: Data<Service>,
    http: HttpRequest,
    at: Path<(String, String)>,
    bytes: Bytes,
) -> Answered {
    let (user, verb) = at.into_inner();
    let request = match verb.as_str() {
        "retire" => Request::RetireUser {
            user,
            why: body::<Why>(&bytes)?.why,
        },
        "activate" => {
            body::<Nothing>(&bytes)?;
            Request::ActivateUser { user }
        }
        "resume" if !body::<Resume>(&bytes)?.new => {
            // Only asks which agent can go on.
            return service.read(move |r| r.open_run(&user)).await;
        }
        "resume" => Request::NewRun { user },
        _ => return no_such_address(http).await,
    };
    service.change(&http, StatusCode::OK, request).await
}

async fn link_run(
    service: Data<Service>,
    http: HttpRequest,
    run: Path<String>,
    bytes: Bytes,
) -> Answered {
    let request = Request::LinkRun {
        run: run.into_inner(),
        agent: body::<Agent>(&bytes)?.agent,
    };
    service.change(&http, StatusCode::OK, request).await
}

async fn new_task(service: Data<Service>, http: HttpRequest, bytes: Bytes) -> Answered {
    service
        .change(
            &http,
            StatusCode::CREATED,
            Request::NewTask {
                task: body(&bytes)?,
            },
        )
        .await
}

async fn set_fields(
    service: Data<Service>,
    http: HttpRequest,
    id: Path<String>,
    bytes: Bytes,
) -> Answered {
    let request = Request::SetFields {
        item: id.into_inner(),
        set: body(&bytes)?,
    };
    service.change(&http, StatusCode::OK, request).await
}

async fn write_section(
    service: Data<Service>,
    http: HttpRequest,
    at: Path<(String, String)>,
    bytes: Bytes,
) -> Answered {
    let ((item, name), write) = (at.into_inner(), body(&bytes)?);
    service
        .change(
            &http,
            StatusCode::OK,
            Request::WriteSection { item, name, write },
        )
        .await
}

async fn append_section(
    service: Data<Service>,
    http: HttpRequest,
    at: Path<(String, String)>,
    bytes: Bytes,
) -> Answered {
    let ((item, name), Words { text }) = (at.into_inner(), body(&bytes)?);
    service
        .change(
            &http,
            StatusCode::OK,
            Request::AppendSection { item, name, text },
        )
        .await
}

/// What is added to an item, or set.
async fn to_item(
    service: Data<Service>,
    http: HttpRequest,
    at: Path<(String, String)>,
    bytes: Bytes,
) -> Answered {
    let (item, part) = at.into_inner();
    let (status, request) = match part.as_str() {
        "log" => (
            StatusCode::CREATED,
            Request::Log {
                item,
                text: body::<Words>(&bytes)?.text,
            },
        ),
        "comments" => (
            StatusCode::CREATED,
            Request::Comment {
                item,
                text: body::<Words>(&bytes)?.text,
            },
        ),
        "links" => (
            StatusCode::CREATED,
            Request::AddLink {
                item,
                link: body(&bytes)?,
            },
        ),
        "claims" => (
            StatusCode::CREATED,
            Request::AddClaim {
                item,
                pattern: body::<Pattern>(&bytes)?.pattern,
            },
        ),
        "depends" => {
            let Depend { on, kind } = body(&bytes)?;
            (StatusCode::CREATED, Request::AddDepend { item, on, kind })
        }
        "waivers" => {
            let Waiver { rule, why } = body(&bytes)?;
            (StatusCode::CREATED, Request::Waive { item, rule, why })
        }
        "state" => {
            let State { to, why } = body(&bytes)?;
            (StatusCode::OK, Request::SetState { item, to, why })
        }
        _ => return no_such_address(http).await,
    };
    service.change(&http, status, request).await
}

async fn from_item(
    service: Data<Service>,
    http: HttpRequest,
    at: Path<(String, String)>,
    bytes: Bytes,
) -> Answered {
    let (item, part) = at.into_inner();
    let request = match part.as_str() {
        "links" => Request::RemoveLink {
            item,
            link: body(&bytes)?,
        },
        "claims" => Request::RemoveClaim {
            item,
            pattern: body::<Pattern>(&bytes)?.pattern,
        },
        "depends" => Request::RemoveDepend {
            item,
            on: body::<On>(&bytes)?.on,
        },
        _ => return no_such_address(http).await,
    };
    service.change(&http, StatusCode::OK, request).await
}

async fn dispatch(service: Data<Service>, http: HttpRequest, bytes: Bytes) -> Answered {
    service
        .change(
            &http,
            StatusCode::CREATED,
            Request::Dispatch {
                dispatch: body(&bytes)?,
            },
        )
        .await
}

async fn step_verb(
    service: Data<Service>,
    http: HttpRequest,
    at: Path<(String, String)>,
    bytes: Bytes,
) -> Answered {
    let (step, verb) = at.into_inner();
    let request = match verb.as_str() {
        "start" | "stop" => {
            body::<Nothing>(&bytes)?;
            if verb == "start" {
                Request::Start { step }
            } else {
                Request::Stop { step }
            }
        }
        "submit" => Request::Submit {
            step,
            submit: body(&bytes)?,
        },
        "pass" => Request::Pass {
            step,
            what: body::<What>(&bytes)?.what,
        },
        "return" => {
            let Points { points, fault } = body(&bytes)?;
            Request::Return {
                step,
                points,
                fault,
            }
        }
        "block" => Request::Block {
            step,
            why: body::<Why>(&bytes)?.why,
        },
        "skip" => Request::Skip {
            step,
            why: body::<Why>(&bytes)?.why,
        },
        "cause" => Request::Cause {
            step,
            text: body::<Words>(&bytes)?.text,
        },
        "withdraw" => {
            let Withdrawn { user, why } = body(&bytes)?;
            Request::Withdraw { step, user, why }
        }
        _ => return no_such_address(http).await,
    };
    service.change(&http, StatusCode::OK, request).await
}

/// What the checks of a hand-over would find now. Changes nothing.
async fn try_submit(
    service: Data<Service>,
    http: HttpRequest,
    step: Path<String>,
    bytes: Bytes,
) -> Answered {
    let request = Request::Submit {
        step: step.into_inner(),
        submit: body(&bytes)?,
    };
    let (who, of) = (service.who(&http)?, service.clone());
    let missing = web::block(move || {
        let checks = of.lock().checks(&who, &request)?;
        Ok::<_, Refusal>(
            checks
                .map(|c| c.run().missing().to_vec())
                .unwrap_or_default(),
        )
    });
    let missing = missing.await.map_err(stopped)??;
    Ok(HttpResponse::Ok().json(json!({ "missing": missing })))
}

async fn no_such_address(http: HttpRequest) -> Answered {
    Err(Refusal::new(
        Code::NotFound,
        format!("There is no {} {}.", http.method(), http.path()),
    )
    .into())
}

/// A page of another site can reach 127.0.0.1 under a name of its own; then the header `Host` has that name.
async fn only_this_machine(
    request: ServiceRequest,
    next: Next<impl actix_web::body::MessageBody + 'static>,
) -> Result<ServiceResponse<impl actix_web::body::MessageBody>, actix_web::Error> {
    let host = request
        .headers()
        .get("Host")
        .and_then(|h| h.to_str().ok())
        .unwrap_or_default();
    let name = host.rsplit_once(':').map_or(host, |(name, _)| name);
    if !matches!(name, "127.0.0.1" | "localhost") {
        return Err(Refused(bad("The service answers only to 127.0.0.1 and localhost.")).into());
    }
    next.call(request).await
}

/// All addresses of the service.
pub fn routes(service: Service) -> impl FnOnce(&mut web::ServiceConfig) {
    move |config| {
        let api = web::scope("/api")
            .wrap(from_fn(only_this_machine))
            .route("/health", web::get().to(health))
            .route("/hello", web::post().to(hello))
            .route("/items", web::get().to(items))
            .route("/items", web::post().to(new_task))
            .route("/items/{id}", web::get().to(item))
            .route("/items/{id}", web::patch().to(set_fields))
            .route("/items/{id}/sections/{name}", web::put().to(write_section))
            .route(
                "/items/{id}/sections/{name}/append",
                web::post().to(append_section),
            )
            .route("/items/{id}/{part}", web::post().to(to_item))
            .route("/items/{id}/{part}", web::delete().to(from_item))
            .route("/dispatch", web::post().to(dispatch))
            .route("/steps/{id}/submit/try", web::post().to(try_submit))
            .route("/steps/{id}/{verb}", web::post().to(step_verb))
            .route("/changes", web::get().to(changes))
            .route("/users", web::get().to(users))
            .route("/users", web::post().to(new_user))
            .route("/users/{id}/{verb}", web::post().to(user_verb))
            .route("/runs/{id}/link", web::post().to(link_run))
            .route("/templates/load", web::post().to(load_templates))
            .default_service(web::to(no_such_address));
        config
            .app_data(Data::new(service))
            .app_data(web::PayloadConfig::new(LARGEST))
            .service(api);
    }
}
