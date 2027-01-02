//! Copies of the database, and the way back to one (DESIGN.md, 11.9).

use crate::rows::{Tx, query};
use crate::work::text;
use crate::{Result, bad, internal};
use rusqlite::{Connection, OpenFlags};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::Command;

/// So many of the newest are kept, and of the days before the last one of each.
const HOURLY: usize = 8;
/// Days of which the last one stays, today among them: 14 files at most. One of the real ledger has about 55 MB.
const DAILY: usize = 7;

fn failed(error: std::io::Error) -> pm_api::Refusal {
    bad(format!("The backup failed: {error}"))
}

/// Opens a copy, looks whether it is whole, and gives the number of its last change.
pub fn check(file: &Path) -> Result<i64> {
    let copy =
        Connection::open_with_flags(file, OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(internal)?;
    let word: String = copy
        .query_row("PRAGMA integrity_check", [], |r| r.get(0))
        .map_err(internal)?;
    if word != "ok" {
        return Err(bad(format!("{} is damaged: {word}", file.display())));
    }
    copy.query_row("SELECT coalesce(max(seq), 0) FROM change", [], |r| r.get(0))
        .map_err(internal)
}

/// Writes a copy of the running database into a folder, when something was changed since the last one, and looks at it.
/// Then the old ones go. `at`: `2026-12-31-1500`, the local time, by which they are ordered.
pub(crate) fn write(connection: &Connection, folder: &Path, at: &str) -> Result<Option<PathBuf>> {
    fs::create_dir_all(folder).map_err(failed)?;
    let last: i64 = connection
        .query_row("SELECT coalesce(max(seq), 0) FROM change", [], |r| r.get(0))
        .map_err(internal)?;
    let have = list(folder)?;
    if let Some(newest) = have.last()
        && check(newest).is_ok_and(|seq| seq == last)
    {
        return Ok(None);
    }
    let (new, file) = (
        folder.join(format!(".pm-{at}.new")),
        folder.join(format!("pm-{at}.db")),
    );
    let _ = fs::remove_file(&new); // of a try which was stopped
    connection
        .execute("VACUUM INTO ?1", [new.to_string_lossy()])
        .map_err(internal)?;
    let seq = check(&new)?;
    if seq != last {
        return Err(bad(format!(
            "The backup ends with change {seq}, the database with {last}."
        )));
    }
    fs::rename(&new, &file).map_err(failed)?;
    for old in superfluous(&list(folder)?) {
        fs::remove_file(old).map_err(failed)?;
    }
    Ok(Some(file))
}

/// The backups of a folder, the oldest first.
pub fn list(folder: &Path) -> Result<Vec<PathBuf>> {
    let mut found: Vec<_> = fs::read_dir(folder)
        .map_err(failed)?
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.file_name().is_some_and(|n| {
                n.to_string_lossy().starts_with("pm-") && n.to_string_lossy().ends_with(".db")
            })
        })
        .collect();
    found.sort();
    Ok(found)
}

fn superfluous(all: &[PathBuf]) -> Vec<PathBuf> {
    let (older, _) = all.split_at(all.len().saturating_sub(HOURLY));
    // Of each day the last one.
    let mut days: BTreeMap<String, &PathBuf> = BTreeMap::new();
    for file in all {
        let name = file
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        days.insert(name.get(3..13).unwrap_or_default().to_owned(), file);
    }
    let daily: Vec<_> = days.values().rev().take(DAILY).collect();
    older
        .iter()
        .filter(|f| !daily.contains(&f))
        .cloned()
        .collect()
}

/// What a restore did.
#[derive(Debug)]
pub struct Restored {
    /// Where the database went which was there.
    pub aside: Option<PathBuf>,
    pub last_change: i64,
    /// Issues changed in this database after the last change of the backup.
    pub newer: Vec<String>,
    /// Files whose content is not in the folder.
    pub without_content: Vec<String>,
}

/// The lock which a running server holds beside its database.
pub fn lock(database: &Path) -> Result<File> {
    let path = database.with_extension("lock");
    let file = File::options()
        .create(true)
        .append(true)
        .open(&path)
        .map_err(failed)?;
    // A program which the holder has just started has the lock too, until it runs: 39 ms at most in a trial, and git is started all the
    // time. It gives nobody a lock which another one holds.
    let until = std::time::Instant::now() + std::time::Duration::from_secs(2);
    while file.try_lock().is_err() {
        if std::time::Instant::now() > until {
            return Err(bad(format!(
                "A server works with {}: stop it first.",
                database.display()
            )));
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    Ok(file)
}

/// Highest number of each kind of id in a text: `T1213`, `B307`, `R0412`.
fn highest(words: &str, found: &mut BTreeMap<char, i64>) {
    let bytes = words.as_bytes();
    for (at, _) in words.match_indices(['T', 'B', 'R']) {
        let digits = bytes[at + 1..]
            .iter()
            .take_while(|b| b.is_ascii_digit())
            .count();
        let alone = at == 0 || !bytes[at - 1].is_ascii_alphanumeric();
        if alone && (3..=6).contains(&digits) {
            let number = words[at + 1..at + 1 + digits].parse().unwrap_or(0);
            let entry = found.entry(char::from(bytes[at])).or_default();
            *entry = (*entry).max(number);
        }
    }
}

/// Puts a backup in the place of the database. No number is given twice which was given after it: those of the database
/// that goes aside, of the ledger folder and of its last commit count.
pub fn restore(backup: &Path, database: &Path, repository: &Path, now: &str) -> Result<Restored> {
    let _lock = lock(database)?;
    let last_change = check(backup)?;
    // Before anything is moved: one which this program cannot open would take the place of a good one.
    crate::schema::fits(backup)?;
    let mut floor: BTreeMap<char, i64> = BTreeMap::new();
    let ids = "SELECT id FROM item WHERE kind IN ('issue', 'delivery') UNION SELECT id FROM run";
    let ledger = repository.join(".claude/ledger");
    let backup_at: i64 = Connection::open_with_flags(backup, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .ok()
        .and_then(|c| {
            c.query_row("SELECT coalesce(max(at), 0) FROM change", [], |r| r.get(0))
                .ok()
        })
        .unwrap_or(0);
    let mut newer: Vec<String> = Vec::new();
    let mut read_db = false;
    let mut aside = None;
    if database.exists() {
        if let Ok(old) = Connection::open_with_flags(database, OpenFlags::SQLITE_OPEN_READ_WRITE) {
            read_db = true;
            let _ = old.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()));
            for row in query(&old, ids, &[]).unwrap_or_default() {
                highest(text(&row, "id"), &mut floor);
            }
            // One of an older form has no such table.
            let last = query(&old, "SELECT max(number) AS n FROM file", &[]).unwrap_or_default();
            if let Some(number) = last.first().and_then(|r| r["n"].as_i64()) {
                floor.insert('D', number);
            }
            // Every id which the history of this database ever touched, and those changed after the backup.
            for row in query(&old, "SELECT item, items, at FROM change", &[]).unwrap_or_default() {
                let touched = format!(
                    "{} {}",
                    text(&row, "item"),
                    text(&row, "items")
                );
                highest(&touched, &mut floor);
                if row["at"].as_i64().unwrap_or(0) > backup_at {
                    for word in touched.split_whitespace() {
                        let id = crate::names::owner_of(word);
                        if crate::ledger::is_issue(id) {
                            newer.push(id.to_owned());
                        }
                    }
                }
            }
        }
        let to = database.with_file_name(format!(
            "{}.replaced-{now}",
            database.file_name().unwrap_or_default().to_string_lossy()
        ));
        fs::rename(database, &to).map_err(failed)?;
        aside = Some(to);
    }
    for end in ["-wal", "-shm"] {
        let _ = fs::remove_file(format!("{}{end}", database.display()));
    }
    // Names of files, and the few files which name the others.
    for folder in ["tasks", "tasks/done", "it"] {
        for entry in fs::read_dir(ledger.join(folder))
            .into_iter()
            .flatten()
            .flatten()
        {
            highest(&entry.file_name().to_string_lossy(), &mut floor);
        }
    }
    for line in fs::read_to_string(ledger.join("gates.tsv"))
        .unwrap_or_default()
        .lines()
    {
        highest(line.split('\t').nth(1).unwrap_or_default(), &mut floor);
    }
    for file in ["runs", "deliveries"] {
        for line in fs::read_to_string(ledger.join(format!("pm/{file}.jsonl")))
            .unwrap_or_default()
            .lines()
        {
            let row: Value = serde_json::from_str(line).unwrap_or_default();
            highest(
                row["id"]
                    .as_str()
                    .or(row["item"].as_str())
                    .unwrap_or_default(),
                &mut floor,
            );
        }
    }
    // Of the files only the number stands there, in the rows of each item.
    for entry in fs::read_dir(ledger.join("pm"))
        .into_iter()
        .flatten()
        .flatten()
    {
        let words = fs::read_to_string(entry.path()).unwrap_or_default();
        let whole: Value = serde_json::from_str(&words).unwrap_or_default();
        let mut rows: Vec<Value> = whole["files"].as_array().cloned().unwrap_or_default();
        if entry.file_name() == "files.jsonl" {
            rows.extend(words.lines().filter_map(|l| serde_json::from_str(l).ok()));
        }
        for number in rows.iter().filter_map(|r| r["number"].as_i64()) {
            let entry = floor.entry('D').or_default();
            *entry = (*entry).max(number);
        }
    }
    // The ids of task and integration files ever committed, also those which were deleted since.
    let log = crate::programs::output(
        Command::new("git").arg("-C").arg(repository).args([
            "log",
            "--all",
            "--format=",
            "--name-only",
            "--diff-filter=A",
            "--",
            ".claude/ledger/tasks",
            ".claude/ledger/it",
        ]),
        b"",
        std::time::Duration::from_secs(30),
    );
    for path in log
        .map(|t| String::from_utf8_lossy(&t.stdout).into_owned())
        .unwrap_or_default()
        .lines()
    {
        highest(path.rsplit('/').next().unwrap_or(path), &mut floor);
    }
    // Without a database to look at: the commits after the backup name the issues changed since.
    if !read_db {
        let log = crate::programs::output(
            Command::new("git").arg("-C").arg(repository).args([
                "log",
                "--all",
                "--format=%ct",
                "--name-only",
                "--",
                ".claude/ledger/tasks",
            ]),
            b"",
            std::time::Duration::from_secs(30),
        );
        let mut after = false;
        for line in log
            .map(|t| String::from_utf8_lossy(&t.stdout).into_owned())
            .unwrap_or_default()
            .lines()
        {
            if let Ok(at) = line.trim().parse::<i64>() {
                after = at > backup_at;
                continue;
            }
            if after
                && let Some(name) = line.rsplit('/').next()
                && let Some(id) = name.split('-').next()
                && crate::ledger::is_issue(id)
            {
                newer.push(id.to_owned());
            }
        }
    }
    fs::copy(backup, database).map_err(failed)?;

    let mut connection = Connection::open(database).map_err(internal)?;
    connection
        .pragma_update(None, "foreign_keys", true)
        .map_err(internal)?;
    let outside = crate::rows::Outside::default();
    let seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64);
    let mut tx = Tx::begin(&mut connection, &outside, seconds)?;
    newer.sort();
    newer.dedup();
    let words = json!(
        floor
            .iter()
            .map(|(k, v)| (k.to_string(), *v))
            .collect::<BTreeMap<_, _>>()
    )
    .to_string();
    let server = pm_api::Actor {
        user: "server".into(),
        run: None,
    };
    crate::requests::keep_version(&mut tx, &server, "setting", FLOOR, &words)?;
    tx.commit(crate::rows::fields(json!({ "user": "server", "verb": "restore", "fingerprint": "", "answer": "{}", "reason": format!("from {}", backup.display()) })))?;
    let contents = crate::files::Contents {
        folder: database.with_file_name("files"),
        most: None,
    };
    let rows = query(
        &connection,
        "SELECT number, sha256 FROM file ORDER BY number",
        &[],
    );
    let without_content = rows
        .unwrap_or_default()
        .iter()
        .filter(|r| !contents.path(text(r, "sha256")).is_file())
        .map(|r| crate::files::id(r["number"].as_i64().unwrap_or(0)))
        .collect();
    Ok(Restored {
        aside,
        last_change,
        newer,
        without_content,
    })
}

const FLOOR: &str = "numbers-above";

/// From now on the numbers of a kind of id go on above this one.
pub(crate) fn raise(tx: &mut Tx<'_>, kind: char, above: i64) -> Result<()> {
    let floor = tx.query(
        "SELECT text FROM setting WHERE name = ?1 ORDER BY version DESC LIMIT 1",
        &[&FLOOR],
    )?;
    let floor: Option<Value> = floor
        .first()
        .and_then(|r| serde_json::from_str(text(r, "text")).ok());
    let mut floor = floor.unwrap_or_else(|| json!({}));
    if floor[kind.to_string()].as_i64().unwrap_or(0) < above {
        floor[kind.to_string()] = json!(above);
        let server = pm_api::Actor {
            user: "server".into(),
            run: None,
        };
        crate::requests::keep_version(tx, &server, "setting", FLOOR, &floor.to_string())?;
    }
    Ok(())
}

/// The next number of a kind of id: above the highest here, and above those given after a backup that was restored.
pub(crate) fn next_id(tx: &Tx<'_>, kind: char, highest: &str) -> Result<i64> {
    let here = tx
        .query(highest, &[])?
        .first()
        .and_then(|r| r["n"].as_i64())
        .unwrap_or(0);
    let floor = tx.query(
        "SELECT text FROM setting WHERE name = ?1 ORDER BY version DESC LIMIT 1",
        &[&FLOOR],
    )?;
    let floor: Value = floor
        .first()
        .and_then(|r| serde_json::from_str(text(r, "text")).ok())
        .unwrap_or_default();
    Ok(here.max(floor[kind.to_string()].as_i64().unwrap_or(0)) + 1)
}

/// Copies the newest backup, and the folders with what cannot be made up, to another place, by a command which gets the
/// files as its last words. Gives what it said when it failed.
pub fn copy_away(command: &[String], files: &[PathBuf]) -> std::result::Result<(), String> {
    let Some((program, words)) = command.split_first() else {
        return Err("no command for the copy is set".into());
    };
    let done = crate::programs::output(
        Command::new(program).args(words).args(files),
        b"",
        std::time::Duration::from_secs(900),
    )
    .map_err(|e| format!("{program}: {e}"))?;
    if done.status.success() {
        Ok(())
    } else {
        Err(format!(
            "{program}: {}",
            String::from_utf8_lossy(&done.stderr).trim()
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn of_old_ones_the_last_of_each_day_stays() {
        let file = |day: usize, hour: usize| {
            PathBuf::from(format!(
                "/b/pm-2027-{:02}-{:02}-{hour:02}00.db",
                1 + day / 28,
                1 + day % 28
            ))
        };
        let all: Vec<_> = (0..40)
            .flat_map(|day| (0..24).map(move |hour| file(day, hour)))
            .collect();
        let gone = superfluous(&all);
        let left: Vec<_> = all.iter().filter(|f| !gone.contains(f)).cloned().collect();
        // Eight hours, and the last one of each of the six days before.
        assert_eq!(left.len(), 8 + 6);
        assert_eq!(
            (&left[0], &left[5], &left[6]),
            (&file(33, 23), &file(38, 23), &file(39, 16))
        );
    }

    #[test]
    fn numbers_are_found_in_names() {
        let mut found = BTreeMap::new();
        for words in [
            "T1213-debug-lines.md",
            "B307.md",
            "R0412",
            "XT9999",
            "T12",
            "patch-T1300-x",
        ] {
            highest(words, &mut found);
        }
        assert_eq!(found, BTreeMap::from([('T', 1300), ('B', 307), ('R', 412)]));
    }
}
