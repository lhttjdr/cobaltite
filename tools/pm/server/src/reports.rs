//! What the pages 测试机, 成本 and 时间线 read. The form of the answers is that of `pm_api::reports`.

use crate::{Answered, Service, question, stopped};
use actix_web::web::{self, Data};
use actix_web::{HttpRequest, HttpResponse};
use pm_core::Reader;
use pm_core::board::{Around, Epics};
use pm_core::reports::MachineCost;
use serde::Deserialize;
use serde_json::json;
use std::sync::PoisonError;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Nothing {}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CostQuestion {
    day: Option<String>,
}

async fn pool(service: Data<Service>, http: HttpRequest) -> Answered {
    let Nothing {} = question(&http)?;
    let (path, now) = (service.path.clone(), service.now());
    let read = web::block(move || {
        let reader = Reader::open(&path)?;
        Ok::<_, pm_api::Refusal>((reader.names()?, reader.head(now)?))
    });
    let (names, head) = read.await.map_err(stopped)??;
    // The names are read before: the machines answer the scripts, which wait only two seconds.
    let mut pool = service
        .at_machines(move |m, now| m.pool(&names, now))
        .await?;
    pool.head = head;
    Ok(HttpResponse::Ok().json(pool))
}

async fn cost(service: Data<Service>, http: HttpRequest) -> Answered {
    let CostQuestion { day } = question(&http)?;
    let (asked, usage) = (day.clone(), service.usage.clone());
    let machines = service
        .at_machines(move |m, now| Ok((MachineCost::of(m, asked.as_deref(), now)?, now)))
        .await?;
    service
        .read(move |r| {
            Ok(json!(r.cost(
                day.as_deref(),
                &usage,
                &machines.0,
                machines.1
            )?))
        })
        .await
}

async fn time(service: Data<Service>, http: HttpRequest) -> Answered {
    let Nothing {} = question(&http)?;
    let workflow_fault = {
        let own = service.own.lock().unwrap_or_else(PoisonError::into_inner);
        own.get("WORKFLOW").cloned()
    };
    let (config, now) = (service.config.clone(), service.lock().now());
    service
        .read(move |reader| {
            let around = Around {
                agents: &config.agents,
                epics: &Epics::default(), // not shown here
                workflow_fault,
                ledger: &config.places.ledger,
                repository: &config.places.repository,
                now,
            };
            Ok(json!(reader.times(&around)?))
        })
        .await
}

pub(crate) fn routes(config: &mut web::ServiceConfig) {
    config
        .route("/pool", web::get().to(pool))
        .route("/cost", web::get().to(cost))
        .route("/time", web::get().to(time));
}
