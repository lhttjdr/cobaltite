//! The writing side: one connection, one change after another.

use crate::checks::{self, Checks, Places, Proof};
use crate::permissions::{self, Roles, roles_of};
use crate::requests::{self, Done};
use crate::rows::{Fields, Outside, Tx, fields, query};
use crate::work::hash;
use crate::{Agents, Reader, Result, bad, files, internal, schema, words};
use crate::{Export, Given, Pass, Snapshot};
use pm_api::{Actor, Answer, Code, Mode, Refusal, Request};
use rusqlite::Connection;
use serde_json::{Map, Value, json};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// How long a request with the same key gets the first answer again.
const KEY_KEPT: i64 = 24 * 3600;

type Clock = Box<dyn Fn() -> i64 + Send>;

/// What is outside of the database.
#[derive(Clone, Debug, Default)]
pub struct Config {
    pub places: Places,
    pub agents: Agents,
}

pub struct Store {
    connection: Connection,
    path: PathBuf,
    clock: Clock,
    places: Places,
    outside: Outside,
    pub(crate) reports: crate::heard::Looked,
}

impl Store {
    pub fn open(path: &Path) -> Result<Store> {
        let now = || {
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |d| d.as_secs() as i64)
        };
        Store::open_with_clock(path, Box::new(now))
    }

    /// `clock` gives UTC seconds.
    pub fn open_with_clock(path: &Path, clock: Clock) -> Result<Store> {
        let mut connection = Connection::open(path).map_err(internal)?;
        connection
            .busy_timeout(Duration::from_secs(10))
            .map_err(internal)?;
        connection
            .pragma_update(None, "journal_mode", "WAL")
            .map_err(internal)?;
        connection
            .pragma_update(None, "foreign_keys", true)
            .map_err(internal)?;
        schema::migrate(&mut connection, Some(path))?;
        let mut store = Store {
            connection,
            path: path.to_owned(),
            clock,
            places: Places::default(),
            outside: Outside::default(),
            reports: Default::default(),
        };
        store.set_up()?;
        store.ensure_conductor()?;
        Ok(store)
    }

    pub fn with(mut self, config: Config) -> Store {
        self.places = config.places;
        self.outside.agents = config.agents;
        self.outside.repository.clone_from(&self.places.repository);
        self.outside.contents = self.places.files.clone();
        self
    }

    pub(crate) fn agents(&self) -> &Agents {
        &self.outside.agents
    }

    pub(crate) fn contents(&self) -> &files::Contents {
        &self.outside.contents
    }

    pub fn now(&self) -> i64 {
        (self.clock)()
    }

    /// Whose token this is. The call counts as a sign of life. Whether the run is still open is looked at with each
    /// change: a request sent again after the end of its run still gets its first answer.
    pub fn identify(&mut self, token: &str) -> Result<Option<Actor>> {
        let Some((run, _)) = token.split_once('.') else {
            return Ok(None);
        };
        let sql = "SELECT r.user FROM run r WHERE r.id = ?1 AND r.token_hash = ?2";
        let Some(row) = query(&self.connection, sql, &[&run, &hash(token)])?.pop() else {
            return Ok(None);
        };
        self.outside.seen.insert(run.to_owned(), (self.clock)());
        Ok(Some(Actor {
            user: row["user"].as_str().unwrap_or_default().to_owned(),
            run: Some(run.to_owned()),
        }))
    }

    /// The last calls of the runs, for [`Reader::team`].
    pub fn seen(&self) -> std::collections::HashMap<String, i64> {
        self.outside.seen.clone()
    }

    /// The runs which have no agent yet, for [`Agents::link`].
    pub fn runs_without_agent(&self) -> Result<Vec<(String, String, i64)>> {
        let rows = query(
            &self.connection,
            "SELECT id, token_hash, started FROM run WHERE ended IS NULL AND agent_id IS NULL AND token_hash IS NOT NULL",
            &[],
        )?;
        let text = |v: &Value| v.as_str().unwrap_or_default().to_owned();
        Ok(rows
            .iter()
            .map(|r| {
                (
                    text(&r["id"]),
                    text(&r["token_hash"]),
                    r["started"].as_i64().unwrap_or(0),
                )
            })
            .collect())
    }

    /// The checks which a request needs, to be run before it without holding this store: [`Checks::run`].
    pub fn checks(&mut self, who: &Actor, request: &Request) -> Result<Option<Checks>> {
        let who = &the_member(&self.connection, who)?;
        let now = (self.clock)();
        let tx = Tx::begin(&mut self.connection, &self.outside, now)?;
        let mut request = request.clone();
        let user = known(&tx, who, &request)?;
        crate::chat::prepare(&tx, who, &mut request)?;
        crate::chat::resolve_told(&tx, &mut request)?;
        permissions::check(&tx, &roles_of(&tx, &request)?, &user, &request)?;
        checks::of(&tx, &request, &self.places)
    }

    /// The lines of the public-surface check which `submit --try` adds; changes nothing.
    pub fn surface_faults(&mut self, task: &str) -> Result<Vec<String>> {
        let now = (self.clock)();
        let tx = Tx::look(&self.connection, &self.outside, now)?;
        crate::surface::fault_lines(&tx, task)
    }

    /// A connection which only reads, also while a change is under way.
    pub fn reader(&self) -> Result<Reader> {
        Reader::open(&self.path)
    }

    /// The one function for changes. All of it is done, with its row of history, or nothing.
    ///
    /// `key` is the `Idempotency-Key`: the same request with the same key gets the first answer again for 24 hours,
    /// without the token which it had. `proof` is the result of [`Store::checks`], when there were any.
    pub fn change(
        &mut self,
        who: &Actor,
        key: Option<&str>,
        request: &Request,
        proof: Option<&Proof>,
    ) -> Result<Answer> {
        let who = &the_member(&self.connection, who)?;
        let fingerprint = fingerprint(who, request)?;
        let now = (self.clock)();
        let mut tx = Tx::begin(&mut self.connection, &self.outside, now)?;
        // Before all rules: the first answer can have been the end of the run which asks again.
        if let Some(key) = key
            && let Some(first) = tx
                .query(
                    "SELECT * FROM change WHERE request = ?1 AND at > ?2 ORDER BY seq DESC LIMIT 1",
                    &[&key, &(now - KEY_KEPT)],
                )?
                .pop()
        {
            if first["fingerprint"] != json!(fingerprint) {
                let verb = first["verb"].as_str().unwrap_or("");
                return Err(bad(format!(
                    "The Idempotency-Key {key} was used for another request ({verb}): take a new one."
                )));
            }
            return serde_json::from_str(first["answer"].as_str().unwrap_or_default())
                .map_err(internal);
        }
        let mut request = request.clone();
        let user = known(&tx, who, &request)?;
        crate::chat::prepare(&tx, who, &mut request)?;
        let told_key = crate::chat::resolve_told(&tx, &mut request)?;
        let roles = roles_of(&tx, &request)?;
        permissions::check(&tx, &roles, &user, &request)?;
        words::check(&tx, &request)?;
        crate::change::is_of_the_files(&tx, who, &request)?;
        crate::ledger::may_change(&tx, &request)?;
        let needed = checks::of(&tx, &request, &self.places)?;
        let mut done: Done = requests::apply(&mut tx, &roles, &user, who, &request)?;
        if let Some(k) = told_key {
            done.more.insert("told_from".into(), json!(k));
        }
        checks::hold(needed.as_ref(), proof)?;
        let change = tx.changed().then_some(tx.seq);
        let mut answer = Answer {
            id: done.id,
            version: done.version,
            number: done.number,
            change,
            more: done.more,
        };
        tx.commit(fields(json!({
            "user": who.user, "run": who.run, "for_user": done.for_user, "request": key, "fingerprint": fingerprint, "item": done.item,
            "verb": request.verb(), "reason": done.reason, "answer": serde_json::to_string(&answer).map_err(internal)?,
        })))?;
        if let Some(token) = done.secret {
            answer.more.insert("token".into(), json!(token));
            answer.more.remove("token_state");
        }
        Ok(answer)
    }

    /// One pass over the files of the ledger: takes over what differs from the database. None: they were being written all the
    /// time, or nothing was changed since the last pass.
    ///
    /// The first pass takes everything over, and from then on the files rule (`mirror`), until `set_mode` says otherwise.
    pub fn mirror(&mut self) -> Result<Option<Pass>> {
        let first = query(
            &self.connection,
            "SELECT 1 AS x FROM import_file LIMIT 1",
            &[],
        )?
        .is_empty();
        let Some(snapshot) =
            crate::ledger::read(&self.places.ledger, &self.places.repository, first)?
        else {
            return Ok(None);
        };
        self.mirror_of(snapshot)
    }

    /// Do the files of the ledger rule?
    pub fn mirrors(&mut self) -> Result<bool> {
        let now = (self.clock)();
        crate::ledger::mirrors(&Tx::look(&self.connection, &self.outside, now)?)
    }

    /// Has this service taken over from the files? A new database has not: nothing was said of it yet.
    pub fn rules(&mut self) -> Result<bool> {
        let now = (self.clock)();
        crate::ledger::is_mode(
            &Tx::look(&self.connection, &self.outside, now)?,
            Mode::Service,
        )
    }

    /// A pass over files which were read already.
    pub fn mirror_of(&mut self, mut snapshot: Snapshot) -> Result<Option<Pass>> {
        let now = (self.clock)();
        let tx = Tx::begin(&mut self.connection, &self.outside, now)?;
        let first = tx
            .query("SELECT 1 AS x FROM import_file LIMIT 1", &[])?
            .is_empty();
        if !first && !crate::ledger::mirrors(&tx)? {
            return Err(bad(
                "This service rules, not the files: a pass over them would undo what was done here.",
            ));
        }
        if first
            && !tx
                .query(
                    "SELECT 1 AS x FROM item WHERE kind <> 'sprint' LIMIT 1",
                    &[],
                )?
                .is_empty()
        {
            return Err(bad(
                "This database has issues of its own: the ledger is taken over into an empty one.",
            ));
        }
        snapshot.beside(&crate::sprint::day_of(&tx, now)?);
        if snapshot.is_kept(&tx)? {
            return Ok(None);
        }
        let roles = Roles::of(tx.connection())?;
        let usage = self.places.programs.with_file_name("usage");
        crate::ledger::pass(tx, &roles, &snapshot, &usage).map(Some)
    }

    /// Writes the whole ledger, as this database has it, into another folder.
    pub fn export_to(&mut self, folder: &Path) -> Result<usize> {
        let now = (self.clock)();
        let tx = Tx::look_ahead(&self.connection, &self.outside, now)?;
        crate::ledger::write_all(
            &tx,
            &Roles::of(tx.connection())?,
            folder,
            &self.places.ledger,
        )
    }

    /// Brings the files of the ledger up to date. Only after this service has taken over from them.
    pub fn export(&mut self) -> Result<Export> {
        let now = (self.clock)();
        let tx = Tx::begin(&mut self.connection, &self.outside, now)?;
        let roles = Roles::of(tx.connection())?;
        crate::ledger::write_changed(tx, &roles, &self.places.ledger)
    }

    /// Writes the members whom the page changed into `people.toml`. False: somebody else has changed the file.
    pub fn write_people(&mut self) -> Result<bool> {
        let path = self.places.repository.join("tools/pm/people.toml");
        let mut tx = self.begin()?;
        let file = crate::people::look_at_file(&mut tx, &path)?;
        if tx.changed() {
            tx.commit(fields(json!({
                "user": "server", "verb": "write_people", "fingerprint": "", "answer": "{}",
            })))?;
        }
        // Killed here, the next look finds the old text, knows it, and writes.
        if let crate::people::File::Write(words) = &file {
            crate::people::write_file(&path, words)?;
        }
        Ok(!matches!(file, crate::people::File::Foreign))
    }

    /// The table which says who goes on with what, for the PM to fill (DESIGN.md, 11.2).
    pub fn switch_table(&mut self) -> Result<String> {
        let now = (self.clock)();
        crate::switch::table(&Tx::look(&self.connection, &self.outside, now)?)
    }

    /// This service rules from now on, with this table; all of it or nothing. `keep` false: only a look whether it would go.
    pub fn switch(
        &mut self,
        table: &str,
        in_next: &dyn Fn(&str) -> bool,
        kept: &crate::Kept,
        keep: bool,
    ) -> Result<Vec<Given>> {
        let now = (self.clock)();
        let mut tx = Tx::begin(&mut self.connection, &self.outside, now)?;
        let roles = Roles::of(tx.connection())?;
        let given = crate::switch::switch(&mut tx, &roles, table, in_next, kept)?;
        if keep {
            tx.keep()?;
        }
        Ok(given)
    }

    /// Files of the export which somebody else changed.
    pub fn foreign(&mut self) -> Result<Vec<String>> {
        let now = (self.clock)();
        crate::ledger::foreign(
            &Tx::look(&self.connection, &self.outside, now)?,
            &self.places.ledger,
        )
    }

    /// Commits the export on `main`; or says why not now.
    pub fn commit_export(&mut self) -> Result<std::result::Result<String, String>> {
        let now = (self.clock)();
        crate::ledger::commit(
            &Tx::look(&self.connection, &self.outside, now)?,
            &self.places.repository,
        )
    }

    /// A copy of the database into a folder, when something was changed since the last one.
    pub fn backup(&mut self, folder: &Path) -> Result<Option<PathBuf>> {
        let sql = "SELECT strftime('%Y-%m-%d-%H%M', ?1, 'unixepoch', 'localtime') AS t";
        let at = query(&self.connection, sql, &[&(self.clock)()])?;
        crate::backup::write(
            &self.connection,
            folder,
            at[0]["t"].as_str().unwrap_or_default(),
        )
    }

    /// Would this request be refused now? Does all of it and keeps nothing, so that the answer is the same.
    pub fn would(&mut self, who: &Actor, request: &Request) -> Result<()> {
        let who = &the_member(&self.connection, who)?;
        let now = (self.clock)();
        let mut tx = Tx::begin(&mut self.connection, &self.outside, now)?;
        let mut request = request.clone();
        let user = known(&tx, who, &request)?;
        crate::chat::prepare(&tx, who, &mut request)?;
        crate::chat::resolve_told(&tx, &mut request)?;
        let roles = roles_of(&tx, &request)?;
        permissions::check(&tx, &roles, &user, &request)?;
        words::check(&tx, &request)?;
        crate::change::is_of_the_files(&tx, who, &request)?;
        crate::ledger::may_change(&tx, &request)?;
        requests::apply(&mut tx, &roles, &user, who, &request)?;
        Ok(()) // the transaction is given up here
    }

    fn ensure_conductor(&mut self) -> Result<()> {
        let now = (self.clock)();
        let mut tx = Tx::begin(&mut self.connection, &self.outside, now)?;
        if crate::chat::ensure_conductor(&mut tx)? {
            tx.commit(fields(json!({ "user": "server", "verb": "conductor_user", "fingerprint": "", "answer": "{}" })))?;
        }
        Ok(())
    }

    /// The users which are there before anybody can ask: the human, and two for what no person does.
    fn set_up(&mut self) -> Result<()> {
        let now = (self.clock)();
        let mut tx = Tx::begin(&mut self.connection, &self.outside, now)?;
        if !tx.query("SELECT id FROM user LIMIT 1", &[])?.is_empty() {
            return Ok(());
        }
        for (id, kind, name) in [
            ("human", "human", "用户"),
            ("server", "system", "服务"),
            ("pool", "system", "测试机池"),
        ] {
            tx.insert(
                "user",
                json!({ "id": id, "kind": kind, "name": name, "created": now }),
            )?;
        }
        tx.commit(fields(
            json!({ "user": "server", "verb": "set_up", "fingerprint": "", "answer": "{}" }),
        ))
    }

    pub(crate) fn connection(&mut self) -> &mut Connection {
        &mut self.connection
    }

    pub(crate) fn begin(&mut self) -> Result<Tx<'_>> {
        let now = (self.clock)();
        Tx::begin(&mut self.connection, &self.outside, now)
    }
}

/// A hand-over with the logs of its self-check: their contents are laid down, and it names them. The store is free meanwhile.
pub fn with_logs(store: &Mutex<Store>, request: &Request) -> Result<Request> {
    let mut request = request.clone();
    if let Request::Submit { task, logs, .. } = &mut request {
        let issue = crate::names::owner_of(task);
        let (places, words, worktree) = {
            let store = store.lock().unwrap_or_else(PoisonError::into_inner);
            let reader = store.reader()?;
            (
                store.places.clone(),
                reader.private_words()?,
                reader.worktree_of(issue)?,
            )
        };
        if crate::ledger::is_issue(issue) {
            let commit = files::commit_of(&places.repository, &worktree);
            *logs = files::logs(
                &places.files,
                &places.ledger,
                issue,
                commit.as_deref(),
                &words,
            )?;
        }
    }
    Ok(request)
}

/// Sends a request with its checks. These run while others go on with the store.
pub fn send(
    store: &Mutex<Store>,
    who: &Actor,
    key: Option<&str>,
    request: &Request,
) -> Result<Answer> {
    // A panic in a change rolled it back: the store is as good as before.
    let lock = || store.lock().unwrap_or_else(PoisonError::into_inner);
    let request = &with_logs(store, request)?;
    // What is refused here is refused again below, unless it is a request sent again, which only gets its answer.
    let checks = lock().checks(who, request).ok().flatten();
    let proof = checks.map(crate::Checks::run);
    lock().change(who, key, request, proof.as_ref())
}

fn fingerprint(who: &Actor, request: &Request) -> Result<String> {
    Ok(hash(
        &serde_json::to_string(&(&who.user, request)).map_err(internal)?,
    ))
}

/// The user of a request. An agent acts only in a run; a new session of the PM begins one.
/// `pm` in the place of a user is the member who is it.
fn the_member(connection: &Connection, who: &Actor) -> Result<Actor> {
    Ok(Actor {
        user: crate::people::member(connection, &who.user)?,
        run: who.run.clone(),
    })
}

fn known(tx: &Tx<'_>, who: &Actor, request: &Request) -> Result<Fields> {
    let refuse = |why: String| Err(Refusal::new(Code::NoUser, why));
    let Some(user) = tx.row("user", json!({ "id": who.user }))? else {
        return refuse(format!("No user {}.", who.user));
    };
    if user["active"] != json!(1) {
        return refuse(format!("{} is retired.", who.user));
    }
    match &who.run {
        Some(run) => {
            let run_row: Option<Map<String, Value>> = tx.row("run", json!({ "id": run }))?;
            if !run_row.is_some_and(|r| r["user"] == json!(who.user) && r["ended"].is_null()) {
                return refuse(format!(
                    "The run {run} of {} is not open; ask the PM.",
                    who.user
                ));
            }
        }
        None if user["kind"] != json!("agent") => {}
        None if user["role"] == json!("pm") && matches!(request, Request::Hello { .. }) => {}
        None => return refuse(format!("{} acts only with the token of its run.", who.user)),
    }
    if matches!(request, Request::Hello { .. }) && user["role"] != json!("pm") {
        return refuse("Only a session of the PM registers itself: pm hello pm.".into());
    }
    Ok(user)
}
