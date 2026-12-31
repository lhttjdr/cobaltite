//! What the pages 测试机, 成本 and 时间线 read. The form of the answers is that of `pm_api::reports`.

use crate::{Answered, Refused, Service, question, stopped};
use actix_web::web::{self, Data};
use actix_web::{HttpRequest, HttpResponse};
use pm_core::Reader;
use pm_core::board::{Around, Epics};
use pm_core::reports::MachineCost;
use serde::Deserialize;
use std::sync::PoisonError;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Nothing {}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CostQuestion {
    day: Option<String>,
}

impl Service {
    /// Reads with what is not in the database.
    async fn look<T: Send + 'static>(
        &self,
        what: impl FnOnce(&Reader, &Around<'_>) -> pm_core::Result<T> + Send + 'static,
    ) -> Result<T, Refused> {
        let workflow_fault = {
            let own = self.own.lock().unwrap_or_else(PoisonError::into_inner);
            own.get("WORKFLOW").cloned()
        };
        let service = self.clone();
        let (config, path, now) = (self.config.clone(), self.path.clone(), self.now());
        let read = web::block(move || {
            let tests = service.machines().begun_tests(now).unwrap_or_default();
            let around = Around {
                agents: &config.agents,
                epics: &Epics::default(), // not shown here
                workflow_fault,
                ledger: &config.places.ledger,
                repository: &config.places.repository,
                tests,
                now,
            };
            what(&Reader::open(&path)?, &around)
        });
        Ok(read.await.map_err(stopped)??)
    }
}

async fn pool(service: Data<Service>, http: HttpRequest) -> Answered {
    let Nothing {} = question(&http)?;
    // The names are read before: the machines answer the scripts, which wait only two seconds.
    let (head, names) = service.look(|r, around| r.frame(around)).await?;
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
        .at_machines(move |m, now| MachineCost::of(m, asked.as_deref(), now))
        .await?;
    let cost = service
        .look(move |r, around| r.cost(day.as_deref(), &usage, &machines, around))
        .await?;
    Ok(HttpResponse::Ok().json(cost))
}

async fn time(service: Data<Service>, http: HttpRequest) -> Answered {
    let Nothing {} = question(&http)?;
    let times = service.look(|r, around| r.times(around)).await?;
    Ok(HttpResponse::Ok().json(times))
}

pub(crate) fn routes(config: &mut web::ServiceConfig) {
    config
        .route("/pool", web::get().to(pool))
        .route("/cost", web::get().to(cost))
        .route("/time", web::get().to(time));
}
