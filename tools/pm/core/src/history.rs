//! The history: all tables can be built from it again.

use crate::rows::{Fields, fields, query, write};
use crate::{Result, TABLES, internal, schema};
use rusqlite::Connection;
use serde_json::Value;
use std::collections::BTreeMap;

pub type Tables = BTreeMap<&'static str, Vec<serde_json::Map<String, Value>>>;

/// All rows of all tables but the history.
pub fn dump(connection: &Connection) -> Result<Tables> {
    let mut all = Tables::new();
    for table in &TABLES {
        let order: Vec<_> = table.key.iter().map(|k| format!("\"{k}\"")).collect();
        // The content of the old files is kept once, beside the history.
        let columns = if table.name == "import_file" {
            "path, sha256"
        } else {
            "*"
        };
        let rows = query(
            connection,
            &format!(
                "SELECT {columns} FROM {} ORDER BY {}",
                table.name,
                order.join(", ")
            ),
            &[],
        )?;
        all.insert(table.name, rows);
    }
    Ok(all)
}

/// An empty database, in memory, with every change of the history done again. It has the same tables, or the history
/// lacks something.
pub fn replay(from: &Connection) -> Result<Connection> {
    let mut to = Connection::open_in_memory().map_err(internal)?;
    to.pragma_update(None, "foreign_keys", true)
        .map_err(internal)?;
    schema::migrate(&mut to, None)?;
    for change in query(from, "SELECT fields FROM change ORDER BY seq", &[])? {
        let noted: Vec<Value> = serde_json::from_str(change["fields"].as_str().unwrap_or_default())
            .map_err(internal)?;
        for row in noted {
            let mut row = fields(row);
            let mut part = |name: &str| match row.remove(name) {
                Some(Value::Object(map)) => Some(map),
                _ => None,
            };
            let (key, before, after): (Option<Fields>, _, _) =
                (part("key"), part("before"), part("after"));
            let table = schema::find(row["table"].as_str().unwrap_or_default())?;
            write(
                &to,
                table,
                &key.unwrap_or_default(),
                after.as_ref(),
                before.is_none(),
            )?;
        }
    }
    Ok(to)
}
