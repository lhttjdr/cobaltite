//! The switch from the files of the ledger to this service, and the way back (DESIGN.md, 11.5, 11.8): what is done to the files.
//! No server works with the database meanwhile.

use crate::{Service, bad};
use pm_api::{Code, Mode, Refusal, Request};
use pm_core::board::{Around, Epics};
use pm_core::{Given, Kept, MARK, Reader, Result, send};
use serde_json::json;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Told after each task which stays when the program is killed: the tests stop there.
type At<'a> = &'a dyn Fn(&'static str);

/// While this file is there the writing scripts of the ledger refuse and name `pm`. It is made first and taken away last: as
/// long as anything is closed, it says so.
fn mark(ledger: &Path) -> PathBuf {
    ledger.join("pm").join(MARK)
}
/// Which this service exports in the top folder. The folder itself stays writable: a merge changes other files in it.
const TABLES: [&str; 4] = ["gates.tsv", "returns.tsv", "scores.tsv", "batches.tsv"];
const FOLDERS: [&str; 2] = ["tasks", "tasks/done"];
/// So often it is looked whether somebody still writes.
const TRIES: usize = 20;

fn failed(path: &Path, error: std::io::Error) -> Refusal {
    bad(format!("{}: {error}", path.display()))
}

fn permit(path: &Path, writable: bool) -> Result<()> {
    let mode = fs::metadata(path)
        .map_err(|e| failed(path, e))?
        .permissions()
        .mode();
    let new = if writable {
        mode | 0o200
    } else {
        mode & !0o222
    };
    if new == mode {
        return Ok(());
    }
    fs::set_permissions(path, fs::Permissions::from_mode(new)).map_err(|e| failed(path, e))
}

/// Takes the write permission from what this service exports, or gives it back: files and folders of the issues. The files alone
/// are not enough, since `sed -i` and `os.replace` put a new one in their place.
fn guard(ledger: &Path, on: bool, at: At) -> Result<()> {
    if !on {
        FOLDERS
            .iter()
            .try_for_each(|f| permit(&ledger.join(f), true))?;
    }
    for folder in FOLDERS {
        let path = ledger.join(folder);
        for entry in fs::read_dir(&path).map_err(|e| failed(&path, e))?.flatten() {
            if entry.file_type().is_ok_and(|t| t.is_file()) {
                permit(&entry.path(), !on)?;
                at("some files");
            }
        }
    }
    for table in TABLES.iter().map(|t| ledger.join(t)).filter(|t| t.exists()) {
        permit(&table, !on)?;
    }
    if on {
        FOLDERS
            .iter()
            .rev()
            .try_for_each(|f| permit(&ledger.join(f), false))?;
    }
    Ok(())
}

/// The newest comparison of the service with the files (`compare.py --live`), a line of `compare.tsv` beside the database, has
/// nothing unexplained and is of the last hour; or the PM says why not.
pub fn compared(database: &Path, now: i64, explained: Option<&str>) -> Result<String> {
    let path = database.with_file_name("compare.tsv");
    let all = fs::read_to_string(&path).unwrap_or_default();
    let last: Vec<_> = all.lines().last().unwrap_or_default().split('\t').collect();
    let at = last.first().and_then(|w| w.parse::<i64>().ok());
    let open = last.get(1).and_then(|w| w.parse::<i64>().ok());
    let problem = match (at, open) {
        (Some(at), _) if now - at > 3600 => {
            format!("the last one is {} minutes old", (now - at) / 60)
        }
        (Some(_), Some(0)) => return Ok("the last comparison is clean".into()),
        (Some(_), Some(n)) => format!(
            "{n} unexplained: {}",
            last.get(4).copied().unwrap_or("not named")
        ),
        _ => "there is none".into(),
    };
    match explained.map(str::trim).filter(|w| !w.is_empty()) {
        Some(words) => Ok(format!(
            "the comparison with the files: {problem}. The PM: {words}"
        )),
        None => Err(bad(format!(
            "The comparison with the files ({}): {problem}. Run tools/pm/compare.py --live; when you know the cause, say it: --explained \"…\". Nothing was switched.",
            path.display()
        ))),
    }
}

impl Service {
    fn ledger(&self) -> PathBuf {
        self.config.places.ledger.clone()
    }

    /// What the screens tell from the files now, for the rows.
    fn kept(&self) -> Result<Kept> {
        let now = self.now();
        let tests = {
            let mut machines = self.machines();
            machines.look_again(now)?;
            machines.begun_tests(now)?
        };
        let around = Around {
            agents: &self.config.agents,
            epics: &Epics::default(),
            workflow_fault: None,
            roles_fault: None,
            ledger: &self.config.places.ledger,
            repository: &self.config.places.repository,
            tests,
            now,
        };
        Reader::open(&self.path)?.kept(&around)
    }

    /// Is this commit in the branch `next`?
    fn is_in(&self, branch: &str, commit: &str) -> bool {
        let mut git = std::process::Command::new("git");
        git.arg("-C").arg(&self.config.places.repository).args([
            "merge-base",
            "--is-ancestor",
            commit,
            branch,
        ]);
        pm_core::programs::output(&mut git, b"", Duration::from_secs(30))
            .is_ok_and(|o| o.status.success())
    }

    /// The table for the PM: who goes on with what.
    pub fn switch_table(&self) -> Result<String> {
        self.follow_the_files(false)?;
        self.lock().switch_table()
    }

    /// Everything as it is told in 11.5, step 5. When something does not fit, the files are as before and nothing is changed.
    /// Killed on the way, `switch_back` puts it right.
    pub fn switch(&self, table: &str, next: &str) -> Result<Vec<Given>> {
        self.switch_by_tasks(table, next, &|_| {})
    }

    #[doc(hidden)]
    pub fn switch_by_tasks(&self, table: &str, next: &str, at: At) -> Result<Vec<Given>> {
        let in_next = |commit: &str| self.is_in(next, commit);
        self.follow_the_files(false)?;
        // First only a look: most often the table is older than the files.
        self.lock().switch(table, &in_next, &self.kept()?, false)?;
        let ledger = self.ledger();
        let done = self
            .guarded(&ledger, at)
            .and_then(|()| self.kept())
            .and_then(|kept| self.lock().switch(table, &in_next, &kept, true));
        let given = match done {
            Ok(given) => given,
            Err(refusal) => {
                self.unguard(&ledger, at)?;
                return Err(refusal);
            }
        };
        at("the service rules");
        // What cannot be written yet is written by the server, each minute.
        if let Err(refusal) = self.write_the_files() {
            eprintln!("pm-server: the first export: {}", refusal.message);
        }
        at("the first export");
        Ok(given)
    }

    /// A switch, or the way back, which was killed: the files rule, and are still closed.
    pub fn is_half_switched(&self) -> Result<bool> {
        Ok(self.lock().mirrors()? && mark(&self.ledger()).exists())
    }

    /// Nobody writes any more, and the database has all that was written.
    fn guarded(&self, ledger: &Path, at: At) -> Result<()> {
        let mark = mark(ledger);
        fs::create_dir_all(ledger.join("pm"))
            .and_then(|()| {
                fs::write(
                    &mark,
                    "The PM service rules this ledger (tools/pm/DESIGN.md, 11.5). Use pm.\n",
                )
            })
            .map_err(|e| failed(&mark, e))?;
        at("the mark");
        guard(ledger, true, at)?;
        at("all files");
        let mut quiet = 0;
        for _ in 0..TRIES {
            quiet = if self.follow_the_files(false)?.is_none() {
                quiet + 1
            } else {
                0
            };
            if quiet == 2 {
                break;
            }
            std::thread::sleep(Duration::from_millis(500));
        }
        if quiet < 2 {
            return Err(bad(
                "The files of the ledger still change: somebody writes them. Nothing was switched.",
            ));
        }
        self.same_as_the_files(ledger)
    }

    /// What this service would write has to be what is there, byte for byte.
    fn same_as_the_files(&self, ledger: &Path) -> Result<()> {
        let trial = self.path.with_file_name("switch-trial");
        if trial.exists() {
            fs::remove_dir_all(&trial).map_err(|e| failed(&trial, e))?;
        }
        self.export_to(&trial)?;
        let mut other = Vec::new();
        for folder in ["tasks", "tasks/done", "."] {
            for entry in fs::read_dir(ledger.join(folder))
                .map_err(|e| failed(ledger, e))?
                .flatten()
            {
                let name = entry.file_name().to_string_lossy().into_owned();
                let ours = if folder == "." {
                    TABLES.contains(&name.as_str())
                } else {
                    name.starts_with('T') && name.ends_with(".md")
                };
                if ours
                    && fs::read(entry.path()).ok() != fs::read(trial.join(folder).join(&name)).ok()
                {
                    other.push(format!("{folder}/{name}"));
                }
            }
        }
        fs::remove_dir_all(&trial).map_err(|e| failed(&trial, e))?;
        if other.is_empty() {
            return Ok(());
        }
        Err(Refusal {
            details: other,
            ..bad("The export is not what the files are; nothing was switched:")
        })
    }

    fn unguard(&self, ledger: &Path, at: At) -> Result<()> {
        guard(ledger, false, at)?;
        at("all files");
        let mark = mark(ledger);
        match fs::remove_file(&mark) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(failed(&mark, e)),
            _ => Ok(()),
        }
    }

    /// The way back: the files have everything, may be written, and rule. What they have no place for stays in the database
    /// and in `pm/`.
    /// Gives false when only a switch was undone which had been killed.
    pub fn switch_back(&self) -> Result<bool> {
        self.switch_back_by_tasks(&|_| {})
    }

    #[doc(hidden)]
    pub fn switch_back_by_tasks(&self, at: At) -> Result<bool> {
        if self.is_half_switched()? {
            self.unguard(&self.ledger(), at)?;
            self.follow_the_files(false)?;
            return Ok(false);
        }
        if self.lock().mirrors()? {
            return Err(bad("The files rule already."));
        }
        self.write_the_files()?;
        let foreign = self.lock().foreign()?;
        if !foreign.is_empty() {
            return Err(Refusal {
                details: foreign,
                ..Refusal::new(
                    Code::BadRequest,
                    "Changed by hand, and not written over: take these over or throw them away first. Nothing was switched back:",
                )
            });
        }
        let who = crate::server();
        send(
            &self.store,
            &who,
            None,
            &Request::SetMode { mode: Mode::Mirror },
        )?;
        at("the files rule");
        self.unguard(&self.ledger(), at)?;
        self.follow_the_files(false)?;
        Ok(true)
    }

    /// The agents get these with the first message after the switch.
    pub fn told(given: &[Given]) -> Vec<String> {
        given.iter().map(|g| json!({ "user": g.user, "task": g.task, "duty": g.duty, "run": g.run, "token": g.token }).to_string()).collect()
    }
}
