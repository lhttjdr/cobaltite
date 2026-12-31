//! Reading. Each reader has a connection of its own which cannot write.

use crate::rows::{Fields, query};
use crate::{Result, bad, internal};
use pm_api::{Code, Refusal};
use rusqlite::{Connection, OpenFlags, ToSql};
use serde_json::{Value, json};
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

    /// An item with the parts asked for: `sections`, `log`, `comments`, `steps`, `links`, `reviews`, `changes`.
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
                    "SELECT * FROM review WHERE step = ?1 OR step IN (SELECT id FROM item WHERE parent = ?1 AND kind = 'step') ORDER BY number"
                )?),
                "steps" => {
                    let mut steps = rows(
                        "SELECT * FROM item WHERE parent = ?1 AND kind = 'step' ORDER BY position",
                    )?;
                    steps.iter_mut().try_for_each(|s| self.complete(s))?;
                    json!(steps)
                }
                "changes" => self.changes(Some(id), None, 0)?["changes"].clone(),
                other => {
                    return Err(bad(format!(
                        "with={other} is not known. These are: sections, log, comments, steps, links, reviews, changes."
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
            Some("task") => "SELECT * FROM task WHERE item = ?1",
            Some("step") => "SELECT * FROM step WHERE item = ?1",
            _ => return Ok(()),
        };
        let mut own = query(&self.0, sql, &[&item["id"].as_str().unwrap_or_default()])?
            .pop()
            .unwrap_or_default();
        own.remove("item");
        item.extend(own);
        Ok(())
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
            WHERE seq > ?3 AND (?2 IS NULL OR user = ?2)
            AND (?1 IS NULL OR instr(items, ' ' || ?1 || ' ') > 0 OR instr(items, ' ' || ?1 || '.') > 0) ORDER BY seq LIMIT ?4";
        let mut changes = query(&self.0, sql, &[&item, &user, &since, &(MOST + 1)])?;
        let next = cut(&mut changes, "seq");
        for change in &mut changes {
            let fields = serde_json::from_str::<Value>(change["fields"].as_str().unwrap_or("[]"))
                .map_err(internal)?;
            change.insert("fields".into(), fields);
        }
        Ok(json!({ "changes": changes, "next": next }))
    }

    pub fn users(&self, role: Option<&str>) -> Result<Value> {
        Ok(
            json!({ "users": query(&self.0, "SELECT * FROM user WHERE ?1 IS NULL OR role = ?1 ORDER BY created, rowid", &[&role])? }),
        )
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
