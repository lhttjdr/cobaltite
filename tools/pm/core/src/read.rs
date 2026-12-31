//! Reading. Each reader has a connection of its own which cannot write.

use crate::rows::{Fields, query};
use crate::templates::{Template, progress};
use crate::{Agents, Result, bad, internal, sign};
use pm_api::{Code, Refusal};
use rusqlite::{Connection, OpenFlags, ToSql};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::path::Path;
use std::time::Duration;

/// The most rows of one answer; `next` says where the rest begins.
const MOST: i64 = 200;

pub struct Reader(Connection);

#[derive(Clone, Debug, Default)]
pub struct ItemFilter {
    pub kind: Option<String>,
    pub state: Option<String>,
    pub parent: Option<String>,
    /// Words in the title.
    pub q: Option<String>,
    /// The `next` of the answer before.
    pub after: Option<String>,
}

impl Reader {
    pub fn open(path: &Path) -> Result<Reader> {
        let connection = Connection::open_with_flags(
            path,
            OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )
        .map_err(internal)?;
        connection
            .busy_timeout(Duration::from_secs(10))
            .map_err(internal)?;
        Ok(Reader(connection))
    }

    pub fn connection(&self) -> &Connection {
        &self.0
    }

    /// Number of the last change.
    pub fn last_change(&self) -> Result<i64> {
        self.0
            .query_row("SELECT coalesce(max(seq), 0) FROM change", [], |r| r.get(0))
            .map_err(internal)
    }

    /// An item with the parts asked for: `sections`, `log`, `comments`, `steps`, `links`, `reviews`,
    /// `users`, `sessions`, `depends`, `claims`, `waivers`, `changes`.
    pub fn item(&self, id: &str, with: &[&str]) -> Result<Value> {
        // One moment for all parts, also while others write.
        let _moment = self.0.unchecked_transaction().map_err(internal)?;
        let mut item = query(&self.0, "SELECT * FROM item WHERE id = ?1", &[&id])?
            .pop()
            .ok_or_else(|| Refusal::new(Code::NotFound, format!("There is no {id}.")))?;
        self.complete(&mut item)?;
        for part in with {
            let rows = |sql: &str| query(&self.0, sql, &[&id]);
            let found = match *part {
                "sections" => json!(rows(
                    "SELECT name, position, text, version FROM section WHERE item = ?1 ORDER BY position"
                )?),
                "log" => json!(rows(
                    "SELECT number, at, user, run, text FROM entry WHERE item = ?1 AND kind = 'log' ORDER BY number"
                )?),
                "comments" => json!(rows(
                    "SELECT * FROM entry WHERE item = ?1 AND kind = 'comment' ORDER BY number"
                )?),
                "links" => json!(rows(
                    "SELECT kind, target, label FROM link WHERE item = ?1 ORDER BY kind, target"
                )?),
                "reviews" => json!(rows(
                    "SELECT * FROM review WHERE item = ?1 OR item IN (SELECT id FROM item WHERE parent = ?1 AND kind = 'step') ORDER BY number"
                )?),
                "steps" => {
                    let mut steps = rows(
                        "SELECT * FROM item WHERE parent = ?1 AND kind = 'step' ORDER BY position",
                    )?;
                    steps.iter_mut().try_for_each(|s| self.complete(s))?;
                    json!(steps)
                }
                "changes" => {
                    let mut found = self.changes(Some(id), None, 0)?;
                    item.insert("changes_next".into(), found["next"].take());
                    found["changes"].take()
                }
                "users" => json!(rows(
                    "SELECT a.user, a.step, a.duty, a.since, a.until, a.end_reason FROM assignment a JOIN item i ON i.id = a.step WHERE a.step = ?1 OR i.parent = ?1 ORDER BY a.number"
                )?),
                "sessions" => json!(rows(
                    "SELECT s.* FROM session s JOIN item i ON i.id = s.step WHERE s.step = ?1 OR i.parent = ?1 ORDER BY s.number"
                )?),
                "depends" => json!(rows(
                    "SELECT on_item, kind FROM depends WHERE item = ?1 ORDER BY on_item"
                )?),
                "claims" => json!(rows(
                    "SELECT pattern FROM claim WHERE task = ?1 ORDER BY pattern"
                )?),
                "waivers" => json!(rows(
                    "SELECT * FROM waiver WHERE item = ?1 OR item IN (SELECT id FROM item WHERE parent = ?1 AND kind = 'step') ORDER BY number"
                )?),
                other => {
                    return Err(bad(format!(
                        "with={other} is not known. These are: sections, log, comments, steps, links, reviews, users, sessions, depends, claims, waivers, changes."
                    )));
                }
            };
            item.insert((*part).to_owned(), found);
        }
        Ok(Value::Object(item))
    }

    /// Adds the fields of the task or step.
    fn complete(&self, item: &mut Fields) -> Result<()> {
        item.remove("field_versions");
        let sql = match item["kind"].as_str() {
            Some(kind @ ("task" | "step" | "sprint" | "delivery")) => {
                format!("SELECT * FROM {kind} WHERE item = ?1")
            }
            _ => return Ok(()),
        };
        let mut own = query(&self.0, &sql, &[&item["id"].as_str().unwrap_or_default()])?
            .pop()
            .unwrap_or_default();
        own.remove("item");
        item.extend(own);
        if item["kind"] == json!("task") {
            item.insert("progress".into(), json!(self.progress(item)?));
        }
        Ok(())
    }

    fn progress(&self, task: &Fields) -> Result<i64> {
        let id = task["id"].as_str().unwrap_or_default();
        let template = query(
            &self.0,
            "SELECT text FROM template WHERE name = ?1 AND version = ?2",
            &[
                &task["template"].as_str(),
                &task["template_version"].as_i64(),
            ],
        )?
        .pop();
        let template = template
            .map(|t| Template::parse(t["text"].as_str().unwrap_or_default()))
            .transpose()?;
        let steps = query(
            &self.0,
            "SELECT s.key, i.state FROM step s JOIN item i ON i.id = s.item WHERE i.parent = ?1",
            &[&id],
        )?;
        let text = |v: &Value| v.as_str().unwrap_or_default().to_owned();
        Ok(progress(
            template.as_ref(),
            task["state"].as_str().unwrap_or_default(),
            steps.iter().map(|s| (text(&s["key"]), text(&s["state"]))),
        ))
    }

    /// `{items, next}` in the order of the numbers.
    pub fn items(&self, filter: &ItemFilter) -> Result<Value> {
        let sql = "SELECT * FROM item WHERE (?1 IS NULL OR kind = ?1) AND (?2 IS NULL OR state = ?2) AND (?3 IS NULL OR parent = ?3)
            AND (?4 IS NULL OR instr(lower(title), lower(?4)) > 0 OR instr(lower(coalesce(short, '')), lower(?4)) > 0)
            AND (?5 IS NULL OR (length(id), id) > (length(?5), ?5)) ORDER BY length(id), id LIMIT ?6";
        let _moment = self.0.unchecked_transaction().map_err(internal)?;
        let ItemFilter {
            kind,
            state,
            parent,
            q,
            after,
        } = filter;
        let parameters: [&dyn ToSql; 6] = [kind, state, parent, q, after, &(MOST + 1)];
        let mut items = query(&self.0, sql, &parameters)?;
        let next = cut(&mut items, "id");
        items.iter_mut().try_for_each(|i| self.complete(i))?;
        Ok(json!({ "items": items, "next": next }))
    }

    /// `{changes, next}`, oldest first. Those of a task are also those of its steps.
    pub fn changes(&self, item: Option<&str>, user: Option<&str>, since: i64) -> Result<Value> {
        let sql = "SELECT seq, at, user, run, for_user, item, verb, reason, fields FROM change
            WHERE fields <> '[]' AND seq > ?3 AND (?2 IS NULL OR user = ?2)
            AND (?1 IS NULL OR instr(items, ' ' || ?1 || ' ') > 0 OR instr(items, ' ' || ?1 || '.') > 0) ORDER BY seq LIMIT ?4";
        let mut changes = query(&self.0, sql, &[&item, &user, &since, &(MOST + 1)])?;
        let next = cut(&mut changes, "seq");
        for change in &mut changes {
            let mut fields: Value = serde_json::from_str(change["fields"].as_str().unwrap_or("[]"))
                .map_err(internal)?;
            fields
                .as_array_mut()
                .into_iter()
                .flatten()
                .for_each(without_hash);
            change.insert("fields".into(), fields);
        }
        Ok(json!({ "changes": changes, "next": next }))
    }

    /// The users with what each has to do: `state` is `free`, `working`, `waiting` (its step is reviewed) or `retired`.
    /// `seen`: the last calls of the runs; `agents`: what the disk tells of the agents.
    pub fn team(
        &self,
        role: Option<&str>,
        seen: &HashMap<String, i64>,
        agents: &Agents,
        now: i64,
    ) -> Result<Value> {
        let sql = "SELECT u.id, u.kind, u.name, u.role, u.active, u.created, u.retired, u.retire_reason, a.step, a.duty, a.since, i.state AS step_state,
                r.id AS run, r.agent_id, r.started AS run_started, coalesce((SELECT max(at) FROM change WHERE run = r.id), 0) AS changed,
                (SELECT max(at) FROM change WHERE instr(items, ' ' || a.step || ' ') > 0) AS step_changed,
                (SELECT max(until) FROM assignment WHERE user = u.id) AS free_since
            FROM user u LEFT JOIN assignment a ON a.user = u.id AND a.until IS NULL LEFT JOIN item i ON i.id = a.step
            LEFT JOIN run r ON r.user = u.id AND r.ended IS NULL
            WHERE ?1 IS NULL OR u.role = ?1 ORDER BY u.created, u.rowid, a.number";
        let mut users = query(&self.0, sql, &[&role])?;
        for user in &mut users {
            let number = |user: &Fields, name: &str| user[name].as_i64().unwrap_or(0);
            let text =
                |user: &Fields, name: &str| user[name].as_str().unwrap_or_default().to_owned();
            let heard = seen
                .get(&text(user, "run"))
                .copied()
                .unwrap_or(0)
                .max(number(user, "changed"));
            let (step_state, duty) = (text(user, "step_state"), text(user, "duty"));
            let state = match (
                user["active"] == json!(1),
                step_state.as_str(),
                duty.as_str(),
            ) {
                (false, ..) => "retired",
                (_, "", _) => "free",
                (_, "review", "author") => "waiting",
                _ => "working",
            };
            let linked = !user["agent_id"].is_null();
            let agent = if linked {
                agents.find(&text(user, "agent_id"))
            } else {
                None
            };
            let since = number(user, "since")
                .max(number(user, "step_changed"))
                .max(number(user, "run_started"));
            let sign = if state == "working" {
                sign(&step_state, &duty, linked, agent, since, heard, now)
            } else {
                None
            };
            let last = heard
                .max(number(user, "run_started"))
                .max(agent.map_or(0, |a| a.last_write));
            user.insert("state".into(), json!(state));
            user.insert("sign".into(), json!(sign.map(|s| s.name())));
            user.insert("last_activity".into(), json!((last > 0).then_some(last)));
            user.insert("agent_finished".into(), json!(agent.map(|a| a.finished)));
            for name in ["changed", "step_changed", "run_started"] {
                user.remove(name);
            }
        }
        Ok(json!({ "users": users }))
    }

    /// The open run of a user, whose agent can be asked to go on.
    pub fn open_run(&self, user: &str) -> Result<Value> {
        let sql = "SELECT r.id AS run, r.user, r.agent_id, r.started, a.step FROM run r LEFT JOIN assignment a ON a.user = r.user AND a.until IS NULL WHERE r.user = ?1 AND r.ended IS NULL";
        let run = query(&self.0, sql, &[&user])?.into_iter().next();
        run.map(Value::Object).ok_or_else(|| {
            Refusal::new(
                Code::NotFound,
                format!("{user} has no open run: dispatch it."),
            )
        })
    }

    pub fn roles(&self) -> Result<Value> {
        Ok(json!({ "roles": query(&self.0, "SELECT * FROM role ORDER BY name", &[])? }))
    }
}

fn cut(rows: &mut Vec<Fields>, key: &str) -> Option<Value> {
    if rows.len() as i64 <= MOST {
        return None;
    }
    rows.truncate(MOST as usize);
    rows.last().map(|r| r[key].clone())
}

/// The hash of a token is nobody's business.
fn without_hash(row: &mut Value) {
    if row["table"] == json!("run") {
        for part in ["before", "after"] {
            if let Some(fields) = row[part].as_object_mut() {
                fields.remove("token_hash");
            }
        }
    }
}
