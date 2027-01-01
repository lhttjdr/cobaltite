//! The code screen's addresses: places, tree, refs, diff, graph (DESIGN.md 7.9). Only reading.

use crate::{Answered, Service, question};
use actix_web::{HttpRequest, HttpResponse};
use actix_web::web::{self, Data};
use pm_core::leads::{GraphAsked, GraphTool};
use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NoQuestion {}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TreeQuestion {
    place: String,
    dir: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DiffQuestion {
    from: String,
    to: String,
    path: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GraphQuestion {
    path: String,
    tree: String,
    program: String,
}

async fn places(service: Data<Service>, http: HttpRequest) -> Answered {
    let _: NoQuestion = question(&http)?;
    let leads = service.leads.clone();
    service.read(move |r| leads.code_places(&r)).await
}

async fn tree(service: Data<Service>, http: HttpRequest) -> Answered {
    let q: TreeQuestion = question(&http)?;
    let leads = service.leads.clone();
    service
        .read(move |_| leads.code_tree(&q.place, q.dir.as_deref()))
        .await
}

async fn refs(service: Data<Service>, http: HttpRequest) -> Answered {
    let _: NoQuestion = question(&http)?;
    let leads = service.leads.clone();
    service.read(move |r| leads.refs(&r)).await
}

async fn diff(service: Data<Service>, http: HttpRequest) -> Answered {
    let q: DiffQuestion = question(&http)?;
    let leads = service.leads.clone();
    service
        .read(move |r| leads.diff(&r, &q.from, &q.to, q.path.as_deref()))
        .await
}

/// Like `Service::read`, but the handler masks what the design says itself (the graph echoes `path`, `place` and `program`).
async fn read_raw(
    service: &Service,
    what: impl FnOnce(pm_core::Reader) -> pm_core::Result<Value> + Send + 'static,
) -> Answered {
    let path = service.path.clone();
    let found = web::block(move || {
        let reader = pm_core::Reader::open(&path)?;
        what(reader)
    });
    Ok(HttpResponse::Ok().json(found.await.map_err(crate::stopped)??))
}

async fn graph(service: Data<Service>, http: HttpRequest) -> Answered {
    let q: GraphQuestion = question(&http)?;
    let leads = service.leads.clone();
    let tool = GraphTool {
        program: service.tools.cobaltite.clone(),
        graphs: service.path.with_file_name("graphs"),
        timeout_secs: 60,
    };
    let slot = service
        .graph_slots
        .clone()
        .acquire_owned()
        .await
        .map_err(|_| {
            pm_api::Refusal::new(
                pm_api::Code::Internal,
                "The service failed; ask for the item to see whether it was changed.",
            )
        })?;
    let asked = GraphAsked {
        path: q.path,
        tree: q.tree,
        program: q.program,
    };
    let answer = read_raw(&service, move |r| leads.graph(&r, &asked, &tool)).await;
    drop(slot);
    answer
}

pub(crate) fn routes(config: &mut web::ServiceConfig) {
    config
        .route("/code/places", web::get().to(places))
        .route("/code/tree", web::get().to(tree))
        .route("/code/refs", web::get().to(refs))
        .route("/code/diff", web::get().to(diff))
        .route("/code/graph", web::get().to(graph));
}
