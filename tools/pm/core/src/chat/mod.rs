//! The chat of the board (DESIGN.md, 16): channels, messages, threads, mentions, deliveries and reads.

mod read;
mod write;

pub(crate) use read::*;
pub(crate) use write::*;
pub use read::{
    channels_answer, channel_answer, messages_answer, thread_answer, unread_answer, inbox_answer,
    outbox_answer, unplaced_answer, unread_total, is_pm_user, brief_chat,
};

use crate::rows::{Fields, Tx, query};
use crate::work::text as field_text;
use crate::{Result, bad, internal};
use pm_api::board::{Head, Named};
use pm_api::chat::*;
use pm_api::{Code, Refusal};
use rusqlite::Connection;
use serde_json::{Value, json};

pub(crate) const HUMAN: &str = crate::workflow::HUMAN;

/// The limits of 16.6.
pub(crate) mod limits {
    pub const MAX_TEXT: usize = 4000;
    pub const MAX_MIRROR: usize = 16_000;
    pub const DIGEST_MINUTES: i64 = 10;
    pub const WAKE_SECONDS: i64 = 60;
    pub const CLAIM_SECONDS: i64 = 300;
    pub const MOST_MESSAGES: usize = 20;
    pub const MOST_CHARS: usize = 10_000;
    pub fn per_minute(kind: &str) -> i64 {
        match kind {
            "sprint" => 12,
            "direct" => 30,
            _ => 20,
        }
    }
    pub fn slow_seconds(kind: &str) -> i64 {
        if kind == "sprint" { 5 } else { 0 }
    }
}

#[derive(Clone, Debug)]
#[allow(dead_code)]
pub(crate) struct Chan {
    pub id: String,
    pub kind: String,
    pub a: String,
    pub b: String,
    pub item: Option<String>,
    pub state: Option<String>,
    pub closed: bool,
    pub goal: Option<String>,
    pub title: String,
    pub item_kind: Option<String>,
}

fn not_found_channel(id: &str) -> Refusal {
    Refusal::new(Code::NotFound, format!("There is no chat channel #{id}."))
}

fn day_ok(tx: &Tx<'_>, day: &str) -> Result<bool> {
    let row = tx.query("SELECT date(?1) AS d", &[&day])?.pop().unwrap_or_default();
    Ok(row["d"] == json!(day))
}

pub(crate) fn kind_label_of(tx: &Tx<'_>, task: &str) -> Result<String> {
    let Some(task_row) = tx.row("task", json!({ "item": task }))? else {
        return Ok(String::new());
    };
    let Some(item) = tx.row("item", json!({ "id": task }))? else {
        return Ok(String::new());
    };
    let parent = field_text(&item, "parent").to_owned();
    let Some(issue) = tx.row("issue", json!({ "item": parent }))? else {
        return Ok(field_text(&task_row, "key").to_owned());
    };
    let tname = field_text(&issue, "template").to_owned();
    let tversion = issue["template_version"].as_i64().unwrap_or(0);
    let Some(tpl) = tx
        .query(
            "SELECT text FROM template WHERE name = ?1 AND version = ?2",
            &[&tname, &tversion],
        )?
        .pop()
    else {
        return Ok(field_text(&task_row, "key").to_owned());
    };
    if let Ok(template) = crate::templates::Template::parse(field_text(&tpl, "text")) {
        if let Some(kind) = template.task.iter().find(|k| k.key == field_text(&task_row, "key")) {
            return Ok(kind.label.clone());
        }
    }
    Ok(field_text(&task_row, "key").to_owned())
}

/// The one function for a channel's id, kind, title, state and closed flag.
pub(crate) fn channel_of(tx: &Tx<'_>, id: &str, now: i64) -> Result<Chan> {
    let Some((kind, rest)) = id.split_once(':') else {
        return Err(not_found_channel(id));
    };
    let chan = match kind {
        "sprint" => {
            if rest.is_empty() || rest.contains(':') {
                return Err(not_found_channel(id));
            }
            let known = tx.row("item", json!({ "id": rest }))?
                .filter(|i| i["kind"] == json!("sprint"));
            if let Some(item) = known {
                let sprint = tx.row("sprint", json!({ "item": rest }))?.unwrap_or_default();
                let state = field_text(&item, "state").to_owned();
                Chan {
                    id: id.into(), kind: kind.into(), a: String::new(), b: String::new(),
                    item: Some(rest.into()), state: Some(state.clone()),
                    closed: matches!(state.as_str(), "closed" | "cancelled"),
                    goal: sprint["goal"].as_str().map(str::to_owned),
                    title: String::new(), item_kind: Some("sprint".into()),
                }
            } else if day_ok(tx, rest)? && {
                let today = crate::sprint::day_of(tx, now)?;
                let tomorrow = tx.query("SELECT date(?1, 'unixepoch', 'localtime', '-9 hours', '+1 day') AS d", &[&now])?
                    .pop().and_then(|r| r["d"].as_str().map(str::to_owned));
                rest == today || Some(rest.to_owned()) == tomorrow
            } {
                Chan {
                    id: id.into(), kind: kind.into(), a: String::new(), b: String::new(),
                    item: Some(rest.into()), state: Some("planned".into()), closed: false,
                    goal: None, title: String::new(), item_kind: Some("sprint".into()),
                }
            } else {
                return Err(not_found_channel(id));
            }
        }
        "delivery" | "issue" | "task" => {
            let item = tx.row("item", json!({ "id": rest }))?.filter(|i| i["kind"] == json!(kind));
            let Some(item) = item else {
                return Err(not_found_channel(id));
            };
            let state = field_text(&item, "state").to_owned();
            let closed = match kind {
                "delivery" => matches!(state.as_str(), "pushed" | "given_up"),
                "issue" => matches!(state.as_str(), "done" | "dropped"),
                "task" => matches!(state.as_str(), "done" | "skipped" | "unrecorded"),
                _ => false,
            };
            Chan {
                id: id.into(), kind: kind.into(), a: String::new(), b: String::new(),
                item: Some(rest.into()), state: Some(state), closed, goal: None,
                title: String::new(), item_kind: Some(kind.into()),
            }
        }
        "direct" => {
            let Some((a, b)) = rest.split_once(':') else {
                return Err(not_found_channel(id));
            };
            if b.contains(':') || a >= b || a.is_empty() || b.is_empty() {
                return Err(not_found_channel(id));
            }
            let user = |id: &str| -> Result<bool> {
                Ok(tx.row("user", json!({ "id": id }))?
                    .is_some_and(|u| matches!(field_text(&u, "kind"), "human" | "agent")))
            };
            if !user(a)? || !user(b)? {
                return Err(not_found_channel(id));
            }
            Chan {
                id: id.into(), kind: kind.into(), a: a.into(), b: b.into(),
                item: None, state: None, closed: false, goal: None,
                title: String::new(), item_kind: None,
            }
        }
        _ => return Err(not_found_channel(id)),
    };
    Ok(chan)
}



/// Creates the channel's row at its first write, with the fences of 16.2.
pub(crate) fn ensure(tx: &mut Tx<'_>, chan: &Chan) -> Result<Fields> {
    if let Some(row) = tx.row("chat_channel", json!({ "id": chan.id }))? {
        return Ok(row);
    }
    let first_chat = tx
        .query("SELECT coalesce(max(number), 0) AS n FROM chat_message WHERE channel = ?1", &[&chan.id])?
        .pop()
        .and_then(|r| r["n"].as_i64())
        .unwrap_or(0);
    let item = chan.item.clone().unwrap_or_default();
    let first_entry = if matches!(chan.kind.as_str(), "sprint" | "delivery" | "issue" | "task") {
        tx.query("SELECT coalesce(max(number), 0) AS n FROM entry WHERE item = ?1", &[&item])?
            .pop()
            .and_then(|r| r["n"].as_i64())
            .unwrap_or(0)
    } else {
        0
    };
    tx.insert(
        "chat_channel",
        json!({
            "id": chan.id, "kind": chan.kind, "a": chan.a, "b": chan.b,
            "created": tx.now, "first_chat": first_chat, "first_entry": first_entry,
        }),
    )?;
    tx.row("chat_channel", json!({ "id": chan.id }))?.ok_or_else(|| internal("channel row"))
}

/// An entry of an item makes the item's channel first (16.3).
pub(crate) fn before_entry(tx: &mut Tx<'_>, item: &str) -> Result<()> {
    let Some(row) = tx.row("item", json!({ "id": item }))? else {
        return Ok(());
    };
    let kind = field_text(&row, "kind").to_owned();
    let id = match kind.as_str() {
        "issue" => format!("issue:{item}"),
        "task" => format!("task:{item}"),
        "delivery" => format!("delivery:{item}"),
        "sprint" => format!("sprint:{item}"),
        _ => return Ok(()),
    };
    let chan = channel_of(tx, &id, tx.now)?;
    ensure(tx, &chan)?;
    Ok(())
}

pub(crate) fn item_channel_of_item_kind(item: &Fields) -> Option<String> {
    let id = field_text(item, "id");
    let kind = field_text(item, "kind");
    match kind {
        "issue" | "task" | "delivery" | "sprint" => Some(format!("{kind}:{id}")),
        _ => None,
    }
}

pub(crate) fn role_label(conn: &Connection, role: &str) -> Result<String> {
    let rows = query(conn, "SELECT label FROM role WHERE name = ?1", &[&role])?;
    Ok(rows.first().map_or_else(|| role.to_owned(), |r| field_text(r, "label").to_owned()))
}

pub(crate) fn user_row(tx: &Tx<'_>, id: &str) -> Result<Option<Fields>> {
    tx.row("user", json!({ "id": id }))
}

pub(crate) fn pm_member(conn: &Connection) -> Result<String> {
    crate::people::member(conn, "pm")
}

pub(crate) fn pm_member_tx(tx: &Tx<'_>) -> Result<String> {
    crate::people::member(tx.connection(), "pm")
}

/// Who wrote a message: member, human 您, server 服务, or an unlinked agent.
pub(crate) fn author(tx: &Tx<'_>, user: Option<&str>, agent: Option<&str>, run: Option<&str>) -> Result<Author> {
    let id = match user {
        Some(u) => Some(u.to_owned()),
        None => {
            if let Some(run) = run {
                tx.query("SELECT user FROM run WHERE id = ?1", &[&run])?
                    .pop()
                    .and_then(|r| r["user"].as_str().map(str::to_owned))
            } else if let Some(agent) = agent {
                tx.query("SELECT user FROM run WHERE agent_id = ?1 ORDER BY started DESC LIMIT 1", &[&agent])?
                    .pop()
                    .and_then(|r| r["user"].as_str().map(str::to_owned))
            } else {
                None
            }
        }
    };
    if let Some(id) = id {
        if let Some(u) = user_row(tx, &id)? {
            return author_of_row(tx, &u);
        }
    }
    let word = agent.unwrap_or("unknown").to_owned();
    Ok(Author {
        kind: "agent".into(),
        id: word.clone(),
        name: format!("agent {word}"),
        role: None,
    })
}

pub(crate) fn author_of_row(tx: &Tx<'_>, u: &Fields) -> Result<Author> {
    let id = field_text(u, "id");
    match field_text(u, "kind") {
        "human" => Ok(Author { kind: "human".into(), id: "human".into(), name: "您".into(), role: None }),
        "agent" => {
            let role = field_text(u, "role").to_owned();
            let label = tx.query("SELECT label FROM role WHERE name = ?1", &[&role])?
                .pop()
                .map_or_else(|| role.clone(), |r| field_text(&r, "label").to_owned());
            Ok(Author {
                kind: "member".into(),
                id: id.to_owned(),
                name: field_text(u, "name").to_owned(),
                role: Some(Named { id: role, label }),
            })
        }
        "system" if id == "server" => {
            Ok(Author { kind: "server".into(), id: id.into(), name: "服务".into(), role: None })
        }
        _ => Ok(Author {
            kind: "agent".into(),
            id: id.to_owned(),
            name: id.to_owned(),
            role: None,
        }),
    }
}



pub(crate) fn effective_author(tx: &Tx<'_>, msg: &Fields) -> Result<Option<String>> {
    if let Some(u) = msg["user"].as_str() {
        return Ok(Some(u.to_owned()));
    }
    Ok(author(tx, None, msg["agent"].as_str(), msg["run"].as_str())?.id.into())
}

/// The name of an actor in a notice: 您, the member's name, 服务.
pub(crate) fn actor_name(tx: &Tx<'_>, id: &str) -> Result<String> {
    match user_row(tx, id)? {
        Some(u) => author_of_row(tx, &u).map(|a| a.name),
        None => Ok(id.to_owned()),
    }
}

pub fn default_head(connection: &Connection, now: i64, workflow_fault: Option<String>, roles_fault: Option<String>) -> Result<Head> {
    let one = |sql: &str| -> Result<i64> {
        Ok(query(connection, sql, &[])?
            .first()
            .and_then(|r| r.values().next().and_then(Value::as_i64))
            .unwrap_or(0))
    };
    let change = one("SELECT coalesce(max(seq), 0) AS n FROM change")?;
    let mode = query(connection, "SELECT text FROM setting WHERE name = 'mode' ORDER BY version DESC LIMIT 1", &[])?
        .first()
        .map(|r| field_text(r, "text").to_owned())
        .unwrap_or_else(|| "mirror".into());
    let workflows = crate::workflow::Workflows::of(connection)?;
    let version = query(connection, "SELECT version FROM setting WHERE name = ?1 ORDER BY version DESC LIMIT 1", &[&crate::workflow::SETTING])?
        .first()
        .and_then(|r| r["version"].as_i64())
        .unwrap_or(0);
    let _ = workflows;
    let not_pushed = one("SELECT count(*) AS n FROM item WHERE kind = 'issue' AND state = 'merge-queue'")?;
    Ok(Head {
        change,
        mode,
        read_at: now,
        workflow: version,
        workflow_fault,
        roles_fault,
        not_pushed,
        notices: Vec::new(),
    })
}

pub(crate) fn state_label(tx: &Tx<'_>, state: &str) -> Result<String> {
    let flows = crate::workflow::Workflows::of(tx.connection())?;
    Ok(flows.state(state).map_or_else(|| state.to_owned(), |s| s.label.clone()))
}



pub(crate) fn not_allowed(user: &Fields, verb: &str) -> Refusal {
    let id = field_text(user, "id");
    let role = user["role"].as_str();
    let called = match role {
        Some(role) if role != id => format!("{id} ({role})"),
        _ => id.to_owned(),
    };
    Refusal::new(Code::NotAllowed, format!("{called} may not do \"{verb}\": the PM does."))
}

pub(crate) fn bad_req(message: impl Into<String>) -> Refusal {
    bad(message)
}

pub(crate) fn not_allowed_words(words: impl Into<String>) -> Refusal {
    Refusal::new(Code::NotAllowed, words.into())
}

/// The refusal words of an admin action for a user id, for reads the server checks itself.
pub fn permission_refusal(connection: &Connection, user_id: &str, verb: &str) -> Result<Refusal> {
    let rows = query(connection, "SELECT * FROM user WHERE id = ?1", &[&user_id])?;
    let user = rows.first().cloned().unwrap_or_default();
    Ok(not_allowed(&user, verb))
}
