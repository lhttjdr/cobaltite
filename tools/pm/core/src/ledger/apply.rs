//! Writes what the files say into the database: the first time with the history which git and `gates.tsv` have, later only
//! what differs. Issues are never deleted: a file which is gone is told.

use super::gates::{self, Line};
use super::io;
use super::model::{Delivery, Issue, Model, Rows, state as word_of};
use super::parse::Notice;
use super::side::Side;
use super::snapshot::Snapshot;
use crate::names::task_id;
use crate::permissions::Roles;
use crate::requests::{Done, keep_version};
use crate::rows::{Fields, Tx, fields};
use crate::templates::Template;
use crate::work::text;
use crate::{Result, bad, internal};
use pm_api::Actor;
use serde_json::{Value, json};

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

/// What a pass over the files did.
#[derive(Clone, Debug, Default)]
pub struct Pass {
    /// The database was empty: everything was taken over, with its history.
    pub first: bool,
    /// Issues and deliveries which were changed, in their order.
    pub changed: Vec<String>,
    pub changes: i64,
    pub notices: Vec<Notice>,
}

impl Pass {
    /// Kind of notice -> how many, and the first of them.
    pub fn summary(&self) -> BTreeMap<&'static str, (usize, String)> {
        let mut found: BTreeMap<&'static str, (usize, String)> = BTreeMap::new();
        for (kind, of, words) in &self.notices {
            let entry = found
                .entry(kind)
                .or_insert_with(|| (0, format!("{of} {words}").trim().to_owned()));
            entry.0 += 1;
        }
        found
    }
}

fn change(verb: &str, item: Option<&str>, reason: Option<&str>, user: &str) -> Fields {
    fields(
        json!({ "user": user, "verb": verb, "item": item, "reason": reason, "fingerprint": "", "answer": "{}" }),
    )
}

/// The newest version of each template.
pub(crate) fn templates(tx: &Tx<'_>) -> Result<BTreeMap<String, (Template, i64)>> {
    let mut found = BTreeMap::new();
    for row in tx.query("SELECT * FROM template ORDER BY version", &[])? {
        found.insert(
            text(&row, "name").to_owned(),
            (
                Template::parse(text(&row, "text"))?,
                row["version"].as_i64().unwrap_or(0),
            ),
        );
    }
    if !found.contains_key("software") {
        return Err(bad(
            "The template software is not loaded: the issues of the ledger need it (pm template load).",
        ));
    }
    Ok(found)
}

/// A local time of the files, `2026-12-31 15:17` or only the day, as UTC seconds.
pub(crate) fn utc(tx: &Tx<'_>, local: &str) -> i64 {
    let full = if local.len() == 10 {
        format!("{local} 00:00")
    } else {
        local.to_owned()
    };
    tx.query("SELECT unixepoch(?1, 'utc') AS at", &[&full])
        .ok()
        .and_then(|r| r[0]["at"].as_i64())
        .unwrap_or(0)
}

pub(crate) fn pass(
    mut tx: Tx<'_>,
    roles: &Roles,
    snapshot: &Snapshot,
    usage: &Path,
) -> Result<Pass> {
    let now = tx.now;
    let first_seq = tx.seq;
    let sums = snapshot.sums();
    let kept: BTreeMap<String, String> = tx
        .query("SELECT path, sha256 FROM import_file", &[])?
        .iter()
        .map(|r| (text(r, "path").to_owned(), text(r, "sha256").to_owned()))
        .collect();
    let first = kept.is_empty();
    if first {
        let server = Actor {
            user: "server".into(),
            run: None,
        };
        let _: Done = keep_version(&mut tx, &server, "setting", "mode", "mirror")?;
        tx.end_change(change("set_mode", None, None, "server"))?;
    }
    let side = Side::of(snapshot);
    let mut run = Run {
        tx,
        now,
        changed: Vec::new(),
        notices: Vec::new(),
        highest: highest_entry(&side),
        usage: usage.to_owned(),
        highest_file: highest_file(&side),
    };
    run.team(&side, first)?;
    run.templates(&side, first)?;
    let model = {
        let tx = &run.tx;
        let cache: RefCell<HashMap<String, i64>> = RefCell::default();
        let clock = |local: &str| {
            if let Some(at) = cache.borrow().get(local) {
                return *at;
            }
            let at = utc(tx, local);
            cache.borrow_mut().insert(local.to_owned(), at);
            at
        };
        Model::of(snapshot, roles, &templates(tx)?, &clock)
    };
    run.notices.extend(model.notices.clone());
    if first {
        let issues = snapshot.issues();
        let private = crate::words::in_texts(
            &run.tx,
            issues.iter().map(|(id, path)| (id, snapshot.text(path))),
        )?;
        run.notices.extend(
            private
                .into_iter()
                .map(|(id, word)| ("private word in an old text", id, word)),
        );
    }
    run.new_items(&model, snapshot)?;
    run.sprints(&model)?;
    for (id, delivery) in &model.deliveries {
        run.delivery(id, delivery, snapshot)?;
    }
    for (id, issue) in &model.issues {
        run.issue(id, issue)?;
    }
    run.of_sprints_and_deliveries(&model)?;
    run.gone(&model)?;
    run.files(snapshot, &sums, &kept)?;
    let changes = run.tx.seq - first_seq;
    let (changed, notices) = (run.changed, run.notices);
    run.tx.keep()?;
    Ok(Pass {
        first,
        changed,
        changes,
        notices,
    })
}

/// Which rows belong to an item or to one of its tasks.
const LINK: [&str; 3] = ["from", "to", "kind"];
/// The links by which an issue or its tasks wait or come after; what a delivery contains stands with the delivery.
const WAITS: &str = "(\"from\" = ?1 OR \"from\" IN (SELECT id FROM item WHERE parent = ?1 AND kind = 'task')) AND kind <> 'contains'";
const ITEM_OR_TASKS: &str =
    "item = ?1 OR item IN (SELECT id FROM item WHERE parent = ?1 AND kind = 'task')";
const OF_TASKS_TOO: &str =
    "task = ?1 OR task IN (SELECT id FROM item WHERE parent = ?1 AND kind = 'task')";

struct Run<'t> {
    tx: Tx<'t>,
    now: i64,
    changed: Vec<String>,
    notices: Vec<Notice>,
    /// The highest number of an entry in `pm/`: those without a number get one above it.
    highest: i64,
    /// `~/.cobaltite/pm/usage`: the role of an agent.
    usage: PathBuf,
    /// And of a file.
    highest_file: i64,
}

fn highest_entry(side: &Side) -> i64 {
    let rows = side.dumps.values().flat_map(|d| d.list("entries"));
    rows.filter_map(|r| r.get("number")?.as_i64())
        .max()
        .unwrap_or(0)
}

fn highest_file(side: &Side) -> i64 {
    let rows = side.dumps.values().flat_map(|d| d.list("files"));
    rows.chain(side.files.iter().cloned())
        .filter_map(|r| r["number"].as_i64())
        .max()
        .unwrap_or(0)
}

/// The rows with the numbers which their files have here.
fn with_files(rows: &Rows, anew: &BTreeMap<i64, i64>) -> Rows {
    let mut rows = rows.clone();
    for row in &mut rows {
        if let Some(new) = row
            .get("file")
            .and_then(Value::as_i64)
            .and_then(|f| anew.get(&f))
        {
            row.insert("file".into(), json!(new));
        }
    }
    rows
}

impl Run<'_> {
    fn end(&mut self, verb: &str, item: &str, reason: Option<&str>) -> Result<()> {
        if self.tx.changed() {
            self.changed.push(item.to_owned());
        }
        self.tx
            .end_change(change(verb, Some(item), reason, "server"))
    }

    /// The users and runs which this service had, when it wrote the files. Tokens are not among them: they are void.
    fn team(&mut self, side: &Side, first: bool) -> Result<()> {
        for row in &side.users {
            if let Some(there) = self.tx.row("user", json!({ "id": row["id"] }))? {
                // What the page changed since the file was loaded, for an empty database only: later nobody changes a member by this file.
                let version = |r: &Fields| r["version"].as_i64().unwrap_or(1);
                if first && there["kind"] == json!("agent") && version(row) > version(&there) {
                    self.tx
                        .update("user", json!({ "id": row["id"] }), row.clone().into())?;
                }
                continue;
            }
            let mut row = row.clone();
            if row["kind"] == json!("agent") {
                // A member comes from `people.toml` or from the page, never from here.
                row.insert("kind".into(), json!("old"));
                row.insert("active".into(), json!(0));
                row.insert("retire_reason".into(), json!("not in people.toml"));
            }
            self.tx.insert("user", row.into())?;
        }
        for row in &side.runs {
            if self.tx.row("run", json!({ "id": row["id"] }))?.is_none() {
                self.tx.insert("run", row.clone().into())?;
            }
        }
        // What the PM did before there is a member for it.
        if crate::people::member(self.tx.connection(), "pm")? == "pm"
            && self.tx.row("user", json!({ "id": "pm" }))?.is_none()
        {
            let row = json!({ "id": "pm", "kind": "old", "name": "pm", "role": "pm", "active": 0, "created": self.now });
            self.tx.insert("user", row)?;
        }
        self.reports_and_files(&side.files, &Rows::new())?;
        self.tx.end_change(change("import", None, None, "server"))
    }

    /// The versions of the templates which the rows in `pm/` name. An empty database has only what is on `main` now, under
    /// the number 1: the numbers of the files count, and a text which they do not have comes after them.
    fn templates(&mut self, side: &Side, first: bool) -> Result<()> {
        let key = |row: &Fields| json!({ "name": row["name"], "version": row["version"] });
        let mut loaded = Vec::new();
        if first {
            for row in self.tx.query("SELECT * FROM template", &[])? {
                if side.templates.iter().any(|t| t["name"] == row["name"]) {
                    self.tx.delete("template", key(&row))?;
                    loaded.push(row);
                }
            }
        }
        for row in &side.templates {
            match self.tx.row("template", key(row))? {
                None => self.tx.insert("template", row.clone().into())?,
                Some(old) if old["text"] != row["text"] => self.notices.push((
                    "template with another text under its number",
                    text(row, "name").to_owned(),
                    format!("version {}", row["version"]),
                )),
                Some(_) => {}
            }
        }
        for row in loaded {
            let who = Actor {
                user: text(&row, "accepted_by").into(),
                run: None,
            };
            let _: Done = keep_version(
                &mut self.tx,
                &who,
                "template",
                text(&row, "name"),
                text(&row, "text"),
            )?;
        }
        self.tx
            .end_change(change("import_templates", None, None, "server"))
    }

    /// The next number of a table, for a row which brings none.
    fn number(&self, table: &str) -> Result<i64> {
        let next = self.tx.next_number(table)?;
        Ok(if table == "entry" {
            next.max(self.highest + 1)
        } else {
            next
        })
    }

    /// Rows whose key is not a number: those which are wanted, of all which belong to an item.
    fn rows(
        &mut self,
        table: &str,
        key: &[&str],
        which: &str,
        of: &str,
        wanted: &Rows,
    ) -> Result<()> {
        let have = self
            .tx
            .query(&format!("SELECT * FROM {table} WHERE {which}"), &[&of])?;
        let same = |a: &Fields, b: &Fields| key.iter().all(|k| a[*k] == b[*k]);
        let key_of = |row: &Fields| -> Value {
            key.iter()
                .map(|k| ((*k).to_owned(), row[*k].clone()))
                .collect::<serde_json::Map<_, _>>()
                .into()
        };
        for old in have.iter().filter(|h| !wanted.iter().any(|w| same(w, h))) {
            self.tx.delete(table, key_of(old))?;
        }
        for new in wanted {
            if have.iter().any(|h| same(h, new)) {
                self.tx.update(table, key_of(new), new.clone().into())?;
            } else {
                self.tx.insert(table, new.clone().into())?;
            }
        }
        Ok(())
    }

    /// Files, before the comments which name them. One is known by its sum, its time and its place; none is taken away. Gives the
    /// new number of each whose own one has another file here.
    fn reports_and_files(&mut self, files: &Rows, counted: &Rows) -> Result<BTreeMap<i64, i64>> {
        let mut anew = BTreeMap::new();
        for file in files {
            let number = file["number"].as_i64().unwrap_or(0);
            let sum = file["sha256"].as_str().unwrap_or_default();
            if sum.len() != 64 || !sum.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Err(crate::bad(format!(
                    "pm/: the file {number} has no sum of a content."
                )));
            }
            let same = |old: &Fields| {
                ["name", "sha256", "at", "agent", "told_at"]
                    .iter()
                    .all(|n| old[*n] == file[*n])
            };
            match self.tx.row("file", json!({ "number": number }))? {
                Some(old) if same(&old) => {
                    self.tx
                        .update("file", json!({ "number": number }), file.clone().into())?;
                    continue;
                }
                None => {
                    self.tx.insert("file", file.clone().into())?;
                    continue;
                }
                Some(_) => {}
            }
            let there = self.tx.query(
                "SELECT number FROM file WHERE item = ?1 AND name = ?2 AND sha256 = ?3 AND at = ?4",
                &[
                    &file["item"].as_str(),
                    &file["name"].as_str(),
                    &file["sha256"].as_str(),
                    &file["at"].as_i64(),
                ],
            )?;
            let new = match there.first().and_then(|r| r["number"].as_i64()) {
                Some(new) => new,
                None => {
                    let new = self.tx.next_number("file")?.max(self.highest_file + 1);
                    let mut row = file.clone();
                    row.insert("number".into(), json!(new));
                    self.tx.insert("file", row.into())?;
                    new
                }
            };
            anew.insert(number, new);
        }
        for row in &with_files(counted, &anew) {
            if self.tx.row("file_counted", row.clone().into())?.is_none() {
                self.tx.insert("file_counted", row.clone().into())?;
            }
        }
        Ok(anew)
    }

    /// Texts, log, comments and links of sprints and deliveries, which only this service has.
    fn of_sprints_and_deliveries(&mut self, model: &Model) -> Result<()> {
        for (id, dump) in model.side.dumps.iter().filter(|d| d.1.kind != "issue") {
            let Some(item) = self.tx.row("item", json!({ "id": id }))? else {
                continue;
            };
            let (files, counted) = (dump.list("files"), dump.list("counted"));
            if dump.kind == "sprint" {
                let mut own = dump.own.clone();
                own.remove("item");
                // The clock gives the others.
                if dump.item["state"] == json!("cancelled") {
                    own.insert("state".into(), json!("cancelled"));
                }
                self.tx.set_item(id, own.into())?;
                self.tasks(id, &super::side::tasks_of(dump))?;
                let anew = self.reports_and_files(&files, &counted)?;
                self.list(
                    "assignment",
                    "task IN (SELECT id FROM item WHERE parent = ?1 AND kind = 'task')",
                    id,
                    &dump.list("assignments"),
                )?;
                self.list(
                    "entry",
                    "item IN (SELECT id FROM item WHERE parent = ?1 AND kind = 'task')",
                    id,
                    &with_files(
                        &dump
                            .list("entries")
                            .into_iter()
                            .filter(|e| text(e, "item") != id)
                            .collect(),
                        &anew,
                    ),
                )?;
            }
            let anew = self.reports_and_files(&files, &counted)?;
            self.tx.set_item(id, json!({ "title": dump.item["title"], "short": dump.item["short"], "position": dump.item.get("position").unwrap_or(&item["position"]) }))?;
            let texts: Vec<_> = dump
                .sections
                .iter()
                .map(|s| (text(s, "name").to_owned(), text(s, "text").to_owned()))
                .collect();
            self.sections(id, &texts)?;
            let of_it = dump
                .list("entries")
                .into_iter()
                .filter(|e| text(e, "item") == id)
                .collect();
            self.list("entry", "item = ?1", id, &with_files(&of_it, &anew))?;
            self.list("session", OF_TASKS_TOO, id, &dump.list("sessions"))?;
            self.list(
                "waiver",
                "item = ?1 OR item IN (SELECT id FROM item WHERE parent = ?1 AND kind = 'task')",
                id,
                &dump.list("waivers"),
            )?;
            self.list("flag", ITEM_OR_TASKS, id, &dump.list("flags"))?;
            self.rows(
                "link",
                &["item", "kind", "target"],
                ITEM_OR_TASKS,
                id,
                &dump.list("links"),
            )?;
            self.rows("issue_link", &LINK, WAITS, id, &dump.list("depends"))?;
            self.end("mirror", id, None)?;
        }
        Ok(())
    }

    /// The names of the old ledger within their issue. They are no members (DESIGN.md, 11.2).
    fn users(&mut self, users: &super::model::Old) -> Result<()> {
        for (id, (role, since)) in users {
            let name = id.split('@').next().unwrap_or_default();
            let there = self.tx.row("user", json!({ "id": id }))?;
            if there.as_ref().is_some_and(|u| !u["role"].is_null()) {
                continue;
            }
            let role = role.clone().or_else(|| self.role_of_agent(name));
            if there.is_some() {
                if role.is_some() {
                    self.tx
                        .update("user", json!({ "id": id }), json!({ "role": role }))?;
                }
                continue;
            }
            let since = if *since == i64::MAX { self.now } else { *since };
            let row = json!({
                "id": id, "kind": "old", "name": id, "role": role, "active": 0, "created": since, "retired": since, "retire_reason": "from the old ledger",
            });
            self.tx.insert("user", row)?;
        }
        Ok(())
    }

    /// From the file which `usage.py` keeps of each agent, by the loaded roles (2.7).
    fn role_of_agent(&self, name: &str) -> Option<String> {
        if !crate::agents::is_id(name) {
            return None;
        }
        let words = std::fs::read_to_string(self.usage.join(format!("{name}.jsonl"))).ok()?;
        let head: Value = serde_json::from_str(words.lines().next()?).ok()?;
        let raw = head["role"].as_str()?;
        let roles = crate::permissions::Roles::of(self.tx.connection()).ok()?;
        let role = roles.role_of_agent(raw).unwrap_or(raw);
        let known = self.tx.row("role", json!({ "name": role })).ok()??;
        Some(text(&known, "name").to_owned())
    }

    /// Items which are not there yet. The first time each comes with its history.
    fn new_items(&mut self, model: &Model, snapshot: &Snapshot) -> Result<()> {
        let mut states: HashMap<&str, Vec<_>> = HashMap::new();
        for change in &snapshot.states {
            states.entry(&change.issue).or_default().push(change);
        }
        for (position, (id, issue)) in (1..).zip(&model.issues) {
            if self.tx.row("item", json!({ "id": id }))?.is_some() {
                continue;
            }
            let history = states.remove(id.as_str()).unwrap_or_default();
            // What happened, in the order of time: the states by git, and the lines of gates.tsv.
            let mut events: Vec<(i64, usize, Event<'_>)> = Vec::new();
            for change in history.iter().skip(1) {
                events.push((
                    change.at,
                    events.len(),
                    Event::State(word_of(&change.state), &change.commit),
                ));
            }
            self.gate_events(
                &issue.lines,
                &issue.keys,
                &issue.handed,
                &issue.reviews,
                &mut events,
            );
            events.sort_by_key(|e| (e.0, e.1));
            let begun = history
                .first()
                .map(|c| c.at)
                .or_else(|| events.first().map(|e| e.0))
                .unwrap_or(self.now);
            let begun = events.first().map_or(begun, |e| begun.min(e.0));
            let first_state = history
                .first()
                .and_then(|c| word_of(&c.state))
                .filter(|_| history.len() > 1)
                .unwrap_or(text(&issue.item, "state"));
            self.tx.now = begun;
            self.users(&issue.users)?;
            self.tx.insert("item", json!({ "id": id, "kind": "issue", "position": position, "title": issue.item["title"], "state": first_state }))?;
            self.tx.insert("issue", json!({ "item": id, "template": issue.issue["template"], "template_version": issue.issue["template_version"] }))?;
            let before = gates::states(id, &issue.lines, 0, &issue.keys);
            for (n, ((key, label, _), task)) in (1..).zip(issue.tasks.iter().zip(before)) {
                self.add_task(id, n, key, label, task.state, task.skipped)?;
            }
            let why = issue
                .blocked_because
                .clone()
                .filter(|_| first_state == "blocked");
            self.end(
                "import",
                id,
                why.or_else(|| history.first().map(|c| format!("git {}", c.commit)))
                    .as_deref(),
            )?;
            for (at, _, event) in events {
                self.tx.now = at;
                self.event(
                    id,
                    &issue.lines,
                    &issue.keys,
                    issue.blocked_because.as_deref(),
                    event,
                )?;
            }
            self.tx.now = self.now;
        }
        for (id, delivery) in &model.deliveries {
            if self.tx.row("item", json!({ "id": id }))?.is_none() {
                let number: i64 = id[1..].parse().unwrap_or(0);
                // Not open yet: another one may still be so, until its row is written.
                self.tx.insert("item", json!({ "id": id, "kind": "delivery", "position": number, "title": format!("Delivery {number}"), "state": "pushed" }))?;
                self.tx.insert("delivery", json!({ "item": id }))?;
                let mut events = Vec::new();
                self.gate_events(
                    &delivery.lines,
                    &delivery.keys,
                    &delivery.handed,
                    &delivery.reviews,
                    &mut events,
                );
                if let Some(first) = events.first() {
                    self.tx.now = first.0;
                }
                self.users(&delivery.users)?;
                for (n, (key, label, _)) in (1..).zip(&delivery.tasks) {
                    self.add_task(id, n, key, label, "todo", None)?;
                }
                self.end("import", id, None)?;
                for (at, _, event) in events {
                    self.tx.now = at;
                    self.event(id, &delivery.lines, &delivery.keys, None, event)?;
                }
                self.tx.now = self.now;
            }
        }
        Ok(())
    }

    fn utc(&self, local: &str) -> Option<i64> {
        Some(utc(&self.tx, local)).filter(|at| *at != 0)
    }

    fn add_task(
        &mut self,
        of: &str,
        n: usize,
        key: &str,
        label: &str,
        state: &str,
        skipped: Option<&str>,
    ) -> Result<()> {
        let id = task_id(of, n);
        self.tx.insert("item", json!({ "id": id, "kind": "task", "parent": of, "position": n, "title": label, "state": state }))?;
        self.tx.insert(
            "task",
            json!({ "item": id, "key": key, "skipped_reason": skipped }),
        )
    }

    /// The user of a name in a line: one of the team of this service, or a former one within its issue.
    fn name_of(&self, who: &str, of: &str) -> Result<String> {
        let who = who.trim();
        if who.eq_ignore_ascii_case("pm") {
            return crate::people::member(self.tx.connection(), "pm");
        }
        let known = self.tx.row("user", json!({ "id": who }))?.is_some();
        Ok(if known {
            who.to_owned()
        } else {
            format!("{who}@{of}")
        })
    }

    /// The lines of gates.tsv with their times, each verdict with its review.
    fn gate_events<'e>(
        &self,
        lines: &[Line],
        keys: &[String],
        handed: &'e Rows,
        reviews: &'e Rows,
        events: &mut Vec<(i64, usize, Event<'e>)>,
    ) {
        let mut review = reviews.iter().filter(|r| r["kind"] == "task");
        let mut handed = handed.iter();
        for (n, line) in lines
            .iter()
            .enumerate()
            .filter(|(_, l)| keys.contains(&l.gate))
        {
            let row = if line.verb == "submit" {
                handed.next()
            } else {
                review.next()
            };
            events.push((
                self.utc(&line.at).unwrap_or(0),
                events.len(),
                Event::Gate(n, row),
            ));
        }
    }

    fn event(
        &mut self,
        id: &str,
        lines: &[Line],
        keys: &[String],
        blocked: Option<&str>,
        event: Event<'_>,
    ) -> Result<()> {
        match event {
            Event::State(None, _) => Ok(()),
            Event::State(Some(state), commit) => {
                self.tx.set_item(id, json!({ "state": state }))?;
                let why = blocked
                    .filter(|_| state == "blocked")
                    .map_or(format!("git {commit}"), str::to_owned);
                self.tx
                    .end_change(change("set_state", Some(id), Some(&why), "server"))
            }
            Event::Gate(n, row) => {
                let line = &lines[n];
                for (at, task) in (1..).zip(gates::states(id, lines, n + 1, keys)) {
                    let by = task
                        .submitted_by
                        .map(|who| self.name_of(&who, id))
                        .transpose()?;
                    self.tx.set_item(&task_id(id, at), json!({ "state": task.state, "round": task.round, "submitted_by": by, "skipped_reason": task.skipped }))?;
                }
                if let Some(row) = row {
                    let table = if row.contains_key("verdict") {
                        "review"
                    } else {
                        "entry"
                    };
                    let mut row = row.clone();
                    if !row.contains_key("number") {
                        row.insert("number".into(), json!(self.number(table)?));
                    }
                    self.tx.insert(table, row.into())?;
                }
                let task = keys
                    .iter()
                    .position(|k| *k == line.gate)
                    .map(|n| task_id(id, n + 1))
                    .unwrap_or_default();
                let who = self.name_of(&line.who, id)?;
                self.tx
                    .end_change(change(&line.verb, Some(&task), Some(&line.what), &who))
            }
        }
    }

    /// The tasks which should be there, in number and names, with their fields.
    fn tasks(&mut self, id: &str, tasks: &[(String, String, Fields)]) -> Result<()> {
        let have = self.tx.query("SELECT i.id, s.key FROM item i JOIN task s ON s.item = i.id WHERE i.parent = ?1 ORDER BY i.position", &[&id])?;
        if !have
            .iter()
            .map(|r| text(r, "key"))
            .eq(tasks.iter().map(|s| s.0.as_str()))
        {
            // Another template: what stood there was only a plan, or came from the same lines and comes again.
            for row in &have {
                let task = text(row, "id");
                for (table, column) in [
                    ("assignment", "task"),
                    ("review", "item"),
                    ("entry", "item"),
                ] {
                    for old in self.tx.query(
                        &format!("SELECT number FROM {table} WHERE {column} = ?1"),
                        &[&task],
                    )? {
                        self.tx.delete(table, json!({ "number": old["number"] }))?;
                    }
                }
                self.tx.delete("task", json!({ "item": task }))?;
                self.tx.delete("item", json!({ "id": task }))?;
            }
            for (n, (key, label, _)) in (1..).zip(tasks) {
                self.add_task(id, n, key, label, "todo", None)?;
            }
        }
        for (n, (_, _, new)) in (1..).zip(tasks) {
            self.tx.set_item(&task_id(id, n), new.clone().into())?;
        }
        Ok(())
    }

    /// Makes the rows of a table which belong together those that are wanted. Most often some came to the end.
    fn list(&mut self, table: &str, which: &str, of: &str, wanted: &Rows) -> Result<()> {
        let have = self.tx.query(
            &format!("SELECT * FROM {table} WHERE {which} ORDER BY number"),
            &[&of],
        )?;
        // An entry which brings its number keeps it, unless another item of this database has it.
        let mut wanted = wanted.clone();
        for new in &mut wanted {
            let Some(number) = new.get("number").cloned() else {
                continue;
            };
            if !have.iter().any(|h| h["number"] == number)
                && self.tx.row(table, json!({ "number": number }))?.is_some()
            {
                new.remove("number");
            }
        }
        let named = |old: &&Fields| {
            wanted
                .iter()
                .any(|w| w.get("number") == Some(&old["number"]))
        };
        let (by_number, others): (Vec<_>, Vec<_>) = have.iter().partition(named);
        let mut others = others.into_iter();
        for new in &wanted {
            let old = match new.get("number") {
                Some(number) => by_number.iter().find(|h| h["number"] == *number).copied(),
                None => others.next(),
            };
            match old {
                Some(old) => {
                    if new.iter().any(|(name, value)| old[name] != *value) {
                        self.tx.update(
                            table,
                            json!({ "number": old["number"] }),
                            new.clone().into(),
                        )?;
                    }
                }
                None => {
                    let mut row = new.clone();
                    if !row.contains_key("number") {
                        row.insert("number".into(), json!(self.number(table)?));
                    }
                    self.tx.insert(table, row.into())?;
                }
            }
        }
        for old in others {
            self.tx.delete(table, json!({ "number": old["number"] }))?;
        }
        Ok(())
    }

    fn issue(&mut self, id: &str, issue: &Issue) -> Result<()> {
        self.users(&issue.users)?;
        let old = self
            .tx
            .row("item", json!({ "id": id }))?
            .ok_or_else(|| internal(format!("{id} is not there")))?;
        let own = self
            .tx
            .row("issue", json!({ "item": id }))?
            .unwrap_or_default();
        self.tasks(id, &issue.tasks)?;
        let mut new = issue.item.clone();
        new.extend(issue.issue.clone());
        new.insert("parent".into(), json!(issue.parent));
        // What the files do not say, but their history does.
        let reached = |state: &str| {
            let sql = "SELECT min(at) AS a, max(at) AS b FROM change WHERE item = ?1 AND verb IN ('set_state', 'import') AND fields LIKE '%\"state\":\"' || ?2 || '\"%'";
            self.tx
                .query(sql, &[&id, &state])
                .map(|r| (r[0]["a"].clone(), r[0]["b"].clone()))
        };
        for (name, time) in [
            ("started", reached("doing")?.0),
            ("finished", reached(text(&issue.item, "state"))?.1),
        ] {
            let over = matches!(text(&issue.item, "state"), "done" | "dropped");
            if !issue.exact && new[name].is_null() && (name == "started" || over) {
                let now = over && old["state"] != issue.item["state"]; // it ended between the last pass and this one
                let known = own.get(name).filter(|v| !v.is_null()).cloned();
                new.insert(
                    name.into(),
                    known.unwrap_or(if name == "finished" && now {
                        json!(self.now)
                    } else {
                        time
                    }),
                );
            }
        }
        // The sprint is that of the day, while it is not over.
        let running = issue
            .sprints
            .iter()
            .find(|(day, row)| row["outcome"].is_null() && self.is_sprint(day))
            .map(|(day, _)| day.clone());
        if !issue.exact {
            new.insert("sprint".into(), json!(running));
        }
        self.tx.set_item(id, new.into())?;

        self.list("review", "(item = ?1 AND kind = 'first' OR item IN (SELECT id FROM item WHERE parent = ?1 AND kind = 'task'))", id, &issue.reviews)?;
        let anew = self.reports_and_files(&issue.files, &issue.counted)?;
        let named = |rows: &Rows| with_files(rows, &anew);
        self.list(
            "entry",
            "item IN (SELECT id FROM item WHERE parent = ?1 AND kind = 'task')",
            id,
            &named(&issue.handed),
        )?;
        self.list(
            "assignment",
            "task IN (SELECT id FROM item WHERE parent = ?1 AND kind = 'task')",
            id,
            &issue.assignments,
        )?;
        self.list("entry", "item = ?1 AND kind = 'log'", id, &issue.log)?;
        self.list(
            "entry",
            "item = ?1 AND kind = 'comment'",
            id,
            &named(&issue.comments),
        )?;
        self.list("session", OF_TASKS_TOO, id, &issue.sessions)?;
        self.list("waiver", ITEM_OR_TASKS, id, &issue.waivers)?;
        self.list("flag", ITEM_OR_TASKS, id, &issue.flags)?;
        self.sections(id, &issue.sections)?;
        self.rows("issue_link", &LINK, WAITS, id, &issue.depends)?;
        self.set(
            "claim",
            "issue",
            id,
            "pattern",
            issue
                .claims
                .iter()
                .map(|p| (p.clone(), json!({})))
                .collect(),
        )?;
        self.rows(
            "link",
            &["item", "kind", "target"],
            ITEM_OR_TASKS,
            id,
            &issue.links,
        )?;
        self.mark(id, issue.mark.as_ref())?;
        let known = |day: &&String| {
            self.tx
                .row("sprint", json!({ "item": day }))
                .is_ok_and(|r| r.is_some())
        };
        let days: Rows = issue
            .sprints
            .iter()
            .filter(|(day, _)| known(day))
            .map(|(_, row)| row.clone())
            .collect();
        self.rows(
            "sprint_issue",
            &["sprint", "issue"],
            "issue = ?1",
            id,
            &days,
        )?;
        let state = text(&issue.item, "state");
        let why = (old["state"] != json!(state) && state == "blocked")
            .then_some(issue.blocked_because.as_deref())
            .flatten();
        let verb = if old["state"] == json!(state) {
            "mirror"
        } else {
            "set_state"
        };
        self.end(verb, id, why)
    }

    fn is_sprint(&self, day: &str) -> bool {
        self.tx
            .row("item", json!({ "id": day }))
            .is_ok_and(|r| r.is_some_and(|r| r["state"] == json!("active")))
    }

    fn sections(&mut self, id: &str, wanted: &[(String, String)]) -> Result<()> {
        let have = self.tx.query(
            "SELECT * FROM section WHERE item = ?1 ORDER BY position",
            &[&id],
        )?;
        let seq = self.tx.seq;
        for (n, (name, words)) in wanted.iter().enumerate() {
            match have.get(n) {
                Some(old) if old["name"] == json!(name) && old["text"] == json!(words) => {}
                Some(old) => {
                    let version = old["version"].as_i64().unwrap_or(0) + 1;
                    self.tx.update(
                        "section",
                        json!({ "item": id, "position": old["position"] }),
                        json!({ "name": name, "text": words, "version": version, "changed": seq }),
                    )?;
                }
                None => {
                    let position = have
                        .last()
                        .and_then(|r| r["position"].as_i64())
                        .unwrap_or(0)
                        .max(0)
                        + (n - have.len()) as i64
                        + 1;
                    self.tx.insert("section", json!({ "item": id, "position": position, "name": name, "text": words, "changed": seq }))?;
                }
            }
        }
        for old in have.iter().skip(wanted.len()) {
            self.tx.delete(
                "section",
                json!({ "item": id, "position": old["position"] }),
            )?;
        }
        Ok(())
    }

    /// Rows whose key is `of` and one more column: wanted key -> the other fields.
    fn set(
        &mut self,
        table: &str,
        of: &str,
        id: &str,
        column: &str,
        wanted: BTreeMap<String, Value>,
    ) -> Result<()> {
        let have = self
            .tx
            .query(&format!("SELECT * FROM {table} WHERE {of} = ?1"), &[&id])?;
        for row in have
            .iter()
            .filter(|r| !wanted.contains_key(text(r, column)))
        {
            self.tx
                .delete(table, json!({ of: id, column: row[column] }))?;
        }
        for (key, new) in wanted {
            match have.iter().find(|r| text(r, column) == key) {
                Some(_) if new.as_object().is_some_and(|n| n.is_empty()) => {}
                Some(_) => drop(self.tx.update(table, json!({ of: id, column: key }), new)?),
                None => {
                    let mut row = fields(new);
                    row.insert(of.into(), json!(id));
                    row.insert(column.into(), json!(key));
                    self.tx.insert(table, row.into())?;
                }
            }
        }
        Ok(())
    }

    fn mark(&mut self, id: &str, wanted: Option<&Fields>) -> Result<()> {
        let have = self
            .tx
            .query("SELECT * FROM mark WHERE item = ?1", &[&id])?
            .pop();
        match (have, wanted) {
            (Some(old), Some(new)) => drop(self.tx.update(
                "mark",
                json!({ "number": old["number"] }),
                new.clone().into(),
            )?),
            (Some(old), None) => self.tx.delete("mark", json!({ "number": old["number"] }))?,
            (None, Some(new)) => {
                let mut row = new.clone();
                row.insert("number".into(), json!(self.tx.next_number("mark")?));
                row.insert("item".into(), json!(id));
                self.tx.insert("mark", row.into())?;
            }
            (None, None) => {}
        }
        Ok(())
    }

    fn delivery(&mut self, id: &str, delivery: &Delivery, snapshot: &Snapshot) -> Result<()> {
        self.users(&delivery.users)?;
        let old = self
            .tx
            .row("item", json!({ "id": id }))?
            .ok_or_else(|| internal(format!("{id} is not there")))?;
        let own = self
            .tx
            .row("delivery", json!({ "item": id }))?
            .unwrap_or_default();
        let version = templates(&self.tx)?.get("delivery").map(|t| t.1);
        let mut new = fields(
            json!({ "state": delivery.state, "template_version": (!delivery.tasks.is_empty()).then_some(version).flatten() }),
        );
        if delivery.state == "pushed" && own["pushed"].is_null() {
            // Its issues became `merged` with its push: git has the time.
            let merged = |issue: &&String| {
                snapshot
                    .states
                    .iter()
                    .rev()
                    .find(|s| s.issue == **issue && word_of(&s.state) == Some("done"))
                    .map(|s| s.at)
            };
            let delivered = delivery
                .issues
                .iter()
                .filter(|(_, r)| r["until"].is_null() && r["planned"] == json!(0))
                .map(|(t, _)| t);
            let pushed = delivered.filter_map(|t| merged(&t)).max();
            let known = pushed.or((old["state"] == json!("open")).then_some(self.now));
            new.insert("pushed".into(), json!(known));
        }
        // What this service kept of it, and the old files cannot say.
        for (name, value) in delivery
            .own
            .iter()
            .filter(|(n, v)| *n != "item" && !v.is_null())
        {
            new.insert(name.clone(), value.clone());
        }
        self.tx.set_item(id, new.into())?;
        self.tasks(id, &delivery.tasks)?;
        let anew = self.reports_and_files(&delivery.files, &delivery.counted)?;
        self.list("review", "(item = ?1 AND kind = 'first' OR item IN (SELECT id FROM item WHERE parent = ?1 AND kind = 'task'))", id, &delivery.reviews)?;
        self.list(
            "entry",
            "item IN (SELECT id FROM item WHERE parent = ?1 AND kind = 'task')",
            id,
            &with_files(&delivery.handed, &anew),
        )?;
        self.list(
            "assignment",
            "task IN (SELECT id FROM item WHERE parent = ?1 AND kind = 'task')",
            id,
            &delivery.assignments,
        )?;
        let issues: Rows = delivery.issues.values().cloned().collect();
        self.rows(
            "issue_link",
            &LINK,
            "\"from\" = ?1 AND kind = 'contains'",
            id,
            &issues,
        )?;
        self.end("mirror", id, None)
    }

    /// A day which stands in the files has a sprint. One that is there keeps its goal.
    fn sprints(&mut self, model: &Model) -> Result<()> {
        let days: std::collections::BTreeSet<_> = model
            .issues
            .values()
            .flat_map(|t| t.sprints.keys().cloned())
            .chain(
                model
                    .side
                    .dumps
                    .iter()
                    .filter(|d| d.1.kind == "sprint")
                    .map(|d| d.0.clone()),
            )
            .collect();
        for day in crate::sprint::mirror(&mut self.tx, &days)? {
            self.end("mirror", &day, None)?;
        }
        Ok(())
    }

    /// An issue whose file is gone stays as it was: a move is two tasks, and nothing is deleted here.
    fn gone(&mut self, model: &Model) -> Result<()> {
        for row in self
            .tx
            .query("SELECT id FROM item WHERE kind = 'issue' ORDER BY id", &[])?
        {
            let id = text(&row, "id");
            if !model.issues.contains_key(id) && !model.unreadable.iter().any(|u| u == id) {
                self.notices
                    .push(("issue whose file is gone", id.to_owned(), String::new()));
            }
        }
        Ok(())
    }

    fn files(
        &mut self,
        snapshot: &Snapshot,
        sums: &BTreeMap<String, String>,
        kept: &BTreeMap<String, String>,
    ) -> Result<()> {
        for (path, content) in &snapshot.files {
            let sum = &sums[path];
            if kept.get(path) == Some(sum) {
                continue;
            }
            let row = json!({ "sha256": sum, "content": { "hex": content.iter().map(|b| format!("{b:02x}")).collect::<String>() } });
            if kept.contains_key(path) {
                self.tx
                    .update("import_file", json!({ "path": path }), row)?;
            } else {
                let mut row = fields(row);
                row.insert("path".into(), json!(path));
                self.tx.insert("import_file", row.into())?;
            }
        }
        for path in kept.keys().filter(|p| !snapshot.files.contains_key(*p)) {
            self.tx.delete("import_file", json!({ "path": path }))?;
        }
        self.tx
            .end_change(change("mirror_files", None, None, "server"))
    }
}

enum Event<'e> {
    State(Option<&'static str>, &'e str),
    /// The line of gates.tsv, and the row it made: a hand-over or a review.
    Gate(usize, Option<&'e Fields>),
}

/// Reads the ledger at one moment; the first time with its history in git.
pub(crate) fn read(
    ledger: &std::path::Path,
    repository: &std::path::Path,
    first: bool,
) -> Result<Option<Snapshot>> {
    let Some(snapshot) = Snapshot::read(ledger).map_err(io)? else {
        return Ok(None);
    };
    if !first {
        return Ok(Some(snapshot));
    }
    snapshot.with_history(repository).map(Some).map_err(io)
}
