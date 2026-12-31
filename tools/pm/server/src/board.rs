//! What the screens read (DESIGN.md, 7.6). The form of the answers is that of `pm_api::board`.

use crate::{Answered, Service, question};
use actix_web::HttpRequest;
use actix_web::web::{self, Data, Path};
use pm_core::board::Around;
use pm_core::{BacklogQuestion, BoardQuestion, Reader};
use serde::Serialize;
use serde_json::json;
use std::sync::PoisonError;
use std::time::{SystemTime, UNIX_EPOCH};

impl Service {
    /// Reads one answer, with what is not in the database.
    async fn screen<T: Serialize>(
        &self,
        what: impl FnOnce(&Reader, &Around<'_>) -> pm_core::Result<T> + Send + 'static,
    ) -> Answered {
        let workflow_fault = {
            let own = self.own.lock().unwrap_or_else(PoisonError::into_inner);
            own.get("WORKFLOW").cloned()
        };
        let epics = {
            let epics = self.epics.lock().unwrap_or_else(PoisonError::into_inner);
            epics.clone()
        };
        // The clock of the system, as in machines.rs: a pass or a backup holds the store for seconds, and this is no place to wait.
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs() as i64);
        let (config, service) = (self.config.clone(), self.clone());
        self.read(move |reader| {
            let tests = service.machines().begun_tests(now).unwrap_or_default();
            let around = Around {
                agents: &config.agents,
                epics: &epics,
                workflow_fault,
                ledger: &config.places.ledger,
                repository: &config.places.repository,
                tests,
                now,
            };
            Ok(json!(what(&reader, &around)?))
        })
        .await
    }
}

async fn board(service: Data<Service>, http: HttpRequest) -> Answered {
    let asked: BoardQuestion = question(&http)?;
    service.screen(move |r, a| r.board(&asked, a)).await
}

async fn backlog(service: Data<Service>, http: HttpRequest) -> Answered {
    let asked: BacklogQuestion = question(&http)?;
    service.screen(move |r, a| r.backlog(&asked, a)).await
}

async fn issue(service: Data<Service>, id: Path<String>) -> Answered {
    service.screen(move |r, a| r.issue(&id, a)).await
}

async fn workflow(service: Data<Service>) -> Answered {
    service.screen(|r, a| r.workflow(a)).await
}

pub(crate) fn routes(config: &mut web::ServiceConfig) {
    config
        .route("/board", web::get().to(board))
        .route("/backlog", web::get().to(backlog))
        .route("/issues/{id}", web::get().to(issue))
        .route("/workflow", web::get().to(workflow));
}
