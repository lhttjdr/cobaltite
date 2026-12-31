//! Files at issues, tasks and deliveries (DESIGN.md, 4.9): upload, list, content. A file is never answered as a page: one from this
//! address could send what the page of the service sends, and would act as the human.

use crate::{Answered, Nothing, Service, bad, body, question, stopped};
use actix_web::http::StatusCode;
use actix_web::http::header::{
    CONTENT_DISPOSITION, CONTENT_SECURITY_POLICY, X_CONTENT_TYPE_OPTIONS,
};
use actix_web::web::{self, Bytes, Data, Path, Payload};
use actix_web::{HttpRequest, HttpResponse};
use pm_api::{FileKind, Refusal, Request};
use pm_core::Reader;
use pm_core::files::{self, FileFilter};
use serde::Deserialize;
use serde_json::Value;
use std::path::PathBuf;

impl Service {
    /// Where the hook writes the last messages of the agents.
    pub fn reports(&self) -> PathBuf {
        self.path.with_file_name("reports")
    }

    /// Takes up what the hook wrote.
    pub fn take_reports(&self) -> pm_core::Result<usize> {
        let mut store = self.lock();
        let done = store.take_reports(&self.reports());
        let over = done.is_ok() && !store.reports_wait();
        drop(store);
        match &done {
            Err(refusal) => self.say("REPORTS", Some(refusal.message.clone())),
            Ok(_) if over => self.say("REPORTS", None),
            Ok(_) => {}
        }
        done
    }

    pub(crate) fn file_lines(&self) -> Vec<(&'static str, String)> {
        Reader::open(&self.path)
            .and_then(|r| r.file_lines(&self.config.places.files, &self.reports()))
            .unwrap_or_else(|r| vec![("FILES", r.message)])
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Upload {
    kind: FileKind,
    name: String,
    /// UTC seconds: when it was last written where it comes from.
    made: i64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Which {
    kind: Option<FileKind>,
    newest: Option<u8>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Part {
    lines: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct To {
    item: String,
}

/// `D0412`
fn number(id: &str) -> pm_core::Result<i64> {
    id.strip_prefix('D')
        .and_then(|n| n.parse().ok())
        .ok_or_else(|| bad(format!("{id} is no number of a file: D0412.")))
}

async fn upload(
    service: Data<Service>,
    http: HttpRequest,
    item: Path<String>,
    content: Payload,
) -> Answered {
    let Upload { kind, name, made } = question(&http)?;
    // Before anything is written down: who asks.
    let who = service.who(&http)?;
    let content = match content.to_bytes_limited(kind.most()).await {
        Ok(Ok(content)) => content,
        Ok(Err(error)) => {
            return Err(bad(format!("The file did not come whole: {error}")).into());
        }
        Err(_) => return Err(files::too_large(kind, &name).into()),
    };
    let (of, item) = (service.clone(), item.into_inner());
    let laid = web::block(move || {
        let reader = Reader::open(&of.path)?;
        let places = &of.config.places;
        let words = reader.private_words()?;
        let mut file = files::lay(&places.files, kind, &name, &content, made, &words)?;
        file.commit = files::commit_of(&places.repository, &reader.worktree_of(&item)?);
        Ok::<_, Refusal>(Request::AddFile { item, file })
    });
    let request = laid.await.map_err(stopped)??;
    service
        .change_as(who, &http, StatusCode::CREATED, request)
        .await
}

async fn of_item(service: Data<Service>, http: HttpRequest, item: Path<String>) -> Answered {
    let Which { kind, newest } = question(&http)?;
    let filter = FileFilter {
        kind: kind.map(|k| k.name().to_owned()),
        newest: newest == Some(1),
    };
    service.read(move |r| r.files_of(&item, &filter)).await
}

async fn reports(service: Data<Service>, issue: Path<String>) -> Answered {
    service.read(move |r| r.reports_of(&issue)).await
}

async fn one(service: Data<Service>, id: Path<String>) -> Answered {
    let number = number(&id)?;
    service.read(move |r| r.file(number)).await
}

async fn content(service: Data<Service>, http: HttpRequest, id: Path<String>) -> Answered {
    let Part { lines } = question(&http)?;
    let number = number(&id)?;
    let of = service.clone();
    let found = web::block(move || {
        let reader = Reader::open(&of.path)?;
        let file = reader.file(number)?;
        let sum = file["sha256"].as_str().unwrap_or_default();
        let mut content = of.config.places.files.read(sum)?;
        // A word can have come into the list of the private ones after the file.
        if file["utf8"] == true {
            let text = String::from_utf8_lossy(&content).into_owned();
            content = reader.hidden()?.mask(text).into_bytes();
        }
        if let Some(lines) = lines {
            if file["kind"] == "picture" {
                return Err(bad("A picture has no lines."));
            }
            content = files::lines_of(&content, &lines)?;
        }
        Ok::<(Value, Vec<u8>), Refusal>((file, content))
    });
    let (file, content) = found.await.map_err(stopped)??;
    let word = |name: &str| file[name].as_str().unwrap_or_default();
    let media = match (word("kind"), file["utf8"] == true) {
        ("picture", _) => word("type"),
        (_, true) => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    };
    // The name has only letters which mean nothing here: it was looked at when the file came.
    Ok(HttpResponse::Ok()
        .content_type(media)
        .insert_header((X_CONTENT_TYPE_OPTIONS, "nosniff"))
        .insert_header((
            CONTENT_DISPOSITION,
            format!("attachment; filename=\"{}\"", word("name")),
        ))
        .insert_header((CONTENT_SECURITY_POLICY, "default-src 'none'; sandbox"))
        .insert_header(("Cross-Origin-Resource-Policy", "same-origin"))
        .body(content))
}

async fn act(
    service: Data<Service>,
    http: HttpRequest,
    at: Path<(String, String)>,
    bytes: Bytes,
) -> Answered {
    let (id, verb) = at.into_inner();
    let file = number(&id)?;
    let request = match verb.as_str() {
        "withdraw" => {
            body::<Nothing>(&bytes)?;
            Request::WithdrawFile { file }
        }
        "move" => Request::MoveFile {
            file,
            item: body::<To>(&bytes)?.item,
        },
        _ => return crate::no_such_address(http).await,
    };
    service.change(&http, StatusCode::OK, request).await
}

/// Before the addresses with a part of an item, which would take these for one.
pub(crate) fn routes(config: &mut web::ServiceConfig) {
    config
        .route("/items/{id}/files", web::post().to(upload))
        .route("/items/{id}/files", web::get().to(of_item))
        .route("/issues/{id}/reports", web::get().to(reports))
        .route("/files/{id}", web::get().to(one))
        .route("/files/{id}/content", web::get().to(content))
        .route("/files/{id}/{verb}", web::post().to(act));
}
