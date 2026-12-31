//! The switch from the files of the ledger to this service, and the way back (DESIGN.md, 11.5, 11.8): what is done to the files.
//! No server works with the database meanwhile.

use crate::{Service, bad};
use pm_api::{Code, Mode, Refusal, Request};
use pm_core::{Given, Result, send};
use serde_json::json;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// While this file is there the writing scripts of the ledger refuse and name `pm`.
pub const SWITCHED: &str = "pm/switched";
/// Which this service exports in the top folder. The folder itself stays writable: a merge changes other files in it.
const TABLES: [&str; 3] = ["gates.tsv", "returns.tsv", "scores.tsv"];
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

/// Takes the write permission from what this service exports, or gives it back: files and folders of the tasks. The files alone
/// are not enough, since `sed -i` and `os.replace` put a new one in their place.
fn guard(ledger: &Path, on: bool) -> Result<()> {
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

impl Service {
    fn ledger(&self) -> PathBuf {
        self.config.places.ledger.clone()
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
    pub fn switch(&self, table: &str, next: &str) -> Result<Vec<Given>> {
        let in_next = |commit: &str| self.is_in(next, commit);
        self.follow_the_files(false)?;
        // First only a look: most often the table is older than the files.
        self.lock().switch(table, &in_next, false)?;
        let ledger = self.ledger();
        let done = self
            .guarded(&ledger)
            .and_then(|()| self.lock().switch(table, &in_next, true));
        let given = match done {
            Ok(given) => given,
            Err(refusal) => {
                self.unguard(&ledger)?;
                return Err(refusal);
            }
        };
        // The service rules now. What cannot be written yet is written by the server, each minute.
        if let Err(refusal) = self.write_the_files() {
            eprintln!("pm-server: the first export: {}", refusal.message);
        }
        Ok(given)
    }

    /// Nobody writes any more, and the database has all that was written.
    fn guarded(&self, ledger: &Path) -> Result<()> {
        let mark = ledger.join(SWITCHED);
        fs::create_dir_all(ledger.join("pm"))
            .and_then(|()| {
                fs::write(
                    &mark,
                    "The PM service rules this ledger (tools/pm/DESIGN.md, 11.5). Use pm.\n",
                )
            })
            .map_err(|e| failed(&mark, e))?;
        guard(ledger, true)?;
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

    fn unguard(&self, ledger: &Path) -> Result<()> {
        guard(ledger, false)?;
        let mark = ledger.join(SWITCHED);
        match fs::remove_file(&mark) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(failed(&mark, e)),
            _ => Ok(()),
        }
    }

    /// The way back: the files have everything, may be written, and rule. What they have no place for stays in the database
    /// and in `pm/`.
    pub fn switch_back(&self) -> Result<()> {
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
        self.unguard(&self.ledger())?;
        self.follow_the_files(false)?;
        Ok(())
    }

    /// The agents get these with the first message after the switch.
    pub fn told(given: &[Given]) -> Vec<String> {
        given.iter().map(|g| json!({ "user": g.user, "step": g.step, "duty": g.duty, "run": g.run, "token": g.token }).to_string()).collect()
    }
}
