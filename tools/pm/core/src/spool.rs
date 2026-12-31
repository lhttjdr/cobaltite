//! The report files of `tools/dev/pool-run.sh` (DESIGN.md, 6.3): only read here, to see whether an agent waits for a run
//! that still lives.

use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

/// `~/.cobaltite/pm/spool`
#[derive(Clone, Debug, Default)]
pub struct Spool(pub PathBuf);

/// Older ones are not looked at.
const LOOKED_AT: i64 = 24 * 3600;

/// The last request for a machine of a task, for each worktree.
#[derive(Clone, Debug, PartialEq)]
pub struct LastRun {
    pub worktree: String,
    pub command: String,
    pub machine: Option<String>,
    pub asked: i64,
    pub ended: bool,
    pub exit_code: Option<i64>,

    /// Its process is there. One which is not there and wrote no end was killed.
    pub alive: bool,
}

impl LastRun {
    pub fn dead(&self) -> bool {
        !self.ended && !self.alive
    }

    pub fn goes_on(&self) -> bool {
        !self.ended && self.alive
    }
}

/// Is this one of the scripts which report their runs?
pub fn is_script(pid: i64) -> bool {
    lives(pid)
}

/// Is this still the script? The number of a process that ended is given to another one.
fn lives(pid: i64) -> bool {
    fs::read(format!("/proc/{pid}/cmdline")).is_ok_and(|c| {
        String::from_utf8_lossy(&c).contains("pool-run")
            || String::from_utf8_lossy(&c).contains("pool-merge")
    })
}

impl Spool {
    /// Task -> its last request of each worktree. Files which cannot be read are left out: they are only a hint.
    pub fn last_runs(&self, now: i64) -> BTreeMap<String, Vec<LastRun>> {
        // One request has up to three files; the names begin with its time, in millionths of a second.
        let mut requests: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for entry in fs::read_dir(&self.0).into_iter().flatten().flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let Some((request, _)) = name.strip_suffix(".json").and_then(|n| n.rsplit_once('-'))
            else {
                continue;
            };
            let asked = request
                .split('-')
                .next()
                .and_then(|t| t.parse::<i64>().ok())
                .map(|t| t / 1_000_000);
            if asked.is_some_and(|at| now - at < LOOKED_AT) {
                requests.entry(request.to_owned()).or_default().push(name);
            }
        }
        let mut last: BTreeMap<(String, String), LastRun> = BTreeMap::new();
        for (_, mut files) in requests {
            files.sort(); // asked, began, ended
            let Some(newest) = files.last() else { continue };
            let found = fs::read_to_string(self.0.join(newest))
                .ok()
                .and_then(|t| serde_json::from_str::<Value>(&t).ok());
            let Some(run) = found else { continue };
            let word = |name: &str| run[name].as_str().map(str::to_owned);
            let Some(task) = word("task") else { continue };
            let worktree = word("worktree").unwrap_or_default();
            let ended = run["event"] == "ended";
            let run = LastRun {
                worktree: worktree.clone(),
                command: word("command").unwrap_or_default(),
                machine: word("machine"),
                asked: run["asked"].as_f64().unwrap_or(0.0) as i64,
                ended,
                exit_code: run["exit_code"].as_i64(),

                alive: !ended && run["pid"].as_i64().is_some_and(lives),
            };
            last.insert((task, worktree), run); // the later request of a worktree takes the place of the earlier
        }
        let mut of_tasks: BTreeMap<String, Vec<LastRun>> = BTreeMap::new();
        for ((task, _), run) in last {
            of_tasks.entry(task).or_default().push(run);
        }
        of_tasks
    }
}
