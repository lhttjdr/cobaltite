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

/// The section in which each author says where the work stands.
pub const STANDS: &str = "Where it stands";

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
    /// Who has a task of it now.
    pub user: Option<String>,
    pub sprint: Option<String>,
    pub delivery: Option<String>,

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

    /// The zone of the machine: seconds which its clocks are ahead of UTC now.
    pub fn zone(&self) -> Result<i64> {
        self.0
            .query_row(
                "SELECT unixepoch('now', 'localtime') - unixepoch('now')",
                [],
                |r| r.get(0),
            )
            .map_err(internal)
    }

    /// What the machines have to know of the work.
    pub fn for_machines(&self) -> Result<crate::machines::Outside> {
        let words = |sql: &str| -> Result<Vec<Fields>> { query(&self.0, sql, &[]) };
        let word = |r: &Fields, n: &str| r[n].as_str().unwrap_or_default().to_owned();
        let over = words(
            "SELECT id FROM item WHERE kind = 'delivery' AND state IN ('pushed', 'given_up')",
        )?;
        let users = words(
            "SELECT i.parent AS issue, a.user FROM assignment a JOIN item i ON i.id = a.task WHERE a.until IS NULL ORDER BY a.duty DESC",
        )?;
        let mode =
            words("SELECT text FROM setting WHERE name = 'mode' ORDER BY version DESC LIMIT 1")?;
        Ok(crate::machines::Outside {
            over: over.iter().map(|r| word(r, "id").to_lowercase()).collect(),
            users: users
                .iter()
                .map(|r| (word(r, "issue"), word(r, "user")))
                .collect(),
            mirror: mode.first().is_some_and(|r| r["text"] == "mirror"),
        })
    }

    /// What was done about the machines, the last ones, the oldest of them first.
    pub fn machine_actions(&self, count: i64) -> Result<Value> {
        let sql = "SELECT * FROM (SELECT * FROM machine_action ORDER BY number DESC LIMIT ?1) ORDER BY number";
        Ok(json!(query(&self.0, sql, &[&count.clamp(1, MOST)])?))
    }

    /// Number of the last change.
    pub fn last_change(&self) -> Result<i64> {
        self.0
            .query_row("SELECT coalesce(max(seq), 0) FROM change", [], |r| r.get(0))
            .map_err(internal)
    }

    /// An item with the parts asked for: `sections`, `log`, `comments`, `tasks`, `files`, `links`, `reviews`,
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
                    "SELECT * FROM entry WHERE item = ?1 AND kind = 'comment' AND withdrawn IS NULL ORDER BY number"
                )?),
                "files" => self.files_of(id, &Default::default())?["files"].take(),
                "links" => json!(rows(
                    "SELECT kind, target, label FROM link WHERE item = ?1 ORDER BY kind, target"
                )?),
                "reviews" => json!(rows(
                    "SELECT * FROM review WHERE item = ?1 OR item IN (SELECT id FROM item WHERE parent = ?1 AND kind = 'task') ORDER BY number"
                )?),
                "tasks" => {
                    let mut tasks = rows(
                        "SELECT * FROM item WHERE parent = ?1 AND kind = 'task' ORDER BY position",
                    )?;
                    tasks.iter_mut().try_for_each(|s| self.complete(s))?;
                    json!(tasks)
                }
                "changes" => {
                    let mut found = self.changes(Some(id), None, 0)?;
                    item.insert("changes_next".into(), found["next"].take());
                    found["changes"].take()
                }
                "users" => json!(rows(
                    "SELECT a.user, a.task, a.duty, a.since, a.until, a.end_reason FROM assignment a JOIN item i ON i.id = a.task WHERE a.task = ?1 OR i.parent = ?1 ORDER BY a.number"
                )?),
                "sessions" => json!(rows(
                    "SELECT s.* FROM session s JOIN item i ON i.id = s.task WHERE s.task = ?1 OR i.parent = ?1 ORDER BY s.number"
                )?),
                "depends" => json!(rows(
                    "SELECT \"to\" AS on_item, iif(kind = 'after', 'order', 'finish') AS kind FROM issue_link WHERE \"from\" = ?1 AND kind IN ('waits_for', 'after') AND until IS NULL ORDER BY \"to\""
                )?),
                "claims" => json!(rows(
                    "SELECT pattern FROM claim WHERE issue = ?1 ORDER BY pattern"
                )?),
                "waivers" => json!(rows(
                    "SELECT * FROM waiver WHERE item = ?1 OR item IN (SELECT id FROM item WHERE parent = ?1 AND kind = 'task') ORDER BY number"
                )?),
                "notices" => {
                    let kind = item["kind"].as_str().unwrap_or_default();
                    json!(crate::surface::for_item(self.connection(), kind, &id)?)
                }
                other => {
                    return Err(bad(format!(
                        "with={other} is not known. These are: sections, log, comments, tasks, files, links, reviews, users, sessions, depends, claims, waivers, changes, notices."
                    )));
                }
            };
            item.insert((*part).to_owned(), found);
        }
        Ok(Value::Object(item))
    }

    /// Adds the fields of the issue or task.
    fn complete(&self, item: &mut Fields) -> Result<()> {
        item.remove("field_versions");
        let sql = match item["kind"].as_str() {
            Some(kind @ ("issue" | "task" | "sprint" | "delivery")) => {
                format!("SELECT * FROM {kind} WHERE item = ?1")
            }
            _ => return Ok(()),
        };
        let mut own = query(&self.0, &sql, &[&item["id"].as_str().unwrap_or_default()])?
            .pop()
            .unwrap_or_default();
        own.remove("item");
        item.extend(own);
        if item["kind"] == json!("issue") {
            item.insert("progress".into(), json!(self.progress(item)?));
        }
        Ok(())
    }

    fn progress(&self, issue: &Fields) -> Result<i64> {
        let id = issue["id"].as_str().unwrap_or_default();
        let template = query(
            &self.0,
            "SELECT text FROM template WHERE name = ?1 AND version = ?2",
            &[
                &issue["template"].as_str(),
                &issue["template_version"].as_i64(),
            ],
        )?
        .pop();
        let template = template
            .map(|t| Template::parse(t["text"].as_str().unwrap_or_default()))
            .transpose()?;
        let tasks = query(
            &self.0,
            "SELECT s.key, i.state FROM task s JOIN item i ON i.id = s.item WHERE i.parent = ?1",
            &[&id],
        )?;
        let text = |v: &Value| v.as_str().unwrap_or_default().to_owned();
        Ok(progress(
            template.as_ref(),
            issue["state"].as_str().unwrap_or_default(),
            tasks.iter().map(|s| (text(&s["key"]), text(&s["state"]))),
        ))
    }

    /// Whose token it is and what it has to do: user, run, duty, task, issue; None in the last three when it has no work.
    pub fn me(&self, user: &str, run: Option<&str>) -> Result<Value> {
        let sql = "SELECT u.id AS user, u.name, u.role, a.task, a.duty, a.since, i.parent AS issue, i.state, s.key, s.round
            FROM user u LEFT JOIN assignment a ON a.user = u.id AND a.until IS NULL LEFT JOIN item i ON i.id = a.task LEFT JOIN task s ON s.item = a.task
            WHERE u.id = ?1 ORDER BY a.number LIMIT 1";
        let mut me = query(&self.0, sql, &[&user])?
            .pop()
            .ok_or_else(|| Refusal::new(Code::NotFound, format!("There is no user {user}.")))?;
        me.insert("run".into(), json!(run));
        Ok(Value::Object(me))
    }

    /// All that a new run has to know of the work of a user (DESIGN.md, 2.3), but for what git and the disk say.
    pub fn brief(&self, user: &str, run: Option<&str>, all: bool) -> Result<Value> {
        let _moment = self.0.unchecked_transaction().map_err(internal)?;
        let mut brief = self.me(user, run)?;
        let Some(issue) = brief["issue"].as_str().map(str::to_owned) else {
            return Ok(brief);
        };
        let task = brief["task"].as_str().unwrap_or_default().to_owned();
        let rows = |sql: &str, of: &str| query(&self.0, sql, &[&of]);
        let mut item = query(&self.0, "SELECT * FROM item WHERE id = ?1", &[&issue])?
            .pop()
            .unwrap_or_default();
        self.complete(&mut item)?;
        let text = |name: &str| -> Result<Value> {
            let sql = "SELECT text, version FROM section WHERE item = ?1 AND name = ?2 ORDER BY position LIMIT 1";
            Ok(query(&self.0, sql, &[&issue, &name])?
                .pop()
                .map_or(Value::Null, Value::Object))
        };
        let last_return = "SELECT user, text, cause, fault, at FROM review WHERE verdict = 'return' AND kind = 'task' AND coalesce(fault_task, item) = ?1 ORDER BY number DESC LIMIT 1";
        let parts = [
            ("item", Value::Object(item)),
            ("brief", text("Brief")?),
            ("stands", text(STANDS)?),
            (
                "last_return",
                rows(last_return, &task)?
                    .pop()
                    .map_or(Value::Null, Value::Object),
            ),
            (
                "claims",
                json!(rows(
                    "SELECT pattern FROM claim WHERE issue = ?1 ORDER BY pattern",
                    &issue
                )?),
            ),
            (
                "links",
                json!(rows(
                    "SELECT kind, target, label FROM link WHERE item = ?1 OR item IN (SELECT id FROM item WHERE parent = ?1 AND kind = 'task') ORDER BY kind, target",
                    &issue
                )?),
            ),
            (
                "comments",
                json!(rows(
                    "SELECT * FROM entry WHERE kind = 'comment' AND file IS NULL AND withdrawn IS NULL AND user IS NOT NULL AND (item = ?1 OR item IN (SELECT id FROM item WHERE parent = ?1 AND kind = 'task')) ORDER BY number",
                    &issue
                )?),
            ),
            ("reports", self.newest_reports(&issue)?),
            ("counted", self.last_counted(&issue)?),
            (
                "log",
                json!(rows(
                    "SELECT * FROM entry WHERE kind = 'log' AND (item = ?1 OR item IN (SELECT id FROM item WHERE parent = ?1 AND kind = 'task')) ORDER BY number",
                    &issue
                )?),
            ),
        ];
        for (name, value) in parts {
            brief[name] = value;
        }
        let (notices, more) = crate::surface::relevant_conn(self.connection(), &task)?;
        brief["notices"] = json!(notices);
        brief["notices_more"] = json!(more);
        brief["notices_term"] = json!(crate::surface::term_of_issue(self.connection(), &issue)?);
        // Of the log and of the comments of the others the last ones. What the user said stands there from the first one on.
        for (name, most) in [("comments", 5), ("log", 10)] {
            let of_user = |e: &Value| name == "comments" && e["user"] == json!("human");
            let Some(entries) = brief[name].as_array_mut() else {
                continue;
            };
            let others = entries.iter().filter(|e| !of_user(e)).count();
            let mut left_out = if all { 0 } else { others.saturating_sub(most) };
            brief[format!("{name}_left_out")] = json!(left_out);
            if let Some(entries) = brief[name].as_array_mut() {
                entries.retain(|e| {
                    let out = left_out > 0 && !of_user(e);
                    left_out -= usize::from(out);
                    !out
                });
            }
        }
        Ok(brief)
    }

    /// `{items, next}` in the order of the numbers.
    pub fn items(&self, filter: &ItemFilter) -> Result<Value> {
        let sql = "SELECT * FROM item WHERE (?1 IS NULL OR kind = ?1) AND (?2 IS NULL OR state = ?2) AND (?3 IS NULL OR parent = ?3)
            AND (?4 IS NULL OR instr(lower(title), lower(?4)) > 0 OR instr(lower(coalesce(short, '')), lower(?4)) > 0)
            AND (?5 IS NULL OR (length(id), id) > (length(?5), ?5)) AND (?7 IS NULL OR EXISTS (SELECT 1 FROM assignment a JOIN item s ON s.id = a.task WHERE a.user = ?7 AND a.until IS NULL AND item.id IN (s.id, s.parent)))
            AND (?8 IS NULL OR id IN (SELECT issue FROM sprint_issue WHERE sprint = ?8))
            AND (?9 IS NULL OR id IN (SELECT \"to\" FROM issue_link WHERE \"from\" = ?9 AND kind = 'contains' AND until IS NULL)) ORDER BY length(id), id LIMIT ?6";
        let _moment = self.0.unchecked_transaction().map_err(internal)?;
        let ItemFilter {
            kind,
            state,
            parent,
            q,
            user,
            sprint,
            delivery,
            after,
        } = filter;
        let parameters: [&dyn ToSql; 9] = [
            kind,
            state,
            parent,
            q,
            after,
            &(MOST + 1),
            user,
            sprint,
            delivery,
        ];
        let mut items = query(&self.0, sql, &parameters)?;
        let next = cut(&mut items, "id");
        items.iter_mut().try_for_each(|i| self.complete(i))?;
        Ok(json!({ "items": items, "next": next }))
    }

    /// `{changes}`: the last ones, the oldest of them first.
    pub fn last_changes(
        &self,
        item: Option<&str>,
        user: Option<&str>,
        count: i64,
    ) -> Result<Value> {
        let user = user
            .map(|u| crate::people::member(&self.0, u))
            .transpose()?;
        let user = user.as_deref();
        let sql = "SELECT * FROM (SELECT seq, at, user, run, for_user, item, verb, reason, fields, answer FROM change
            WHERE fields <> '[]' AND (?2 IS NULL OR user = ?2)
            AND (?1 IS NULL OR instr(items, ' ' || ?1 || ' ') > 0 OR instr(items, ' ' || ?1 || '-') > 0 OR instr(items, ' ' || ?1 || '.') > 0) ORDER BY seq DESC LIMIT ?3) ORDER BY seq";
        let mut changes = query(&self.0, sql, &[&item, &user, &count.clamp(1, MOST)])?;
        changes.iter_mut().try_for_each(with_fields)?;
        for row in &mut changes {
            told_from_of(row);
        }
        Ok(json!({ "changes": changes }))
    }

    /// `{changes, next}`, oldest first. Those of an issue are also those of its tasks.
    pub fn changes(&self, item: Option<&str>, user: Option<&str>, since: i64) -> Result<Value> {
        let user = user
            .map(|u| crate::people::member(&self.0, u))
            .transpose()?;
        let user = user.as_deref();
        let sql = "SELECT seq, at, user, run, for_user, item, verb, reason, fields, answer FROM change
            WHERE fields <> '[]' AND seq > ?3 AND (?2 IS NULL OR user = ?2)
            AND (?1 IS NULL OR instr(items, ' ' || ?1 || ' ') > 0 OR instr(items, ' ' || ?1 || '-') > 0 OR instr(items, ' ' || ?1 || '.') > 0) ORDER BY seq LIMIT ?4";
        let mut changes = query(&self.0, sql, &[&item, &user, &since, &(MOST + 1)])?;
        let next = cut(&mut changes, "seq");
        changes.iter_mut().try_for_each(with_fields)?;
        for row in &mut changes {
            told_from_of(row);
        }
        Ok(json!({ "changes": changes, "next": next }))
    }

    /// The users with what each has to do: `state` is `free`, `working`, `waiting` (its task is reviewed) or `retired`.
    /// `seen`: the last calls of the runs; `agents`: what the disk tells of the agents.
    pub fn team(
        &self,
        role: Option<&str>,
        seen: &HashMap<String, i64>,
        agents: &Agents,
        now: i64,
    ) -> Result<Value> {
        let sql = "SELECT u.id, u.kind, u.name, u.role, u.good_at, u.active, u.version, u.created, u.retired, u.retire_reason, a.task, a.duty, a.since, i.state AS task_state,
                r.id AS run, r.agent_id, r.started AS run_started, CASE WHEN r.id IS NULL THEN 0 ELSE coalesce((SELECT max(at) FROM change WHERE run = r.id), 0) END AS changed,
                CASE WHEN a.task IS NULL THEN NULL ELSE (SELECT max(at) FROM change WHERE instr(items, ' ' || a.task || ' ') > 0) END AS task_changed,
                (SELECT max(until) FROM assignment WHERE user = u.id) AS free_since
            FROM user u LEFT JOIN assignment a ON a.user = u.id AND a.until IS NULL LEFT JOIN item i ON i.id = a.task
            LEFT JOIN run r ON r.user = u.id AND r.ended IS NULL
            WHERE u.kind <> 'old' AND (?1 IS NULL OR u.role = ?1) ORDER BY u.created, u.rowid, a.number";
        let mut users = query(&self.0, sql, &[&role])?;
        let roles = crate::permissions::Roles::of(&self.0).unwrap_or_default(); // `wake` tells of a fault
        for user in &mut users {
            let number = |user: &Fields, name: &str| user[name].as_i64().unwrap_or(0);
            let text =
                |user: &Fields, name: &str| user[name].as_str().unwrap_or_default().to_owned();
            let heard = seen
                .get(&text(user, "run"))
                .copied()
                .unwrap_or(0)
                .max(number(user, "changed"));
            let (task_state, duty) = (text(user, "task_state"), text(user, "duty"));
            let state = match (
                user["active"] == json!(1),
                task_state.as_str(),
                duty.as_str(),
            ) {
                (false, ..) => "retired",
                (_, "", _) => "free",
                (_, "review", "author") => "waiting",
                _ => "working",
            };
            let good: Value = serde_json::from_str(&text(user, "good_at")).unwrap_or_default();
            user.insert("good_at".into(), good);
            let role = roles.role.get(&text(user, "role"));
            let label = role.map(|r| r.label.clone());
            // `pm`: what the one member of a role is called in commands.
            let called = role
                .filter(|r| r.single && user["active"] == json!(1))
                .map(|r| r.short.clone());
            user.insert("called".into(), json!(called));
            user.insert("role_label".into(), json!(label));
            let role_name = text(user, "role");
            let agent = role.map(|r| r.agent.clone().unwrap_or_else(|| role_name.clone()));
            user.insert("role_agent".into(), json!(agent));
            user.insert("role_builtin".into(), json!(role.is_some_and(|r| r.builtin)));
            let linked = !user["agent_id"].is_null();
            let agent = if linked {
                agents.find(&text(user, "agent_id"))
            } else {
                None
            };
            let since = number(user, "since")
                .max(number(user, "task_changed"))
                .max(number(user, "run_started"));
            let sign = if state == "working" {
                sign(&task_state, &duty, linked, agent, since, heard, now)
            } else {
                None
            };
            let last = heard
                .max(number(user, "run_started"))
                .max(agent.map_or(0, |a| a.last_write));
            user.insert("state".into(), json!(state));
            // Can it be given a task? Whoever is not bound to one, always.
            let many = roles.many(&text(user, "role"));
            let free =
                user["kind"] == json!("agent") && (state == "free" || many && state != "retired");
            user.insert("free".into(), json!(free));
            user.insert("sign".into(), json!(sign.map(|s| s.name())));
            user.insert("last_activity".into(), json!((last > 0).then_some(last)));
            user.insert("agent_finished".into(), json!(agent.map(|a| a.finished)));
            for name in ["changed", "task_changed", "run_started"] {
                user.remove(name);
            }
        }
        Ok(json!({ "users": users }))
    }

    /// The open run of a user, whose agent can be asked to go on.
    pub fn open_run(&self, user: &str) -> Result<Value> {
        let user = &*crate::people::member(&self.0, user)?;
        let sql = "SELECT r.id AS run, r.user, r.agent_id, r.started, a.task FROM run r LEFT JOIN assignment a ON a.user = r.user AND a.until IS NULL WHERE r.user = ?1 AND r.ended IS NULL";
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

/// The rows of a change as JSON, without the hashes of tokens.
fn with_fields(change: &mut Fields) -> Result<()> {
    let mut fields: Value =
        serde_json::from_str(change["fields"].as_str().unwrap_or("[]")).map_err(internal)?;
    fields
        .as_array_mut()
        .into_iter()
        .flatten()
        .for_each(without_hash);
    change.insert("fields".into(), fields);
    Ok(())
}

/// A change which quoted the user's words from a chat message carries `told_from` (DESIGN.md, 16.7).
fn told_from_of(change: &mut Fields) {
    let answer: Value = serde_json::from_str(change["answer"].as_str().unwrap_or("{}")).unwrap_or_default();
    change.remove("answer");
    if let Some(key) = answer["told_from"].as_str() {
        change.insert("told_from".into(), json!(key));
    }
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
