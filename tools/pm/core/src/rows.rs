//! Rows as JSON, and the transaction through which all of them are written.

use crate::agents::Agents;
use crate::files::Contents;
use crate::schema::{self, Table};
use crate::{Result, internal};
use rusqlite::types::{Value as Sql, ValueRef};
use rusqlite::{Connection, Row, ToSql, Transaction, params_from_iter};
use serde_json::{Map, Value, json};
use std::collections::{BTreeSet, HashMap, HashSet};

pub(crate) type Fields = Map<String, Value>;

/// The fields of a row from `json!({…})`.
pub(crate) fn fields(value: Value) -> Fields {
    match value {
        Value::Object(map) => map,
        other => unreachable!("not the fields of a row: {other}"),
    }
}

/// Bytes stand as `{"hex": "…"}`; no other value of a table is an object.
fn to_json(value: ValueRef<'_>) -> Result<Value> {
    Ok(match value {
        ValueRef::Null => Value::Null,
        ValueRef::Integer(i) => json!(i),
        ValueRef::Real(f) => json!(f),
        ValueRef::Text(t) => json!(std::str::from_utf8(t).map_err(internal)?),
        ValueRef::Blob(b) => {
            json!({ "hex": b.iter().map(|b| format!("{b:02x}")).collect::<String>() })
        }
    })
}

fn to_sql(value: &Value) -> Result<Sql> {
    let unknown = || internal(format!("not a value of a table: {value}"));
    Ok(match value {
        Value::Null => Sql::Null,
        Value::Bool(b) => Sql::Integer(i64::from(*b)),
        Value::Number(n) => match n.as_i64() {
            Some(i) => Sql::Integer(i),
            None => Sql::Real(n.as_f64().ok_or_else(unknown)?),
        },
        Value::String(s) => Sql::Text(s.clone()),
        Value::Object(o) => {
            let hex = o
                .get("hex")
                .and_then(Value::as_str)
                .filter(|h| h.len() % 2 == 0 && h.is_ascii())
                .ok_or_else(unknown)?;
            let bytes = (0..hex.len())
                .step_by(2)
                .map(|i| u8::from_str_radix(&hex[i..i + 2], 16));
            Sql::Blob(
                bytes
                    .collect::<std::result::Result<_, _>>()
                    .map_err(internal)?,
            )
        }
        Value::Array(_) => return Err(unknown()),
    })
}

/// 4 in a column of fractions is 4.0, and no change.
fn same(a: &Sql, b: &Sql) -> bool {
    match (a, b) {
        (Sql::Integer(i), Sql::Real(f)) | (Sql::Real(f), Sql::Integer(i)) => *i as f64 == *f,
        _ => a == b,
    }
}

fn row_to_json(row: &Row<'_>) -> Result<Fields> {
    let mut found = Map::new();
    for (i, name) in row.as_ref().column_names().enumerate() {
        found.insert(name.to_owned(), to_json(row.get_ref(i).map_err(internal)?)?);
    }
    Ok(found)
}

/// Only reads: a statement that writes is refused.
pub(crate) fn query(
    connection: &Connection,
    sql: &str,
    parameters: &[&dyn ToSql],
) -> Result<Vec<Fields>> {
    let mut statement = connection.prepare_cached(sql).map_err(internal)?;
    if !statement.readonly() {
        return Err(internal(format!("a change outside of the history: {sql}")));
    }
    let mut rows = statement.query(parameters).map_err(internal)?;
    let mut found = Vec::new();
    while let Some(row) = rows.next().map_err(internal)? {
        found.push(row_to_json(row)?);
    }
    Ok(found)
}

fn row_with_key(connection: &Connection, table: &Table, key: &Fields) -> Result<Option<Fields>> {
    let (wanted, values) = condition(table, key)?;
    let sql = format!("SELECT * FROM {} WHERE {wanted}", table.name);
    let values: Vec<&dyn ToSql> = values.iter().map(|v| v as &dyn ToSql).collect();
    Ok(query(connection, &sql, &values)?.pop())
}

fn condition(table: &Table, key: &Fields) -> Result<(String, Vec<Sql>)> {
    let mut values = Vec::new();
    for name in table.key {
        values.push(to_sql(
            key.get(*name)
                .filter(|v| !v.is_null())
                .ok_or_else(|| internal(format!("no {name} for {}", table.name)))?,
        )?);
    }
    let words: Vec<_> = table
        .key
        .iter()
        .map(|name| format!("\"{name}\" = ?"))
        .collect();
    Ok((words.join(" AND "), values))
}

fn key_of(table: &Table, row: &Fields) -> Fields {
    table
        .key
        .iter()
        .map(|name| {
            (
                (*name).to_owned(),
                row.get(*name).cloned().unwrap_or(Value::Null),
            )
        })
        .collect()
}

/// Writes what one entry of the history says. Used by the change itself and by the replay, so both do the same.
pub(crate) fn write(
    connection: &Connection,
    table: &Table,
    key: &Fields,
    after: Option<&Fields>,
    new: bool,
) -> Result<()> {
    let columns = |fields: &Fields, form: fn(&str) -> String| {
        fields
            .keys()
            .map(|n| form(n))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let (sql, mut values) = match after {
        Some(row) if new => {
            let marks = vec!["?"; row.len()].join(", ");
            (
                format!(
                    "INSERT INTO {} ({}) VALUES ({marks})",
                    table.name,
                    columns(row, |n| format!("\"{n}\""))
                ),
                row.values().map(to_sql).collect::<Result<Vec<_>>>()?,
            )
        }
        Some(row) => (
            format!(
                "UPDATE {} SET {}",
                table.name,
                columns(row, |n| format!("\"{n}\" = ?"))
            ),
            row.values().map(to_sql).collect::<Result<_>>()?,
        ),
        None => (format!("DELETE FROM {}", table.name), Vec::new()),
    };
    let sql = if new {
        sql
    } else {
        let (wanted, key) = condition(table, key)?;
        values.extend(key);
        format!("{sql} WHERE {wanted}")
    };
    let changed = connection
        .prepare_cached(&sql)
        .and_then(|mut s| s.execute(params_from_iter(values)))
        .map_err(|e| internal(format!("{}: {e}", table.name)))?;
    if changed == 1 {
        Ok(())
    } else {
        Err(internal(format!(
            "{changed} rows of {} instead of one",
            table.name
        )))
    }
}

/// What a change must know from outside of the database.
#[derive(Default)]
pub(crate) struct Outside {
    /// Run -> its last call, also one which only read.
    pub seen: HashMap<String, i64>,
    pub agents: Agents,
    /// The main checkout.
    pub repository: std::path::PathBuf,
    pub contents: Contents,
}

/// Where a change is written, or only looked at.
enum Base<'a> {
    Change(Transaction<'a>),
    Look(&'a Connection),
}

impl std::ops::Deref for Base<'_> {
    type Target = Connection;

    fn deref(&self) -> &Connection {
        match self {
            Base::Change(transaction) => transaction,
            Base::Look(connection) => connection,
        }
    }
}

/// One change under way. Rows are written only by `insert`, `update`, `set_item` and `delete`, which note each of them.
pub(crate) struct Tx<'a> {
    transaction: Base<'a>,
    outside: &'a Outside,
    /// Number of this change in the history.
    pub seq: i64,
    pub now: i64,
    rows_before: u64,
    noted: Vec<Value>,
    items: BTreeSet<String>,
    raised: HashSet<String>,
}

impl<'a> Tx<'a> {
    pub fn begin(connection: &'a mut Connection, outside: &'a Outside, now: i64) -> Result<Tx<'a>> {
        let transaction = connection
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
            .map_err(internal)?;
        let seq = transaction
            .query_row("SELECT coalesce(max(seq), 0) + 1 FROM change", [], |r| {
                r.get(0)
            })
            .map_err(internal)?;
        let rows_before = transaction.total_changes();
        let transaction = Base::Change(transaction);

        Ok(Tx {
            transaction,
            outside,
            seq,
            now,
            rows_before,
            noted: Vec::new(),
            items: BTreeSet::new(),
            raised: HashSet::new(),
        })
    }

    /// Only looks: for the rules on a connection which reads. Nothing can be written there.
    pub fn look(connection: &'a Connection, outside: &'a Outside, now: i64) -> Result<Tx<'a>> {
        let (transaction, rows_before) = (Base::Look(connection), connection.total_changes());
        Ok(Tx {
            transaction,
            outside,
            seq: 0,
            now,
            rows_before,
            noted: Vec::new(),
            items: BTreeSet::new(),
            raised: HashSet::new(),
        })
    }

    /// As `look`, and knows the number which the next change would have.
    pub fn look_ahead(
        connection: &'a Connection,
        outside: &'a Outside,
        now: i64,
    ) -> Result<Tx<'a>> {
        let mut tx = Tx::look(connection, outside, now)?;
        tx.seq = connection
            .query_row("SELECT coalesce(max(seq), 0) + 1 FROM change", [], |r| {
                r.get(0)
            })
            .map_err(internal)?;
        Ok(tx)
    }

    pub fn query(&self, sql: &str, parameters: &[&dyn ToSql]) -> Result<Vec<Fields>> {
        query(&self.transaction, sql, parameters)
    }

    pub fn row(&self, table: &str, key: Value) -> Result<Option<Fields>> {
        row_with_key(&self.transaction, schema::find(table)?, &fields(key))
    }

    pub fn connection(&self) -> &Connection {
        &self.transaction
    }

    /// The last call of a run which was noticed; 0 when there was none.
    pub fn seen(&self, run: &str) -> i64 {
        self.outside.seen.get(run).copied().unwrap_or(0)
    }

    /// The commit at which `main` is now.
    pub fn tip_of_main(&self) -> Option<String> {
        let mut git = std::process::Command::new("git");
        git.arg("-C").arg(&self.outside.repository);
        git.args(["rev-parse", "--verify", "--quiet", "main^{commit}"]);
        let longest = std::time::Duration::from_secs(10);
        let out = crate::programs::output(&mut git, b"", longest).ok()?;
        let commit = String::from_utf8(out.stdout).ok()?.trim().to_owned();
        (out.status.success() && !commit.is_empty()).then_some(commit)
    }

    pub fn contents(&self) -> &Contents {
        &self.outside.contents
    }

    pub fn agent_ended(&self, agent: &str) -> bool {
        self.outside.agents.find(agent).is_some_and(|a| a.finished)
    }

    pub fn spawn_depth(&self, agent: &str) -> Option<i64> {
        self.outside.agents.spawn_depth(agent)
    }

    /// `14:50`, in the zone of the machine.
    pub fn clock(&self, at: i64) -> Result<String> {
        self.transaction
            .query_row(
                "SELECT strftime('%H:%M', ?1, 'unixepoch', 'localtime')",
                [at],
                |r| r.get(0),
            )
            .map_err(internal)
    }

    /// The next number of a table which counts its rows. Such rows are never deleted.
    pub fn next_number(&self, table: &str) -> Result<i64> {
        let table = schema::find(table)?.name;
        self.transaction
            .query_row(
                &format!("SELECT coalesce(max(number), 0) + 1 FROM {table}"),
                [],
                |r| r.get(0),
            )
            .map_err(internal)
    }

    /// `row`: the whole row, which names the item also when only another column was changed.
    fn note(
        &mut self,
        table: &Table,
        row: &Fields,
        key: Fields,
        mut before: Option<Fields>,
        mut after: Option<Fields>,
    ) {
        // The files are in git; the history has only their sums.
        if table.name == "import_file" {
            before
                .iter_mut()
                .chain(after.iter_mut())
                .for_each(|r| drop(r.remove("content")));
        }
        // A link is a matter of both its ends.
        let other = (table.name == "issue_link").then_some("to");
        for item in table.item.into_iter().chain(other) {
            self.items.extend(row[item].as_str().map(str::to_owned));
        }
        self.noted
            .push(json!({ "table": table.name, "key": key, "before": before, "after": after }));
    }

    pub fn insert(&mut self, table: &str, row: Value) -> Result<()> {
        let (table, row) = (schema::find(table)?, fields(row));
        write(&self.transaction, table, &Map::new(), Some(&row), true)?;
        // Read again, with the values which the table gives by itself.
        let key = key_of(table, &row);
        let after = row_with_key(&self.transaction, table, &key)?
            .ok_or_else(|| internal("the new row is not there"))?;
        self.note(table, &after.clone(), key, None, Some(after));
        Ok(())
    }

    /// False when everything was so already. Items, issues and tasks go through `set_item`, which counts their version.
    pub fn update(&mut self, table: &str, key: Value, new: Value) -> Result<bool> {
        if matches!(table, "item" | "issue" | "task" | "sprint" | "delivery") {
            return Err(internal(format!("{table} is changed without its version")));
        }
        self.write_changed(schema::find(table)?, fields(key), fields(new))
    }

    fn write_changed(&mut self, table: &Table, key: Fields, new: Fields) -> Result<bool> {
        let row = row_with_key(&self.transaction, table, &key)?
            .ok_or_else(|| internal(format!("no such row of {}", table.name)))?;
        let mut before = Map::new();
        let mut after = Map::new();
        for (name, value) in new {
            let old = row
                .get(&name)
                .ok_or_else(|| internal(format!("no column {name} in {}", table.name)))?;
            if !same(&to_sql(old)?, &to_sql(&value)?) {
                before.insert(name.clone(), old.clone());
                after.insert(name, value);
            }
        }
        if after.is_empty() {
            return Ok(false);
        }
        write(&self.transaction, table, &key, Some(&after), false)?;
        // As the table has them now: 4 in a column of fractions is 4.0.
        let row = row_with_key(&self.transaction, table, &key)?
            .ok_or_else(|| internal("the row is gone"))?;
        for (name, value) in &mut after {
            *value = row[name].clone();
        }
        self.note(table, &row, key, Some(before), Some(after));
        Ok(true)
    }

    /// Changes fields of an item, wherever they stand, and counts its version up, once for each change.
    pub fn set_item(&mut self, id: &str, new: Value) -> Result<bool> {
        let item = self
            .row("item", json!({ "id": id }))?
            .ok_or_else(|| internal(format!("no item {id}")))?;
        let new_state = new.get("state").and_then(Value::as_str).map(str::to_owned);
        let own = item["kind"]
            .as_str()
            .filter(|k| *k != "group")
            .map(str::to_owned);
        let own = own.as_deref();
        let (mut in_item, mut in_own, mut names) = (Map::new(), Map::new(), Vec::new());
        for (name, value) in fields(new) {
            names.push(name.clone());
            if item.contains_key(&name) {
                in_item.insert(name, value)
            } else {
                in_own.insert(name, value)
            };
        }
        // Whatever else moves a task, moves it out of the state which only the workflow knows.
        if own == Some("task") && names.iter().any(|n| n == "state") {
            in_own.entry("workflow_state").or_insert_with(|| {
                names.push("workflow_state".into());
                Value::Null
            });
        }
        let current = |tx: &Self| -> Result<Fields> {
            let mut all = tx.row("item", json!({ "id": id }))?.unwrap_or_default();
            if let Some(own) = own {
                all.extend(tx.row(own, json!({ "item": id }))?.unwrap_or_default());
            }
            Ok(all)
        };
        let before = current(self)?;
        let was_review = own == Some("task") && before.get("state") == Some(&json!("review"));
        let mut changed = false;
        if !in_item.is_empty() {
            changed |=
                self.write_changed(schema::find("item")?, fields(json!({ "id": id })), in_item)?;
        }
        if !in_own.is_empty() {
            let own = own.ok_or_else(|| internal(format!("{id} has no such fields")))?;
            changed |=
                self.write_changed(schema::find(own)?, fields(json!({ "item": id })), in_own)?;
        }
        if changed {
            let after = current(self)?;
            let changed = names.into_iter().filter(|n| before.get(n) != after.get(n));
            self.raise(&item, changed.collect())?;
        }
        // A task whose `state` field is written and changed from review to any other value
        // leaves review without a pass and supersedes its pending hand-over (DESIGN.md, 18.4).
        if was_review && changed && matches!(new_state.as_deref(), Some(s) if s != "review") {
            crate::surface::settle(self, id)?;
        }
        Ok(changed)
    }

    /// Counts the version of an item up, once for each change, and notes the fields which it is of.
    fn raise(&mut self, item: &Fields, names: Vec<String>) -> Result<()> {
        let id = item["id"].as_str().unwrap_or_default();
        let mut version = item["version"].as_i64().unwrap_or(0);
        if self.raised.insert(id.to_owned()) {
            version += 1;
        }
        let mut versions = field_versions(item)?;
        for name in names {
            versions.insert(name, json!([version, self.seq]));
        }
        let counted =
            json!({ "version": version, "field_versions": Value::Object(versions).to_string() });
        let key = fields(json!({ "id": id }));
        self.write_changed(schema::find("item")?, key, fields(counted))?;
        Ok(())
    }

    /// A change which stands in another table, and is one of this item as well.
    pub fn count(&mut self, id: &str, name: &str) -> Result<()> {
        let item = self
            .row("item", json!({ "id": id }))?
            .ok_or_else(|| internal(format!("no item {id}")))?;
        self.raise(&item, vec![name.to_owned()])
    }

    pub fn delete(&mut self, table: &str, key: Value) -> Result<()> {
        let (table, key) = (schema::find(table)?, fields(key));
        let before = row_with_key(&self.transaction, table, &key)?
            .ok_or_else(|| internal(format!("no such row of {}", table.name)))?;
        write(&self.transaction, table, &key, None, false)?;
        self.note(table, &before.clone(), key, Some(before), None);
        Ok(())
    }

    /// Was anything written?
    pub fn changed(&self) -> bool {
        !self.noted.is_empty()
    }

    /// Writes the row of history and commits both. When more or fewer rows were written than are noted, nothing is kept.
    pub fn commit(mut self, change: Fields) -> Result<()> {
        self.end_change(change)?;
        self.keep()
    }

    /// Ends this change with its row of history; another one can follow in the same transaction, at another time.
    pub fn end_change(&mut self, mut change: Fields) -> Result<()> {
        let written = self.transaction.total_changes() - self.rows_before;
        if written != self.noted.len() as u64 {
            return Err(internal(format!(
                "{written} rows were written and {} are in the history",
                self.noted.len()
            )));
        }
        // Of a request which changed nothing only the answer is kept, for the same request sent again.
        if self.noted.is_empty() && change.get("request").is_none_or(Value::is_null) {
            return Ok(());
        }
        let items: String = std::mem::take(&mut self.items)
            .iter()
            .map(|i| format!("{i} "))
            .collect();
        change.insert("seq".into(), json!(self.seq));
        change.insert("at".into(), json!(self.now));
        change.insert("items".into(), json!(format!(" {items}")));
        change.insert(
            "fields".into(),
            json!(Value::Array(std::mem::take(&mut self.noted)).to_string()),
        );
        const HISTORY: Table = Table {
            name: "change",
            key: &["seq"],
            item: None,
        };
        write(
            &self.transaction,
            &HISTORY,
            &Map::new(),
            Some(&change),
            true,
        )?;
        self.seq += 1;
        self.raised.clear();
        self.rows_before = self.transaction.total_changes();
        Ok(())
    }

    /// Keeps all changes which were ended.
    pub fn keep(self) -> Result<()> {
        if !self.noted.is_empty() || self.transaction.total_changes() != self.rows_before {
            return Err(internal("a change was not ended"));
        }
        match self.transaction {
            Base::Change(transaction) => transaction.commit().map_err(internal),
            Base::Look(_) => Err(internal("a change on a connection which only looks")),
        }
    }
}

/// Field -> [version of the item, number of the change] of its last change.
pub(crate) fn field_versions(item: &Fields) -> Result<Fields> {
    serde_json::from_str(item["field_versions"].as_str().unwrap_or("{}")).map_err(internal)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Store;

    fn store() -> (tempfile::TempDir, Store) {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::open(&folder.path().join("pm.db")).unwrap();
        (folder, store)
    }

    fn change() -> Fields {
        fields(json!({ "user": "server", "fingerprint": "", "verb": "test", "answer": "{}" }))
    }

    fn roles(store: &mut Store) -> usize {
        query(store.connection(), "SELECT * FROM role", &[])
            .unwrap()
            .len()
    }

    #[test]
    fn a_row_written_past_the_history_is_not_kept() {
        let (_folder, mut store) = store();
        let before = roles(&mut store);
        let outside = Outside::default();
        let mut tx = Tx::begin(store.connection(), &outside, 1).unwrap();
        tx.insert("role", json!({ "name": "a", "label": "a", "short": "a" }))
            .unwrap();
        tx.transaction
            .execute(
                "INSERT INTO role (name, label, short) VALUES ('b', 'b', 'b')",
                [],
            )
            .unwrap();
        let refused = tx.commit(change()).unwrap_err();
        assert!(
            refused
                .message
                .contains("2 rows were written and 1 are in the history"),
            "{refused}"
        );
        assert_eq!(roles(&mut store), before);
    }

    #[test]
    fn a_question_cannot_write_and_versions_cannot_be_passed_by() {
        let (_folder, mut store) = store();
        let outside = Outside::default();
        let mut tx = Tx::begin(store.connection(), &outside, 1).unwrap();
        let refused = tx.query("DELETE FROM user RETURNING id", &[]).unwrap_err();
        assert!(
            refused.message.contains("outside of the history"),
            "{refused}"
        );
        let refused = tx
            .update("item", json!({ "id": "T0001" }), json!({ "title": "x" }))
            .unwrap_err();
        assert!(refused.message.contains("without its version"), "{refused}");
    }

    #[test]
    fn the_history_itself_cannot_be_changed() {
        let (_folder, mut store) = store();
        for sql in ["UPDATE change SET user = 'pool'", "DELETE FROM change"] {
            let refused = store.connection().execute(sql, []).unwrap_err().to_string();
            assert!(refused.contains("the history is not"), "{refused}");
        }
    }

    /// The rows of the old files which lack something (DESIGN.md, 11.1), each written and played again.
    #[test]
    fn rows_of_the_old_files_have_a_place() {
        let (_folder, mut store) = store();
        let outside = Outside::default();
        let mut tx = Tx::begin(store.connection(), &outside, 1).unwrap();
        let rows = [
            // batches.tsv: no time.
            (
                "item",
                json!({ "id": "B291", "kind": "delivery", "position": 1, "title": "x", "state": "pushed" }),
            ),
            ("delivery", json!({ "item": "B291" })),
            (
                "item",
                json!({ "id": "T0862", "kind": "issue", "position": 1, "title": "x", "state": "done" }),
            ),
            ("issue", json!({ "item": "T0862" })),
            (
                "issue_link",
                json!({ "from": "B291", "to": "T0862", "kind": "contains" }),
            ),
            // returns.tsv: no time, no round, and the issue has no tasks.
            (
                "review",
                json!({ "number": 1, "kind": "first", "item": "T0862", "delivery": "B291", "verdict": "return", "text": "case missed" }),
            ),
            (
                "review",
                json!({ "number": 2, "kind": "first", "item": "T0862", "delivery": "B291", "verdict": "pass", "text": "" }),
            ),
            // A closed issue with gate lines, one of whose tasks has no pass.
            (
                "item",
                json!({ "id": "T0862-1", "kind": "task", "parent": "T0862", "position": 1, "title": "x", "state": "unrecorded" }),
            ),
            ("task", json!({ "item": "T0862-1", "key": "design" })),
            // scores.tsv: no time. The mark of a finding.
            (
                "mark",
                json!({ "number": 1, "item": "T0862", "c": 6, "m": 10, "r": 10, "g": 10, "u": 10, "ground": "85 returns" }),
            ),
            ("mark", json!({ "number": 2, "finding": "F0088", "c": 6 })),
        ];
        for (table, row) in rows {
            tx.insert(table, row.clone())
                .unwrap_or_else(|e| panic!("{table} {row}: {e}"));
        }
        // What this service writes itself has all of it.
        let task = json!({ "number": 3, "item": "T0862-1", "verdict": "pass", "text": "" });
        assert!(tx.insert("review", task).is_err());
        assert!(tx.insert("mark", json!({ "number": 3 })).is_err());
        tx.commit(change()).unwrap();
        let copy = crate::replay(store.connection()).unwrap();
        let tables = crate::dump(store.connection()).unwrap();
        assert_eq!(crate::dump(&copy).unwrap(), tables);
        assert_eq!((tables["review"].len(), tables["mark"].len()), (2, 2));
    }

    #[test]
    fn bytes_and_fractions_come_back_as_they_were() {
        let (_folder, mut store) = store();
        let content = json!({ "hex": "00ff0a" });
        let outside = Outside::default();
        let mut tx = Tx::begin(store.connection(), &outside, 1).unwrap();
        tx.insert(
            "import_file",
            json!({ "path": "a", "sha256": "x", "content": content }),
        )
        .unwrap();
        assert_eq!(
            tx.row("import_file", json!({ "path": "a" }))
                .unwrap()
                .unwrap()["content"],
            content
        );
        tx.commit(change()).unwrap();
        let copy = crate::replay(store.connection()).unwrap();
        assert_eq!(
            crate::dump(&copy).unwrap(),
            crate::dump(store.connection()).unwrap()
        );
        let history = query(store.connection(), "SELECT fields FROM change", &[]).unwrap();
        assert!(
            !json!(history).to_string().contains("00ff0a"),
            "the content of a file is not in the history"
        );
    }
}
