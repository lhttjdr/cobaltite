//! The tables and their numbered changes.

use crate::{Result, internal};
use rusqlite::Connection;
use std::path::Path;

/// A new one adds tables and columns. It renames and drops none: the history names them, and is played again from the start.
const MIGRATIONS: [&str; 3] = [
    include_str!("../migrations/0001.sql"),
    include_str!("../migrations/0002.sql"),
    include_str!("../migrations/flag.sql"),
];

/// A table whose rows the history has.
pub struct Table {
    pub name: &'static str,
    pub key: &'static [&'static str],
    /// The column which names the item that a row belongs to.
    pub item: Option<&'static str>,
}

const fn table(
    name: &'static str,
    key: &'static [&'static str],
    item: Option<&'static str>,
) -> Table {
    Table { name, key, item }
}

/// All tables but `change`, which is the history itself. A test compares this list with the database.
pub const TABLES: [Table; 26] = [
    table("role", &["name"], None),
    table("user", &["id"], None),
    table("run", &["id"], None),
    table("template", &["name", "version"], None),
    table("setting", &["name", "version"], None),
    table("item", &["id"], Some("id")),
    table("sprint", &["item"], Some("item")),
    table("delivery", &["item"], Some("item")),
    table("task", &["item"], Some("item")),
    table("step", &["item"], Some("item")),
    table("assignment", &["number"], Some("step")),
    table("session", &["number"], Some("step")),
    table("depends", &["item", "on_item"], Some("item")),
    table("claim", &["task", "pattern"], Some("task")),
    table("section", &["item", "position"], Some("item")),
    table("entry", &["number"], Some("item")),
    table("review", &["number"], Some("item")),
    table("link", &["item", "kind", "target"], Some("item")),
    table("sprint_task", &["sprint", "task"], Some("task")),
    table("delivery_task", &["delivery", "task"], Some("task")),
    table("mark", &["number"], Some("item")),
    table("waiver", &["number"], Some("item")),
    table("import_file", &["path"], None),
    table("import_key", &["source", "key"], None),
    table("machine_action", &["number"], None),
    table("flag", &["number"], Some("item")),
];

pub(crate) fn find(name: &str) -> Result<&'static Table> {
    TABLES
        .iter()
        .find(|t| t.name == name)
        .ok_or_else(|| internal(format!("no table {name}")))
}

/// Brings the database to the newest form. One that has data is copied first, to `<file>.before-<number>`.
pub(crate) fn migrate(connection: &mut Connection, file: Option<&Path>) -> Result<()> {
    migrate_with(connection, file, &MIGRATIONS)
}

pub(crate) fn migrate_with(
    connection: &mut Connection,
    file: Option<&Path>,
    migrations: &[&str],
) -> Result<()> {
    let have: usize = connection
        .pragma_query_value(None, "user_version", |r| r.get::<_, i64>(0))
        .map_err(internal)? as usize;
    if have > migrations.len() {
        return Err(internal(format!(
            "the database has form {have}, this program knows only {}: use the newer program",
            migrations.len()
        )));
    }
    if have > 0
        && have < migrations.len()
        && let Some(file) = file
    {
        let copy = format!("{}.before-{}", file.display(), have + 1);
        // An older copy of the same name is of a try that failed: the data is still the same.
        if Path::new(&copy).exists() {
            std::fs::remove_file(&copy).map_err(internal)?;
        }
        connection
            .execute("VACUUM INTO ?1", [&copy])
            .map_err(internal)?;
    }
    for (number, sql) in migrations.iter().enumerate().skip(have) {
        let tx = connection.transaction().map_err(internal)?;
        tx.execute_batch(sql).map_err(internal)?;
        tx.pragma_update(None, "user_version", number as i64 + 1)
            .map_err(internal)?;
        tx.commit().map_err(internal)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_form_is_taken_after_a_copy() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("pm.db");
        let version = |c: &Connection| {
            c.pragma_query_value(None, "user_version", |r| r.get::<_, i64>(0))
                .unwrap()
        };
        let mut c = Connection::open(&file).unwrap();
        migrate_with(&mut c, Some(&file), &["CREATE TABLE a (x)"]).unwrap();
        assert_eq!(
            std::fs::read_dir(folder.path()).unwrap().count(),
            1,
            "nothing to copy at the beginning"
        );
        c.execute("INSERT INTO a VALUES (7)", []).unwrap();

        // One that fails changes nothing.
        assert!(migrate_with(&mut c, Some(&file), &["", "ALTER TABLE a ADD y; NONSENSE"]).is_err());
        assert_eq!(version(&c), 1);
        assert!(c.prepare("SELECT y FROM a").is_err());

        migrate_with(&mut c, Some(&file), &["", "ALTER TABLE a ADD y"]).unwrap();
        assert_eq!(version(&c), 2);
        assert!(c.prepare("SELECT y FROM a").is_ok());
        let copy = Connection::open(folder.path().join("pm.db.before-2")).unwrap();
        assert_eq!(
            (
                version(&copy),
                copy.query_row("SELECT x FROM a", [], |r| r.get::<_, i64>(0))
                    .unwrap()
            ),
            (1, 7)
        );

        let refused = migrate_with(&mut c, Some(&file), &[""]).unwrap_err();
        assert!(
            refused
                .message
                .contains("has form 2, this program knows only 1"),
            "{refused}"
        );
    }
}
