//! The tables and their numbered changes.

use crate::{Result, internal};
use rusqlite::Connection;
use std::path::Path;

/// A new one adds tables and columns. A table can be made anew with more columns; none gets another name or goes: the history names them, and is played again from the start.
const MIGRATIONS: [&str; 7] = [
    include_str!("../migrations/0003.sql"),
    include_str!("../migrations/0004.sql"),
    include_str!("../migrations/0005.sql"),
    include_str!("../migrations/0006.sql"),
    include_str!("../migrations/0007.sql"),
    include_str!("../migrations/0008.sql"),
    include_str!("../migrations/0009.sql"),
];
/// The number of the first of them. The forms before it had steps in the place of tasks: such a database is not converted but filled
/// anew (DESIGN.md, 11.4).
pub(crate) const FIRST: usize = 3;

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
pub const TABLES: [Table; 37] = [
    table("role", &["name"], None),
    table("agent", &["name"], None),
    table("user", &["id"], None),
    table("run", &["id"], None),
    table("template", &["name", "version"], None),
    table("setting", &["name", "version"], None),
    table("item", &["id"], Some("id")),
    table("sprint", &["item"], Some("item")),
    table("delivery", &["item"], Some("item")),
    table("issue", &["item"], Some("item")),
    table("task", &["item"], Some("item")),
    table("assignment", &["number"], Some("task")),
    table("session", &["number"], Some("task")),
    table("claim", &["issue", "pattern"], Some("issue")),
    table("section", &["item", "position"], Some("item")),
    table("entry", &["number"], Some("item")),
    table("review", &["number"], Some("item")),
    table("link", &["item", "kind", "target"], Some("item")),
    table("sprint_issue", &["sprint", "issue"], Some("issue")),
    table("issue_link", &["from", "to", "kind"], Some("from")),
    table("mark", &["number"], Some("item")),
    table("waiver", &["number"], Some("item")),
    table("import_file", &["path"], None),
    table("import_key", &["source", "key"], None),
    table("machine_action", &["number"], None),
    table("flag", &["number"], Some("item")),
    table("file", &["number"], Some("item")),
    table("file_counted", &["file", "task", "round"], Some("task")),
    table("surface_submit", &["number"], Some("task")),
    table("surface_notice", &["number"], Some("task")),
    table("chat_channel", &["id"], None),
    table("chat_message", &["number"], None),
    table("chat_mention", &["number"], None),
    table("chat_read", &["channel", "user"], None),
    table("chat_thread_read", &["root", "user"], None),
    table("chat_delivery", &["number"], None),
    table("chat_edit", &["number"], None),
];

pub(crate) fn find(name: &str) -> Result<&'static Table> {
    TABLES
        .iter()
        .find(|t| t.name == name)
        .ok_or_else(|| internal(format!("no table {name}")))
}

/// Refuses a file with a form which this program does not open.
pub(crate) fn fits(file: &Path) -> Result<()> {
    let flags = rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY;
    let have: i64 = Connection::open_with_flags(file, flags)
        .and_then(|c| c.pragma_query_value(None, "user_version", |r| r.get(0)))
        .map_err(internal)?;
    let (first, newest) = (FIRST as i64, (FIRST + MIGRATIONS.len() - 1) as i64);
    if (first..=newest).contains(&have) {
        return Ok(());
    }
    Err(crate::bad(format!(
        "{} has form {have}, and this program opens {first} to {newest}: nothing was moved. {}",
        file.display(),
        if have < first {
            "Its issues have no tasks yet; the files of the ledger fill a new database, and it can be read with sqlite3."
        } else {
            "Use the newer program."
        }
    )))
}

/// Brings the database to the newest form. One that has data is copied first, to `<file>.before-<number>`.
pub(crate) fn migrate(connection: &mut Connection, file: Option<&Path>) -> Result<()> {
    migrate_with(connection, file, &MIGRATIONS, FIRST)
}

pub(crate) fn migrate_with(
    connection: &mut Connection,
    file: Option<&Path>,
    migrations: &[&str],
    first: usize,
) -> Result<()> {
    let have: usize = connection
        .pragma_query_value(None, "user_version", |r| r.get::<_, i64>(0))
        .map_err(internal)? as usize;
    let newest = first + migrations.len() - 1;
    if have > newest {
        return Err(internal(format!(
            "the database has form {have}, this program knows only {newest}: use the newer program"
        )));
    }
    if have > 0 && have < first {
        return Err(internal(format!(
            "the database has form {have}, from before {first}: it is filled anew, not converted"
        )));
    }
    let done = if have == 0 { 0 } else { have + 1 - first };
    if have > 0
        && have < newest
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
    // A table which is made anew is gone for a moment: the references to it are looked at when all is in place.
    let on: bool = connection
        .pragma_query_value(None, "foreign_keys", |r| r.get(0))
        .map_err(internal)?;
    connection
        .pragma_update(None, "foreign_keys", false)
        .map_err(internal)?;
    let done = each_form(connection, first, migrations, done);
    connection
        .pragma_update(None, "foreign_keys", on)
        .map_err(internal)?;
    done
}

fn each_form(
    connection: &mut Connection,
    first: usize,
    migrations: &[&str],
    done: usize,
) -> Result<()> {
    for (number, sql) in (first..).zip(migrations).skip(done) {
        let tx = connection.transaction().map_err(internal)?;
        tx.execute_batch(sql).map_err(internal)?;
        let lost: i64 = tx
            .query_row("SELECT count(*) FROM pragma_foreign_key_check", [], |r| {
                r.get(0)
            })
            .map_err(internal)?;
        if lost > 0 {
            return Err(internal(format!(
                "form {number}: {lost} references lead nowhere, so the database stays as it was"
            )));
        }
        tx.pragma_update(None, "user_version", number as i64)
            .map_err(internal)?;
        tx.commit().map_err(internal)?;
    }
    Ok(())
}

impl Table {
    pub(crate) fn key_of(&self, row: &crate::rows::Fields) -> serde_json::Value {
        let one = |k: &&str| ((*k).to_owned(), row[*k].clone());
        serde_json::Value::Object(self.key.iter().map(one).collect())
    }
}

/// The columns of a table which name a user.
pub(crate) fn naming_users(connection: &Connection, table: &str) -> Result<Vec<String>> {
    let sql = "SELECT \"from\" AS name FROM pragma_foreign_key_list(?1) WHERE \"table\" = 'user'";
    let rows = crate::rows::query(connection, sql, &[&table])?;
    Ok(rows
        .iter()
        .filter_map(|r| r["name"].as_str().map(str::to_owned))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A database with an issue and what was said of it takes the tables of the files, and keeps all.
    #[test]
    fn the_files_come_to_a_database_in_use() {
        let mut c = Connection::open_in_memory().unwrap();
        let before = MIGRATIONS
            .iter()
            .position(|m| m.contains("CREATE TABLE file ("))
            .unwrap();
        migrate_with(&mut c, None, &MIGRATIONS[..before], FIRST).unwrap();
        c.execute_batch(
            "INSERT INTO item (id, kind, position, title, state) VALUES ('T0001', 'issue', 1, 'a', 'todo');
             INSERT INTO entry (number, item, at, kind, text) VALUES (7, 'T0001', 5, 'comment', 'before');",
        )
        .unwrap();
        migrate(&mut c, None).unwrap();
        let row = |r: &rusqlite::Row<'_>| Ok((r.get(0)?, r.get(1)?, r.get(2)?));
        let kept: (i64, String, Option<i64>) = c
            .query_row("SELECT number, text, file FROM entry", [], row)
            .unwrap();
        assert_eq!(kept, (7, "before".into(), None));
        c.execute_batch(
            "INSERT INTO file (number, item, kind, name, size, sha256, type, utf8, at, made) VALUES (1, 'T0001', 'log', 'a.log', 1, 'a', 'text/plain', 1, 6, 6);
             UPDATE entry SET file = 1;",
        )
        .unwrap();
    }

    #[test]
    fn a_new_form_is_taken_after_a_copy() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("pm.db");
        let version = |c: &Connection| {
            c.pragma_query_value(None, "user_version", |r| r.get::<_, i64>(0))
                .unwrap()
        };
        let mut c = Connection::open(&file).unwrap();
        migrate_with(&mut c, Some(&file), &["CREATE TABLE a (x)"], 1).unwrap();
        assert_eq!(
            std::fs::read_dir(folder.path()).unwrap().count(),
            1,
            "nothing to copy at the beginning"
        );
        c.execute("INSERT INTO a VALUES (7)", []).unwrap();

        // One that fails changes nothing.
        assert!(
            migrate_with(
                &mut c,
                Some(&file),
                &["", "ALTER TABLE a ADD y; NONSENSE"],
                1
            )
            .is_err()
        );
        assert_eq!(version(&c), 1);
        assert!(c.prepare("SELECT y FROM a").is_err());

        migrate_with(&mut c, Some(&file), &["", "ALTER TABLE a ADD y"], 1).unwrap();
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

        let refused = migrate_with(&mut c, Some(&file), &[""], 1).unwrap_err();
        assert!(
            refused
                .message
                .contains("has form 2, this program knows only 1"),
            "{refused}"
        );
    }
}
