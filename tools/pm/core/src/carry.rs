//! A database from before issues had tasks (forms 1 and 2) is not converted but filled anew from the files (DESIGN.md, 11.4). What
//! only the service has goes with it: roles, words and workflow in all their versions, and the goals and results of
//! the sprints. Members come from `people.toml`, never from there.
//!
//! Killed at any place, the next start goes on: the old one is moved aside first, and the new one gets its name when it is whole.

use crate::rows::{Fields, fields, query};
use crate::work::text;
use crate::{Result, Store, bad, internal};
use rusqlite::{Connection, OpenFlags};
use serde_json::json;
use std::fs;
use std::path::{Path, PathBuf};

/// The first form with issues and tasks.
const FIRST: i64 = crate::schema::FIRST as i64;

/// What a renewal did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Renewed {
    /// Where the old one is now; its history stays there to be read.
    pub aside: PathBuf,
    pub users: usize,
    pub sprints: usize,
}

fn form(connection: &Connection) -> Result<i64> {
    connection
        .pragma_query_value(None, "user_version", |r| r.get(0))
        .map_err(internal)
}

fn moved(from: &Path, to: &Path) -> Result<()> {
    fs::rename(from, to)
        .map_err(|e| internal(format!("{} to {}: {e}", from.display(), to.display())))
}

fn beside(database: &Path, end: &str) -> PathBuf {
    let stem = database.file_stem().unwrap_or_default().to_string_lossy();
    database.with_file_name(format!("{stem}{end}"))
}

/// Looks at the database before it is opened. None: there is nothing to do. `ready`: can the new one be filled? Without the types
/// it would stay empty, and the old one is not touched.
pub fn renew(database: &Path, ready: &dyn Fn() -> Result<()>) -> Result<Option<Renewed>> {
    let aside = beside(database, "-steps.db");
    if database.exists() {
        let old = Connection::open(database).map_err(internal)?;
        let have = form(&old)?;
        if have == 0 || have >= FIRST {
            return Ok(None);
        }
        let mode = "SELECT text FROM setting WHERE name = 'mode' ORDER BY version DESC LIMIT 1";
        if query(&old, mode, &[])?
            .first()
            .is_some_and(|m| text(m, "text") != "mirror")
        {
            return Err(bad(
                "This database rules the ledger and has steps in the place of tasks: it is not converted. Start this program with a new database, or with the program which made it.",
            ));
        }
        if aside.exists() {
            return Err(bad(format!(
                "{} is there already, and {} is of the old form too: take one of them away.",
                aside.display(),
                database.display()
            )));
        }
        ready()?;
        // All of it in the one file, so that a single rename moves it.
        old.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()))
            .map_err(internal)?;
        drop(old);
        moved(database, &aside)?;
        for end in ["-wal", "-shm"] {
            let _ = fs::remove_file(format!("{}{end}", database.display()));
        }
    }
    if !aside.exists() {
        return Ok(None);
    }
    ready()?;
    let new = beside(database, "-new.db");
    for end in ["", "-wal", "-shm"] {
        let _ = fs::remove_file(format!("{}{end}", new.display())); // of a start which was stopped
    }
    let old =
        Connection::open_with_flags(&aside, OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(internal)?;
    let mut store = Store::open(&new)?;
    let (users, sprints) = store.carry_over(&old)?;
    store
        .connection()
        .query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()))
        .map_err(internal)?;
    drop(store);
    moved(&new, database)?;
    Ok(Some(Renewed {
        aside,
        users,
        sprints,
    }))
}

impl Store {
    /// In one change, which names where it comes from. Runs and tokens are not carried: the PM registers again, and the numbers of
    /// runs go on above the old ones.
    fn carry_over(&mut self, old: &Connection) -> Result<(usize, usize)> {
        let rows = |sql: &str| query(old, sql, &[]);
        let mut tx = self.begin()?;
        // `former` stood for names of the old ledger; these are of a kind of their own now.
        for role in rows("SELECT * FROM role WHERE name <> 'former'")? {
            tx.insert("role", role.into())?;
        }
        let mut users = 0;
        // Those with an @ are names of the files, and come from there again. The program of before made the others by itself: they are no
        // members. What the PM, the WBS planner and the coach did is of their member as soon as there is one.
        let sql = "SELECT id, id AS name, role, created FROM user WHERE kind = 'agent' AND id NOT LIKE '%@%' ORDER BY rowid";
        for mut user in rows(sql)? {
            user.insert("kind".into(), json!("old"));
            user.insert("active".into(), json!(0));
            user.insert("retired".into(), json!(tx.now));
            user.insert("retire_reason".into(), json!("not in people.toml"));
            tx.insert("user", user.into())?;
            users += 1;
        }
        for setting in rows("SELECT * FROM setting ORDER BY name, version")? {
            tx.insert("setting", setting.into())?;
        }
        // The types of before have steps, which nobody can read any more, and no row names one of them: those of `main` are loaded
        // at the start.
        let mut sprints = 0;
        let sql = "SELECT i.id, i.position, i.title, i.short, i.state, s.goal, s.\"from\", s.\"to\", s.reached, s.reason
            FROM item i JOIN sprint s ON s.item = i.id ORDER BY i.id";
        for row in rows(sql)? {
            let of = |names: &[&str]| -> Fields {
                names
                    .iter()
                    .map(|n| ((*n).to_owned(), row[*n].clone()))
                    .collect()
            };
            let mut item = of(&["id", "position", "title", "short", "state"]);
            item.insert("kind".into(), json!("sprint"));
            tx.insert("item", item.into())?;
            let mut sprint = of(&["goal", "from", "to", "reached", "reason"]);
            sprint.insert("item".into(), row["id"].clone());
            tx.insert("sprint", sprint.into())?;
            sprints += 1;
        }
        let last = "SELECT max(CAST(substr(id, 2) AS INTEGER)) AS n FROM run";
        let last = rows(last)?[0]["n"].as_i64().unwrap_or(0);
        crate::backup::raise(&mut tx, 'R', last)?;
        tx.commit(fields(json!({
            "user": "server", "verb": "carry_over", "fingerprint": "", "answer": "{}", "reason": "carried over from pm-steps.db",
        })))?;
        Ok((users, sprints))
    }
}
