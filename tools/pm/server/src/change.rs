//! What the user writes on the board (DESIGN.md, 7.1 and slice B-3). Its rules are in `pm-core`, `change.rs`.

use crate::{Answered, Service, body};
use actix_web::HttpRequest;
use actix_web::http::StatusCode;
use actix_web::web::{self, Bytes, Data, Path};
use pm_api::Request;
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Chosen {
    #[serde(alias = "task")] // as `pm sprint choose` sends it
    issue: String,
    why: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Reason {
    why: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Nothing {}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Ended {
    reached: bool,
    why: Option<String>,
}

type Asked = (Data<Service>, HttpRequest, Path<String>, Bytes);

async fn send(service: Data<Service>, http: HttpRequest, request: Request) -> Answered {
    service.change(&http, StatusCode::OK, request).await
}

async fn shift((service, http, id, bytes): Asked) -> Answered {
    let (task, by) = (id.into_inner(), body(&bytes)?);
    send(service, http, Request::Move { task, by }).await
}

async fn flag((service, http, id, bytes): Asked) -> Answered {
    let (item, set) = (id.into_inner(), body(&bytes)?);
    send(service, http, Request::SetFlag { item, set }).await
}

async fn unflag((service, http, id, bytes): Asked) -> Answered {
    let (item, Reason { why }) = (id.into_inner(), body(&bytes)?);
    send(service, http, Request::TakeFlag { item, why }).await
}

async fn choose((service, http, id, bytes): Asked) -> Answered {
    let (sprint, Chosen { issue: task, why }) = (id.into_inner(), body(&bytes)?);
    send(service, http, Request::ChooseTask { sprint, task, why }).await
}

async fn remove((service, http, id, bytes): Asked) -> Answered {
    let (sprint, Chosen { issue: task, why }) = (id.into_inner(), body(&bytes)?);
    send(service, http, Request::UnchooseTask { sprint, task, why }).await
}

async fn start((service, http, id, bytes): Asked) -> Answered {
    let (sprint, Nothing {}) = (id.into_inner(), body(&bytes)?);
    send(service, http, Request::StartSprint { sprint }).await
}

async fn end((service, http, id, bytes): Asked) -> Answered {
    let (sprint, Ended { reached, why }) = (id.into_inner(), body(&bytes)?);
    let request = Request::EndSprint {
        sprint,
        reached,
        why,
    };
    send(service, http, request).await
}

/// Before the addresses of `lib.rs`, some of which take any last word.
pub(crate) fn routes(config: &mut web::ServiceConfig) {
    config
        .route("/tasks/{id}/move", web::post().to(shift))
        .route("/items/{id}/flag", web::post().to(flag))
        .route("/items/{id}/unflag", web::post().to(unflag))
        .route("/sprints/{day}/choose", web::post().to(choose))
        .route("/sprints/{day}/remove", web::post().to(remove))
        .route("/sprints/{day}/start", web::post().to(start))
        .route("/sprints/{day}/end", web::post().to(end));
}
