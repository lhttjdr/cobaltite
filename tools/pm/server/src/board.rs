//! What the screens read (DESIGN.md, 7.6). The form of the answers is that of `pm_api::board`.

use crate::{Answered, Refused, Service, question, stopped};
use actix_web::http::header;
use actix_web::web::{self, Data, Path};
use actix_web::{HttpRequest, HttpResponse};
use pm_core::board::Around;
use pm_core::{BacklogQuestion, BoardQuestion, Reader};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::PoisonError;
use std::time::{SystemTime, UNIX_EPOCH};

impl Service {
    pub(crate) fn workflow_fault(&self) -> Option<String> {
        let own = self.own.lock().unwrap_or_else(PoisonError::into_inner);
        own.get("WORKFLOW").cloned()
    }

    /// The differences of `roles.toml` and `.claude/agents` on `main`, as one text (2.7).
    pub(crate) fn roles_fault(&self) -> Option<String> {
        let own = self.own.lock().unwrap_or_else(PoisonError::into_inner);
        own.get("AGENTS").cloned()
    }

    /// The clock of the system, as in machines.rs: a pass or a backup holds the store for seconds, and this is no place to wait.
    pub(crate) fn clock() -> i64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs() as i64)
    }

    /// Reads one answer, with what is not in the database, and without a tag: for what rests on more than the tag knows, such as
    /// the index of the search.
    pub(crate) async fn read_around<T: Serialize>(
        &self,
        what: impl FnOnce(&Reader, &Around<'_>) -> pm_core::Result<T> + Send + 'static,
    ) -> Answered {
        let (workflow_fault, roles_fault, now) =
            (self.workflow_fault(), self.roles_fault(), Self::clock());
        let epics = self
            .epics
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        let (config, service) = (self.config.clone(), self.clone());
        self.read(move |reader| {
            let tests = service.machines().begun_tests(now).unwrap_or_default();
            let around = Around {
                agents: &config.agents,
                epics: &epics,
                workflow_fault,
                roles_fault,
                ledger: &config.places.ledger,
                repository: &config.places.repository,
                tests,
                now,
            };
            Ok(json!(what(&reader, &around)?))
        })
        .await
    }

    /// Reads one answer, with what is not in the database. A page which has it already gets 304 before anything is worked out.
    async fn screen<T: Serialize>(
        &self,
        http: &HttpRequest,
        what: impl FnOnce(&Reader, &Around<'_>) -> pm_core::Result<T> + Send + 'static,
    ) -> Answered {
        let (fault, roles_fault) = (self.workflow_fault(), self.roles_fault());
        let tag = self
            .tag(http, Self::clock(), fault.as_deref(), roles_fault.as_deref())
            .await?;
        let has_it = http
            .headers()
            .get(header::IF_NONE_MATCH)
            .and_then(|v| v.to_str().ok())
            .is_some_and(|v| {
                v.split(',')
                    .any(|t| t.trim().trim_start_matches("W/") == tag)
            });
        if has_it {
            return Ok(HttpResponse::NotModified()
                .insert_header((header::ETAG, tag))
                .insert_header((header::CACHE_CONTROL, "no-cache"))
                .finish());
        }
        let mut answer = self.read_around(what).await?;
        // It was read after the tag was made: at worst the page asks once more.
        let headers = answer.headers_mut();
        if let Ok(tag) = tag.parse() {
            headers.insert(header::ETAG, tag);
        }
        headers.insert(
            header::CACHE_CONTROL,
            header::HeaderValue::from_static("no-cache"),
        );
        Ok(answer)
    }

    /// Changes with each thing on which an answer rests: the program, what is asked, the last change, the lines of the PM about the
    /// deliveries, a fault of the workflow. What has no such mark (agents, branches, the clock) is looked at anew each minute.
    async fn tag(
        &self,
        http: &HttpRequest,
        now: i64,
        fault: Option<&str>,
        roles_fault: Option<&str>,
    ) -> Result<String, Refused> {
        let (path, folder) = (self.path.clone(), self.config.places.ledger.join("it"));
        let marks = web::block(move || {
            let change = Reader::open(&path)?.last_change()?;
            let files = std::fs::read_dir(folder).into_iter().flatten().flatten();
            let mut files: Vec<_> = files
                .filter_map(|f| {
                    let about = f.metadata().ok()?;
                    Some((f.file_name(), about.len(), about.modified().ok()?))
                })
                .collect();
            files.sort();
            pm_core::Result::Ok((change, files))
        });
        let marks = marks.await.map_err(stopped)??;
        let mut hash = DefaultHasher::new();
        let program = env!("CARGO_PKG_VERSION");
        (
            program,
            self.started,
            http.uri().to_string(),
            marks,
            now / 60,
            fault,
            roles_fault,
        )
            .hash(&mut hash);
        Ok(format!("\"{:016x}\"", hash.finish()))
    }
}

async fn board(service: Data<Service>, http: HttpRequest) -> Answered {
    let asked: BoardQuestion = question(&http)?;
    service.screen(&http, move |r, a| r.board(&asked, a)).await
}

async fn backlog(service: Data<Service>, http: HttpRequest) -> Answered {
    let asked: BacklogQuestion = question(&http)?;
    service
        .screen(&http, move |r, a| r.backlog(&asked, a))
        .await
}

async fn issue(service: Data<Service>, http: HttpRequest, id: Path<String>) -> Answered {
    service.screen(&http, move |r, a| r.issue(&id, a)).await
}

async fn workflow(service: Data<Service>, http: HttpRequest) -> Answered {
    service.screen(&http, |r, a| r.workflow(a)).await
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
        .screen(&http, move |r, a| {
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

async fn person(service: Data<Service>, http: HttpRequest, id: Path<String>) -> Answered {
    let seen = service.last_calls();
    service
        .screen(&http, move |r, a| r.person(&id, a, &seen))
        .await
}

async fn role(service: Data<Service>, http: HttpRequest, id: Path<String>) -> Answered {
    let seen = service.last_calls();
    service
        .screen(&http, move |r, a| r.role_page(&id, a, &seen))
        .await
}

pub(crate) fn routes(config: &mut web::ServiceConfig) {
    config
        .route("/board", web::get().to(board))
        .route("/backlog", web::get().to(backlog))
        .route("/issues/{id}", web::get().to(issue))
        .route("/people", web::get().to(people))
        .route("/people/{id}", web::get().to(person))
        .route("/roles/{role}", web::get().to(role))
        .route("/workflow", web::get().to(workflow));
}
