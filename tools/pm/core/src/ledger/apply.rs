//! Writes what the files say into the database: the first time with the history which git and `gates.tsv` have, later only
//! what differs. Tasks are never deleted: a file which is gone is told.

use super::gates::{self, Line};
use super::io;
use super::model::{Delivery, Model, Rows, Task, state as word_of};
use super::parse::Notice;
use super::snapshot::Snapshot;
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

/// What a pass over the files did.
#[derive(Clone, Debug, Default)]
pub struct Pass {
    /// The database was empty: everything was taken over, with its history.
    pub first: bool,
    /// Tasks and deliveries which were changed, in their order.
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
            "The template software is not loaded: the tasks of the ledger need it (pm template load).",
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

pub(crate) fn pass(mut tx: Tx<'_>, roles: &Roles, snapshot: &Snapshot) -> Result<Pass> {
    let now = tx.now;
    let first_seq = tx.seq;
    let sums = snapshot.sums();
    let kept: BTreeMap<String, String> = tx
        .query("SELECT path, sha256 FROM import_file", &[])?
        .iter()
        .map(|r| (text(r, "path").to_owned(), text(r, "sha256").to_owned()))
        .collect();
    let first = kept.is_empty();
    let model = {
        let cache: RefCell<HashMap<String, i64>> = RefCell::default();
        let clock = |local: &str| {
            if let Some(at) = cache.borrow().get(local) {
                return *at;
            }
            let at = utc(&tx, local);
            cache.borrow_mut().insert(local.to_owned(), at);
            at
        };
        Model::of(snapshot, roles, &templates(&tx)?, &clock)
    };
    if first {
        let server = Actor {
            user: "server".into(),
            run: None,
        };
        let _: Done = keep_version(&mut tx, &server, "setting", "mode", "mirror")?;
        tx.end_change(change("set_mode", None, None, "server"))?;
    }
    let mut notices = model.notices.clone();
    if first {
        let tasks = snapshot.tasks();
        let private = crate::words::in_texts(
            &tx,
            tasks.iter().map(|(id, path)| (id, snapshot.text(path))),
        )?;
        notices.extend(
            private
                .into_iter()
                .map(|(id, word)| ("private word in an old text", id, word)),
        );
    }
    let mut run = Run {
        tx,
        now,
        changed: Vec::new(),
        notices,
    };
    run.new_items(&model, snapshot)?;
    run.sprints(&model)?;
    for (id, delivery) in &model.deliveries {
        run.delivery(id, delivery, snapshot)?;
    }
    for (id, task) in &model.tasks {
        run.task(id, task)?;
    }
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

struct Run<'t> {
    tx: Tx<'t>,
    now: i64,
    changed: Vec<String>,
    notices: Vec<Notice>,
}

impl Run<'_> {
    fn end(&mut self, verb: &str, item: &str, reason: Option<&str>) -> Result<()> {
        if self.tx.changed() {
            self.changed.push(item.to_owned());
        }
        self.tx
            .end_change(change(verb, Some(item), reason, "server"))
    }

    fn users(&mut self, users: &BTreeMap<String, (String, i64)>) -> Result<()> {
        for (id, (role, since)) in users {
            if self.tx.row("user", json!({ "id": id }))?.is_none() {
                let since = if *since == i64::MAX { self.now } else { *since };
                let row = json!({
                    "id": id, "kind": "agent", "name": id, "role": role, "active": false, "created": since, "retired": self.now, "retire_reason": "from the old ledger",
                });
                self.tx.insert("user", row)?;
            }
        }
        Ok(())
    }

    /// Items which are not there yet. The first time each comes with its history.
    fn new_items(&mut self, model: &Model, snapshot: &Snapshot) -> Result<()> {
        let mut states: HashMap<&str, Vec<_>> = HashMap::new();
        for change in &snapshot.states {
            states.entry(&change.task).or_default().push(change);
        }
        for (position, (id, task)) in (1..).zip(&model.tasks) {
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
                &task.lines,
                &task.keys,
                &task.handed,
                &task.reviews,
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
                .unwrap_or(text(&task.item, "state"));
            self.tx.now = begun;
            self.users(&task.users)?;
            self.tx.insert("item", json!({ "id": id, "kind": "task", "position": position, "title": task.item["title"], "state": first_state }))?;
            self.tx.insert("task", json!({ "item": id, "template": task.task["template"], "template_version": task.task["template_version"] }))?;
            let before = gates::states(id, &task.lines, 0, &task.keys);
            for (n, ((key, label, _), step)) in (1..).zip(task.steps.iter().zip(before)) {
                self.add_step(id, n, key, label, step.state, step.skipped)?;
            }
            let why = task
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
                    &task.lines,
                    &task.keys,
                    task.blocked_because.as_deref(),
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
                for (n, (key, label, _)) in (1..).zip(&delivery.steps) {
                    self.add_step(id, n, key, label, "todo", None)?;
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

    fn add_step(
        &mut self,
        of: &str,
        n: usize,
        key: &str,
        label: &str,
        state: &str,
        skipped: Option<&str>,
    ) -> Result<()> {
        let id = format!("{of}.{n}");
        self.tx.insert("item", json!({ "id": id, "kind": "step", "parent": of, "position": n, "title": label, "state": state }))?;
        self.tx.insert(
            "step",
            json!({ "item": id, "key": key, "skipped_reason": skipped }),
        )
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
        let mut review = reviews.iter().filter(|r| r["kind"] == "step");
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
                for (at, step) in (1..).zip(gates::states(id, lines, n + 1, keys)) {
                    let by = step.submitted_by.map(|who| {
                        if who.eq_ignore_ascii_case("pm") {
                            "pm".to_owned()
                        } else {
                            format!("{}@{id}", who.trim())
                        }
                    });
                    self.tx.set_item(&format!("{id}.{at}"), json!({ "state": step.state, "round": step.round, "submitted_by": by, "skipped_reason": step.skipped }))?;
                }
                if let Some(row) = row {
                    let table = if row.contains_key("verdict") {
                        "review"
                    } else {
                        "entry"
                    };
                    let mut row = row.clone();
                    row.insert("number".into(), json!(self.tx.next_number(table)?));
                    self.tx.insert(table, row.into())?;
                }
                let step = keys
                    .iter()
                    .position(|k| *k == line.gate)
                    .map(|n| format!("{id}.{}", n + 1))
                    .unwrap_or_default();
                let who = if line.who.eq_ignore_ascii_case("pm") {
                    "pm".to_owned()
                } else {
                    format!("{}@{id}", line.who.trim())
                };
                self.tx
                    .end_change(change(&line.verb, Some(&step), Some(&line.what), &who))
            }
        }
    }

    /// The steps which should be there, in number and names, with their fields.
    fn steps(&mut self, id: &str, steps: &[(String, String, Fields)]) -> Result<()> {
        let have = self.tx.query("SELECT i.id, s.key FROM item i JOIN step s ON s.item = i.id WHERE i.parent = ?1 ORDER BY i.position", &[&id])?;
        if !have
            .iter()
            .map(|r| text(r, "key"))
            .eq(steps.iter().map(|s| s.0.as_str()))
        {
            // Another template: what stood there was only a plan, or came from the same lines and comes again.
            for row in &have {
                let step = text(row, "id");
                for (table, column) in [
                    ("assignment", "step"),
                    ("review", "item"),
                    ("entry", "item"),
                ] {
                    for old in self.tx.query(
                        &format!("SELECT number FROM {table} WHERE {column} = ?1"),
                        &[&step],
                    )? {
                        self.tx.delete(table, json!({ "number": old["number"] }))?;
                    }
                }
                self.tx.delete("step", json!({ "item": step }))?;
                self.tx.delete("item", json!({ "id": step }))?;
            }
            for (n, (key, label, _)) in (1..).zip(steps) {
                self.add_step(id, n, key, label, "todo", None)?;
            }
        }
        for (n, (_, _, new)) in (1..).zip(steps) {
            self.tx.set_item(&format!("{id}.{n}"), new.clone().into())?;
        }
        Ok(())
    }

    /// Makes the rows of a table which belong together those that are wanted. Most often some came to the end.
    fn list(&mut self, table: &str, which: &str, of: &str, wanted: &Rows) -> Result<()> {
        let have = self.tx.query(
            &format!("SELECT * FROM {table} WHERE {which} ORDER BY number"),
            &[&of],
        )?;
        for (n, new) in wanted.iter().enumerate() {
            match have.get(n) {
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
                    row.insert("number".into(), json!(self.tx.next_number(table)?));
                    self.tx.insert(table, row.into())?;
                }
            }
        }
        for old in have.iter().skip(wanted.len()) {
            self.tx.delete(table, json!({ "number": old["number"] }))?;
        }
        Ok(())
    }

    fn task(&mut self, id: &str, task: &Task) -> Result<()> {
        self.users(&task.users)?;
        let old = self
            .tx
            .row("item", json!({ "id": id }))?
            .ok_or_else(|| internal(format!("{id} is not there")))?;
        let own = self
            .tx
            .row("task", json!({ "item": id }))?
            .unwrap_or_default();
        self.steps(id, &task.steps)?;
        let mut new = task.item.clone();
        new.extend(task.task.clone());
        new.insert("parent".into(), json!(task.parent));
        // What the files do not say, but their history does.
        let reached = |state: &str| {
            let sql = "SELECT min(at) AS a, max(at) AS b FROM change WHERE item = ?1 AND verb IN ('set_state', 'import') AND fields LIKE '%\"state\":\"' || ?2 || '\"%'";
            self.tx
                .query(sql, &[&id, &state])
                .map(|r| (r[0]["a"].clone(), r[0]["b"].clone()))
        };
        for (name, time) in [
            ("started", reached("doing")?.0),
            ("finished", reached(text(&task.item, "state"))?.1),
        ] {
            let over = matches!(text(&task.item, "state"), "done" | "dropped");
            if new[name].is_null() && (name == "started" || over) {
                let now = over && old["state"] != task.item["state"]; // it ended between the last pass and this one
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
        let running = task
            .sprints
            .iter()
            .find(|(day, outcome)| outcome.is_none() && self.is_sprint(day))
            .map(|(day, _)| day.clone());
        new.insert("sprint".into(), json!(running));
        self.tx.set_item(id, new.into())?;

        self.list("review", "(item = ?1 AND kind = 'first' OR item IN (SELECT id FROM item WHERE parent = ?1 AND kind = 'step'))", id, &task.reviews)?;
        self.list(
            "entry",
            "kind = 'log' AND item IN (SELECT id FROM item WHERE parent = ?1 AND kind = 'step')",
            id,
            &task.handed,
        )?;
        self.list(
            "assignment",
            "step IN (SELECT id FROM item WHERE parent = ?1 AND kind = 'step')",
            id,
            &task.assignments,
        )?;
        self.list("entry", "item = ?1 AND kind = 'log'", id, &task.log)?;
        self.list(
            "entry",
            "item = ?1 AND kind = 'comment'",
            id,
            &task.comments,
        )?;
        self.list("session", "step = ?1", id, &task.sessions)?;
        self.sections(id, &task.sections)?;
        self.set(
            "depends",
            "item",
            id,
            "on_item",
            task.depends
                .iter()
                .map(|(on, kind)| (on.clone(), json!({ "kind": kind })))
                .collect(),
        )?;
        self.set(
            "claim",
            "task",
            id,
            "pattern",
            task.claims.iter().map(|p| (p.clone(), json!({}))).collect(),
        )?;
        self.links(id, task)?;
        self.mark(id, task.mark.as_ref())?;
        self.set("sprint_task", "task", id, "sprint", {
            let days = task.sprints.iter().filter(|(day, _)| {
                self.tx
                    .row("sprint", json!({ "item": day }))
                    .is_ok_and(|r| r.is_some())
            });
            days.map(|(day, outcome)| {
                (
                    day.clone(),
                    json!({ "chosen": "start", "outcome": outcome }),
                )
            })
            .collect()
        })?;
        let state = text(&task.item, "state");
        let why = (old["state"] != json!(state) && state == "blocked")
            .then_some(task.blocked_because.as_deref())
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

    fn links(&mut self, id: &str, task: &Task) -> Result<()> {
        let have = self
            .tx
            .query("SELECT kind, target FROM link WHERE item = ?1", &[&id])?;
        let is =
            |r: &Fields, l: &(&str, String)| text(r, "kind") == l.0 && text(r, "target") == l.1;
        for row in have.iter().filter(|r| !task.links.iter().any(|l| is(r, l))) {
            self.tx.delete(
                "link",
                json!({ "item": id, "kind": row["kind"], "target": row["target"] }),
            )?;
        }
        for link in task.links.iter().filter(|l| !have.iter().any(|r| is(r, l))) {
            self.tx.insert(
                "link",
                json!({ "item": id, "kind": link.0, "target": link.1 }),
            )?;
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
            json!({ "state": delivery.state, "template_version": (!delivery.steps.is_empty()).then_some(version).flatten() }),
        );
        if delivery.state == "pushed" && own["pushed"].is_null() {
            // Its tasks became `merged` with its push: git has the time.
            let merged = |task: &&String| {
                snapshot
                    .states
                    .iter()
                    .rev()
                    .find(|s| s.task == **task && word_of(&s.state) == Some("done"))
                    .map(|s| s.at)
            };
            let delivered = delivery
                .tasks
                .iter()
                .filter(|(_, o)| **o == Some("delivered"))
                .map(|(t, _)| t);
            let pushed = delivered.filter_map(|t| merged(&t)).max();
            let known = pushed.or((old["state"] == json!("open")).then_some(self.now));
            new.insert("pushed".into(), json!(known));
        }
        self.tx.set_item(id, new.into())?;
        self.steps(id, &delivery.steps)?;
        self.list("review", "(item = ?1 AND kind = 'first' OR item IN (SELECT id FROM item WHERE parent = ?1 AND kind = 'step'))", id, &delivery.reviews)?;
        self.list(
            "entry",
            "kind = 'log' AND item IN (SELECT id FROM item WHERE parent = ?1 AND kind = 'step')",
            id,
            &delivery.handed,
        )?;
        self.list(
            "assignment",
            "step IN (SELECT id FROM item WHERE parent = ?1 AND kind = 'step')",
            id,
            &delivery.assignments,
        )?;
        self.set(
            "delivery_task",
            "delivery",
            id,
            "task",
            delivery
                .tasks
                .iter()
                .map(|(t, o)| (t.clone(), json!({ "outcome": o })))
                .collect(),
        )?;
        self.end("mirror", id, None)
    }

    /// A day which stands in the files has a sprint. One that is there keeps its goal.
    fn sprints(&mut self, model: &Model) -> Result<()> {
        let days: std::collections::BTreeSet<_> = model
            .tasks
            .values()
            .flat_map(|t| t.sprints.keys().cloned())
            .collect();
        for day in crate::sprint::mirror(&mut self.tx, &days)? {
            self.end("mirror", &day, None)?;
        }
        Ok(())
    }

    /// A task whose file is gone stays as it was: a move is two steps, and nothing is deleted here.
    fn gone(&mut self, model: &Model) -> Result<()> {
        for row in self
            .tx
            .query("SELECT id FROM item WHERE kind = 'task' ORDER BY id", &[])?
        {
            let id = text(&row, "id");
            if !model.tasks.contains_key(id) && !model.unreadable.iter().any(|u| u == id) {
                self.notices
                    .push(("task whose file is gone", id.to_owned(), String::new()));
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
