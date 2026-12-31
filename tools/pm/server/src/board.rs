//! What the screens read (DESIGN.md, 7.6). The form of the answers is that of `pm_api::board`.

use crate::{Answered, Service, question};
use actix_web::HttpRequest;
use actix_web::web::{self, Data, Path};
use pm_core::board::Around;
use pm_core::{BacklogQuestion, BoardQuestion, Reader};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::HashMap;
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
        let config = self.config.clone();
        self.read(move |reader| {
            let around = Around {
                agents: &config.agents,
                epics: &epics,
                workflow_fault,
                ledger: &config.places.ledger,
                repository: &config.places.repository,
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

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
struct PeopleQuestion {
    role: Option<String>,
    /// 1 or 0; left out: both.
    free: Option<u8>,
    active: Option<u8>,
}

impl Service {
    /// The last calls of the runs. A pass over the files holds the store for seconds: nobody has a run then.
    fn last_calls(&self) -> HashMap<String, i64> {
        self.store.try_lock().map(|s| s.seen()).unwrap_or_default()
    }
}

async fn people(service: Data<Service>, http: HttpRequest) -> Answered {
    let asked: PeopleQuestion = question(&http)?;
    let seen = service.last_calls();
    let fits = |wanted: Option<u8>, is: bool| wanted.is_none_or(|w| (w == 1) == is);
    service
        .screen(move |r, a| {
            let mut found = r.people(a, &seen)?;
            found.people.retain(|p| {
                asked.role.as_ref().is_none_or(|r| p.role.id == *r)
                    && fits(
                        asked.free,
                        p.active && p.state.as_deref().is_none_or(|s| s == "free"),
                    )
                    && fits(asked.active, p.active)
            });
            Ok(found)
        })
        .await
}

async fn person(service: Data<Service>, id: Path<String>) -> Answered {
    let seen = service.last_calls();
    service.screen(move |r, a| r.person(&id, a, &seen)).await
}

pub(crate) fn routes(config: &mut web::ServiceConfig) {
    config
        .route("/board", web::get().to(board))
        .route("/backlog", web::get().to(backlog))
        .route("/issues/{id}", web::get().to(issue))
        .route("/people", web::get().to(people))
        .route("/people/{id}", web::get().to(person))
        .route("/workflow", web::get().to(workflow));
}
