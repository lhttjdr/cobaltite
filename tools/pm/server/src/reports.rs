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
        let (workflow_fault, roles_fault) = {
            let own = self.own.lock().unwrap_or_else(PoisonError::into_inner);
            (own.get("WORKFLOW").cloned(), own.get("AGENTS").cloned())
        };
        let service = self.clone();
        let (config, path, now) = (self.config.clone(), self.path.clone(), self.now());
        let read = web::block(move || {
            let tests = service.machines().begun_tests(now).unwrap_or_default();
            let around = Around {
                agents: &config.agents,
                epics: &Epics::default(), // not shown here
                workflow_fault,
                roles_fault,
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

async fn burn(service: Data<Service>, http: HttpRequest) -> Answered {
    let Nothing {} = question(&http)?;
    let history = service.history.clone();
    let burn = service
        .look(move |r, around| r.burn(&history, around))
        .await?;
    Ok(HttpResponse::Ok().json(burn))
}

async fn ages(service: Data<Service>, http: HttpRequest) -> Answered {
    let Nothing {} = question(&http)?;
    let history = service.history.clone();
    let ages = service
        .look(move |r, around| r.ages(&history, around))
        .await?;
    Ok(HttpResponse::Ok().json(ages))
}

async fn returns(service: Data<Service>, http: HttpRequest) -> Answered {
    let Nothing {} = question(&http)?;
    let returns = service.look(|r, around| r.returns(around)).await?;
    Ok(HttpResponse::Ok().json(returns))
}

async fn estimates(service: Data<Service>, http: HttpRequest) -> Answered {
    let Nothing {} = question(&http)?;
    let history = service.history.clone();
    let estimates = service
        .look(move |r, around| r.estimates(&history, around))
        .await?;
    Ok(HttpResponse::Ok().json(estimates))
}

async fn load(service: Data<Service>, http: HttpRequest) -> Answered {
    let Nothing {} = question(&http)?;
    let history = service.history.clone();
    let waits = service
        .at_machines(|m, now| m.waits(now - 24 * 3600))
        .await?;
    let load = service
        .look(move |r, around| r.load(&history, &waits, around))
        .await?;
    Ok(HttpResponse::Ok().json(load))
}

async fn path(service: Data<Service>, http: HttpRequest) -> Answered {
    let Nothing {} = question(&http)?;
    let history = service.history.clone();
    let path = service
        .look(move |r, around| r.path(&history, around))
        .await?;
    Ok(HttpResponse::Ok().json(path))
}

async fn wbs(service: Data<Service>, http: HttpRequest) -> Answered {
    let Nothing {} = question(&http)?;
    let history = service.history.clone();
    let wbs = service
        .look(move |r, around| r.wbs(&history, around))
        .await?;
    Ok(HttpResponse::Ok().json(wbs))
}

impl Service {
    /// The charts read each hour of the history of the ledger once: before somebody asks for them.
    pub fn read_the_history(&self) -> pm_core::Result<()> {
        self.history.warm(self.now())
    }
}

pub(crate) fn routes(config: &mut web::ServiceConfig) {
    config
        .route("/pool", web::get().to(pool))
        .route("/cost", web::get().to(cost))
        .route("/ages", web::get().to(ages))
        .route("/burn", web::get().to(burn))
        .route("/estimates", web::get().to(estimates))
        .route("/load", web::get().to(load))
        .route("/path", web::get().to(path))
        .route("/returns", web::get().to(returns))
        .route("/wbs", web::get().to(wbs))
        .route("/time", web::get().to(time));
}
