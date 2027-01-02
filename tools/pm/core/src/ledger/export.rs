//! Writes the ledger back in its own format (DESIGN.md, 11.7). Each file is the one that was there last, with what was
//! changed here since: nothing else of it moves, so what this service does not know stays as it was.

use super::gates;
use super::io;
use super::model::{Issue, Model};
use super::parse::{field, heading, lines_with_code, parts};
use super::side::{self, Dump};
use super::snapshot::{BESIDE, MARK, Snapshot};
use crate::keep::KEEP;
use crate::names::{owner_of, parts_of};
use crate::permissions::Roles;
use crate::rows::{Fields, Tx, fields};
use crate::work::{Place, text};
use crate::{Result, bad, internal};
use pm_api::{Code, Refusal};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::Command;

/// The number of the last change which stands in the files, kept like a file of this name.
const EXPORTED: &str = "(exported)";
/// Before the path of a file which could not be written, because somebody else has changed it: tried again each time.
const PENDING: &str = "(pending) ";
/// The sum of one which should be gone.
const GONE: &str = "gone";

/// What an export did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Export {
    /// Files which were written, or taken away.
    pub written: Vec<String>,
    /// Files which somebody else changed since: they were left alone.
    pub foreign: Vec<String>,
}

fn sum(content: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(content)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn bytes(hex: &Value) -> Vec<u8> {
    let hex = hex["hex"].as_str().unwrap_or_default();
    (0..hex.len() / 2)
        .filter_map(|i| u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).ok())
        .collect()
}

/// The files as they were seen or written last.
fn kept(tx: &Tx<'_>) -> Result<Snapshot> {
    let mut snapshot = Snapshot::default();
    let rows = tx.query("SELECT * FROM import_file", &[])?;
    let gone: Vec<_> = rows
        .iter()
        .filter(|r| text(r, "sha256") == GONE)
        .filter_map(|r| text(r, "path").strip_prefix(PENDING))
        .collect();
    for row in &rows {
        let path = text(row, "path");
        if path == BESIDE {
            let beside: Value = serde_json::from_slice(&bytes(&row["content"])).unwrap_or_default();
            snapshot.causes = serde_json::from_value(beside["causes"].clone()).unwrap_or_default();
        } else if !path.starts_with('(') && !gone.contains(&path) {
            snapshot
                .files
                .insert(path.to_owned(), bytes(&row["content"]));
        }
    }
    Ok(snapshot)
}

/// A line of a table or a log: no breaks, no tabs.
fn one_line(words: &str) -> String {
    words.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn hours(value: &Value) -> String {
    let hours = value.as_f64().unwrap_or(0.0);
    if hours.fract() == 0.0 {
        format!("{hours:.0}")
    } else {
        hours.to_string()
    }
}

fn quoted(value: &str) -> String {
    format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""))
}

/// Puts a field into the head of an issue file: over its last line, or as a new one at the end.
fn set_field(file: &mut String, name: &str, value: &str) {
    let Some(end) = parts(file).map(|p| 4 + p.head.len()) else {
        return;
    };
    let (mut at, mut found) = (4, None);
    let lines: Vec<_> = file[4..end]
        .split_inclusive('\n')
        .map(str::to_owned)
        .collect();
    for (n, line) in lines.iter().enumerate() {
        if field(line).is_some_and(|f| f.0 == name) {
            // With the lines of its list, when it has one in lines of its own.
            let more: usize = lines[n + 1..]
                .iter()
                .take_while(|l| l.starts_with([' ', '\t']) && l.trim_start().starts_with("- "))
                .map(String::len)
                .sum();
            found = Some((at, at + line.len() + more));
        }
        at += line.len();
    }
    let (from, to) = found.unwrap_or((end, end));
    // A break in it would begin another field.
    let value = one_line(value);
    let space = if value.is_empty() { "" } else { " " };
    file.replace_range(from..to, &format!("{name}:{space}{value}\n"));
}

/// Where the body of the `n`th section of a name stands.
fn section(file: &str, name: &str, n: usize) -> Option<(usize, usize)> {
    let parts = parts(file)?;
    let base = file.as_ptr() as usize;
    let mut found = parts
        .sections
        .iter()
        .filter(|(line, _)| heading(line) == name);
    found.nth(n).map(|(_, body)| {
        let from = body.as_ptr() as usize - base;
        (from, from + body.len())
    })
}

fn set_section(file: &mut String, name: &str, n: usize, words: &str) {
    let words = words.trim_matches('\n');
    // A heading within a text would begin a section of the file.
    let inside: String = lines_with_code(words)
        .map(|(line, code)| {
            if line.starts_with("## ") && !code {
                format!("#{line}")
            } else {
                line.to_owned()
            }
        })
        .collect();
    let words = inside.as_str();
    let body = if words.is_empty() {
        "\n".to_owned()
    } else {
        format!("\n{words}\n\n")
    };
    match section(file, name, n) {
        Some((from, to)) => {
            let last = to == file.len();
            file.replace_range(
                from..to,
                if last {
                    body.strip_suffix('\n')
                        .filter(|b| b.len() > 1)
                        .unwrap_or(&body)
                } else {
                    &body
                },
            );
        }
        None => {
            let gap = if file.ends_with("\n\n") {
                ""
            } else if file.ends_with('\n') {
                "\n"
            } else {
                "\n\n"
            };
            file.push_str(&format!(
                "{gap}## {name}\n{}",
                if words.is_empty() {
                    body
                } else {
                    format!("\n{words}\n")
                }
            ));
        }
    }
}

/// Adds lines to the end of a section, which is made when it is not there.
fn add_lines(file: &mut String, name: &str, lines: &[String]) {
    if lines.is_empty() {
        return;
    }
    let old = section(file, name, 0)
        .map(|(from, to)| file[from..to].trim_matches('\n').to_owned())
        .unwrap_or_default();
    let all = if old.is_empty() {
        lines.join("\n")
    } else {
        format!("{old}\n{}", lines.join("\n"))
    };
    set_section(file, name, 0, &all);
}

struct Writer<'w> {
    tx: &'w Tx<'w>,
    snapshot: Snapshot,
    model: Model,
    paths: BTreeMap<String, String>,
    /// The member who is the PM.
    pm: Option<String>,
}

pub(crate) fn templates_of(tx: &Tx<'_>) -> Result<BTreeMap<String, (crate::Template, i64)>> {
    super::apply::templates(tx)
}

/// All files as they should be now.
fn render(tx: &Tx<'_>, roles: &Roles, since: i64) -> Result<BTreeMap<String, Vec<u8>>> {
    let snapshot = kept(tx)?;
    if snapshot.files.is_empty() {
        return Err(bad(
            "There is nothing to write back: no ledger was taken over.",
        ));
    }
    let clock = |local: &str| super::apply::utc(tx, local);
    let model = Model::of(&snapshot, roles, &templates_of(tx)?, &clock);
    let paths = snapshot.issues();
    let mut writer = Writer {
        tx,
        snapshot,
        model,
        paths,
        pm: roles.pm.clone(),
    };
    let touched: Vec<_> = tx.query("SELECT items, fields, verb, item, at, user, for_user, reason FROM change WHERE seq > ?1 AND fields <> '[]' ORDER BY seq", &[&since])?;
    let mut issues = BTreeSet::new();
    for row in &touched {
        issues.extend(
            text(row, "items")
                .split_whitespace()
                .map(|i| owner_of(i).to_owned())
                .filter(|i| super::is_issue(i)),
        );
    }
    for id in &issues {
        writer.issue(id, &touched)?;
    }
    writer.gates(&touched)?;
    writer.scores(&issues)?;
    writer.beside(&touched)?;
    Ok(writer.snapshot.files)
}

/// The rows of a table which a change made new.
fn added(change: &Fields, table: &str) -> Vec<Fields> {
    let rows: Vec<Value> = serde_json::from_str(text(change, "fields")).unwrap_or_default();
    rows.into_iter()
        .filter(|r| r["table"] == table && r["before"].is_null())
        .map(|r| fields(r["after"].clone()))
        .collect()
}

/// What a move on the board did, in the word of the agents; empty: nothing which `gates.tsv` has a line for.
fn moved(change: &Fields) -> &'static str {
    let said = |begin: &str| {
        let entries = added(change, "entry");
        entries.iter().any(|e| text(e, "text").starts_with(begin))
    };
    let rows: Vec<Value> = serde_json::from_str(text(change, "fields")).unwrap_or_default();
    let left_out = |r: &Value| r["table"] == "item" && r["after"]["state"] == "skipped";
    if said("Submitted: ") {
        "submit"
    } else if said("Opened again: ") {
        "reopen"
    } else if !added(change, "review").is_empty() {
        "pass" // or a return: the line has its verdict
    } else if rows.iter().any(left_out) {
        "skip"
    } else {
        ""
    }
}

impl Writer<'_> {
    /// The old files and their scripts know the PM by this word.
    fn called<'u>(&self, user: &'u str) -> &'u str {
        if self.pm.as_deref() == Some(user) {
            "pm"
        } else {
            user
        }
    }

    fn local(&self, at: &Value) -> Result<String> {
        let row = self.tx.query(
            "SELECT strftime('%Y-%m-%d %H:%M', ?1, 'unixepoch', 'localtime') AS t",
            &[&at.as_i64()],
        )?;
        Ok(text(&row[0], "t").to_owned())
    }

    fn put(&mut self, path: &str, words: String) {
        self.snapshot
            .files
            .insert(path.to_owned(), words.into_bytes());
    }

    /// Why an issue is blocked, when that was said here: by the flag, or by `pm state`.
    fn why_blocked(&self, id: &str, flag: Option<&Fields>) -> Result<Option<String>> {
        let Some(flag) = flag else {
            let sql = "SELECT reason FROM change WHERE item = ?1 AND verb = 'set_state' ORDER BY seq DESC LIMIT 1";
            let last = self.tx.query(sql, &[&id])?.pop();
            return Ok(last.and_then(|r| r["reason"].as_str().map(one_line)));
        };
        if flag["by"] == json!("server") {
            return Ok(None); // the switch took it from the file
        }
        let why = one_line(text(flag, "reason"));
        let comment = flag["comment"].as_i64().map(|n| format!("#{n}"));
        let on = ["on_item", "user", "words"]
            .iter()
            .map(|n| one_line(text(flag, n)));
        let on = on
            .chain(comment)
            .find(|w| !w.is_empty() && !why.contains(w.as_str()));
        Ok(Some(on.map_or_else(
            || why.clone(),
            |w| format!("{why}（等 {w}）"),
        )))
    }

    fn new_file(id: &str, title: &str, kind: &str, phases: &[String]) -> (String, String) {
        let slug: String = title
            .to_lowercase()
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
            .collect();
        let slug = slug
            .split('-')
            .filter(|w| !w.is_empty())
            .take(6)
            .collect::<Vec<_>>()
            .join("-");
        let file = format!(
            "---\nid: {id}\ntitle: {}\nstate: todo\npriority:\nsize:\nestimate_h:\nactual_min: 0\ndepends: []\nclaims: []\nprogress: 0\nkind: {kind}\nphases: [{}]\n---\n\n",
            quoted(title),
            phases.join(", ")
        );
        (
            format!(
                "tasks/{id}-{}.md",
                if slug.is_empty() { "issue" } else { &slug }
            ),
            file,
        )
    }

    fn issue(&mut self, id: &str, touched: &[Fields]) -> Result<()> {
        let row = |table: &str, key: &str| self.tx.row(table, json!({ key: id }));
        let (Some(item), Some(issue)) = (row("item", "id")?, row("issue", "item")?) else {
            return Ok(());
        };
        // What the switch only took over from the files stands there.
        let own = |c: &&Fields| {
            text(c, "items")
                .split_whitespace()
                .any(|i| owner_of(i) == id)
        };
        let mut mine = touched.iter().filter(own).peekable();
        if mine.peek().is_some() && mine.all(|c| text(c, "verb") == KEEP) {
            return Ok(());
        }
        let old = self.paths.get(id).cloned();
        let (path, mut file) = match &old {
            Some(path) => (path.clone(), self.snapshot.text(path)),
            None => {
                let keys = self.tx.query("SELECT s.key FROM task s JOIN item i ON i.id = s.item WHERE i.parent = ?1 ORDER BY i.position", &[&id])?;
                let keys: Vec<_> = keys.iter().map(|r| text(r, "key").to_owned()).collect();
                let kind = text(&issue, "template");
                Self::new_file(
                    id,
                    text(&item, "title"),
                    if kind == "software" { "code" } else { kind },
                    &keys,
                )
            }
        };
        let nothing = Issue::default();
        let base = self.model.issues.get(id).unwrap_or(&nothing);
        let was = |name: &str| {
            base.item
                .get(name)
                .or_else(|| base.issue.get(name))
                .cloned()
                .unwrap_or(Value::Null)
        };

        // The head.
        let mut set: Vec<(&str, String)> = Vec::new();
        for (name, value) in [("title", &item["title"]), ("short", &item["short"])] {
            if was(name) != *value {
                set.push((name, value.as_str().map(quoted).unwrap_or_default()));
            }
        }
        let state = text(&item, "state");
        // 受阻 marked on the board is `blocked` in the old words, whatever the state is.
        let now = self.tx.query(
            "SELECT * FROM flag WHERE item = ?1 AND until IS NULL ORDER BY number DESC",
            &[&id],
        )?;
        let marked = !now.is_empty() && !matches!(state, "done" | "dropped");
        let shown = if marked { "blocked" } else { state };
        let was_marked = base
            .flags
            .iter()
            .any(|f| f["item"] == json!(id) && f["until"].is_null());
        let before = if was_marked {
            json!("blocked")
        } else {
            was("state")
        };
        let was_blocked = before == json!("blocked");
        if before != json!(shown) {
            set.push((
                "state",
                if shown == "done" { "merged" } else { shown }.to_owned(),
            ));
        }
        let told = value_of(&file, "wait_reason");
        if shown != "blocked" {
            if was_blocked && told.is_some_and(|w| !w.is_empty()) {
                set.push(("wait_reason", String::new()));
            }
        } else if let Some(why) = self.why_blocked(id, now.first())?
            && told.map(super::unquoted).as_ref() != Some(&why)
        {
            set.push(("wait_reason", quoted(&why)));
        }
        for (name, column) in [
            ("priority", "priority"),
            ("size", "size"),
            ("worktree", "worktree"),
            ("branch", "branch"),
            ("owner", "role_wanted"),
        ] {
            let (now, before) = (&issue[column], was(column));
            if *now != before {
                set.push((name, now.as_str().unwrap_or_default().to_owned()));
            }
        }
        if was("estimate_h").as_f64() != issue["estimate_h"].as_f64() {
            set.push((
                "estimate_h",
                if issue["estimate_h"].is_null() {
                    String::new()
                } else {
                    hours(&issue["estimate_h"])
                },
            ));
        }
        if json!(base.parent) != item["parent"] {
            set.push(("parent", owner_of(text(&item, "parent")).to_owned()));
        }
        let number = |id: &Value| {
            id.as_str()
                .map(|b| b.trim_start_matches('B').to_owned())
                .unwrap_or_default()
        };
        if was("delivery") != issue["delivery"] {
            set.push(("batch", number(&issue["delivery"])));
        }
        let days = self.tx.query(
            "SELECT sprint, outcome FROM sprint_issue WHERE issue = ?1 ORDER BY sprint",
            &[&id],
        )?;
        let mut running = days
            .iter()
            .filter(|d| d["outcome"].is_null() || d["outcome"] == json!("done"))
            .map(|d| text(d, "sprint").to_owned());
        let mut back = days
            .iter()
            .rev()
            .filter(|d| d["outcome"] == json!("back"))
            .map(|d| text(d, "sprint").to_owned());
        let before: Vec<_> = base
            .sprints
            .iter()
            .map(|(d, r)| (d.clone(), r["outcome"].clone()))
            .collect();
        if before
            != days
                .iter()
                .map(|d| (text(d, "sprint").to_owned(), d["outcome"].clone()))
                .collect::<Vec<_>>()
        {
            set.push(("sprint", running.next_back().unwrap_or_default()));
            set.push(("from_sprint", back.next().unwrap_or_default()));
        }
        for name in ["started", "finished"] {
            // One which the files did not say, but git, is not written into them.
            let known = |v: &Value| v.as_i64().map(|t| t / 60);
            let changed = touched.iter().any(|c| {
                text(c, "fields").contains(&format!("\"{name}\""))
                    && text(c, "items").contains(&format!(" {id} "))
            });
            if changed && known(&was(name)) != known(&issue[name]) {
                set.push((
                    name,
                    if issue[name].is_null() {
                        String::new()
                    } else {
                        self.local(&issue[name])?
                    },
                ));
            }
        }
        let list = |items: Vec<String>| format!("[{}]", items.join(", "));
        let depends = self.tx.query(
            "SELECT \"to\", kind FROM issue_link WHERE \"from\" = ?1 AND kind IN ('waits_for', 'after') AND until IS NULL ORDER BY \"to\"",
            &[&id],
        )?;
        for (name, kind) in [("depends", "waits_for"), ("after", "after")] {
            let now: Vec<_> = depends
                .iter()
                .filter(|d| d["kind"] == json!(kind))
                .map(|d| text(d, "to").to_owned())
                .collect();
            let before: Vec<_> = base
                .depends
                .iter()
                .filter(|d| {
                    d["kind"] == json!(kind) && d["from"] == json!(id) && d["until"].is_null()
                })
                .map(|d| text(d, "to").to_owned())
                .collect();
            if now != before {
                set.push((name, list(now)));
            }
        }
        let claims: Vec<_> = self
            .tx
            .query(
                "SELECT pattern FROM claim WHERE issue = ?1 ORDER BY pattern",
                &[&id],
            )?
            .iter()
            .map(|c| text(c, "pattern").to_owned())
            .collect();
        if !claims.iter().eq(base.claims.iter()) {
            set.push(("claims", list(claims)));
        }
        let commits = "SELECT DISTINCT target FROM link WHERE kind = 'commit' AND (item = ?1 OR item IN (SELECT id FROM item WHERE parent = ?1 AND kind = 'task')) ORDER BY target";
        let commits: Vec<_> = self
            .tx
            .query(commits, &[&id])?
            .iter()
            .map(|c| text(c, "target").to_owned())
            .collect();
        let before: Vec<_> = base
            .links
            .iter()
            .filter(|l| l["kind"] == json!("commit"))
            .map(|l| text(l, "target").to_owned())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        if commits != before {
            set.push(("commits", list(commits)));
        }
        let mine: Vec<_> = touched
            .iter()
            .filter(|c| own(c) && text(c, "verb") != KEEP)
            .collect();
        let of_issue = |r: &Fields, column: &str| owner_of(text(r, column)) == id;

        // What was said and done since: log and time. Comments have a file of their own.
        let (mut log, mut time): (Vec<String>, Vec<String>) = (Vec::new(), Vec::new());
        for entry in mine
            .iter()
            .flat_map(|c| added(c, "entry"))
            .filter(|e| e["kind"] == json!("log") && of_issue(e, "item"))
        {
            log.push(format!(
                "- {} {}: {}",
                self.local(&entry["at"])?,
                self.called(entry["user"].as_str().unwrap_or("server")),
                text(&entry, "text").replace('\n', "\n  ")
            ));
        }
        // A session is written when it has ended: a line that is there is never changed again.
        let mut minutes = 0;
        for change in &mine {
            let rows: Vec<Value> = serde_json::from_str(text(change, "fields")).unwrap_or_default();
            for row in rows.iter().filter(|r| {
                r["table"] == "session"
                    && r["before"]["to"].is_null()
                    && !r["after"]["to"].is_null()
            }) {
                let session = self
                    .tx
                    .row("session", row["key"].clone())?
                    .unwrap_or_default();
                if of_issue(&session, "task") {
                    minutes += session["minutes"].as_i64().unwrap_or(0);
                    time.push(format!(
                        "- {} → {} {} ({} min)",
                        self.local(&session["from"])?,
                        self.local(&session["to"])?,
                        self.called(text(&session, "user")),
                        session["minutes"]
                    ));
                }
            }
        }
        if minutes > 0 {
            let before = file_number(&file, "actual_min");
            set.push(("actual_min", (before + minutes).to_string()));
        }
        if mine.iter().any(|c| {
            text(c, "fields").contains("\"table\":\"task\"")
                || text(c, "fields").contains("\"key\":{\"id\":\"")
                    && text(c, "items")
                        .split_whitespace()
                        .any(|i| i != id && owner_of(i) == id)
        }) && !issue["template_version"].is_null()
        {
            set.push((
                "progress",
                Place::of_issue(self.tx, id)?.progress().to_string(),
            ));
        }
        if !mine.is_empty() {
            set.push(("updated", self.local(&mine[mine.len() - 1]["at"])?));
        }
        for (name, value) in set {
            set_field(&mut file, name, &value);
        }

        // The texts.
        let sections = self.tx.query(
            "SELECT name, text FROM section WHERE item = ?1 ORDER BY position",
            &[&id],
        )?;
        let mut names: BTreeMap<&str, usize> = BTreeMap::new();
        for (n, now) in sections.iter().enumerate() {
            let (name, words) = (text(now, "name"), text(now, "text").trim_matches('\n'));
            let place = names.entry(name).or_default();
            if base
                .sections
                .get(n)
                .is_none_or(|b| b.0 != name || b.1 != words)
            {
                set_section(&mut file, name, *place, words);
            }
            *place += 1;
        }
        add_lines(&mut file, "Log", &log);
        add_lines(&mut file, "Time", &time);

        // An issue which is over lies in done/.
        let name = path.rsplit('/').next().unwrap_or(&path).to_owned();
        let folder = if matches!(state, "done" | "dropped") {
            "tasks/done"
        } else {
            "tasks"
        };
        if let Some(old) = old {
            self.snapshot.files.remove(&old);
        }
        self.put(&format!("{folder}/{name}"), file);
        Ok(())
    }

    /// Adds what was handed over, passed, returned, opened again and left out since, in the words of `gate.py`.
    fn gates(&mut self, touched: &[Fields]) -> Result<()> {
        let mut file = self.snapshot.text("gates.tsv");
        let mut returns = self.snapshot.text("returns.tsv");
        let (mut lines, _) = gates::read(&file);
        for change in touched {
            let verb = text(change, "verb");
            // A move on the board is told as what was done by it.
            let verb = if verb == "move" { moved(change) } else { verb };
            if !matches!(verb, "submit" | "pass" | "return" | "reopen" | "skip") {
                continue;
            }
            let who = change["for_user"].as_str();
            let who = self.called(who.unwrap_or(text(change, "user"))).to_owned();
            let mut new: Vec<(String, &str, String, String, String)> = Vec::new(); // task, verb, who, what, to
            let task = text(change, "item").to_owned();
            let small = |of: &str| {
                self.tx
                    .row("issue", json!({ "item": of }))
                    .ok()
                    .flatten()
                    .is_some_and(|t| t["small"] == json!(1))
            };
            // Opened again by the PM, or left out: no verdict of a review.
            let verdict = matches!(verb, "pass" | "return");
            match verb {
                "submit" => {
                    let what = added(change, "entry")
                        .first()
                        .map(|e| text(e, "text").trim_start_matches("Submitted: ").to_owned())
                        .unwrap_or_default();
                    new.push((task, "submit", who, what, String::new()));
                }
                "skip" => new.push((
                    task,
                    "pass",
                    who,
                    format!("left out: {}", text(change, "reason")),
                    String::new(),
                )),
                "reopen" => new.push((
                    task,
                    "return",
                    who,
                    format!("opened again: {}", text(change, "reason")),
                    String::new(),
                )),
                _ => {
                    for review in added(change, "review") {
                        let to = review["fault"]
                            .as_str()
                            .or(review["fault_task"].as_str())
                            .unwrap_or_default()
                            .to_owned();
                        new.push((
                            text(&review, "item").to_owned(),
                            if review["verdict"] == json!("pass") {
                                "pass"
                            } else {
                                "return"
                            },
                            who.clone(),
                            text(&review, "text").to_owned(),
                            to,
                        ));
                    }
                }
            }
            for (task, verb, who, what, to) in new {
                let Some((of, n)) = parts_of(&task).map(|(of, n)| (of.to_owned(), n)) else {
                    continue;
                };
                let keys: Vec<_> = self.tx.query("SELECT s.key FROM task s JOIN item i ON i.id = s.item WHERE i.parent = ?1 ORDER BY i.position", &[&of])?.iter().map(|r| text(r, "key").to_owned()).collect();
                let Some(key) = keys.get(n - 1).cloned() else {
                    continue;
                };
                let delivery = self
                    .tx
                    .row("issue", json!({ "item": of }))?
                    .map(|t| text(&t, "delivery").trim_start_matches('B').to_owned());
                if verdict && super::is_issue(&of) {
                    returns.push_str(&format!(
                        "{}\t{of}\t{verb}\t{}\n",
                        delivery.unwrap_or_default(),
                        one_line(&what)
                    ));
                }
                // gate.py knows the four gates of code and the two of a batch; the others stand in pm/.
                if !gates::GATES.contains(&key.as_str()) && !gates::OF_BATCH.contains(&key.as_str())
                {
                    continue;
                }
                let before = lines.entry(of.clone()).or_default();
                let (mut gate, mut to) = (
                    key.clone(),
                    parts_of(&to)
                        .and_then(|(_, n)| keys.get(n - 1).cloned())
                        .unwrap_or(to),
                );
                let passed = gates::states(&of, before, before.len(), &keys)[n - 1].state == "done";
                if verb == "return" && passed && n < keys.len() && super::is_issue(&of) {
                    // A passed task which was opened again from later: only a return of the last gate opens those between.
                    (gate, to) = (keys[keys.len() - 1].clone(), key.clone());
                }
                if to == gate {
                    to = String::new();
                }
                let what = if verb == "submit"
                    && key == "design"
                    && small(&of)
                    && !what.starts_with("small:")
                {
                    format!("small: {what}")
                } else {
                    what
                };
                let at = self.local(&change["at"])?;
                file.push_str(&format!(
                    "{at}\t{of}\t{verb}\t{gate}\t{who}\t{}\t{to}\n",
                    one_line(&what)
                ));
                before.push(gates::Line {
                    at,
                    verb: verb.into(),
                    gate,
                    who,
                    what: one_line(&what),
                    to,
                });
            }
        }
        if self.snapshot.text("gates.tsv") != file {
            self.put("gates.tsv", file);
        }
        if self.snapshot.text("returns.tsv") != returns {
            self.put("returns.tsv", returns);
        }
        Ok(())
    }

    fn scores(&mut self, issues: &BTreeSet<String>) -> Result<()> {
        let mut lines: Vec<String> = self
            .snapshot
            .text("scores.tsv")
            .lines()
            .map(str::to_owned)
            .collect();
        let before = lines.clone();
        for id in issues {
            let Some(now) = self
                .tx
                .query(
                    "SELECT c, m, r, g, u, ground FROM mark WHERE item = ?1",
                    &[&id],
                )?
                .pop()
            else {
                continue;
            };
            let same = |old: &Fields| old.iter().all(|(name, value)| now.get(name) == Some(value));
            if self
                .model
                .issues
                .get(id)
                .and_then(|t| t.mark.as_ref())
                .is_some_and(same)
            {
                continue;
            }
            let marks: Vec<_> = ["c", "m", "r", "g", "u"]
                .iter()
                .map(|m| now[*m].to_string())
                .collect();
            let line = format!(
                "{id}\t{}\t{}",
                marks.join("\t"),
                one_line(text(&now, "ground"))
            );
            match lines.iter_mut().find(|l| l.split('\t').next() == Some(id)) {
                Some(old) => *old = line,
                None => lines.push(line),
            }
        }
        if lines != before {
            self.put("scores.tsv", lines.join("\n") + "\n");
        }
        Ok(())
    }

    /// What the old format has no place for: the rows of each issue, sprint and delivery which was touched here since the
    /// files were taken over, and the team. No token, and no hash of one.
    fn beside(&mut self, touched: &[Fields]) -> Result<()> {
        for (name, sql) in [
            (
                "users",
                "SELECT * FROM user WHERE id NOT LIKE '%@%' ORDER BY rowid",
            ),
            (
                "runs",
                "SELECT id, user, agent_id, started, last_activity, ended, end_reason FROM run ORDER BY id",
            ),
            // `main` has only the last text of each, and the rows of an issue name the version it began with.
            ("templates", "SELECT * FROM template ORDER BY name, version"),
            // Those with a place stand with their issue.
            (
                "files",
                "SELECT * FROM file WHERE item IS NULL ORDER BY number",
            ),
        ] {
            let words: String = self
                .tx
                .query(sql, &[])?
                .into_iter()
                .map(|r| format!("{}\n", Value::Object(r)))
                .collect();
            let path = format!("pm/{name}.jsonl");
            if !words.is_empty() || self.snapshot.files.contains_key(&path) {
                self.put(&path, words);
            }
        }
        let owners = touched
            .iter()
            // The hours of the tasks are read from the files again.
            .filter(|c| text(c, "verb") != KEEP || !c["item"].is_null())
            .flat_map(|c| text(c, "items").split_whitespace())
            .map(|i| owner_of(i).to_owned());
        let mut all: BTreeSet<String> = owners.collect();
        // Those of before are written again: a line of a table can have been added for them.
        all.extend(self.model.side.dumps.keys().cloned());
        // The deliveries and sprints in which these issues were: the old files name only the last one.
        let of = "SELECT \"to\" AS issue, \"from\" AS id FROM issue_link WHERE kind = 'contains' UNION SELECT issue, sprint FROM sprint_issue";
        for row in self.tx.query(of, &[])? {
            if all.contains(text(&row, "issue")) {
                all.insert(text(&row, "id").to_owned());
            }
        }
        let paths = self.snapshot.issues();
        for id in all {
            if let Some(dump) =
                Dump::of(self.tx, &id, side::sum(&self.snapshot, &id, paths.get(&id)))?
            {
                self.put(&format!("pm/{id}.json"), dump.words());
            }
        }
        Ok(())
    }
}

/// The value of a field of the head, as it stands there.
fn value_of<'f>(file: &'f str, name: &str) -> Option<&'f str> {
    let head = parts(file)?.head;
    head.lines()
        .filter_map(field)
        .rfind(|f| f.0 == name)
        .map(|f| f.1)
}

fn file_number(file: &str, name: &str) -> i64 {
    let head = parts(file).map(|p| p.head).unwrap_or_default();
    let value = head
        .lines()
        .filter_map(field)
        .rfind(|f| f.0 == name)
        .map(|f| f.1)
        .unwrap_or_default();
    value
        .chars()
        .take_while(char::is_ascii_digit)
        .collect::<String>()
        .parse()
        .unwrap_or(0)
}

fn since(tx: &Tx<'_>) -> Result<i64> {
    if super::mirrors(tx)? {
        return Ok(tx.seq - 1); // the files are what they say themselves
    }
    if let Some(row) = tx.row("import_file", json!({ "path": EXPORTED }))? {
        return text(&row, "sha256").parse().map_err(internal);
    }
    // The files were followed until the service took over.
    let row = tx.query(
        "SELECT max(seq) AS seq FROM change WHERE verb IN ('mirror_files', 'set_mode')",
        &[],
    )?;
    Ok(row[0]["seq"].as_i64().unwrap_or(0))
}

/// Where a folder is or would be, without a link in its way. Nothing is made.
fn place_of(folder: &Path) -> Result<std::path::PathBuf> {
    let whole = std::path::absolute(folder).map_err(io)?;
    for there in whole.ancestors() {
        let Ok(real) = there.canonicalize() else {
            continue;
        };
        let rest = whole.strip_prefix(there).map_err(internal)?;
        if rest
            .components()
            .any(|c| c == std::path::Component::ParentDir)
        {
            return Err(bad(format!(
                "{} is not there: name it without `..`.",
                folder.display()
            )));
        }
        return Ok(real.join(rest));
    }
    Err(bad(format!("{} is no folder.", folder.display())))
}

/// The last change which the files should have.
fn last(tx: &Tx<'_>) -> Result<i64> {
    let sql = "SELECT max(seq) AS seq FROM change WHERE verb <> 'export' AND fields <> '[]'";
    Ok(tx.query(sql, &[])?[0]["seq"].as_i64().unwrap_or(0))
}

/// Is something changed here which the files do not have yet? Never while they rule, or when there are none.
pub(crate) fn waits(tx: &Tx<'_>) -> Result<bool> {
    let files = tx.query("SELECT path FROM import_file", &[])?;
    if files.is_empty() || super::mirrors(tx)? {
        return Ok(false);
    }
    Ok(since(tx)? < last(tx)? || files.iter().any(|r| text(r, "path").starts_with(PENDING)))
}

/// Writes all files into another folder: a whole ledger, on which the old scripts run. Never into the ledger itself, by
/// whatever name it is called: that is written only by `write_changed`.
pub(crate) fn write_all(tx: &Tx<'_>, roles: &Roles, folder: &Path, ledger: &Path) -> Result<usize> {
    let to = place_of(folder)?;
    if let Ok(ledger) = ledger.canonicalize()
        && (to.starts_with(&ledger) || ledger.starts_with(&to))
    {
        return Err(bad(format!(
            "{} is the ledger, or holds it: name another folder.",
            folder.display()
        )));
    }
    let files = render(tx, roles, since(tx)?)?;
    for (path, content) in &files {
        let path = folder.join(path);
        std::fs::create_dir_all(path.parent().unwrap_or(folder))
            .and_then(|()| std::fs::write(&path, content))
            .map_err(io)?;
    }
    Ok(files.len())
}

/// Brings the ledger itself up to date: only files which differ, and none which somebody else has changed.
pub(crate) fn write_changed(mut tx: Tx<'_>, roles: &Roles, ledger: &Path) -> Result<Export> {
    if super::mirrors(&tx)? {
        return Err(Refusal::new(
            Code::Mirror,
            "The files rule: they are not written from here.",
        ));
    }
    let (last, since) = (last(&tx)?, since(&tx)?);
    let kept: BTreeMap<String, String> = tx
        .query("SELECT path, sha256 FROM import_file", &[])?
        .iter()
        .map(|r| (text(r, "path").to_owned(), text(r, "sha256").to_owned()))
        .collect();
    if since >= last && !kept.keys().any(|p| p.starts_with(PENDING)) {
        return Ok(Export::default());
    }
    let files = render(&tx, roles, since)?;
    let mut done = Export::default();
    for (path, content) in &files {
        let (new, old) = (sum(content), kept.get(path));
        let pending = format!("{PENDING}{path}");
        if old == Some(&new) && !kept.contains_key(&pending) {
            continue;
        }
        // The sum in the database is that of the file which was written last, the content what should stand there.
        let on_disk = std::fs::read(ledger.join(path)).ok().map(|c| sum(&c));
        let ours = on_disk.as_ref() == old || on_disk.as_ref() == Some(&new);
        let row = |sum: &str| json!({ "path": path, "sha256": sum, "content": { "hex": content.iter().map(|b| format!("{b:02x}")).collect::<String>() } });
        if ours {
            write(&ledger.join(path), content).map_err(io)?;
            done.written.push(path.clone());
            keep_file(&mut tx, old.is_some(), row(&new))?;
            if kept.contains_key(&pending) {
                tx.delete("import_file", json!({ "path": pending }))?;
            }
        } else {
            done.foreign.push(path.clone());
            keep_file(&mut tx, old.is_some(), row(old.map_or("", String::as_str)))?;
            keep_file(
                &mut tx,
                kept.contains_key(&pending),
                json!({ "path": pending, "sha256": new }),
            )?;
        }
    }
    // An issue which was finished lies in the other folder now.
    for (path, old) in kept
        .iter()
        .filter(|(p, _)| !files.contains_key(*p) && !p.starts_with('('))
    {
        let pending = format!("{PENDING}{path}");
        match std::fs::read(ledger.join(path)).ok().map(|c| sum(&c)) {
            Some(now) if now != *old => {
                done.foreign.push(path.clone());
                keep_file(
                    &mut tx,
                    kept.contains_key(&pending),
                    json!({ "path": pending, "sha256": GONE }),
                )?;
                continue;
            }
            Some(_) => {
                remove(&ledger.join(path)).map_err(io)?;
                done.written.push(path.clone());
            }
            None => {}
        }
        tx.delete("import_file", json!({ "path": path }))?;
        if kept.contains_key(&pending) {
            tx.delete("import_file", json!({ "path": pending }))?;
        }
    }
    keep_file(
        &mut tx,
        kept.contains_key(EXPORTED),
        json!({ "path": EXPORTED, "sha256": last.to_string() }),
    )?;
    tx.commit(fields(
        json!({ "user": "server", "verb": "export", "fingerprint": "", "answer": "{}" }),
    ))?;
    Ok(done)
}

fn keep_file(tx: &mut Tx<'_>, there: bool, row: Value) -> Result<()> {
    if there {
        tx.update("import_file", json!({ "path": row["path"] }), row)
            .map(drop)
    } else {
        tx.insert("import_file", row)
    }
}

/// Does something in a folder which nobody may write, with the permission for that moment.
fn opened<T>(folder: &Path, what: impl FnOnce() -> std::io::Result<T>) -> std::io::Result<T> {
    use std::os::unix::fs::PermissionsExt;
    let mode = std::fs::metadata(folder)?.permissions();
    if mode.mode() & 0o200 != 0 {
        return what();
    }
    let mut open = mode.clone();
    open.set_mode(open.mode() | 0o200);
    std::fs::set_permissions(folder, open)?;
    let done = what();
    std::fs::set_permissions(folder, mode)?;
    done
}

fn remove(path: &Path) -> std::io::Result<()> {
    opened(path.parent().unwrap_or(Path::new(".")), || {
        std::fs::remove_file(path)
    })
}

/// Whole at once, so that a script which reads it never sees half of it. The file keeps its permissions.
fn write(path: &Path, content: &[u8]) -> std::io::Result<()> {
    let folder = path.parent().unwrap_or(Path::new("."));
    std::fs::create_dir_all(folder)?;
    let mode = std::fs::metadata(path).ok().map(|m| m.permissions());
    let guarded = std::fs::metadata(folder)?.permissions().readonly();
    let new = folder.join(format!(
        ".{}.pm-new",
        path.file_name().unwrap_or_default().to_string_lossy()
    ));
    opened(folder, || {
        std::fs::write(&new, content)?;
        // A new file in a folder which nobody may write is one which nobody may write.
        let mode =
            mode.or_else(|| guarded.then(|| std::os::unix::fs::PermissionsExt::from_mode(0o444)));
        if let Some(mode) = mode {
            std::fs::set_permissions(&new, mode)?;
        }
        std::fs::rename(&new, path)
    })
}

/// Files of the export which somebody else changed since they were written.
pub(crate) fn foreign(tx: &Tx<'_>, ledger: &Path) -> Result<Vec<String>> {
    if super::mirrors(tx)?
        || tx
            .row("import_file", json!({ "path": EXPORTED }))?
            .is_none()
    {
        return Ok(Vec::new());
    }
    let ours = |p: &str| {
        p.starts_with("tasks/")
            || p.starts_with("pm/")
            || matches!(
                p,
                "gates.tsv" | "returns.tsv" | "scores.tsv" | "batches.tsv"
            )
    };
    let rows = tx.query("SELECT path, sha256 FROM import_file ORDER BY path", &[])?;
    let rows = rows.iter().filter(|r| ours(text(r, "path")));
    Ok(rows
        .filter(|r| {
            std::fs::read(ledger.join(text(r, "path")))
                .ok()
                .map(|c| sum(&c))
                .as_deref()
                != Some(text(r, "sha256"))
        })
        .map(|r| text(r, "path").to_owned())
        .collect())
}

/// Commits the export: only its paths, only on `main`, not while a merge goes on there, and not from the first join of a
/// delivery until its push: its tested tree could not be fast-forwarded any more. Gives the commit, or why there is none.
pub(crate) fn commit(
    tx: &Tx<'_>,
    repository: &Path,
) -> Result<std::result::Result<String, String>> {
    // They hold the work of others: not even added.
    if super::mirrors(tx)? {
        return Ok(Err("the files rule".into()));
    }
    let git = |words: &[&str]| {
        crate::programs::output(
            Command::new("git").arg("-C").arg(repository).args(words),
            b"",
            std::time::Duration::from_secs(60),
        )
        .map_err(io)
    };
    let said = |out: std::process::Output| String::from_utf8_lossy(&out.stdout).trim().to_owned();
    if let Some(open) = tx
        .query(
            "SELECT id FROM item WHERE kind = 'delivery' AND state = 'open'",
            &[],
        )?
        .first()
    {
        return Ok(Err(format!("{} is open", text(open, "id"))));
    }
    let joined = "SELECT i.id FROM item i JOIN issue t ON t.item = i.id WHERE i.state = 'merge-queue' AND t.joined_commit IS NOT NULL ORDER BY i.id LIMIT 1";
    if let Some(issue) = tx.query(joined, &[])?.first() {
        return Ok(Err(format!(
            "{} is joined into next and not pushed",
            text(issue, "id")
        )));
    }
    if said(git(&["branch", "--show-current"])?) != "main" {
        return Ok(Err("the checkout is not on main".into()));
    }
    let folder = said(git(&["rev-parse", "--absolute-git-dir"])?);
    if [
        "MERGE_HEAD",
        "CHERRY_PICK_HEAD",
        "REVERT_HEAD",
        "rebase-merge",
        "rebase-apply",
        "index.lock",
    ]
    .iter()
    .any(|f| Path::new(&folder).join(f).exists())
    {
        return Ok(Err("a merge or another command of git goes on there".into()));
    }
    let mut paths: Vec<_> = ["tasks", "gates.tsv", "returns.tsv", "scores.tsv", "pm"]
        .map(|p| format!(".claude/ledger/{p}"))
        .into_iter()
        .filter(|p| repository.join(p).exists())
        .collect();
    let people = "tools/pm/people.toml";
    if crate::people::is_written_here(tx.connection(), &repository.join(people))? {
        paths.push(people.into());
    }
    // Never the mark: brought back by a stash or a reset it would close the scripts of a ledger which the files rule. Where
    // .gitignore has it, git refuses to be told the same again.
    let mark = format!(".claude/ledger/pm/{MARK}");
    if !git(&["check-ignore", "-q", &mark])?.status.success() {
        paths.push(format!(":(exclude){mark}"));
    }
    let paths: Vec<_> = paths.iter().map(String::as_str).collect();
    let add = git(&[&["add", "-A", "--"], paths.as_slice()].concat())?;
    if !add.status.success() {
        return Err(bad(format!(
            "git add: {}",
            String::from_utf8_lossy(&add.stderr).trim()
        )));
    }
    if git(&[&["diff", "--cached", "--quiet", "--"], paths.as_slice()].concat())?
        .status
        .success()
    {
        return Ok(Err("nothing was changed".into()));
    }
    let done = git(&[
        &[
            "commit",
            "-q",
            "-m",
            "Ledger: export of the PM service",
            "--",
        ],
        paths.as_slice(),
    ]
    .concat())?;
    if !done.status.success() {
        return Err(bad(format!(
            "git commit: {}",
            String::from_utf8_lossy(&done.stderr).trim()
        )));
    }
    Ok(Ok(said(git(&["rev-parse", "--short", "HEAD"])?)))
}
