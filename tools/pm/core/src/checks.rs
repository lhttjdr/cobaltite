//! The checks of a template (DESIGN.md, section 5): run before the change, without holding up others.

use crate::programs::output;
use crate::rows::Tx;
use crate::templates::{At, Check};
use crate::work::{Place, returns_of};
use crate::{Result, permissions::waived};
use pm_api::{Code, Refusal, Request};
use serde_json::{Value, json};
use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;

const LONGEST: Duration = Duration::from_secs(30);

/// Where the files are which checks read.
#[derive(Clone, Debug, Default)]
pub struct Places {
    /// `.claude/ledger`: `selfcheck/` and `it/`.
    pub ledger: PathBuf,
    /// The main checkout. Programs run as they are committed on its `main`.
    pub repository: PathBuf,
    /// Where the programs are written to run, beside the database.
    pub programs: PathBuf,
    /// The contents of the files, beside the database.
    pub files: crate::files::Contents,
}

/// What is to be checked before a request.
#[derive(Debug)]
pub struct Checks {
    at: Stamp,
    checks: Vec<Check>,
    issue: String,
    input: Value,
    places: Places,
}

/// The task as it was when it was checked.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Stamp {
    task: String,
    version: i64,
    pass: bool,
}

/// The result: what is missing, in lines.
#[derive(Debug)]
pub struct Proof {
    at: Stamp,
    missing: Vec<String>,
}

fn asked<'r>(tx: &Tx<'_>, request: &'r Request) -> Result<Option<(&'r str, At)>> {
    Ok(match request {
        Request::Submit { task, .. } => Some((task, At::Submit)),
        Request::Pass { task, .. } => Some((task, At::Pass)),
        Request::Move { task, by } if crate::change::needs_checks(tx, task, by)? => {
            Some((task, At::Submit))
        }
        _ => None,
    })
}

/// The checks which a request needs; none for most.
pub(crate) fn of(tx: &Tx<'_>, request: &Request, places: &Places) -> Result<Option<Checks>> {
    let Some((task, at)) = asked(tx, request)? else {
        return Ok(None);
    };
    let place = Place::of(tx, task)?;
    let row = &place.tasks[place.at];
    let checks: Vec<_> = place
        .template
        .task(place.key())
        .map(|s| s.check.iter().filter(|c| c.at == at).cloned().collect())
        .unwrap_or_default();
    if checks.is_empty() || waived(tx, task, Code::CheckFailed)? {
        return Ok(None);
    }
    let issue = row["parent"].as_str().unwrap_or_default().to_owned();
    let shared = tx.query(
        "SELECT 1 AS x FROM issue t JOIN item i ON i.id = t.item WHERE t.branch = ?1 AND i.id <> ?2 AND i.state NOT IN ('done', 'dropped')",
        &[&place.issue.get("branch").and_then(Value::as_str), &issue],
    )?;
    let input = json!({
        "issue": issue, "task": task, "key": row["key"], "round": row["round"], "returns": returns_of(tx, task)?.len(),
        "small": place.issue.get("small") == Some(&json!(1)), "branch": place.issue.get("branch"), "branch_shared": !shared.is_empty(),
        "worktree": place.issue.get("worktree"), "ledger": places.ledger, "repository": places.repository,
        "files": crate::files::for_checks(tx, &issue, if let Request::Submit { logs, .. } = request { logs } else { &[] })?,
    });
    let at = Stamp {
        task: task.into(),
        version: row["version"].as_i64().unwrap_or(0),
        pass: at == At::Pass,
    };
    Ok(Some(Checks {
        at,
        checks,
        issue,
        input,
        places: places.clone(),
    }))
}

impl Checks {
    /// Takes up to 30 seconds for each program.
    pub fn run(self) -> Proof {
        let missing = self.checks.iter().flat_map(|c| self.one(c)).collect();
        Proof {
            at: self.at,
            missing,
        }
    }

    fn one(&self, check: &Check) -> Vec<String> {
        if let Some(file) = &check.file {
            let file = file
                .replace("{issue}", &self.issue)
                .replace("{delivery}", &self.issue);
            if self.places.ledger.join(&file).is_file() {
                return Vec::new();
            }
            return vec![
                format!(
                    "{file} is missing. {}",
                    check.message.as_deref().unwrap_or_default()
                )
                .trim_end()
                .to_owned(),
            ];
        }
        self.program(&check.run).unwrap_or_else(|e| {
            vec![format!(
                "the check {} did not run: {e}",
                check.run.join(" ")
            )]
        })
    }

    /// The folder with `checks/` of `main`. It is written once for each state of these files.
    fn programs(&self) -> std::io::Result<PathBuf> {
        let git = |words: &[&str]| {
            let out = output(
                Command::new("git")
                    .arg("-C")
                    .arg(&self.places.repository)
                    .args(words),
                b"",
                std::time::Duration::from_secs(30),
            )?;
            if out.status.success() {
                return Ok(out.stdout);
            }
            Err(std::io::Error::other(
                String::from_utf8_lossy(&out.stderr).trim().to_owned(),
            ))
        };
        let text = |bytes: Vec<u8>| String::from_utf8_lossy(&bytes).into_owned();
        let state = text(git(&["rev-parse", "main:tools/pm/checks"])?)
            .trim()
            .to_owned();
        let folder = self.places.programs.join(&state);
        if !folder.is_dir() {
            std::fs::create_dir_all(&self.places.programs)?;
            // Complete at once: another check may look at the same time.
            let new = tempfile::Builder::new()
                .prefix(".new-")
                .tempdir_in(&self.places.programs)?;
            std::fs::create_dir(new.path().join("checks"))?;
            for path in text(git(&[
                "ls-tree",
                "--name-only",
                "main",
                "tools/pm/checks/",
            ])?)
            .lines()
            {
                let name = path.rsplit('/').next().unwrap_or(path);
                std::fs::write(
                    new.path().join("checks").join(name),
                    git(&["show", &format!("main:{path}")])?,
                )?;
            }
            let new = new.keep();
            if std::fs::rename(&new, &folder).is_err() {
                std::fs::remove_dir_all(&new)?; // the other one was first
            }
        }
        Ok(folder)
    }

    fn program(&self, words: &[String]) -> std::io::Result<Vec<String>> {
        let (program, rest) = words
            .split_first()
            .ok_or_else(|| std::io::Error::other("no program"))?;
        let mut command = Command::new(program);
        command.args(rest).current_dir(self.programs()?);
        let done = output(&mut command, self.input.to_string().as_bytes(), LONGEST)?;
        let lines = |b: &[u8]| {
            String::from_utf8_lossy(b)
                .lines()
                .map(str::to_owned)
                .collect::<Vec<_>>()
        };
        let (status, out, err) = (done.status, lines(&done.stdout), lines(&done.stderr));
        Ok(match status.code() {
            Some(0) => Vec::new(),
            Some(1) if !out.is_empty() => out,
            // Not a finding but a fault of the check: it is told, and proves nothing.
            _ => out
                .into_iter()
                .chain(err)
                .chain([format!("the check {} ended with {status}", words.join(" "))])
                .collect(),
        })
    }
}

impl Proof {
    /// For a try without a change.
    pub fn missing(&self) -> &[String] {
        &self.missing
    }
}

/// Refuses when a check found something, was not run, or saw another state of the task.
pub(crate) fn hold(needed: Option<&Checks>, proof: Option<&Proof>) -> Result<()> {
    let Some(needed) = needed else { return Ok(()) };
    let task = &needed.at.task;
    let refuse = |message: String, details: Vec<String>| {
        Err(Refusal {
            details,
            ..Refusal::new(Code::CheckFailed, message)
        })
    };
    match proof {
        None => refuse(format!("The checks of {task} were not run."), Vec::new()),
        Some(proof) if proof.at != needed.at => refuse(
            format!("{task} was changed while it was checked: try again."),
            Vec::new(),
        ),
        Some(proof) if !proof.missing.is_empty() => refuse(
            format!(
                "{task} is not {}:",
                if needed.at.pass {
                    "passed"
                } else {
                    "handed over"
                }
            ),
            proof.missing.clone(),
        ),
        Some(_) => Ok(()),
    }
}
