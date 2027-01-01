//! The search over tasks and texts (DESIGN.md, 15.8): it only reads.

use crate::{Answered, Service, bad, question};
use actix_web::HttpRequest;
use actix_web::web::{self, Data, Path};
use pm_api::{Answer, Request};
use pm_core::Reader;
use pm_core::board::Around;
use pm_core::search::{Question, Renewed, Search, Wanted, as_on_the_board};
use serde::Deserialize;
use serde_json::{Value, json};
use std::time::Duration;

/// Hits of each group when nothing is said, and the most.
const FEW: usize = 10;
const MOST: usize = 200;

/// The database is looked at each second, the files with each 15th look, as the ledger is.
const LOOK_EVERY: Duration = Duration::from_secs(1);
const FILES_EVERY: u32 = 15;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FindQuestion {
    q: String,
    /// issue, task or page
    kind: Option<String>,
    /// A finer kind: log, review, study
    what: Option<String>,
    r#in: Option<String>,
    lang: Option<String>,
    /// The language of a doc which has the words in several: zh, or `question` for that of the question
    first: Option<String>,
    since: Option<String>,
    most: Option<usize>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NamedQuestion {
    of: String,
    most: Option<usize>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PageQuestion {
    /// Only its headings
    headings: Option<u8>,
    part: Option<String>,
    /// `40-90`, `40`
    lines: Option<String>,
    all: Option<u8>,
}

async fn find(service: Data<Service>, http: HttpRequest) -> Answered {
    let asked: FindQuestion = question(&http)?;
    let question = Question {
        q: asked.q,
        kind: asked.kind,
        what: asked.what,
        first: Some(asked.first.unwrap_or_else(|| "zh".into())).filter(|f| f != "question"),
        within: asked.r#in,
        lang: asked.lang,
        since: asked.since,
        most: asked.most.unwrap_or(FEW).min(MOST),
    };
    let search = service.search.clone();
    let found = move |reader: &Reader, around: &Around<'_>| {
        let mut found = search.find(&question)?;
        as_on_the_board(reader, around, &mut found)?;
        Ok(found)
    };
    service.read_around(found).await
}

async fn named(service: Data<Service>, http: HttpRequest) -> Answered {
    let NamedQuestion { of, most } = question(&http)?;
    service
        .search(move |s| s.named(&of, most.unwrap_or(MOST).min(MOST)))
        .await
}

async fn page(service: Data<Service>, http: HttpRequest, path: Path<String>) -> Answered {
    let wanted = match question(&http)? {
        // As the screens show it, with all that belongs to it.
        PageQuestion { headings: None, part: None, lines: None, all: None } => {
            let search = service.search.clone();
            let page = move |reader: &Reader, around: &Around<'_>| {
                let mut page = search.whole_page(&path)?;
                as_on_the_board(reader, around, &mut page)?;
                Ok(page)
            };
            return service.read_around(page).await;
        }
        PageQuestion { headings: Some(1), part: None, lines: None, all: None } => Wanted::Headings,
        PageQuestion { headings: None, part: Some(part), lines: None, all: None } => Wanted::Part(part),
        PageQuestion { headings: None, part: None, lines: Some(lines), all: None } => {
            let (from, to) = lines.split_once('-').unwrap_or((&lines, &lines));
            match (from.trim().parse(), to.trim().parse()) {
                (Ok(from), Ok(to)) => Wanted::Lines(from, to),
                _ => return Err(bad(format!("{lines} are no lines: 40-90.")).into()),
            }
        }
        PageQuestion { headings: None, part: None, lines: None, all: Some(1) } => Wanted::All,
        _ => return Err(bad("Give one of headings=1, part, lines and all=1, or nothing for the page of the screens.").into()),
    };
    service.search(move |s| s.page(&path, &wanted)).await
}

async fn spaces(service: Data<Service>) -> Answered {
    service.search(Search::spaces).await
}

pub fn routes(config: &mut web::ServiceConfig) {
    config
        .route("/find", web::get().to(find))
        .route("/spaces", web::get().to(spaces))
        .route("/named", web::get().to(named))
        .route("/docs/{path:.*}", web::get().to(page));
}

impl Service {
    async fn search(
        &self,
        what: impl FnOnce(&Search) -> pm_core::Result<Value> + Send + 'static,
    ) -> Answered {
        let search = self.search.clone();
        let found = web::block(move || what(&search))
            .await
            .map_err(crate::stopped)?;
        Ok(actix_web::HttpResponse::Ok().json(found?))
    }

    /// Takes in what is new; `files`: also from the disk and from `main`.
    pub fn renew_index(&self, files: bool) -> pm_core::Result<Renewed> {
        self.search.renew(files)
    }

    /// Builds the index anew.
    pub fn new_index(&self) -> pm_core::Result<Renewed> {
        self.search.forget()?;
        self.search.renew(true)
    }

    /// Keeps the index up to date from now on, beside everything else: a first reading takes its time.
    pub fn keep_the_index(&self) {
        let service = self.clone();
        std::thread::spawn(move || {
            let mut last = String::new();
            let mut round = 0_u32;
            loop {
                let failed = service.renew_index(round.is_multiple_of(FILES_EVERY)).err();
                // Not each second the same words.
                let words = failed.map(|r| r.message).unwrap_or_default();
                if !words.is_empty() && words != last {
                    eprintln!("pm-server: search: {words}");
                }
                if !words.is_empty() || round.is_multiple_of(FILES_EVERY) {
                    last = words;
                }
                round = round.wrapping_add(1);
                std::thread::sleep(LOOK_EVERY);
            }
        });
    }

    /// Tells which tasks and deliveries the texts of a change name that are not there.
    pub(crate) fn tell_unknown(&self, request: &Request, answer: &mut Answer) {
        let Ok(value) = serde_json::to_value(request) else {
            return;
        };
        let mut texts = Vec::new();
        strings(&value, &mut texts);
        // The change is done: a failure here takes nothing of it back.
        let unknown = self.search.unknown(texts.into_iter()).unwrap_or_default();
        if unknown.is_empty() {
            return;
        }
        let new = unknown.iter().map(|n| json!(format!("{n} is not known")));
        match answer
            .more
            .get_mut("warnings")
            .and_then(Value::as_array_mut)
        {
            Some(warnings) => warnings.extend(new),
            None => drop(answer.more.insert("warnings".into(), new.collect())),
        }
    }
}

fn strings<'v>(value: &'v Value, found: &mut Vec<&'v str>) {
    match value {
        Value::String(s) => found.push(s),
        Value::Array(a) => a.iter().for_each(|v| strings(v, found)),
        Value::Object(o) => o.values().for_each(|v| strings(v, found)),
        _ => {}
    }
}
