//! What the words of a text lead to, and the files and commits behind them (DESIGN.md, 7.8). Only reading.

use crate::{Answered, Service, bad, question};
use actix_web::HttpRequest;
use actix_web::web::{self, Data, Path};
use pm_core::leads::Asked;
use pm_core::search::as_on_the_board;
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FileQuestion {
    path: String,
    rev: Option<String>,
    of: Option<String>,
    tree: Option<String>,
    from: Option<usize>,
    /// Where the screen puts the eye; it changes nothing here.
    #[serde(rename = "line")]
    _line: Option<usize>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CommitQuestion {
    path: Option<String>,
}

/// `of=T1310&w=…&w=…`
async fn resolve(service: Data<Service>, http: HttpRequest) -> Answered {
    let asked: Vec<(String, String)> = question(&http)?;
    let (mut words, mut of) = (Vec::new(), None);
    for (name, value) in asked {
        match name.as_str() {
            "w" => words.push(value),
            "of" => of = Some(value),
            _ => return Err(bad(format!("{name} is not known: of, w.")).into()),
        }
    }
    let leads = service.leads.clone();
    let found = move |reader: &pm_core::Reader, around: &pm_core::board::Around<'_>| {
        let mut found = leads.resolve(reader, &words, of.as_deref())?;
        as_on_the_board(reader, around, &mut found)?;
        Ok(found)
    };
    service.read_around(found).await
}

async fn file(service: Data<Service>, http: HttpRequest) -> Answered {
    let asked: FileQuestion = question(&http)?;
    let asked = Asked {
        path: asked.path,
        rev: asked.rev,
        of: asked.of,
        tree: asked.tree,
        from: asked.from.unwrap_or(1),
    };
    let leads = service.leads.clone();
    service.read(move |r| leads.file(&r, &asked)).await
}

async fn commit(service: Data<Service>, http: HttpRequest, id: Path<String>) -> Answered {
    let CommitQuestion { path } = question(&http)?;
    let leads = service.leads.clone();
    service
        .read(move |r| leads.commit(&r, &id, path.as_deref()))
        .await
}

pub(crate) fn routes(config: &mut web::ServiceConfig) {
    config
        .route("/resolve", web::get().to(resolve))
        .route("/file", web::get().to(file))
        .route("/commit/{id}", web::get().to(commit));
}
