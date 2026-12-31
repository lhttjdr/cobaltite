//! What the screens tell from the files and the present rows have no place for goes into rows when the service begins to rule
//! (DESIGN.md, 11.5): why an issue is blocked, which tasks were begun, who joined and read a delivery, the hours of each task.

use crate::board::{Around, Desk, number};
use crate::facts::kind_of;
use crate::ledger::{TimeLine, sessions};
use crate::names::owner_of;
use crate::rows::Tx;
use crate::switch::end;
use crate::work::text;
use crate::{Reader, Result, internal};
use serde_json::json;
use std::collections::HashMap;

/// The changes of the switch which only take over what the files say: nothing of them is written back.
pub(crate) const KEEP: &str = "keep";

/// A task whose state no row has.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Begun {
    pub task: String,
    /// doing, returned, done
    pub state: &'static str,
    pub since: Option<i64>,
    pub role: Option<String>,
    pub words: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Blocked {
    issue: String,
    reason: String,
    since: Option<i64>,
}

/// As the screens had it with the files, read before the switch while nobody writes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Kept {
    blocked: Vec<Blocked>,
    tasks: Vec<Begun>,
    /// Session of an issue -> the task of it which the line of the file names.
    hours: Vec<(i64, String)>,
}

impl Reader {
    pub fn kept(&self, around: &Around<'_>) -> Result<Kept> {
        let _moment = self
            .connection()
            .unchecked_transaction()
            .map_err(internal)?;
        let desk = Desk::new(self, around)?;
        let mut kept = Kept {
            hours: self.hours_of_tasks()?,
            ..Kept::default()
        };
        let mut all = desk.issues("i.state NOT IN ('done', 'dropped')", &[])?;
        all.extend(desk.deliveries(None, around.now)?);
        for whole in all {
            if whole.file == "blocked"
                && let Some(flag) = &whole.flag
                && let Some(reason) = flag.reason.clone().filter(|r| !r.trim().is_empty())
            {
                kept.blocked.push(Blocked {
                    issue: whole.id.clone(),
                    reason,
                    since: flag.since,
                });
            }
            kept.tasks.extend(whole.begun);
        }
        Ok(kept)
    }

    fn hours_of_tasks(&self) -> Result<Vec<(i64, String)>> {
        let rows = |sql: &str| crate::rows::query(self.connection(), sql, &[]);
        let mut tasks: HashMap<String, HashMap<String, String>> = HashMap::new();
        for row in rows(
            "SELECT i.parent, i.id, t.key FROM item i JOIN task t ON t.item = i.id WHERE i.parent GLOB 'T*'",
        )? {
            let of = tasks.entry(text(&row, "parent").to_owned()).or_default();
            of.insert(text(&row, "key").to_owned(), text(&row, "id").to_owned());
        }
        let mut lines: HashMap<String, Vec<(i64, i64, i64)>> = HashMap::new();
        for row in rows(
            "SELECT number, task, \"from\", \"to\" FROM session WHERE source = 'ledger' ORDER BY number",
        )? {
            let get = |name: &str| number(&row, name).unwrap_or(0);
            let one = (get("number"), get("from"), get("to"));
            lines
                .entry(text(&row, "task").to_owned())
                .or_default()
                .push(one);
        }
        let mut found = Vec::new();
        for (issue, own) in &mut lines {
            let Some(tasks) = tasks.get(issue) else {
                continue;
            };
            let kinds: Vec<_> = tasks.keys().map(String::as_str).collect();
            for (line, words) in sessions(&self.file_of(issue)?) {
                let TimeLine::Session { from, to, .. } = line else {
                    continue;
                };
                let (from, to) = (self.utc(&from), to.map(|t| self.utc(&t)));
                let is_it = |s: &(i64, i64, i64)| s.1 == from && to.is_none_or(|t| t == s.2);
                // Two lines can have the same times: each has its own row, in the order of the file.
                if let Some(at) = own.iter().position(is_it) {
                    let (session, ..) = own.remove(at);
                    let task = kind_of(words, &kinds).and_then(|k| tasks.get(k));
                    found.extend(task.map(|t| (session, t.clone())));
                }
            }
        }
        found.sort();
        Ok(found)
    }
}

/// `runtime-engineer@T1213`, as the import names those of the files.
fn old_user(tx: &mut Tx<'_>, role: &str, task: &str, since: i64) -> Result<String> {
    let id = format!("{role}@{}", owner_of(task));
    if tx.row("user", json!({ "id": id }))?.is_none() {
        let known = tx.row("role", json!({ "name": role }))?.is_some();
        let role = if known { role } else { "former" };
        tx.insert("user", json!({
            "id": id, "kind": "agent", "name": id, "role": role, "active": false, "created": since, "retired": since, "retire_reason": "from the old ledger",
        }))?;
    }
    Ok(id)
}

/// Writes it into the rows.
pub(crate) fn keep(tx: &mut Tx<'_>, kept: &Kept) -> Result<()> {
    let flag = crate::change::the_flag(tx)?.id;
    for one in &kept.blocked {
        // Of a switch before, after which the files ruled again.
        let open = "SELECT reason FROM flag WHERE item = ?1 AND flag = ?2 AND until IS NULL";
        if let Some(old) = tx.query(open, &[&one.issue, &flag])?.pop() {
            if text(&old, "reason") == one.reason {
                continue;
            }
            crate::change::end_flag(tx, &one.issue, &flag, "the file says another reason")?;
        }
        // 0: the files do not say since when.
        let number = tx.next_number("flag")?;
        tx.insert("flag", json!({ "number": number, "item": one.issue, "flag": flag, "reason": one.reason, "by": "server", "since": one.since.unwrap_or(0) }))?;
        let told = format!("the switch: blocked, {}", one.reason);
        end(tx, KEEP, Some(&one.issue), told)?;
    }
    for one in &kept.tasks {
        let row = tx
            .row("item", json!({ "id": one.task }))?
            .ok_or_else(|| internal(format!("{} is not there", one.task)))?;
        if text(&row, "state") != one.state {
            tx.set_item(&one.task, json!({ "state": one.state }))?;
        }
        if let (Some(role), Some(since)) = (&one.role, one.since) {
            let user = old_user(tx, role, &one.task, since)?;
            who(tx, one, &user, since)?;
        }
        let told = format!("the switch: the files say {}", one.state);
        end(tx, KEEP, Some(&one.task), told)?;
    }
    for (session, task) in &kept.hours {
        tx.update(
            "session",
            json!({ "number": session }),
            json!({ "task": task }),
        )?;
    }
    if !kept.hours.is_empty() {
        let told = format!("the switch: {} times belong to a task", kept.hours.len());
        end(tx, KEEP, None, told)?;
    }
    Ok(())
}

/// Who did it, unless a switch before this one wrote it already.
fn who(tx: &mut Tx<'_>, one: &Begun, user: &str, since: i64) -> Result<()> {
    let there = match one.state {
        "done" => "SELECT 1 AS x FROM entry WHERE item = ?1 AND user = ?2 AND at = ?3",
        "returned" => "SELECT 1 AS x FROM review WHERE item = ?1 AND user = ?2 AND at = ?3",
        _ => "SELECT 1 AS x FROM assignment WHERE task = ?1 AND user = ?2 AND since = ?3",
    };
    if !tx.query(there, &[&one.task, &user, &since])?.is_empty() {
        return Ok(());
    }
    match one.state {
        "done" => {
            let number = tx.next_number("entry")?;
            let words = format!("Submitted: {}", one.words);
            tx.insert("entry", json!({ "number": number, "item": one.task, "at": since, "user": user, "kind": "log", "text": words }))?;
            tx.set_item(&one.task, json!({ "submitted_by": user }))
                .map(drop)
        }
        "returned" => {
            let row = tx.row("task", json!({ "item": one.task }))?;
            let round = row.and_then(|r| number(&r, "round")).unwrap_or(1);
            let number = tx.next_number("review")?;
            tx.insert("review", json!({ "number": number, "kind": "task", "item": one.task, "round": round, "user": user, "verdict": "return", "text": one.words, "at": since }))?;
            tx.set_item(&one.task, json!({ "round": round + 1 }))
                .map(drop)
        }
        _ => {
            let number = tx.next_number("assignment")?;
            tx.insert("assignment", json!({ "number": number, "user": user, "task": one.task, "duty": "author", "since": since, "until": tx.now, "end_reason": "the switch" })).map(drop)
        }
    }
}
