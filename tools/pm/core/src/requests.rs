//! What each request does. The rules of the steps (DESIGN.md, 4) are not here yet.

use crate::rows::{Fields, Tx, field_versions};
use crate::{Result, bad, names};
use pm_api::{Actor, Code, NewRole, NewTask, NewUser, Refusal, Request, SetFields};
use serde_json::{Map, Value, json};
use std::collections::HashSet;

/// What the answer and the row of history say.
#[derive(Default)]
pub(crate) struct Done {
    pub id: String,
    pub version: Option<i64>,
    pub number: Option<i64>,
    pub item: Option<String>,
    pub reason: Option<String>,
}

pub(crate) fn apply(tx: &mut Tx<'_>, who: &Actor, request: &Request) -> Result<Done> {
    match request {
        Request::NewRole(role) => new_role(tx, role),
        Request::NewUser(user) => new_user(tx, user),
        Request::NewTask(task) => new_task(tx, task),
        Request::SetFields { item, set } => set_fields(tx, item, set),
        Request::WriteSection { item, name, write } => {
            write_section(tx, item, name, write.version, &write.text)
        }
        Request::AppendSection { item, name, append } => {
            append_section(tx, item, name, &append.text)
        }
        Request::Log { item, text } => entry(tx, who, item, "log", &text.text),
        Request::Comment { item, text } => entry(tx, who, item, "comment", &text.text),
        Request::AddLink { item, link } => {
            the_item(tx, item)?;
            not_empty("target", &link.target)?;
            let key = json!({ "item": item, "kind": link.kind.name(), "target": link.target });
            if tx.row("link", key.clone())?.is_some() {
                tx.update("link", key, json!({ "label": link.label }))?;
            } else {
                tx.insert("link", json!({ "item": item, "kind": link.kind.name(), "target": link.target, "label": link.label }))?;
            }
            Ok(of_item(item, None))
        }
        Request::RemoveLink { item, link } => {
            the_item(tx, item)?;
            let key = json!({ "item": item, "kind": link.kind.name(), "target": link.target });
            if tx.row("link", key.clone())?.is_none() {
                return Err(Refusal::new(
                    Code::NotFound,
                    format!("{item} has no link {} {}.", link.kind.name(), link.target),
                ));
            }
            tx.delete("link", key)?;
            Ok(of_item(item, None))
        }
    }
}

fn of_item(item: &str, version: Option<i64>) -> Done {
    Done {
        id: item.into(),
        item: Some(item.into()),
        version,
        ..Done::default()
    }
}

fn not_empty(field: &str, value: &str) -> Result<()> {
    if value.trim().is_empty() {
        Err(bad(format!("{field} is empty.")))
    } else {
        Ok(())
    }
}

fn the_item(tx: &Tx<'_>, id: &str) -> Result<Fields> {
    tx.row("item", json!({ "id": id }))?
        .ok_or_else(|| Refusal::new(Code::NotFound, format!("There is no {id}.")))
}

fn new_role(tx: &mut Tx<'_>, role: &NewRole) -> Result<Done> {
    for (field, value) in [
        ("name", &role.name),
        ("label", &role.label),
        ("short", &role.short),
    ] {
        not_empty(field, value)?;
    }
    if !role
        .short
        .bytes()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
    {
        return Err(bad(
            "short has only small letters and digits: it begins the ids of users.",
        ));
    }
    let taken = tx.query(
        "SELECT name FROM role WHERE name = ?1 OR short = ?2 OR label = ?3",
        &[&role.name, &role.short, &role.label],
    )?;
    if let Some(other) = taken.first() {
        return Err(bad(format!(
            "The role {} has this name, label or short name already.",
            other["name"].as_str().unwrap_or("")
        )));
    }
    tx.insert("role", json!({ "name": role.name, "label": role.label, "short": role.short, "single": role.single, "permission_set": role.permission_set }))?;
    Ok(Done {
        id: role.name.clone(),
        ..Done::default()
    })
}

fn new_user(tx: &mut Tx<'_>, user: &NewUser) -> Result<Done> {
    let role = tx
        .row("role", json!({ "name": user.role }))?
        .ok_or_else(|| Refusal::new(Code::NotFound, format!("There is no role {}.", user.role)))?;
    let (short, label) = (
        role["short"].as_str().unwrap_or_default(),
        role["label"].as_str().unwrap_or_default(),
    );
    let free =
        |tx: &Tx<'_>, id: &str| Ok::<_, Refusal>(tx.row("user", json!({ "id": id }))?.is_none());
    let (id, name) = if role["single"] == json!(1) {
        if !free(tx, short)? {
            return Err(bad(format!(
                "The role {} has one worker only, {short}.",
                user.role
            )));
        }
        (short.to_owned(), label.to_owned())
    } else {
        // Nobody is ever deleted, so the first free letter was never given to another.
        let mut number = 0;
        while !free(tx, &format!("{short}-{}", names::letters(number)))? {
            number += 1;
        }
        (
            format!("{short}-{}", names::letters(number)),
            format!("{label}{}", names::sign(number)),
        )
    };
    tx.insert(
        "user",
        json!({ "id": id, "kind": "agent", "name": name, "role": user.role, "created": tx.now }),
    )?;
    Ok(Done {
        id,
        ..Done::default()
    })
}

fn new_task(tx: &mut Tx<'_>, task: &NewTask) -> Result<Done> {
    not_empty("title", &task.title)?;
    if let Some(parent) = &task.parent {
        the_item(tx, parent)?;
    }
    let mut keys = HashSet::new();
    for step in &task.steps {
        not_empty("key of a step", &step.key)?;
        not_empty("title of a step", &step.title)?;
        if !keys.insert(&step.key) {
            return Err(bad(format!("Two steps are called {}.", step.key)));
        }
    }
    let first = |rows: Vec<Fields>| rows.first().and_then(|r| r["n"].as_i64()).unwrap_or(1);
    let number = first(tx.query("SELECT coalesce(max(CAST(substr(id, 2) AS INTEGER)), 0) + 1 AS n FROM item WHERE kind = 'task'", &[])?);
    let position = first(tx.query(
        "SELECT coalesce(max(position), 0) + 1 AS n FROM item WHERE parent IS ?1",
        &[&task.parent],
    )?);
    let id = format!("T{number:04}");
    tx.insert("item", json!({ "id": id, "kind": "task", "parent": task.parent, "position": position, "title": task.title, "short": task.short, "state": "todo" }))?;
    tx.insert("task", json!({ "item": id }))?;
    for (n, step) in (1..).zip(&task.steps) {
        let step_id = format!("{id}.{n}");
        tx.insert("item", json!({ "id": step_id, "kind": "step", "parent": id, "position": n, "title": step.title, "state": "todo" }))?;
        tx.insert("step", json!({ "item": step_id, "key": step.key }))?;
    }
    if let Some(brief) = task.brief.as_deref().filter(|b| !b.is_empty()) {
        write_section(tx, &id, "Brief", None, brief)?;
    }
    Ok(of_item(&id, Some(1)))
}

enum Form {
    /// Never empty.
    Title,
    Text,
    Hours,
    YesNo,
    OneOf(&'static [&'static str]),
}

const OF_ALL: [(&str, Form); 2] = [("title", Form::Title), ("short", Form::Text)];
/// The other fields of a task are set by requests of their own, with their rules.
const OF_TASKS: [(&str, Form); 10] = [
    ("role_wanted", Form::Text),
    ("priority", Form::OneOf(&["high", "medium", "low"])),
    ("small", Form::YesNo),
    ("size", Form::OneOf(&["XS", "S", "M", "L", "XL"])),
    ("estimate_raw_h", Form::Hours),
    ("estimate_h", Form::Hours),
    ("estimate_low_h", Form::Hours),
    ("estimate_high_h", Form::Hours),
    ("worktree", Form::Text),
    ("branch", Form::Text),
];

fn set_fields(tx: &mut Tx<'_>, id: &str, set: &SetFields) -> Result<Done> {
    let item = the_item(tx, id)?;
    let own: &[(&str, Form)] = if item["kind"] == json!("task") {
        &OF_TASKS
    } else {
        &[]
    };
    let mut new = Map::new();
    for (name, value) in &set.fields {
        let Some((_, form)) = OF_ALL.iter().chain(own).find(|(n, _)| n == name) else {
            let known: Vec<_> = OF_ALL.iter().chain(own).map(|(n, _)| *n).collect();
            return Err(bad(format!(
                "{name} of {id} cannot be set here. These can: {}.",
                known.join(", ")
            )));
        };
        let wanted = match (form, value) {
            (Form::Title, Value::String(s)) if !s.trim().is_empty() => None,
            (Form::Title, _) => Some("a text which is not empty".to_owned()),
            (Form::YesNo, Value::Bool(_)) => None,
            (Form::YesNo, _) => Some("true or false".to_owned()),
            (_, Value::Null) | (Form::Text, Value::String(_)) => None,
            (Form::Text, _) => Some("a text or null".to_owned()),
            (Form::Hours, v) => v
                .as_f64()
                .is_none_or(|h| h < 0.0)
                .then(|| "hours, 0 or more, or null".to_owned()),
            (Form::OneOf(words), v) => (!words.iter().any(|w| v == w))
                .then(|| format!("one of {}, or null", words.join(", "))),
        };
        if let Some(wanted) = wanted {
            return Err(bad(format!("{name} is {wanted}, not {value}.")));
        }
        new.insert(name.clone(), value.clone());
    }
    if new.is_empty() {
        return Err(bad("No field is named."));
    }
    let have = item["version"].as_i64().unwrap_or(0);
    let Some(read) = set.version else {
        return Err(Refusal::new(
            Code::VersionMissing,
            format!("{id} has version {have}: read it, then give the version which you read."),
        ));
    };
    if read > have {
        return Err(bad(format!(
            "{id} has version {have}, there is no {read} yet."
        )));
    }
    let versions = field_versions(&item)?;
    for name in new.keys() {
        let last = |n: usize| versions.get(name).and_then(|v| v[n].as_i64()).unwrap_or(0);
        if last(0) > read {
            let now = match tx.row("task", json!({ "item": id }))? {
                Some(task) if !item.contains_key(name) => task[name].clone(),
                _ => item[name].clone(),
            };
            return Err(conflict(
                tx,
                name,
                id,
                last(1),
                have,
                read,
                json!({ "version": have, name: now }),
            )?);
        }
    }
    tx.set_item(id, Value::Object(new))?;
    let version = the_item(tx, id)?["version"].as_i64();
    Ok(Done {
        reason: set.why.clone(),
        ..of_item(id, version)
    })
}

/// `Result of T1213 was changed by runtime-a at 14:50 (version 7, yours 6).`
fn conflict(
    tx: &Tx<'_>,
    what: &str,
    id: &str,
    change: i64,
    have: i64,
    read: i64,
    current: Value,
) -> Result<Refusal> {
    let row = tx.query("SELECT user, strftime('%H:%M', at, 'unixepoch', 'localtime') AS at FROM change WHERE seq = ?1", &[&change])?.pop();
    let by = row
        .map(|r| {
            format!(
                " by {} at {}",
                r["user"].as_str().unwrap_or(""),
                r["at"].as_str().unwrap_or("")
            )
        })
        .unwrap_or_default();
    let message = format!("{what} of {id} was changed{by} (version {have}, yours {read}).");
    Ok(Refusal {
        current: Some(current),
        ..Refusal::new(Code::VersionConflict, message)
    })
}

/// An old task can have a name twice: the first one is meant.
fn the_section(tx: &Tx<'_>, item: &str, name: &str) -> Result<Option<Fields>> {
    Ok(tx
        .query(
            "SELECT * FROM section WHERE item = ?1 AND name = ?2 ORDER BY position LIMIT 1",
            &[&item, &name],
        )?
        .pop())
}

fn write_section(
    tx: &mut Tx<'_>,
    item: &str,
    name: &str,
    read: Option<i64>,
    text: &str,
) -> Result<Done> {
    the_item(tx, item)?;
    not_empty("The name of the text", name)?;
    let Some(section) = the_section(tx, item, name)? else {
        if let Some(read) = read.filter(|v| *v != 0) {
            return Err(bad(format!(
                "{item} has no text {name} yet, and so no version {read}: leave the version out."
            )));
        }
        return put_section(tx, item, name, None, text);
    };
    let have = section["version"].as_i64().unwrap_or(0);
    match read {
        None if section["text"] != json!("") => Err(Refusal::new(
            Code::VersionMissing,
            format!(
                "{name} of {item} exists (version {have}): read it, then give version {have}, or add to its end."
            ),
        )),
        Some(read) if read != have => {
            let change = section["changed"].as_i64().unwrap_or(0);
            Err(conflict(
                tx,
                name,
                item,
                change,
                have,
                read,
                json!({ "version": have, "text": section["text"] }),
            )?)
        }
        _ => put_section(tx, item, name, Some(&section), text),
    }
}

fn append_section(tx: &mut Tx<'_>, item: &str, name: &str, text: &str) -> Result<Done> {
    the_item(tx, item)?;
    not_empty("The name of the text", name)?;
    not_empty("text", text)?;
    let section = the_section(tx, item, name)?;
    let before = section
        .as_ref()
        .and_then(|s| s["text"].as_str())
        .unwrap_or("");
    let between = if before.is_empty() || before.ends_with('\n') {
        ""
    } else {
        "\n"
    };
    let whole = format!("{before}{between}{text}");
    put_section(tx, item, name, section.as_ref(), &whole)
}

fn put_section(
    tx: &mut Tx<'_>,
    item: &str,
    name: &str,
    section: Option<&Fields>,
    text: &str,
) -> Result<Done> {
    let Some(section) = section else {
        let position = tx.query(
            "SELECT coalesce(max(position), 0) + 1 AS n FROM section WHERE item = ?1",
            &[&item],
        )?[0]["n"]
            .clone();
        tx.insert("section", json!({ "item": item, "name": name, "position": position, "text": text, "changed": tx.seq }))?;
        return Ok(of_item(item, Some(1)));
    };
    let mut version = section["version"].as_i64().unwrap_or(0);
    if section["text"] != json!(text) {
        version += 1;
        tx.update(
            "section",
            json!({ "item": item, "position": section["position"] }),
            json!({ "text": text, "version": version, "changed": tx.seq }),
        )?;
    }
    Ok(of_item(item, Some(version)))
}

fn entry(tx: &mut Tx<'_>, who: &Actor, item: &str, kind: &str, text: &str) -> Result<Done> {
    the_item(tx, item)?;
    not_empty("text", text)?;
    let number = tx.next_number("entry")?;
    tx.insert("entry", json!({ "number": number, "item": item, "at": tx.now, "user": who.user, "run": who.run, "kind": kind, "text": text }))?;
    Ok(Done {
        number: Some(number),
        ..of_item(item, None)
    })
}
