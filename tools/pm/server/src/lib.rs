//! The HTTP side (DESIGN.md, section 7). It translates requests and answers; what they mean is in `pm-core`.

mod board;
mod change;
mod files;
mod chat;
mod code;
mod leads;
mod lsp;
mod load;
mod machines;
mod reports;
mod search;
mod switch;

use actix_web::dev::{ServiceRequest, ServiceResponse};
use actix_web::http::StatusCode;
use actix_web::middleware::{Next, from_fn};
use actix_web::web::{self, Bytes, Data, Path};
use actix_web::{HttpRequest, HttpResponse, ResponseError};
use pm_api::{Actor, Code, DependKind, IssueState, Mode, Refusal, Request, TakenOut};
use pm_core::backup;
use pm_core::leads::Leads;
use pm_core::machines::{Folders, Limits, Machines};
use pm_core::search::Search;
use pm_core::{
    Agents, Config, Export, Hidden, ItemFilter, Pass, Places, Reader, Spool, Store, send,
};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::SystemTime;

const NO_USER: &str = "No user: give your token (pm -t …). Without it you can only read. The token of an ended run is void; ask the PM.";
/// Long texts are whole requests; the largest of the old ledger has less than 1 MB.
const LARGEST: usize = 8 << 20;

#[derive(Clone)]
pub struct Service {
    store: Arc<Mutex<Store>>,
    path: Arc<PathBuf>,
    config: Arc<Config>,
    spool: Arc<Spool>,
    revision: Arc<str>,
    machines: Arc<Mutex<Machines>>,
    search: Arc<Search>,
    leads: Arc<Leads>,
    chat_path: Arc<PathBuf>,
    pool_token: Arc<str>,
    /// `pool-tidy.sh`
    tidy: Arc<std::path::Path>,
    /// What the service has to say of itself in `wake`: files changed by hand, a backup which failed.
    own: Arc<Mutex<BTreeMap<&'static str, String>>>,
    /// When the database was copied to another place.
    copied: Arc<Mutex<Option<i64>>>,
    goes_away: Arc<AtomicBool>,
    epics: Arc<Mutex<Arc<pm_core::board::Epics>>>,
    usage: Arc<pm_core::reports::Usage>,
    history: Arc<pm_core::charts::History>,
    /// Another start can be another program, whose answers have another form.
    started: SystemTime,
    /// The folder `tools/pm` of `main` as it was taken up last.
    loaded: Arc<Mutex<Option<String>>>,
    /// Held as long as this service lives: no other one works with the same database.
    _lock: Arc<std::fs::File>,
    /// `--lsp` and `--cobaltite`.
    tools: Tools,
    /// At most 4 language sessions and 2 graph runs at once.
    lsp_slots: Arc<tokio::sync::Semaphore>,
    graph_slots: Arc<tokio::sync::Semaphore>,
}

/// The programs the code screen runs: `--lsp` (default `cobaltite-lsp`) and `--cobaltite` (default `cobaltite`).
#[derive(Clone, Debug)]
pub struct Tools {
    pub lsp: PathBuf,
    pub cobaltite: PathBuf,
}

impl Default for Tools {
    fn default() -> Tools {
        Tools {
            lsp: PathBuf::from("cobaltite-lsp"),
            cobaltite: PathBuf::from("cobaltite"),
        }
    }
}

/// Where the service finds its files.
#[derive(Clone, Debug)]
pub struct Paths {
    pub database: PathBuf,
    /// The main checkout: templates, roles and words as they are committed on `main`, and the ledger folder.
    pub repository: PathBuf,
    /// `~/.claude/projects`
    pub transcripts: PathBuf,
    /// The report files of `pool-run.sh`, `~/.cobaltite/pm/spool`.
    pub spool: PathBuf,
    /// Whose roles, words and templates are taken: `main`. Another one only for a trial.
    pub revision: String,
    /// `~/.cobaltite`: the file `ec2/reserved`, the folders of full tests in `logs`, `pool-tidy.sh`.
    pub pool: PathBuf,
    /// The SendMessage hook spool, `~/.cobaltite/pm/chat` (16.4).
    pub chat: PathBuf,
}

impl Service {
    pub fn start(paths: Paths) -> pm_core::Result<Service> {
        Service::start_with(paths, Tools::default())
    }

    pub fn start_with(paths: Paths, tools: Tools) -> pm_core::Result<Service> {
        let lock = Arc::new(backup::lock(&paths.database)?);
        if let Some(renewed) = pm_core::renew(&paths.database, &|| {
            load::types_are_there(&paths.repository, &paths.revision)
        })? {
            eprintln!(
                "pm-server: a database with issues and tasks; {} users and {} sprints were carried over, the old one is {}",
                renewed.users,
                renewed.sprints,
                renewed.aside.display()
            );
        }
        let programs = paths.database.with_file_name("checks");
        let files = pm_core::files::Contents {
            folder: paths.database.with_file_name("files"),
            most: None,
        };
        let places = Places {
            files,
            ledger: paths.repository.join(".claude/ledger"),
            repository: paths.repository,
            programs,
        };
        let config = Config {
            places,
            agents: Agents(paths.transcripts),
        };
        let store = Store::open(&paths.database)?.with(config.clone());
        let folders = Folders {
            database: paths.database.with_file_name("machines.db"),
            spool: paths.spool.clone(),
            reserved: paths.pool.join("ec2/reserved"),
            logs: paths.pool.join("logs"),
        };
        let limits = Limits::parse(include_str!("../../machines.toml"))?; // until `load` has those of main
        let machines = Machines::open(folders, limits, store.now(), Box::new(pm_core::is_script))?;
        let index = paths.database.with_file_name("search.db");
        let search = Search::open(
            &index,
            &paths.database,
            config.places.clone(),
            &paths.revision,
        )?;
        let search = Arc::new(search);
        let logs = paths.pool.join("logs");
        let leads = Leads::new(&config.places, &paths.revision, logs, search.clone());
        let pool_token: Arc<str> = pool_token(&paths.database.with_file_name("pool.token"))?.into();
        let usage = pm_core::reports::Usage::new(paths.database.with_file_name("usage"));
        let chat_path = paths.chat.clone();
        let service = Service {
            usage: Arc::new(usage),
            history: Arc::new(pm_core::charts::History::new(paths.database.clone(), config.places.ledger.clone())),
            store: Arc::new(Mutex::new(store)),
            path: Arc::new(paths.database),
            config: Arc::new(config),
            spool: Arc::new(Spool(paths.spool)),
            revision: paths.revision.into(),
            machines: Arc::new(Mutex::new(machines)),
            search,
            leads: Arc::new(leads),
            chat_path: Arc::new(chat_path),
            pool_token,
            tidy: paths.pool.join("pool-tidy.sh").into(),
            own: Arc::default(),
            copied: Arc::default(),
            goes_away: Arc::default(),
            epics: Arc::default(),
            started: SystemTime::now(),
            loaded: Arc::default(),
            _lock: lock,
            tools,
            lsp_slots: Arc::new(tokio::sync::Semaphore::new(4)),
            graph_slots: Arc::new(tokio::sync::Semaphore::new(2)),
        };
        // Takes up SendMessage mirror files at the start and every 500 ms (16.4).
        let _ = service.take_chat_hook();
        service.clean_chat_tmp();
        let weak = Arc::downgrade(&service.store);
        let folder = service.chat_path.clone();
        std::thread::spawn(move || loop {
            std::thread::sleep(std::time::Duration::from_millis(500));
            let Some(store) = weak.upgrade() else { break };
            let _ = chat::take_hook_files(&store, &folder);
        });
        Ok(service)
    }

    fn lock(&self) -> MutexGuard<'_, Store> {
        self.store.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Holds the store, as a pass over the files does: for a test of what goes on meanwhile.
    #[doc(hidden)]
    pub fn hold(&self) -> impl Sized + '_ {
        self.lock()
    }

    /// Takes up roles, words and templates from `main`; what is as before changes nothing. Gives what it could not take.
    pub fn load(&self, who: &Actor) -> pm_core::Result<Vec<String>> {
        if let Some(limits) = load::limits(&self.config.places.repository, &self.revision)? {
            self.machines().set_limits(limits);
        }
        // A fault in one of them keeps no other back: it is told, and what was there before stays in force.
        let (mut loaded, mut faults) = (Vec::new(), Vec::new());
        let mut words: Vec<String> = Vec::new();
        for request in load::from(&self.config.places.repository, &self.revision)? {
            let is_roles = matches!(request, Request::LoadRoles { .. });
            match send(&self.store, who, None, &request) {
                Ok(answer) => {
                    if is_roles {
                        self.say("AGENTS", None);
                    }
                    loaded.push(answer.id);
                }
                Err(refusal) => {
                    if is_roles {
                        let text = if refusal.details.is_empty() {
                            refusal.message.clone()
                        } else {
                            refusal.details.join("; ")
                        };
                        self.say("AGENTS", Some(text));
                    } else {
                        words.push(refusal.message.clone());
                    }
                    faults.push(refusal);
                }
            }
        }
        self.say("TYPES", (!words.is_empty()).then(|| words.join("; ")));
        if let Some(request) = load::workflow(&self.config.places.repository, &self.revision)? {
            let done = send(&self.store, who, None, &request);
            let words = done.as_ref().err().map(|r| r.message.clone());
            self.say(
                "WORKFLOW",
                words.map(|w| format!("{w} The one before stays in force")),
            );
            match done {
                Ok(answer) => loaded.push(answer.id),
                Err(refusal) => faults.push(refusal),
            }
        }
        if let Some(text) = load::surfaces(&self.config.places.repository, &self.revision)? {
            let done = send(&self.store, who, None, &Request::LoadSurfaces { text });
            let words = done.as_ref().err().map(|r| r.message.clone());
            self.say(
                "SURFACES",
                words.map(|w| format!("{w} The one before stays in force")),
            );
            match done {
                Ok(answer) => loaded.push(answer.id),
                Err(refusal) => faults.push(refusal),
            }
        } else {
            // No file on main: the catalog before stays, and no line of a fault stands.
            self.say("SURFACES", None);
        }
        if let Some(text) = load::epics(&self.config.places.repository, &self.revision)? {
            let epics = pm_core::board::Epics::parse(&text).and_then(|e| {
                send(&self.store, who, None, &Request::LoadEpics { text }).map(|_| e)
            });
            self.say("EPICS", epics.as_ref().err().map(|r| r.message.clone()));
            match epics {
                Ok(epics) => {
                    *self.epics.lock().unwrap_or_else(PoisonError::into_inner) = Arc::new(epics);
                }
                Err(refusal) => faults.push(refusal),
            }
        }
        if let Some(request) = load::people(&self.config.places.repository, &self.revision)? {
            let done = send(&self.store, who, None, &request);
            self.say("PEOPLE", done.as_ref().err().map(|r| r.message.clone()));
            match done {
                Ok(answer) => loaded.push(answer.id),
                Err(refusal) => faults.push(refusal),
            }
        }
        faults.into_iter().next().map_or(Ok(loaded), Err)
    }

    /// Takes them up again when `main` has moved and any of them is another.
    pub fn look_at_main(&self) -> pm_core::Result<()> {
        let now = load::state(&self.config.places.repository, &self.revision)?;
        let mut last = self.loaded.lock().unwrap_or_else(PoisonError::into_inner);
        if last.as_ref() == Some(&now) {
            return Ok(());
        }
        let first = last.is_none();
        *last = Some(now); // one with a fault is told once, and tried again when it is another
        drop(last);
        if first {
            return Ok(()); // the start has just taken them up
        }
        self.load(&server()).map(drop)
    }

    /// One request, for the programs which work with the database themselves.
    pub fn request(&self, who: &Actor, request: &Request) -> pm_core::Result<pm_api::Answer> {
        send(&self.store, who, None, request)
    }

    /// The user of a token.
    pub fn identify(&self, token: &str) -> pm_core::Result<Actor> {
        self.lock()
            .identify(token)?
            .ok_or_else(|| Refusal::new(Code::NoUser, NO_USER))
    }

    /// So that the first page does not wait for the files of all agents.
    pub fn warm(&self) {
        self.config.agents.warm();
    }

    /// Finds the agents of the runs which have none yet, by the token in their first message.
    pub fn link_agents(&self) -> pm_core::Result<usize> {
        let runs = self.lock().runs_without_agent()?;
        // Reading the transcripts takes its time: the store is free meanwhile.
        let found = self.config.agents.link(&runs);
        let mut taken = Vec::new();
        for (run, agent) in &found {
            let request = Request::LinkRun {
                run: run.clone(),
                agent: agent.clone(),
            };
            match send(&self.store, &server(), None, &request) {
                // Told until the run has ended; the reports of the agent stay with the first member.
                Err(refusal) if refusal.error == Code::AgentTaken => taken.push(refusal.message),
                other => drop(other?),
            }
        }
        self.say("AGENT", (!taken.is_empty()).then(|| taken.join("; ")));
        Ok(found.len())
    }

    /// Keeps the token counts of the agents beside the database, before Claude Code deletes their transcripts (6.4).
    pub fn keep_usage(&self) -> pm_core::Result<()> {
        let out = pm_core::programs::output(
            std::process::Command::new("python3")
                .arg("-I")
                .arg(
                    self.config
                        .places
                        .repository
                        .join("tools/pm/recorders/usage.py"),
                )
                .arg(&self.config.agents.0)
                .arg(self.path.with_file_name("usage")),
            b"",
            std::time::Duration::from_secs(300),
        )
        .map_err(|e| bad(format!("python3: {e}")))?;
        if out.status.success() {
            return Ok(());
        }
        let words = String::from_utf8_lossy(&out.stderr);
        Err(bad(words.lines().last().unwrap_or("usage.py failed")))
    }

    /// Ends and begins sprints when it is time.
    pub fn look_at_the_clock(&self) -> pm_core::Result<()> {
        if self.lock().mirrors()? {
            return Ok(()); // the files say which issues a sprint has
        }
        send(&self.store, &server(), None, &Request::Clock {}).map(drop)
    }

    /// One pass over the files of the ledger, while they rule. `begin`: takes an empty database for it.
    pub fn follow_the_files(&self, begin: bool) -> pm_core::Result<Option<Pass>> {
        let mut store = self.lock();
        if begin || store.mirrors()? {
            store.mirror()
        } else {
            Ok(None)
        }
    }

    fn own_lines(&self) -> Vec<(&'static str, String)> {
        let half = self.is_half_switched().unwrap_or(false).then(|| ("SWITCH", "a switch was stopped on its way: the files rule, and nobody can write them. Stop the server; run pm-server switch-back to open them again".to_owned()));
        let nowhere_else = self.no_copy_elsewhere();
        let lines = self.machine_lines().unwrap_or_else(|r| vec![r.message]);
        let of_machines = lines.into_iter().map(|l| ("MACHINE", l));
        self.own
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .iter()
            .map(|(kind, words)| (*kind, words.clone()))
            .chain(of_machines)
            .chain(self.file_lines())
            .chain(half)
            .chain(nowhere_else)
            .chain(self.search.line_for_wake().map(|l| ("SEARCH", l)))
            .chain(self.chat_bad_line())
            .collect()
    }

    /// Copies go to another place too (`copy_away`): then only one that failed is told.
    pub fn copies_go_away(&self) {
        self.goes_away.store(true, Ordering::Relaxed);
    }


    fn no_copy_elsewhere(&self) -> Option<(&'static str, String)> {
        let zone = Reader::open(&self.path).and_then(|r| r.zone()).ok()?;
        let told =
            !self.goes_away.load(Ordering::Relaxed) && is_time_to_tell(self.lock().now(), zone);
        told.then(|| ("COPY", "no copy of the database exists outside of this machine; beside it the last 7 days are kept".into()))
    }

    /// Says something in `wake` until it is not so any more.
    fn say(&self, kind: &'static str, words: Option<String>) {
        let mut own = self.own.lock().unwrap_or_else(PoisonError::into_inner);
        match words {
            Some(words) => drop(own.insert(kind, words)),
            None => drop(own.remove(kind)),
        }
    }

    /// Writes the files of the ledger which differ, when this service has taken over from them; and looks whether somebody
    /// else changed one.
    pub fn write_the_files(&self) -> pm_core::Result<Export> {
        let mut store = self.lock();
        if store.mirrors()? {
            return Ok(Export::default());
        }
        let done = store.export()?;
        let mut foreign = store.foreign()?;
        let people = store.write_people();
        if matches!(people, Ok(false)) {
            foreign.push("tools/pm/people.toml".into());
        }
        drop(store);
        let words = format!(
            "changed by hand, and not written over: {}",
            foreign.join(", ")
        );
        self.say("FOREIGN", (!foreign.is_empty()).then_some(words));
        people?;
        Ok(done)
    }

    /// Commits them; or says why not now.
    pub fn commit_the_files(&self) -> pm_core::Result<Result<String, String>> {
        self.lock().commit_export()
    }

    /// Writes the whole ledger into another folder.
    pub fn export_to(&self, folder: &std::path::Path) -> pm_core::Result<usize> {
        self.lock().export_to(folder)
    }

    /// A copy of the database beside it, looked at.
    pub fn back_up(&self) -> pm_core::Result<Option<PathBuf>> {
        let made = self.lock().backup(&self.path.with_file_name("backup"));
        self.say("BACKUP", made.as_ref().err().map(|r| r.message.clone()));
        made
    }

    /// The newest copy goes to another place too, once a day; when it failed, again each time this is asked. Until one arrives
    /// `wake` says so: a good copy beside the database takes nothing of it away.
    pub fn copy_away(&self, command: &[String]) -> pm_core::Result<bool> {
        let now = self.lock().now();
        let mut last = self.copied.lock().unwrap_or_else(PoisonError::into_inner);
        if last.is_some_and(|at| now - at < 23 * 3600) {
            return Ok(false);
        }
        let Some(newest) = backup::list(&self.path.with_file_name("backup"))?.pop() else {
            return Ok(false);
        };
        // The contents of the files never change: those which are not there yet go after it, one by one.
        let files = &self.config.places.files.folder;
        let done = backup::copy_away(command, &[newest]).and_then(|()| {
            if files.is_dir() {
                backup::copy_away(command, &["--files".into(), files.clone()])
            } else {
                Ok(())
            }
        });
        self.say(
            "COPY",
            done.as_ref()
                .err()
                .map(|why| format!("the database was not copied to the other place: {why}")),
        );
        if done.is_ok() {
            *last = Some(now);
        }
        Ok(done.is_ok())
    }

    /// Points, `wake` and `next` as they are now, for a comparison with the scripts of the ledger.
    pub fn figures(&self) -> pm_core::Result<Value> {
        let (seen, now) = outside(self);
        let reader = Reader::open(&self.path)?;
        Ok(
            json!({ "points": reader.points()?, "wake": reader.wake(&seen, &self.config.agents, &self.spool, &self.own_lines(), now)?, "next": reader.next(None)? }),
        )
    }

    /// The user behind a request: by its token, or the human, when it comes from the page of this service.
    fn who(&self, http: &HttpRequest) -> pm_core::Result<Actor> {
        let header = |name: &str| http.headers().get(name).and_then(|v| v.to_str().ok());
        let refused = || Refusal::new(Code::NoUser, NO_USER);
        if http.headers().contains_key("Authorization") {
            let token = header("Authorization")
                .and_then(|v| v.strip_prefix("Bearer "))
                .ok_or_else(refused)?;
            return self.lock().identify(token.trim())?.ok_or_else(refused);
        }
        // Another page can send neither this header nor the origin of this one.
        let own = header("Host").map(|h| format!("http://{h}"));
        if header("X-PM-Request").is_some() && own.is_some() && header("Origin") == own.as_deref() {
            return Ok(Actor {
                user: "human".into(),
                run: None,
            });
        }
        Err(refused())
    }

    /// The user of a token whose run is still open: for questions which only it may ask of itself.
    pub(crate) fn open(&self, http: &HttpRequest) -> pm_core::Result<Actor> {
        let who = self.who(http)?;
        let run = who.run.clone().unwrap_or_default();
        let open = Reader::open(&self.path)?
            .open_run(&who.user)
            .is_ok_and(|r| r["run"] == json!(run));
        if open || who.run.is_none() {
            Ok(who)
        } else {
            Err(Refusal::new(Code::NoUser, NO_USER))
        }
    }

    async fn read(
        &self,
        what: impl FnOnce(Reader) -> pm_core::Result<Value> + Send + 'static,
    ) -> Answered {
        let path = self.path.clone();
        let found = web::block(move || {
            let reader = Reader::open(&path)?;
            // An old text can have a private word or a key: it leaves this program with neither.
            let hidden = Hidden::of(reader.connection())?;
            let mut found = what(reader)?;
            hidden.mask_all(&mut found);
            Ok::<_, Refusal>(found)
        });
        Ok(HttpResponse::Ok().json(found.await.map_err(stopped)??))
    }

    /// An answer which does not come from the database, without what is hidden.
    pub(crate) fn without_private(&self, mut answer: Value) -> Answered {
        let hidden = Hidden::of(Reader::open(&self.path)?.connection())?;
        hidden.mask_all(&mut answer);
        Ok(HttpResponse::Ok().json(answer))
    }

    async fn change(&self, http: &HttpRequest, status: StatusCode, request: Request) -> Answered {
        self.change_as(self.who(http)?, http, status, request).await
    }

    pub(crate) async fn change_answer(
        &self,
        who: Actor,
        http: &HttpRequest,
        request: Request,
    ) -> Result<pm_api::Answer, Refused> {
        let key = match http.headers().get("Idempotency-Key").map(|k| k.to_str()) {
            None => None,
            Some(Ok(key)) if (1..=200).contains(&key.len()) => Some(key.to_owned()),
            Some(_) => return Err(bad("Idempotency-Key is 1 to 200 plain characters.").into()),
        };
        let service = self.clone();
        let change = move || {
            let mut answer =
                send(&service.store, &who, key.as_deref(), &request).map_err(|mut refusal| {
                    // After a conflict of versions it has the text as it is now.
                    if let (Some(text), Ok(reader)) =
                        (&mut refusal.current, Reader::open(&service.path))
                        && let Ok(hidden) = Hidden::of(reader.connection())
                    {
                        hidden.mask_all(text);
                    }
                    refusal
                })?;
            service.tell_unknown(&request, &mut answer);
            if who.run.is_some() && !matches!(request, Request::ChatRead { .. }) {
                if let Ok(reader) = Reader::open(&service.path) {
                    if let Ok(n) = pm_core::chat::unread_total(reader.connection(), &who.user, Service::clock()) {
                        answer.more.insert("chat_unread".into(), json!(n));
                    }
                }
            }
            Ok::<_, Refusal>(answer)
        };
        let done = web::block(change).await.map_err(stopped)?;
        done.map_err(Refused::from)
    }

    async fn change_as(
        &self,
        who: Actor,
        http: &HttpRequest,
        status: StatusCode,
        request: Request,
    ) -> Answered {
        let answer = self.change_answer(who, http, request).await?;
        Ok(HttpResponse::build(status).json(answer))
    }
}

/// The service itself, for what no person does.
pub use switch::compared;

pub fn server() -> Actor {
    Actor {
        user: "server".into(),
        run: None,
    }
}

/// A refusal as an answer.
#[derive(Debug)]
struct Refused(Refusal);

type Answered = Result<HttpResponse, Refused>;

impl From<Refusal> for Refused {
    fn from(refusal: Refusal) -> Refused {
        Refused(refusal)
    }
}

impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

impl ResponseError for Refused {
    fn status_code(&self) -> StatusCode {
        StatusCode::from_u16(self.0.error.status()).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR)
    }

    fn error_response(&self) -> HttpResponse {
        if self.0.error == Code::Internal {
            eprintln!("pm-server: {}", self.0.message);
        }
        let mut response = HttpResponse::build(self.status_code());
        if let Some(n) = self.0.retry_after {
            response.insert_header(("Retry-After", n.to_string()));
        }
        response.json(&self.0)
    }
}

fn bad(message: impl Into<String>) -> Refusal {
    Refusal::new(Code::BadRequest, message)
}

/// What is so every day is told for one hour of it, the first of a sprint, and not at each look.
fn is_time_to_tell(now: i64, zone: i64) -> bool {
    (now + zone).rem_euclid(24 * 3600) / 3600 == 9
}

/// A new token for the reporter and the scripts of the pool, in a file which only this account reads.
fn pool_token(path: &std::path::Path) -> pm_core::Result<String> {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    let failed = |e: std::io::Error| bad(format!("{}: {e}", path.display()));
    let mut random = [0_u8; 16];
    getrandom::fill(&mut random).map_err(|e| bad(e.to_string()))?;
    let token: String = random.iter().map(|b| format!("{b:02x}")).collect();
    let new = path.with_extension("new");
    let _ = std::fs::remove_file(&new);
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&new)
        .map_err(failed)?;
    file.write_all(token.as_bytes())
        .and_then(|()| std::fs::rename(&new, path))
        .map_err(failed)?;
    Ok(token)
}

fn stopped(_: actix_web::error::BlockingError) -> Refusal {
    Refusal::new(
        Code::Internal,
        "The service failed; ask for the item to see whether it was changed.",
    )
}

/// The body, whatever its content type says. The error names the field.
fn body<T: DeserializeOwned>(bytes: &Bytes) -> Result<T, Refusal> {
    let bytes: &[u8] = if bytes.is_empty() { b"{}" } else { bytes };
    serde_json::from_slice(bytes).map_err(|e| bad(format!("The request is not well formed: {e}")))
}

fn question<T: DeserializeOwned>(http: &HttpRequest) -> Result<T, Refusal> {
    Ok(web::Query::<T>::from_query(http.query_string())
        .map_err(|e| bad(format!("The request is not well formed: {e}")))?
        .into_inner())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ItemsQuestion {
    user: Option<String>,
    sprint: Option<String>,
    delivery: Option<String>,
    kind: Option<String>,
    state: Option<String>,
    parent: Option<String>,
    q: Option<String>,
    after: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ItemQuestion {
    #[serde(default)]
    with: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BriefQuestion {
    /// The whole log and all comments.
    #[serde(default)]
    all: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ChangesQuestion {
    item: Option<String>,
    user: Option<String>,
    /// So many of the last ones, in place of those from `since` on.
    last: Option<i64>,
    #[serde(default)]
    since: i64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct UsersQuestion {
    role: Option<String>,
}

async fn health(service: Data<Service>) -> Answered {
    service
        .read(|r| Ok(json!({ "version": env!("CARGO_PKG_VERSION"), "change": r.last_change()?, "zone": r.zone()? })))
        .await
}

async fn items(service: Data<Service>, http: HttpRequest) -> Answered {
    let ItemsQuestion {
        user,
        sprint,
        delivery,
        kind,
        state,
        parent,
        q,
        after,
    } = question(&http)?;
    service
        .read(move |r| {
            r.items(&ItemFilter {
                user,
                sprint,
                delivery,
                kind,
                state,
                parent,
                q,
                after,
            })
        })
        .await
}

async fn item(service: Data<Service>, http: HttpRequest, id: Path<String>) -> Answered {
    let with = question::<ItemQuestion>(&http)?.with;
    service
        .read(move |r| {
            r.item(
                &id,
                &with
                    .split(',')
                    .filter(|w| !w.is_empty())
                    .collect::<Vec<_>>(),
            )
        })
        .await
}

async fn changes(service: Data<Service>, http: HttpRequest) -> Answered {
    let ChangesQuestion {
        item,
        user,
        last,
        since,
    } = question(&http)?;
    service
        .read(move |r| match last {
            Some(count) => r.last_changes(item.as_deref(), user.as_deref(), count),
            None => r.changes(item.as_deref(), user.as_deref(), since),
        })
        .await
}

async fn users(service: Data<Service>, http: HttpRequest) -> Answered {
    let role = question::<UsersQuestion>(&http)?.role;
    let (seen, now) = outside(&service);
    let config = service.config.clone();
    service
        .read(move |r| r.team(role.as_deref(), &seen, &config.agents, now))
        .await
}

/// Bodies which are a request without its item.
macro_rules! bodies {
    ($($name:ident { $($(#[$attribute:meta])* $field:ident: $type:ty),* $(,)? })*) => {
        $(#[derive(Deserialize)] #[serde(deny_unknown_fields)] struct $name { $($(#[$attribute])* $field: $type),* })*
    };
}

bodies! {
    Nothing {}
    Words { text: String }
    Why { why: String }
    What { what: String }
    Added { id: String, name: String, role: String, #[serde(default)] good_at: Vec<String>, why: String }
    Changed { name: Option<String>, role: Option<String>, good_at: Option<Vec<String>>, version: Option<i64>, why: String }
    Left { version: Option<i64>, why: String }
    Points { points: String, fault: Option<String> }
    Withdrawn { user: Option<String>, why: Option<String> }
    State { to: IssueState, why: Option<String>, until: Option<String> }
    First { words: Option<String>, told: Option<String>, #[serde(default)] told_from: Option<String> }
    Joined { commit: String }
    OfDelivery { delivery: Option<String> }
    Goal { goal: Option<String>, reached: Option<bool>, why: Option<String>, told: Option<String>, #[serde(default)] told_from: Option<String>, version: Option<i64> }
    Cancelled { why: String, told: Option<String>, #[serde(default)] told_from: Option<String> }
    Issue { issue: String }
    Out { issue: String, #[serde(default)] red: String, #[serde(default)] cause: String, #[serde(default)] repeat: String }
    Pushed { commit: String, #[serde(default)] confirm: Vec<String> }
    Checked { #[serde(default)] confirm: Vec<String> }
    Depend { on: String, kind: DependKind }
    On { on: String }
    Pattern { pattern: String }
    Waiver { rule: Code, why: String }
    Agent { agent: String }
        Hello { #[serde(default)] take_over: bool, #[serde(default)] session: Option<String> }
    Rules { mode: Mode }
    Resume { #[serde(default)] new: bool }
}

async fn hello(service: Data<Service>, http: HttpRequest, bytes: Bytes) -> Answered {
    let Hello { take_over, session } = body(&bytes)?;
    // The one request without a token: it asks for one.
    let pm = Actor {
        user: "pm".into(),
        run: None,
    };
    service
        .change_as(pm, &http, StatusCode::CREATED, Request::Hello { take_over, session })
        .await
}

async fn set_mode(service: Data<Service>, http: HttpRequest, bytes: Bytes) -> Answered {
    service
        .change(
            &http,
            StatusCode::OK,
            Request::SetMode {
                mode: body::<Rules>(&bytes)?.mode,
            },
        )
        .await
}

async fn load_templates(service: Data<Service>, http: HttpRequest) -> Answered {
    let (who, of) = (service.who(&http)?, service.clone());
    let loaded = web::block(move || of.load(&who)).await.map_err(stopped)??;
    Ok(HttpResponse::Ok().json(json!({ "loaded": loaded })))
}

async fn add_person(service: Data<Service>, http: HttpRequest, bytes: Bytes) -> Answered {
    let Added {
        id,
        name,
        role,
        good_at,
        why,
    } = body(&bytes)?;
    let person = pm_api::NewPerson {
        id,
        name,
        role,
        good_at,
    };
    service
        .change(
            &http,
            StatusCode::CREATED,
            Request::AddPerson { person, why },
        )
        .await
}

async fn set_person(
    service: Data<Service>,
    http: HttpRequest,
    person: Path<String>,
    bytes: Bytes,
) -> Answered {
    let Changed {
        name,
        role,
        good_at,
        version,
        why,
    } = body(&bytes)?;
    let request = Request::SetPerson {
        person: person.into_inner(),
        set: pm_api::SetPerson {
            name,
            role,
            good_at,
            version,
        },
        why,
    };
    service.change(&http, StatusCode::OK, request).await
}

async fn person_verb(
    service: Data<Service>,
    http: HttpRequest,
    at: Path<(String, String)>,
    bytes: Bytes,
) -> Answered {
    let (person, verb) = at.into_inner();
    let request = match verb.as_str() {
        "retire" => {
            let Left { version, why } = body(&bytes)?;
            Request::RetirePerson {
                person,
                version,
                why,
            }
        }
        "activate" => {
            let Left { version, why } = body(&bytes)?;
            Request::ActivatePerson {
                person,
                version,
                why,
            }
        }
        _ => return no_such_address(http).await,
    };
    service.change(&http, StatusCode::OK, request).await
}

async fn user_verb(
    service: Data<Service>,
    http: HttpRequest,
    at: Path<(String, String)>,
    bytes: Bytes,
) -> Answered {
    let (user, verb) = at.into_inner();
    let request = match verb.as_str() {
        "resume" if !body::<Resume>(&bytes)?.new => {
            // Only asks which agent can go on.
            return service.read(move |r| r.open_run(&user)).await;
        }
        "resume" => Request::NewRun { user },
        _ => return no_such_address(http).await,
    };
    service.change(&http, StatusCode::OK, request).await
}

async fn link_run(
    service: Data<Service>,
    http: HttpRequest,
    run: Path<String>,
    bytes: Bytes,
) -> Answered {
    let request = Request::LinkRun {
        run: run.into_inner(),
        agent: body::<Agent>(&bytes)?.agent,
    };
    service.change(&http, StatusCode::OK, request).await
}

async fn new_issue(service: Data<Service>, http: HttpRequest, bytes: Bytes) -> Answered {
    service
        .change(
            &http,
            StatusCode::CREATED,
            Request::NewIssue {
                issue: body(&bytes)?,
            },
        )
        .await
}

async fn set_fields(
    service: Data<Service>,
    http: HttpRequest,
    id: Path<String>,
    bytes: Bytes,
) -> Answered {
    let request = Request::SetFields {
        item: id.into_inner(),
        set: body(&bytes)?,
    };
    service.change(&http, StatusCode::OK, request).await
}

async fn write_section(
    service: Data<Service>,
    http: HttpRequest,
    at: Path<(String, String)>,
    bytes: Bytes,
) -> Answered {
    let ((item, name), write) = (at.into_inner(), body(&bytes)?);
    service
        .change(
            &http,
            StatusCode::OK,
            Request::WriteSection { item, name, write },
        )
        .await
}

async fn append_section(
    service: Data<Service>,
    http: HttpRequest,
    at: Path<(String, String)>,
    bytes: Bytes,
) -> Answered {
    let ((item, name), Words { text }) = (at.into_inner(), body(&bytes)?);
    service
        .change(
            &http,
            StatusCode::OK,
            Request::AppendSection { item, name, text },
        )
        .await
}

/// What is added to an item, or set.
async fn to_item(
    service: Data<Service>,
    http: HttpRequest,
    at: Path<(String, String)>,
    bytes: Bytes,
) -> Answered {
    let (item, part) = at.into_inner();
    let (status, request) = match part.as_str() {
        "log" => (
            StatusCode::CREATED,
            Request::Log {
                item,
                text: body::<Words>(&bytes)?.text,
            },
        ),
        "comments" => (
            StatusCode::CREATED,
            Request::Comment {
                item,
                text: body::<Words>(&bytes)?.text,
            },
        ),
        "links" => (
            StatusCode::CREATED,
            Request::AddLink {
                item,
                link: body(&bytes)?,
            },
        ),
        "claims" => (
            StatusCode::CREATED,
            Request::AddClaim {
                item,
                pattern: body::<Pattern>(&bytes)?.pattern,
            },
        ),
        "depends" => {
            let Depend { on, kind } = body(&bytes)?;
            (StatusCode::CREATED, Request::AddDepend { item, on, kind })
        }
        "waivers" => {
            let Waiver { rule, why } = body(&bytes)?;
            (StatusCode::CREATED, Request::Waive { item, rule, why })
        }
        "marks" => (
            StatusCode::OK,
            Request::SetMark {
                item,
                mark: body(&bytes)?,
            },
        ),
        "first" => {
            let First { words, told, told_from } = body(&bytes)?;
            (StatusCode::OK, Request::SetFirst { item, words, told, told_from })
        }
        "join" => (
            StatusCode::OK,
            Request::Join {
                issue: item,
                commit: body::<Joined>(&bytes)?.commit,
            },
        ),
        "state" => {
            let State { to, why, until } = body(&bytes)?;
            (
                StatusCode::OK,
                Request::SetState {
                    item,
                    to,
                    why,
                    until,
                },
            )
        }
        _ => return no_such_address(http).await,
    };
    service.change(&http, status, request).await
}

async fn from_item(
    service: Data<Service>,
    http: HttpRequest,
    at: Path<(String, String)>,
    bytes: Bytes,
) -> Answered {
    let (item, part) = at.into_inner();
    let request = match part.as_str() {
        "links" => Request::RemoveLink {
            item,
            link: body(&bytes)?,
        },
        "claims" => Request::RemoveClaim {
            item,
            pattern: body::<Pattern>(&bytes)?.pattern,
        },
        "depends" => Request::RemoveDepend {
            item,
            on: body::<On>(&bytes)?.on,
        },
        _ => return no_such_address(http).await,
    };
    service.change(&http, StatusCode::OK, request).await
}

async fn dispatch(service: Data<Service>, http: HttpRequest, bytes: Bytes) -> Answered {
    service
        .change(
            &http,
            StatusCode::CREATED,
            Request::Dispatch {
                dispatch: body(&bytes)?,
            },
        )
        .await
}

async fn task_verb(
    service: Data<Service>,
    http: HttpRequest,
    at: Path<(String, String)>,
    bytes: Bytes,
) -> Answered {
    let (task, verb) = at.into_inner();
    let request = match verb.as_str() {
        "start" | "stop" => {
            body::<Nothing>(&bytes)?;
            if verb == "start" {
                Request::Start { task }
            } else {
                Request::Stop { task }
            }
        }
        "submit" => Request::Submit {
            task,
            submit: body(&bytes)?,
            logs: Vec::new(), // `send` finds them
        },
        "pass" => Request::Pass {
            task,
            what: body::<What>(&bytes)?.what,
        },
        "return" => {
            let Points { points, fault } = body(&bytes)?;
            Request::Return {
                task,
                points,
                fault,
            }
        }
        "block" => Request::Block {
            task,
            why: body::<Why>(&bytes)?.why,
        },
        "skip" => Request::Skip {
            task,
            why: body::<Why>(&bytes)?.why,
        },
        "reopen" => Request::Reopen {
            task,
            why: body::<Why>(&bytes)?.why,
        },
        "cause" => Request::Cause {
            task,
            text: body::<Words>(&bytes)?.text,
        },
        "withdraw" => {
            let Withdrawn { user, why } = body(&bytes)?;
            Request::Withdraw { task, user, why }
        }
        _ => return no_such_address(http).await,
    };
    service.change(&http, StatusCode::OK, request).await
}

/// What the checks of a hand-over would find now. Changes nothing.
async fn try_submit(
    service: Data<Service>,
    http: HttpRequest,
    task: Path<String>,
    bytes: Bytes,
) -> Answered {
    let request = Request::Submit {
        task: task.into_inner(),
        submit: body(&bytes)?,
        logs: Vec::new(),
    };
    let (who, of) = (service.who(&http)?, service.clone());
    let missing = web::block(move || {
        let request = pm_core::with_logs(&of.store, &request)?;
        let mut store = of.lock();
        let checks = store.checks(&who, &request)?;
        let mut missing = checks
            .map(|c| c.run().missing().to_vec())
            .unwrap_or_default();
        if let Request::Submit { task, .. } = &request {
            missing.extend(store.surface_faults(task)?);
        }
        Ok::<_, Refusal>(missing)
    });
    let missing = missing.await.map_err(stopped)??;
    Ok(HttpResponse::Ok().json(json!({ "missing": missing })))
}

/// What everybody may see of the runs: their last calls.
pub(crate) fn outside(service: &Service) -> (std::collections::HashMap<String, i64>, i64) {
    let store = service.lock();
    (store.seen(), store.now())
}

/// Whose token this is, and what it has to do.
async fn me(service: Data<Service>, http: HttpRequest) -> Answered {
    let who = service.open(&http)?;
    let now = Service::clock();
    service
        .read(move |r| {
            let mut me = r.me(&who.user, who.run.as_deref())?;
            if who.run.is_some() {
                me["chat_unread"] = json!(pm_core::chat::unread_total(r.connection(), &who.user, now)?);
            }
            Ok(me)
        })
        .await
}

/// What a new run needs to know: from the database, from git and from the report files of its tests.
async fn brief(service: Data<Service>, http: HttpRequest) -> Answered {
    let BriefQuestion { all } = question(&http)?;
    let who = service.open(&http)?;
    let (repository, spool, now) = (
        service.config.places.repository.clone(),
        service.spool.clone(),
        service.lock().now(),
    );
    service
        .read(move |r| {
            let mut brief = r.brief(&who.user, who.run.as_deref(), all)?;
            brief["tree"] = worktree(&repository, brief["item"]["worktree"].as_str().unwrap_or_default());
            if who.run.is_some() {
                let now = Service::clock();
                let (total, messages, count, more) = pm_core::chat::brief_chat(r.connection(), &who.user, now)?;
                brief["chat_unread"] = json!(total);
                if total > 0 || !messages.is_empty() {
                    brief["chat"] = json!({ "unread": total, "messages": messages, "count": count, "more": more });
                }
            }
            let issue = brief["issue"].as_str().unwrap_or_default().to_owned();
            let runs = spool.last_runs(now).remove(&issue).unwrap_or_default();
            let words = |run: &pm_core::LastRun| if run.ended { "ended" } else if run.goes_on() { "goes on" } else { "was killed" };
            brief["tests"] = runs.iter().map(|t| json!({ "asked": t.asked, "machine": t.machine, "command": t.command, "state": words(t), "exit_code": t.exit_code })).collect();
            Ok(brief)
        })
        .await
}

/// What git says of a worktree now. The old names stand beside the main checkout: `../koopa-rs-x`, `koopa-rs-x`.
fn worktree(repository: &std::path::Path, name: &str) -> Value {
    if name.is_empty() {
        return Value::Null;
    }
    let beside = repository
        .parent()
        .unwrap_or(repository)
        .join(name.trim_start_matches("../"));
    let folder = if std::path::Path::new(name).is_absolute() {
        PathBuf::from(name)
    } else {
        beside
    };
    let git = |words: &[&str]| {
        let out = pm_core::programs::output(
            std::process::Command::new("git")
                .arg("--no-optional-locks")
                .arg("-C")
                .arg(&folder)
                .args(words),
            b"",
            std::time::Duration::from_secs(10),
        )
        .ok()?;
        out.status
            .success()
            .then(|| String::from_utf8_lossy(&out.stdout).trim_end().to_owned())
    };
    json!({
        "folder": folder, "there": folder.is_dir(), "branch": git(&["branch", "--show-current"]), "commit": git(&["log", "-1", "--format=%h %s"]),
        "uncommitted": git(&["status", "--porcelain"]).map(|s| s.lines().count()),
    })
}

/// The actor of a read which only adds `chat_unread` when a token is sent; without one it stays a read for all (16.11).
fn optional_actor(service: &Service, http: &HttpRequest) -> Result<Option<Actor>, Refused> {
    if http.headers().contains_key("Authorization") {
        service.open(http).map(Some).map_err(Refused::from)
    } else {
        Ok(None)
    }
}

fn with_chat_unread(answer: &mut Value, actor: Option<&Actor>, reader: &pm_core::Reader, now: i64) -> pm_core::Result<()> {
    if let Some(a) = actor {
        if a.run.is_some() {
            answer["chat_unread"] = json!(pm_core::chat::unread_total(reader.connection(), &a.user, now)?);
        }
    }
    Ok(())
}

async fn notices(service: Data<Service>, http: HttpRequest) -> Answered {
    let asked: Vec<(String, String)> = question(&http)?;
    let q = pm_core::surface::parse_question(&asked)?;
    service.read_around(move |r, a| r.notices(&q, a)).await
}

async fn wake(service: Data<Service>, http: HttpRequest) -> Answered {
    let actor = optional_actor(&service, &http)?;
    let (seen, now) = outside(&service);
    let (config, spool) = (service.config.clone(), service.spool.clone());
    let own = service.own_lines();
    service
        .read(move |r| {
            let mut answer = r.wake(&seen, &config.agents, &spool, &own, now)?;
            with_chat_unread(&mut answer, actor.as_ref(), &r, Service::clock())?;
            Ok(answer)
        })
        .await
}

async fn next(service: Data<Service>, http: HttpRequest) -> Answered {
    let actor = optional_actor(&service, &http)?;
    let OfDelivery { delivery } = question(&http)?;
    service
        .read(move |r| {
            let mut answer = r.next(delivery.as_deref())?;
            with_chat_unread(&mut answer, actor.as_ref(), &r, Service::clock())?;
            Ok(answer)
        })
        .await
}

async fn sprint(service: Data<Service>, day: Path<String>) -> Answered {
    service.read(move |r| r.sprint(&day)).await
}

/// The goal, or after its end whether it was reached.
async fn set_sprint(
    service: Data<Service>,
    http: HttpRequest,
    day: Path<String>,
    bytes: Bytes,
) -> Answered {
    let sprint = day.into_inner();
    let request = match body(&bytes)? {
        Goal {
            goal: Some(goal),
            reached: None,
            why: None,
            told,
            told_from,
            version,
        } => Request::SetGoal {
            sprint,
            goal,
            told,
            told_from,
            version,
        },
        Goal {
            goal: None,
            reached: Some(reached),
            why,
            told: None,
            told_from: None,
            version: None,
        } => Request::SetReached {
            sprint,
            reached,
            why,
        },
        _ => return Err(bad("Give the goal (with told), or reached (with why).").into()),
    };
    service.change(&http, StatusCode::OK, request).await
}

async fn sprint_verb(
    service: Data<Service>,
    http: HttpRequest,
    at: Path<(String, String)>,
    bytes: Bytes,
) -> Answered {
    let (sprint, verb) = at.into_inner();
    let request = match verb.as_str() {
        "cancel" => {
            let Cancelled { why, told, told_from } = body(&bytes)?;
            Request::CancelSprint { sprint, why, told, told_from }
        }
        _ => return no_such_address(http).await,
    };
    service.change(&http, StatusCode::OK, request).await
}

async fn open_delivery(service: Data<Service>, http: HttpRequest, bytes: Bytes) -> Answered {
    service
        .change(
            &http,
            StatusCode::CREATED,
            Request::OpenDelivery {
                open: body(&bytes)?,
            },
        )
        .await
}

async fn delivery(service: Data<Service>, id: Path<String>) -> Answered {
    service.read(move |r| r.delivery(&id)).await
}

async fn delivery_verb(
    service: Data<Service>,
    http: HttpRequest,
    at: Path<(String, String)>,
    bytes: Bytes,
) -> Answered {
    let (delivery, verb) = at.into_inner();
    let request = match verb.as_str() {
        "add" => Request::AddToDelivery {
            delivery,
            issue: body::<Issue>(&bytes)?.issue,
        },
        "remove" => {
            let Out {
                issue,
                red,
                cause,
                repeat,
            } = body(&bytes)?;
            Request::TakeOutOfDelivery {
                delivery,
                issue,
                taken: TakenOut { red, cause, repeat },
            }
        }
        "push" => {
            let Pushed { commit, confirm } = body(&bytes)?;
            Request::PushDelivery {
                delivery,
                commit,
                confirm,
            }
        }
        "give-up" => Request::GiveUpDelivery {
            delivery,
            why: body::<Why>(&bytes)?.why,
        },
        "check" => {
            let Checked { confirm } = body(&bytes)?;
            return would_push(service, delivery, confirm).await;
        }
        _ => return no_such_address(http).await,
    };
    service.change(&http, StatusCode::OK, request).await
}

/// Would the push be refused now? The push itself is done and given up again, so the answer is the same. It only reads,
/// and needs no user.
async fn would_push(service: Data<Service>, delivery: String, confirm: Vec<String>) -> Answered {
    let request = Request::PushDelivery {
        delivery,
        commit: "checked before the push".into(),
        confirm,
    };
    let human = Actor {
        user: "human".into(),
        run: None,
    };
    let refused = web::block(move || service.lock().would(&human, &request).err())
        .await
        .map_err(stopped)?;
    match refused {
        Some(refusal) if matches!(refusal.error, Code::Internal | Code::NotFound) => {
            Err(refusal.into())
        }
        refused => {
            Ok(HttpResponse::Ok()
                .json(json!({ "pushable": refused.is_none(), "refused": refused })))
        }
    }
}

async fn no_such_address(http: HttpRequest) -> Answered {
    Err(Refusal::new(
        Code::NotFound,
        format!("There is no {} {}.", http.method(), http.path()),
    )
    .into())
}

/// A page of another site can reach 127.0.0.1 under a name of its own; then the header `Host` has that name.
async fn only_this_machine(
    request: ServiceRequest,
    next: Next<impl actix_web::body::MessageBody + 'static>,
) -> Result<ServiceResponse<impl actix_web::body::MessageBody>, actix_web::Error> {
    let host = request
        .headers()
        .get("Host")
        .and_then(|h| h.to_str().ok())
        .unwrap_or_default();
    let name = host.rsplit_once(':').map_or(host, |(name, _)| name);
    if !matches!(name, "127.0.0.1" | "localhost") {
        return Err(Refused(bad("The service answers only to 127.0.0.1 and localhost.")).into());
    }
    next.call(request).await
}

/// All addresses of the service.
pub fn routes(service: Service) -> impl FnOnce(&mut web::ServiceConfig) {
    move |config| {
        let api = web::scope("/api")
            .wrap(from_fn(only_this_machine))
            .configure(change::routes)
            .route("/health", web::get().to(health))
            .route("/hello", web::post().to(hello))
            .route("/mode", web::post().to(set_mode))
            .route("/items", web::get().to(items))
            .route("/items", web::post().to(new_issue))
            .route("/items/{id}", web::get().to(item))
            .route("/items/{id}", web::patch().to(set_fields))
            .route("/items/{id}/sections/{name}", web::put().to(write_section))
            .route(
                "/items/{id}/sections/{name}/append",
                web::post().to(append_section),
            )
            .configure(files::routes)
            .route("/items/{id}/{part}", web::post().to(to_item))
            .route("/items/{id}/{part}", web::delete().to(from_item))
            .route("/dispatch", web::post().to(dispatch))
            .route("/tasks/{id}/submit/try", web::post().to(try_submit))
            .route("/tasks/{id}/{verb}", web::post().to(task_verb))
            .route("/me", web::get().to(me))
            .configure(chat::routes)
            .configure(machines::routes)
            .configure(board::routes)
            .configure(search::routes)
            .configure(leads::routes)
            .configure(code::routes)
            .configure(lsp::routes)
            .configure(reports::routes)
            .route("/brief", web::get().to(brief))
            .route("/notices", web::get().to(notices))
            .route("/wake", web::get().to(wake))
            .route("/next", web::get().to(next))
            .route("/sprints/{day}", web::get().to(sprint))
            .route("/sprints/{day}", web::patch().to(set_sprint))
            .route("/sprints/{day}/{verb}", web::post().to(sprint_verb))
            .route("/deliveries", web::post().to(open_delivery))
            .route("/deliveries/{id}", web::get().to(delivery))
            .route("/deliveries/{id}/{verb}", web::post().to(delivery_verb))
            .route("/changes", web::get().to(changes))
            .route("/users", web::get().to(users))
            .route("/people", web::post().to(add_person))
            .route("/people/{id}", web::patch().to(set_person))
            .route("/people/{id}/{verb}", web::post().to(person_verb))
            .route("/users/{id}/{verb}", web::post().to(user_verb))
            .route("/runs/{id}/link", web::post().to(link_run))
            .route("/templates/load", web::post().to(load_templates))
            .default_service(web::to(no_such_address));
        config
            .app_data(Data::new(service))
            .app_data(web::PayloadConfig::new(LARGEST))
            .service(api);
    }
}

#[cfg(test)]
mod tests {
    use super::is_time_to_tell;

    #[test]
    fn once_a_day_from_nine_to_ten() {
        let tokyo = 9 * 3600;
        let midnight = 1_798_729_200; // 2027-01-01 00:00 there
        let told: Vec<_> = (0..48 * 60)
            .filter(|m| is_time_to_tell(midnight + m * 60, tokyo))
            .collect();
        assert_eq!(
            (told.len(), told[0], told[59], told[60]),
            (120, 540, 599, 24 * 60 + 540)
        );
    }
}
