//! The HTTP side (DESIGN.md, section 7). It translates requests and answers; what they mean is in `pm-core`.

use actix_web::dev::{ServiceRequest, ServiceResponse};
use actix_web::http::StatusCode;
use actix_web::middleware::{Next, from_fn};
use actix_web::web::{self, Bytes, Data, Path};
use actix_web::{HttpRequest, HttpResponse, ResponseError};
use pm_api::{Actor, Code, Refusal, Request, Text, WriteSection};
use pm_core::{ItemFilter, Reader, Store};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};

/// Who sends a request, by its token or as the page of the human.
pub type Who = Arc<dyn Fn(&HttpRequest) -> Option<Actor> + Send + Sync>;

/// The tokens come with the dispatch (slice 1b). Until then nobody is known, and the service only reads.
pub fn nobody() -> Who {
    Arc::new(|_| None)
}

const NO_USER: &str = "No user: give your token (pm -t …). Without it you can only read. The token of an ended run is void; ask the PM.";
/// Long texts are whole requests; the largest of the old ledger has less than 1 MB.
const LARGEST: usize = 8 << 20;

#[derive(Clone)]
pub struct Service {
    store: Arc<Mutex<Store>>,
    path: Arc<PathBuf>,
    who: Who,
}

impl Service {
    pub fn open(path: PathBuf, who: Who) -> pm_core::Result<Service> {
        Ok(Service {
            store: Arc::new(Mutex::new(Store::open(&path)?)),
            path: Arc::new(path),
            who,
        })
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
        let who = (self.who)(http).ok_or_else(|| Refusal::new(Code::NoUser, NO_USER))?;
        let key = match http.headers().get("Idempotency-Key").map(|k| k.to_str()) {
            None => None,
            Some(Ok(key)) if (1..=200).contains(&key.len()) => Some(key.to_owned()),
            Some(_) => return Err(bad("Idempotency-Key is 1 to 200 plain characters.").into()),
        };
        let store = self.store.clone();
        // A panic in a change rolled it back: the store is as good as before.
        let done = web::block(move || {
            store.lock().unwrap_or_else(PoisonError::into_inner).change(
                &who,
                key.as_deref(),
                &request,
            )
        });
        Ok(HttpResponse::build(status).json(done.await.map_err(stopped)??))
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
    service.read(move |r| r.users(role.as_deref())).await
}

async fn new_user(service: Data<Service>, http: HttpRequest, bytes: Bytes) -> Answered {
    service
        .change(&http, StatusCode::CREATED, Request::NewUser(body(&bytes)?))
        .await
}

async fn new_task(service: Data<Service>, http: HttpRequest, bytes: Bytes) -> Answered {
    service
        .change(&http, StatusCode::CREATED, Request::NewTask(body(&bytes)?))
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
    let ((item, name), write) = (at.into_inner(), body::<WriteSection>(&bytes)?);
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
    let ((item, name), append) = (at.into_inner(), body::<Text>(&bytes)?);
    service
        .change(
            &http,
            StatusCode::OK,
            Request::AppendSection { item, name, append },
        )
        .await
}

async fn log(
    service: Data<Service>,
    http: HttpRequest,
    id: Path<String>,
    bytes: Bytes,
) -> Answered {
    let request = Request::Log {
        item: id.into_inner(),
        text: body(&bytes)?,
    };
    service.change(&http, StatusCode::CREATED, request).await
}

async fn comment(
    service: Data<Service>,
    http: HttpRequest,
    id: Path<String>,
    bytes: Bytes,
) -> Answered {
    let request = Request::Comment {
        item: id.into_inner(),
        text: body(&bytes)?,
    };
    service.change(&http, StatusCode::CREATED, request).await
}

async fn add_link(
    service: Data<Service>,
    http: HttpRequest,
    id: Path<String>,
    bytes: Bytes,
) -> Answered {
    let request = Request::AddLink {
        item: id.into_inner(),
        link: body(&bytes)?,
    };
    service.change(&http, StatusCode::CREATED, request).await
}

async fn remove_link(
    service: Data<Service>,
    http: HttpRequest,
    id: Path<String>,
    bytes: Bytes,
) -> Answered {
    let request = Request::RemoveLink {
        item: id.into_inner(),
        link: body(&bytes)?,
    };
    service.change(&http, StatusCode::OK, request).await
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
            .route("/items", web::get().to(items))
            .route("/items", web::post().to(new_task))
            .route("/items/{id}", web::get().to(item))
            .route("/items/{id}", web::patch().to(set_fields))
            .route("/items/{id}/sections/{name}", web::put().to(write_section))
            .route(
                "/items/{id}/sections/{name}/append",
                web::post().to(append_section),
            )
            .route("/items/{id}/log", web::post().to(log))
            .route("/items/{id}/comments", web::post().to(comment))
            .route("/items/{id}/links", web::post().to(add_link))
            .route("/items/{id}/links", web::delete().to(remove_link))
            .route("/changes", web::get().to(changes))
            .route("/users", web::get().to(users))
            .route("/users", web::post().to(new_user))
            .default_service(web::to(no_such_address));
        config
            .app_data(Data::new(service))
            .app_data(web::PayloadConfig::new(LARGEST))
            .service(api);
    }
}
