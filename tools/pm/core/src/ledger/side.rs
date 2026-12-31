//! What the old format has no place for: `pm/<id>.json`, one file for each task, sprint and delivery which this service
//! touched, with its rows as they are; `pm/users.jsonl`, `pm/runs.jsonl` and `pm/templates.jsonl`.
//!
//! A task whose old files are as this service wrote them is taken from its rows, so nothing of it is lost. When somebody
//! changed the old files since, they rule, and the rows give only what those cannot say.

use super::model::{Model, Task};
use super::snapshot::Snapshot;
use crate::Result;
use crate::rows::{Fields, Tx};
use crate::work::text;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

/// The rows of each table which belong to an item, for one that has steps: which of them, by its number `?1`.
/// A test looks whether each table of an item stands here or is written elsewhere.
pub(crate) const TABLES: [(&str, &str, &str); 12] = [
    (
        "steps",
        "step",
        "SELECT i.position, i.title, i.short, i.state, s.* FROM step s JOIN item i ON i.id = s.item WHERE i.parent = ?1 ORDER BY i.position",
    ),
    (
        "entries",
        "entry",
        "SELECT * FROM entry WHERE item = ?1 OR item IN (SELECT id FROM item WHERE parent = ?1 AND kind = 'step') ORDER BY at, item, kind, number",
    ),
    (
        "sessions",
        "session",
        "SELECT * FROM session WHERE step = ?1 OR step IN (SELECT id FROM item WHERE parent = ?1 AND kind = 'step') ORDER BY \"from\", step, number",
    ),
    (
        "reviews",
        "review",
        "SELECT * FROM review WHERE item = ?1 OR item IN (SELECT id FROM item WHERE parent = ?1 AND kind = 'step') ORDER BY at, item, number",
    ),
    (
        "assignments",
        "assignment",
        "SELECT * FROM assignment WHERE step IN (SELECT id FROM item WHERE parent = ?1 AND kind = 'step') ORDER BY since, step, duty, number",
    ),
    (
        "depends",
        "depends",
        "SELECT * FROM depends WHERE item = ?1 OR item IN (SELECT id FROM item WHERE parent = ?1 AND kind = 'step') ORDER BY item, on_item",
    ),
    (
        "links",
        "link",
        "SELECT * FROM link WHERE item = ?1 OR item IN (SELECT id FROM item WHERE parent = ?1 AND kind = 'step') ORDER BY item, kind, target",
    ),
    (
        "waivers",
        "waiver",
        "SELECT * FROM waiver WHERE item = ?1 OR item IN (SELECT id FROM item WHERE parent = ?1 AND kind = 'step') ORDER BY at, item, number",
    ),
    (
        "flags",
        "flag",
        "SELECT * FROM flag WHERE item = ?1 OR item IN (SELECT id FROM item WHERE parent = ?1 AND kind = 'step') ORDER BY since, item, number",
    ),
    ("marks", "mark", "SELECT * FROM mark WHERE item = ?1"),
    (
        "sprints",
        "sprint_task",
        "SELECT * FROM sprint_task WHERE task = ?1 ORDER BY sprint",
    ),
    (
        "deliveries",
        "delivery_task",
        "SELECT * FROM delivery_task WHERE task = ?1 ORDER BY delivery",
    ),
];

/// The rows of one item: name of a list in `TABLES` -> rows; `own` is the row of `task`, `sprint` or `delivery`.
#[derive(Clone, Debug, Default)]
pub(crate) struct Dump {
    pub kind: String,
    pub item: Fields,
    pub own: Fields,
    pub rows: BTreeMap<String, Vec<Fields>>,
    /// Only of sprints and deliveries: the texts of a task stand in its file.
    pub sections: Vec<Fields>,
    /// Of the old files as they were written with these rows.
    pub sum: String,
}

#[derive(Debug, Default)]
pub(crate) struct Side {
    pub dumps: BTreeMap<String, Dump>,
    pub users: Vec<Fields>,
    pub runs: Vec<Fields>,
    /// Every version of each template: the rows of the tasks name them.
    pub templates: Vec<Fields>,
}

fn rows_of(value: &Value) -> Vec<Fields> {
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|r| r.as_object().cloned())
        .collect()
}

impl Dump {
    pub fn of(tx: &Tx<'_>, id: &str, sum: String) -> Result<Option<Dump>> {
        let Some(mut item) = tx.row("item", json!({ "id": id }))? else {
            return Ok(None);
        };
        let kind = text(&item, "kind").to_owned();
        for counter in ["version", "field_versions"] {
            item.remove(counter);
        }
        let own = tx.row(&kind, json!({ "item": id }))?.unwrap_or_default();
        let mut rows = BTreeMap::new();
        for (name, _, sql) in TABLES {
            let mut found = tx.query(sql, &[&id])?;
            // The order says it; a number is given anew with each taking over. That of a comment stays: answers name it.
            if name != "entries" {
                found.iter_mut().for_each(|r| drop(r.remove("number")));
            }
            rows.insert(name.to_owned(), found);
        }
        let texts = "SELECT position, name, text FROM section WHERE item = ?1 OR item IN (SELECT id FROM item WHERE parent = ?1 AND kind = 'step') ORDER BY item, position";
        let sections = if kind == "task" {
            Vec::new()
        } else {
            tx.query(texts, &[&id])?
        };
        Ok(Some(Dump {
            kind,
            item,
            own,
            rows,
            sections,
            sum,
        }))
    }

    /// One row a line, so that git keeps only what differs.
    pub fn words(&self) -> String {
        let list = |rows: &[Fields]| {
            rows.iter()
                .map(|r| format!("\n  {}", json!(r)))
                .collect::<Vec<_>>()
                .join(",")
        };
        let mut parts = vec![
            format!("\"sum\": {}", json!(self.sum)),
            format!("\"kind\": {}", json!(self.kind)),
            format!("\"item\": {}", json!(self.item)),
            format!("\"own\": {}", json!(self.own)),
        ];
        parts.extend(
            self.rows
                .iter()
                .filter(|r| !r.1.is_empty())
                .map(|(name, rows)| format!("{}: [{}]", json!(name), list(rows))),
        );
        if !self.sections.is_empty() {
            parts.push(format!("\"sections\": [{}]", list(&self.sections)));
        }
        format!("{{\n{}\n}}\n", parts.join(",\n"))
    }

    fn read(words: &str) -> Option<Dump> {
        let value: Value = serde_json::from_str(words).ok()?;
        let one = |name: &str| value[name].as_object().cloned().unwrap_or_default();
        let rows = TABLES
            .iter()
            .map(|(name, ..)| ((*name).to_owned(), rows_of(&value[*name])))
            .collect();
        Some(Dump {
            kind: value["kind"].as_str()?.to_owned(),
            item: one("item"),
            own: one("own"),
            rows,
            sections: rows_of(&value["sections"]),
            sum: value["sum"].as_str()?.to_owned(),
        })
    }

    pub fn list(&self, name: &str) -> Vec<Fields> {
        self.rows.get(name).cloned().unwrap_or_default()
    }
}

/// The old files of a task, as one sum: its own and its lines in the tables.
pub(crate) fn sum(snapshot: &Snapshot, id: &str, path: Option<&String>) -> String {
    let mut all = Sha256::new();
    all.update(path.map(|p| snapshot.text(p)).unwrap_or_default());
    // A batch is called B306 in the tables, and in pm/ too.
    for table in ["gates.tsv", "returns.tsv", "scores.tsv", "batches.tsv"] {
        let words = snapshot.text(table);
        let column = usize::from(matches!(table, "gates.tsv" | "returns.tsv"));
        for line in words.lines().filter(|l| {
            l.split('\t')
                .nth(column)
                .is_some_and(|c| c.split(' ').next() == Some(id))
        }) {
            all.update(line);
            all.update("\n");
        }
    }
    all.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

impl Side {
    pub fn of(snapshot: &Snapshot) -> Side {
        let mut side = Side::default();
        for (path, content) in snapshot.files.iter().filter(|f| f.0.starts_with("pm/")) {
            let words = String::from_utf8_lossy(content);
            let lines = || {
                words
                    .lines()
                    .filter_map(|l| serde_json::from_str::<Value>(l).ok()?.as_object().cloned())
                    .collect()
            };
            match path.as_str() {
                "pm/users.jsonl" => side.users = lines(),
                "pm/runs.jsonl" => side.runs = lines(),
                "pm/templates.jsonl" => side.templates = lines(),
                _ => {
                    if let (Some(id), Some(dump)) = (
                        path.strip_prefix("pm/")
                            .and_then(|p| p.strip_suffix(".json")),
                        Dump::read(&words),
                    ) {
                        side.dumps.insert(id.to_owned(), dump);
                    }
                }
            }
        }
        side
    }

    pub fn knows(&self, user: &str) -> bool {
        self.users.iter().any(|u| text(u, "id") == user)
    }

    /// Puts the rows into what the old files say.
    pub fn complete(&self, model: &mut Model, snapshot: &Snapshot) {
        let paths = snapshot.tasks();
        for (id, dump) in self.dumps.iter().filter(|d| d.1.kind == "task") {
            let Some(task) = model.tasks.get_mut(id) else {
                continue;
            };
            if dump.sum == sum(snapshot, id, paths.get(id)) {
                whole(task, dump, id);
            } else {
                beside(task, dump, id);
            }
        }
    }
}

/// The old files are as they were written: the rows say all, and more exactly.
fn whole(task: &mut Task, dump: &Dump, id: &str) {
    task.exact = true;
    task.item = dump.item.clone();
    for name in ["id", "kind", "parent"] {
        task.item.remove(name);
    }
    task.parent = dump
        .item
        .get("parent")
        .and_then(Value::as_str)
        .map(str::to_owned);
    task.task = dump.own.clone();
    task.task.remove("item");
    steps(task, dump);
    let (on_task, on_steps): (Vec<_>, Vec<_>) = dump
        .list("entries")
        .into_iter()
        .partition(|e| text(e, "item") == id);
    (task.log, task.comments) = on_task.into_iter().partition(|e| e["kind"] == json!("log"));
    task.handed = on_steps;
    task.sessions = dump.list("sessions");
    task.reviews = dump.list("reviews");
    task.assignments = dump.list("assignments");
    task.waivers = dump.list("waivers");
    task.flags = dump.list("flags");
    task.depends = dump.list("depends");
    task.links = dump.list("links");
    task.mark = dump.list("marks").pop();
    task.sprints = dump
        .list("sprints")
        .into_iter()
        .map(|r| (text(&r, "sprint").to_owned(), r))
        .collect();
    // The former users stay: they are named by the old lines.
}

fn steps(task: &mut Task, dump: &Dump) {
    task.steps = steps_of(dump);
}

pub(crate) fn steps_of(dump: &Dump) -> Vec<(String, String, Fields)> {
    let one = |mut step: Fields| {
        let (key, label) = (
            text(&step, "key").to_owned(),
            text(&step, "title").to_owned(),
        );
        for name in ["item", "key", "title", "position"] {
            step.remove(name);
        }
        (key, label, step)
    };
    dump.list("steps").into_iter().map(one).collect()
}

/// Somebody went on in the old files: only what they have no place for.
fn beside(task: &mut Task, dump: &Dump, id: &str) {
    let own = &dump.own;
    let same = |name: &str| task.task.get(name) == own.get(name);
    let mut take = vec![
        "first",
        "estimate_raw_h",
        "estimate_low_h",
        "estimate_high_h",
        "small",
        "joined_commit",
    ];
    if same("priority") {
        take.push("priority_told");
    }
    if task.task["role_wanted"].is_null() {
        take.push("role_wanted");
    }
    let taken: Vec<_> = take
        .iter()
        .filter_map(|n| Some(((*n).to_owned(), own.get(*n)?.clone())))
        .collect();
    task.task.extend(taken);
    // A step of which it was cut: the old files know only the task.
    let step = dump.item.get("parent").and_then(Value::as_str);
    if step.and_then(|s| s.split('.').next()) == task.parent.as_deref() {
        task.parent = step.map(str::to_owned);
    }
    // gate.py knows only the four gates of code: the steps of another template stand only here.
    if own
        .get("template")
        .is_some_and(|t| !t.is_null() && *t != json!("software"))
    {
        for name in ["template", "template_version"] {
            task.task.insert(name.into(), own[name].clone());
        }
        steps(task, dump);
        task.reviews = dump.list("reviews");
        task.assignments = dump.list("assignments");
        task.handed = dump
            .list("entries")
            .into_iter()
            .filter(|e| text(e, "item") != id)
            .collect();
    }
    task.waivers = dump.list("waivers");
    task.flags = dump.list("flags");
    task.links.extend(
        dump.list("links")
            .into_iter()
            .filter(|l| l["kind"] != json!("commit")),
    );
    task.links.sort_by_key(|l| json!(l).to_string());
    task.links
        .dedup_by(|a, b| ["item", "kind", "target"].iter().all(|n| a[*n] == b[*n]));
    // What stands in both is the same entry and keeps its number; the comments of the users stand only here.
    let mut entries = dump.list("entries");
    let of_files = task.log.iter_mut().chain(&mut task.comments);
    for entry in of_files.chain(&mut task.handed) {
        let same = |old: &Fields| {
            ["item", "kind", "text"]
                .iter()
                .all(|n| old[*n] == entry[*n])
        };
        if let Some(at) = entries.iter().position(same) {
            let old = entries.remove(at);
            entry.extend(old.get("number").map(|n| ("number".to_owned(), n.clone())));
        }
    }
    let (on_task, on_steps): (Vec<_>, Vec<_>) = entries
        .into_iter()
        .filter(|e| e["kind"] == json!("comment") && !e["user"].is_null())
        .partition(|e| text(e, "item") == id);
    task.comments.extend(on_task);
    task.handed.extend(on_steps);
    let known: Vec<_> = task.depends.iter().map(|d| d["on_item"].clone()).collect();
    let more = dump.list("depends").into_iter().filter(|d| {
        (text(d, "item") != id || !super::is_task(text(d, "on_item")))
            && !known.contains(&d["on_item"])
    });
    task.depends.extend(more.collect::<Vec<_>>());
    if let (Some(now), Some(old)) = (&mut task.mark, dump.list("marks").pop())
        && ["c", "m", "r", "g", "u", "ground"]
            .iter()
            .all(|n| now[*n] == old[*n])
    {
        *now = old;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A new table of an item has to be written somewhere: here, or as said.
    #[test]
    fn each_table_of_an_item_is_written() {
        let elsewhere = [
            ("item", "each dump has it"),
            ("task", "the own row"),
            ("sprint", "the own row"),
            ("delivery", "the own row"),
            ("claim", "the head of the task file"),
            (
                "section",
                "the task file; those of sprints and deliveries in the dump",
            ),
        ];
        for table in crate::TABLES.iter().filter(|t| t.item.is_some()) {
            let here = TABLES.iter().any(|t| t.1 == table.name);
            assert!(
                here || elsewhere.iter().any(|e| e.0 == table.name),
                "{} is written nowhere",
                table.name
            );
        }
    }
}
