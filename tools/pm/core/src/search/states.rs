//! The states of issues and tasks in an answer of the search: those which the board shows, worked out in the same place.

use crate::board::{Around, Desk};
use crate::names::owner_of;
use crate::{Reader, Result};
use serde_json::{Value, json};
use std::collections::{BTreeSet, HashMap};

/// Wherever an answer names an issue or a task with its state, that of now is put in.
pub fn as_on_the_board(reader: &Reader, around: &Around<'_>, answer: &mut Value) -> Result<()> {
    let is_page = answer.get("groups").is_none();
    let mut named: Vec<&mut Value> = Vec::new();
    let list = answer.get_mut(if is_page { "issues" } else { "groups" });
    for one in list.and_then(Value::as_array_mut).into_iter().flatten() {
        if is_page {
            named.push(one);
        } else {
            let hits = one.get_mut("hits").and_then(Value::as_array_mut);
            named.extend(
                hits.into_iter()
                    .flatten()
                    .filter(|h| h["state"].is_string()),
            );
        }
    }
    let id = |v: &Value| v["id"].as_str().unwrap_or_default().to_owned();
    let ids: BTreeSet<String> = named.iter().map(|v| owner_of(&id(v)).to_owned()).collect();
    if ids.is_empty() {
        return Ok(());
    }
    let desk = Desk::new(reader, around)?;
    let (deliveries, issues): (Vec<&str>, Vec<&str>) = ids
        .iter()
        .map(String::as_str)
        .partition(|i| i.starts_with('B'));
    let list = json!(issues).to_string();
    let mut all = desk.issues("i.id IN (SELECT value FROM json_each(?1))", &[&list])?;
    if !deliveries.is_empty() {
        all.extend(desk.deliveries(Some(&deliveries), 0)?);
    }
    let mut states = HashMap::new();
    for whole in &all {
        for task in &whole.tasks {
            states.insert(task.id.as_str(), (task.state.as_str(), task.category));
        }
        states.insert(whole.id.as_str(), (whole.state.as_str(), whole.category));
    }
    for one in named {
        if let Some((state, category)) = states.get(id(one).as_str()) {
            one["state"] = json!(state);
            one["category"] = json!(category);
        }
    }
    Ok(())
}
