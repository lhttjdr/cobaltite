//! The database of the measurements, and the report files of `pool-run.sh` and `pool-merge.sh`.

use super::{MINUTE, Machines, Report, name_of};
use crate::rows::{Fields, query};
use crate::{Result, internal};
use rusqlite::{Connection, ToSql};
use serde_json::Value;
use std::collections::HashSet;
use std::path::Path;
use std::time::Duration;

const TABLES: &str = "
CREATE TABLE IF NOT EXISTS report (at INTEGER PRIMARY KEY, body TEXT NOT NULL) STRICT;
-- USD of a day by the last report of it. Beside the reports, which are many and go after 30 days.
CREATE TABLE IF NOT EXISTS money (day TEXT PRIMARY KEY, usd REAL NOT NULL, at INTEGER NOT NULL) STRICT;
CREATE TABLE IF NOT EXISTS test_run (
  request TEXT PRIMARY KEY, kind TEXT, task TEXT, name TEXT NOT NULL, worktree TEXT, \"commit\" TEXT, branch TEXT, uncommitted INTEGER,
  command TEXT NOT NULL, wish TEXT, machine TEXT, given_by TEXT, pid INTEGER, asked INTEGER NOT NULL, began INTEGER, ended INTEGER,
  exit_code INTEGER, others INTEGER,
  gone INTEGER -- its process is not there and it reported no end: the end is not known
) STRICT;
CREATE INDEX IF NOT EXISTS test_run_open ON test_run (asked) WHERE ended IS NULL AND gone IS NULL;
CREATE INDEX IF NOT EXISTS test_run_command ON test_run (command, ended);
CREATE INDEX IF NOT EXISTS test_run_name ON test_run (name, asked);
CREATE TABLE IF NOT EXISTS problem (
  number INTEGER PRIMARY KEY, kind TEXT NOT NULL, of TEXT NOT NULL, owner TEXT NOT NULL, since INTEGER NOT NULL, over INTEGER, words TEXT NOT NULL,
  action TEXT NOT NULL, taken_by TEXT, taken_at INTEGER
) STRICT;
CREATE INDEX IF NOT EXISTS problem_of ON problem (kind, of);
";

/// From the reports of a database which had no such table. Beside `max(at)` the other columns are of the same row.
const MONEY_OF_BEFORE: &str = "INSERT INTO money (day, usd, at)
  SELECT date(at, 'unixepoch', 'localtime'), json_extract(body, '$.spent') + 0.0, max(at) FROM report
  WHERE json_extract(body, '$.spent') IS NOT NULL AND NOT EXISTS (SELECT 1 FROM money) GROUP BY 1";

pub(super) fn open(path: &Path) -> Result<Connection> {
    let db = Connection::open(path).map_err(internal)?;
    db.busy_timeout(Duration::from_secs(5)).map_err(internal)?;
    db.pragma_update(None, "journal_mode", "WAL")
        .map_err(internal)?;
    db.execute_batch(TABLES).map_err(internal)?;
    db.execute(MONEY_OF_BEFORE, []).map_err(internal)?;
    Ok(db)
}

/// A run which was asked for and is not over.
#[derive(Clone, Debug)]
pub(super) struct Open {
    pub request: String,
    pub kind: String,
    pub name: String,
    pub command: String,
    pub machine: Option<String>,
    pub began: Option<i64>,
}

impl Machines {
    pub(super) fn rows(&self, sql: &str, parameters: &[&dyn ToSql]) -> Result<Vec<Fields>> {
        query(&self.db, sql, parameters)
    }

    pub(super) fn write(&self, sql: &str, parameters: &[&dyn ToSql]) -> Result<usize> {
        self.db.execute(sql, parameters).map_err(internal)
    }

    pub(super) fn keep_report(&self, report: &Report) -> Result<()> {
        let mut report = report.clone();
        if let Some(usd) = report.spent {
            let day = self.day(report.at)?;
            let of = report.spent_day.clone().unwrap_or_else(|| day.clone());
            self.write(
                "INSERT INTO money (day, usd, at) VALUES (?1, ?2, ?3)
                ON CONFLICT (day) DO UPDATE SET usd = excluded.usd, at = excluded.at WHERE excluded.at >= at",
                &[&of, &usd, &report.at],
            )?;
            if of != day {
                report.spent = None; // what this day costs is not known yet
            }
        }
        let body = serde_json::to_string(&report).map_err(internal)?;
        self.write(
            "INSERT OR REPLACE INTO report (at, body) VALUES (?1, ?2)",
            &[&report.at, &body],
        )?;
        Ok(())
    }

    /// Those of the last while, the oldest first.
    pub(super) fn reports(&self, since: i64) -> Vec<Report> {
        let rows = self
            .rows(
                "SELECT body FROM report WHERE at >= ?1 ORDER BY at",
                &[&since],
            )
            .unwrap_or_default();
        rows.iter()
            .filter_map(|r| serde_json::from_str(r["body"].as_str()?).ok())
            .collect()
    }

    pub(super) fn last_report(&self) -> Option<Report> {
        let row = self
            .rows("SELECT body FROM report ORDER BY at DESC LIMIT 1", &[])
            .ok()?
            .pop()?;
        serde_json::from_str(row["body"].as_str()?).ok()
    }

    /// Takes up the report files which are new, in their order, and ends the runs whose script is gone.
    pub(super) fn take_up(&mut self, now: i64) -> Result<()> {
        // Looked at before the files: a script writes its end before it ends.
        let gone: Vec<(String, i64)> = self
            .rows(
                "SELECT request, pid FROM test_run WHERE ended IS NULL AND gone IS NULL",
                &[],
            )?
            .iter()
            .filter_map(|r| Some((r["request"].as_str()?.to_owned(), r["pid"].as_i64()?)))
            .filter(|(_, pid)| !(self.alive)(*pid))
            .collect();
        let mut names: Vec<String> = std::fs::read_dir(&self.folders.spool)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| n.ends_with(".json") && !n.starts_with('.') && !self.seen.contains(n))
            .collect();
        names.sort();
        self.number += i64::from(!names.is_empty());
        // Many at the first look: all in one go.
        self.db.execute_batch("BEGIN").map_err(internal)?;
        let mut done = Ok(());
        for name in &names {
            let read = std::fs::read_to_string(self.folders.spool.join(name)).ok();
            let Some(run) = read.and_then(|t| serde_json::from_str::<Value>(&t).ok()) else {
                continue; // it is complete when it has its name: this one never will be
            };
            done = done.and_then(|()| self.keep_run(&run));
        }
        self.db
            .execute_batch(if done.is_ok() { "COMMIT" } else { "ROLLBACK" })
            .map_err(internal)?;
        done?;
        self.seen.extend(names);
        for (request, _) in gone {
            let sql = "UPDATE test_run SET gone = ?2 WHERE request = ?1 AND ended IS NULL";
            self.number += self.write(sql, &[&request, &now])? as i64;
        }
        let begun = "SELECT 1 AS x FROM test_run WHERE request = ?1 AND (began IS NOT NULL OR ended IS NOT NULL OR gone IS NOT NULL)";
        let mut over = Vec::new();
        for request in self.waiting.keys() {
            if !self.rows(begun, &[request])?.is_empty() {
                over.push(request.clone());
            }
        }
        for request in over {
            self.waiting.remove(&request);
        }
        Ok(())
    }

    fn keep_run(&self, run: &Value) -> Result<()> {
        let word = |name: &str| run[name].as_str().map(str::to_owned);
        let time = |name: &str| run[name].as_f64().map(|t| t as i64);
        let (Some(request), Some(asked)) = (word("request"), time("asked")) else {
            return Ok(());
        };
        let worktree = word("worktree").unwrap_or_default();
        // A seed has no worktree of its own.
        let name = if run["kind"] == "seed" {
            "seed"
        } else {
            name_of(&worktree)
        };
        let wish = word("wanted").filter(|w| w != "any");
        let sql = "INSERT INTO test_run (request, kind, task, name, worktree, \"commit\", branch, uncommitted, command, wish, machine, given_by, pid, asked, began, ended, exit_code, others)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18)
            ON CONFLICT (request) DO UPDATE SET machine = coalesce(excluded.machine, machine), given_by = coalesce(excluded.given_by, given_by),
              began = coalesce(excluded.began, began), ended = coalesce(excluded.ended, ended), exit_code = coalesce(excluded.exit_code, exit_code),
              others = coalesce(excluded.others, others)";
        self.write(
            sql,
            &[
                &request,
                &word("kind"),
                &word("task"),
                &name,
                &worktree,
                &word("commit"),
                &word("branch"),
                &run["uncommitted"].as_bool(),
                &word("command").unwrap_or_default(),
                &wish,
                &word("machine"),
                &word("given_by"),
                &run["pid"].as_i64(),
                &asked,
                &time("began"),
                &time("ended"),
                &run["exit_code"].as_i64(),
                &run["others"].as_i64(),
            ],
        )?;
        Ok(())
    }

    pub(super) fn open_runs(&self) -> Result<Vec<Open>> {
        let rows = self.rows(
            "SELECT * FROM test_run WHERE ended IS NULL AND gone IS NULL ORDER BY asked",
            &[],
        )?;
        let word = |r: &Fields, n: &str| r[n].as_str().map(str::to_owned);
        Ok(rows
            .iter()
            .map(|r| Open {
                request: word(r, "request").unwrap_or_default(),
                kind: word(r, "kind").unwrap_or_default(),
                name: word(r, "name").unwrap_or_default(),
                command: word(r, "command").unwrap_or_default(),
                machine: word(r, "machine"),
                began: r["began"].as_i64(),
            })
            .collect())
    }

    /// Seconds of the last run of this command which ended with 0: one that failed at once says nothing.
    pub(super) fn expected(&self, command: &str) -> i64 {
        let sql = "SELECT ended - began AS s FROM test_run WHERE command = ?1 AND exit_code = 0 AND began IS NOT NULL ORDER BY ended DESC LIMIT 1";
        let last = self
            .rows(sql, &[&command])
            .ok()
            .and_then(|mut r| r.pop()?["s"].as_i64());
        last.unwrap_or(self.limits.unknown_run * MINUTE)
    }

    /// Where a worktree ran last.
    pub(super) fn last_machine(&self, name: &str) -> Option<String> {
        let sql = "SELECT machine FROM test_run WHERE name = ?1 AND machine IS NOT NULL ORDER BY began DESC LIMIT 1";
        self.rows(sql, &[&name]).ok()?.pop()?["machine"]
            .as_str()
            .map(str::to_owned)
    }

    /// Machines of a full test under way: those which it reported, and those in its folder, as `pool-run.sh` finds them.
    pub(super) fn full_tests(&self, runs: &[Open], now: i64) -> HashSet<String> {
        let reported = runs
            .iter()
            .filter(|r| r.kind == "delivery")
            .filter_map(|r| r.machine.clone());
        let mut found: HashSet<String> = reported.collect();
        for folder in std::fs::read_dir(&self.folders.logs)
            .into_iter()
            .flatten()
            .flatten()
        {
            let path = folder.path();
            let changed = folder.metadata().and_then(|m| m.modified()).ok();
            let at = changed
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map_or(0, |d| d.as_secs() as i64);
            if !folder.file_name().to_string_lossy().starts_with("pm-2")
                || now - at > 120 * MINUTE
                || !path.is_dir()
            {
                continue;
            }
            let summary = std::fs::read_to_string(path.join("summary.txt")).unwrap_or_default();
            if summary.lines().any(|l| l.starts_with("pm_green")) {
                continue;
            }
            let ids =
                (0..10).filter_map(|n| std::fs::read_to_string(path.join(format!("id{n}"))).ok());
            found.extend(
                ids.map(|id| id.trim().to_owned())
                    .filter(|id| !id.is_empty()),
            );
        }
        found
    }

    /// Each day: reports older than 30 days, but for one an hour, go; report files which stand here go into a folder of the day.
    pub fn tidy_up(&mut self, now: i64) -> Result<()> {
        let old = now - 30 * 24 * 60 * MINUTE;
        self.write("DELETE FROM report WHERE at < ?1 AND at NOT IN (SELECT min(at) FROM report WHERE at < ?1 GROUP BY at / 3600)", &[&old])?;
        let taken = self.folders.spool.join("taken");
        std::fs::create_dir_all(&taken).map_err(internal)?;
        for name in self.seen.clone() {
            let asked = name
                .split('-')
                .next()
                .and_then(|t| t.parse::<i64>().ok())
                .map_or(now, |t| t / 1_000_000);
            if now - asked > 2 * 24 * 60 * MINUTE
                && std::fs::rename(self.folders.spool.join(&name), taken.join(&name)).is_ok()
            {
                self.seen.remove(&name);
            }
        }
        Ok(())
    }
}
