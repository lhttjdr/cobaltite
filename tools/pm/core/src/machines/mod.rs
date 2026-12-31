//! The test machines (DESIGN.md, 6.3): what is reported of them, which one a waiting run takes, and what is wrong.
//!
//! These are measurements, not decisions about work: they lie in a database of their own beside the other one, and have no
//! row of history. What somebody does about a machine is a [`pm_api::Request`] as everything else.
//!
//! Nothing here starts, ends or holds a machine, or stops a run.

mod choice;
mod pool;
mod problems;
mod records;

pub use choice::Turn;
pub use problems::{Outside, Problem};

use crate::{Result, bad};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::PathBuf;

pub(crate) const MINUTE: i64 = 60;

/// `machines.toml`
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Limits {
    pub most: usize,
    pub day: f64,
    pub life: i64,
    pub report_old: i64,
    pub report_gone: i64,
    pub given: i64,
    pub gave_up: f64,
    pub starting: i64,
    pub unknown_run: i64,
    pub spare: i64,
    pub memory_low_gb: f64,
    pub disk_free_gb: f64,
    pub disk_low_gb: f64,
    pub disk_full: f64,
    pub disk_tidy: f64,
    pub long_wait: i64,
    pub long_wait_delivery: i64,
    pub near_end: i64,
    pub held_idle: i64,
    pub held_free: i64,
    pub idle: i64,
    pub idle_processor: f64,
    pub to_the_pm: i64,
    pub size: Vec<Size>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Size {
    pub cores: i64,
    pub places: i64,
    pub usd: f64,
}

impl Limits {
    pub fn parse(text: &str) -> Result<Limits> {
        let limits: Limits =
            toml::from_str(text).map_err(|e| bad(format!("machines.toml: {e}")))?;
        if limits.size.is_empty() || limits.size.iter().any(|s| s.cores < 1 || s.places < 1) {
            return Err(bad("machines.toml: a size has cores and places."));
        }
        Ok(limits)
    }

    /// Of a machine with so many cores; of another number that of the largest which is not larger.
    fn size(&self, cores: i64) -> &Size {
        let fitting = self.size.iter().filter(|s| s.cores <= cores);
        fitting
            .max_by_key(|s| s.cores)
            .or(self.size.iter().min_by_key(|s| s.cores))
            .unwrap_or(&self.size[0])
    }
}

/// What the reporter sends each minute.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Report {
    pub at: i64,
    /// USD of the day, by `pool.sh spend`.
    #[serde(default)]
    pub spent: Option<f64>,
    /// The day which that names, `2027-01-01`. None: a reporter of before, which meant the day of `at`.
    #[serde(default)]
    pub spent_day: Option<String>,
    pub machines: Vec<Sample>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sample {
    pub id: String,
    /// Cores.
    pub size: i64,
    pub state: String,
    pub since: i64,
    pub answers: bool,
    /// Of one that does not answer: did its ssh port say anything?
    #[serde(default)]
    pub banner: Option<bool>,
    #[serde(default)]
    pub processor: Option<f64>,
    #[serde(default)]
    pub load: Option<f64>,
    #[serde(default)]
    pub memory_free_gb: Option<f64>,
    #[serde(default)]
    pub disk_free_gb: Option<f64>,
    #[serde(default)]
    pub disk_percent: Option<f64>,
    /// Its tools and databases are there. `seeded`: as reports before called it, which waited for a build nobody makes any more.
    #[serde(default, alias = "seeded")]
    pub ready: bool,
    /// `<worktree> <program>`, busy for a long time without a pause.
    #[serde(default)]
    pub stuck: Vec<String>,
}

/// What `pool-run.sh` asks for.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ask {
    pub request: String,
    pub worktree: String,
    #[serde(default)]
    pub command: String,
    #[serde(default)]
    pub wish: Option<String>,
}

struct Waiting {
    ask: Ask,
    since: i64,
    polled: i64,
    given: Option<(String, i64)>,
    /// Machines on which the script found no free place, until when they are left out.
    out: BTreeMap<String, i64>,
}

/// Where the files are.
#[derive(Clone, Debug)]
pub struct Folders {
    pub database: PathBuf,
    pub spool: PathBuf,
    /// `<machine> <name>` or `<machine> drain`, a line each. It works without this service too.
    pub reserved: PathBuf,
    /// The folders of `pool-merge.sh`, `pm-<date>-<time>`.
    pub logs: PathBuf,
}

pub struct Machines {
    db: Connection,
    folders: Folders,
    limits: Limits,
    alive: Box<dyn Fn(i64) -> bool + Send>,
    /// Report files which were taken up.
    seen: HashSet<String>,
    waiting: BTreeMap<String, Waiting>,
    held_since: HashMap<(String, String), i64>,
    /// Deliveries whose machine was given back, and when.
    freed: HashMap<String, i64>,
    started: i64,
    /// When the dispatcher asked last.
    watched: Option<i64>,
    /// Grows with each change of what is shown.
    number: i64,
}

/// `b307` of `b307` and `b307-x`.
pub fn delivery_of(name: &str) -> Option<&str> {
    let digits = name
        .strip_prefix(['b', 'B'])?
        .bytes()
        .take_while(u8::is_ascii_digit)
        .count();
    let after = name.as_bytes().get(1 + digits);
    (digits >= 3 && after.is_none_or(|b| !b.is_ascii_alphanumeric() || b.is_ascii_lowercase()))
        .then(|| &name[..=digits])
}

/// The name of a worktree, as `pool-run.sh` has it.
pub(crate) fn name_of(worktree: &str) -> &str {
    let last = worktree
        .trim_end_matches('/')
        .rsplit('/')
        .next()
        .unwrap_or(worktree);
    last.strip_prefix("koopa-rs-").unwrap_or(last)
}

impl Machines {
    /// `alive`: is this process one of the scripts?
    pub fn open(
        folders: Folders,
        limits: Limits,
        now: i64,
        alive: Box<dyn Fn(i64) -> bool + Send>,
    ) -> Result<Machines> {
        let mut machines = Machines {
            db: records::open(&folders.database)?,
            folders,
            limits,
            alive,
            seen: HashSet::new(),
            waiting: BTreeMap::new(),
            held_since: HashMap::new(),
            freed: HashMap::new(),
            started: now,
            watched: None,
            number: now,
        };
        machines.look_again(now)?;
        Ok(machines)
    }

    pub fn set_limits(&mut self, limits: Limits) {
        self.limits = limits;
    }

    /// What the report files and the file `reserved` say now.
    pub fn look_again(&mut self, now: i64) -> Result<()> {
        self.take_up(now)?;
        let held: Vec<_> = self
            .reserved()
            .into_iter()
            .filter(|r| r.1 != DRAIN)
            .collect();
        self.held_since.retain(|k, _| held.contains(k));
        for key in held {
            self.held_since.entry(key).or_insert(now);
        }
        let most = (self.limits.gave_up * MINUTE as f64) as i64;
        let before = self.waiting.len();
        // One which got a machine and did not begin is gone too.
        let given = self.limits.given * MINUTE;
        self.waiting.retain(|_, w| {
            now - w.polled <= most && w.given.as_ref().is_none_or(|g| now - g.1 <= given)
        });
        self.number += i64::from(before != self.waiting.len());
        Ok(())
    }

    pub fn report(&mut self, report: &Report, now: i64) -> Result<()> {
        // A clock which goes wrong must not make an old report new.
        if (report.at - now).abs() > 5 * MINUTE {
            return Err(bad(format!(
                "The report is of another time ({}); it is {now}.",
                report.at
            )));
        }
        self.number += 1;
        self.keep_report(report)
    }

    /// Lines of `reserved`: machine, and a name or `drain`.
    pub fn reserved(&self) -> Vec<(String, String)> {
        let words = std::fs::read_to_string(&self.folders.reserved).unwrap_or_default();
        let line = |l: &str| {
            let mut words = l.split_whitespace();
            Some((words.next()?.to_owned(), words.next()?.to_owned()))
        };
        words
            .lines()
            .filter(|l| !l.starts_with('#'))
            .filter_map(line)
            .collect()
    }

    /// Writes `reserved` with a line more or fewer, whole at once.
    pub fn reserve(&mut self, machine: &str, name: &str, on: bool, now: i64) -> Result<()> {
        let mut lines = self.reserved();
        for (_, name) in lines
            .iter()
            .filter(|(m, n)| m == machine && n != DRAIN && name != DRAIN)
        {
            let of = delivery_of(name).unwrap_or(name);
            self.freed.insert(of.to_owned(), now);
        }
        lines.retain(|(m, n)| m != machine || (n == DRAIN) != (name == DRAIN));
        if on {
            lines.push((machine.into(), name.into()));
        }
        let words: String = lines.iter().map(|(m, n)| format!("{m} {n}\n")).collect();
        let failed = |e: std::io::Error| {
            bad(format!(
                "{} cannot be written: {e}",
                self.folders.reserved.display()
            ))
        };
        let new = self.folders.reserved.with_extension("new");
        std::fs::write(&new, words)
            .and_then(|()| std::fs::rename(&new, &self.folders.reserved))
            .map_err(failed)?;
        self.number += 1;
        Ok(())
    }

    /// Is this machine one which was reported last?
    pub fn knows(&self, machine: &str) -> bool {
        self.last_report()
            .is_some_and(|r| r.machines.iter().any(|m| m.id == machine))
    }

    /// `{number, at, age, machines, queue, problems}`; only the number when nothing was changed since.
    pub fn state(&mut self, since: Option<i64>, now: i64) -> Result<Value> {
        if since == Some(self.number) {
            return Ok(json!({ "number": self.number }));
        }
        let report = self.last_report();
        let problems = self.standing()?;
        let queue = self.queue(now)?;
        Ok(json!({
            "number": self.number, "at": now, "reported": report.as_ref().map(|r| r.at), "spent": report.as_ref().and_then(|r| r.spent),
            "machines": self.shown(now)?, "queue": queue, "problems": problems,
        }))
    }
}

pub(crate) const DRAIN: &str = "drain";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        for (name, delivery) in [
            ("b307", Some("b307")),
            ("b307-x", Some("b307")),
            ("b307prep", Some("b307")),
            ("b30", None),
            ("t1297-1a", None),
            ("board", None),
        ] {
            assert_eq!(delivery_of(name), delivery, "{name}");
        }
        assert_eq!(
            (name_of("/a/koopa-rs-b307/"), name_of("koopa-rs")),
            ("b307", "koopa-rs")
        );
    }

    #[test]
    fn limits_of_the_file() {
        let limits = Limits::parse(include_str!("../../../machines.toml")).unwrap();
        assert_eq!(
            [32, 16, 8, 64, 4].map(|c| limits.size(c).places),
            [5, 3, 2, 5, 2]
        );
        assert!(Limits::parse("most = 7").is_err());
    }
}
