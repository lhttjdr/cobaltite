//! The checks of a template (DESIGN.md, section 5): run before the change, without holding up others.

use crate::rows::Tx;
use crate::templates::{At, Check};
use crate::work::{Place, returns_of};
use crate::{Result, permissions::waived};
use pm_api::{Code, Refusal, Request};
use serde_json::{Value, json};
use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const LONGEST: Duration = Duration::from_secs(30);

/// Where the files are which checks read.
#[derive(Clone, Debug, Default)]
pub struct Places {
    /// `.claude/ledger`: `selfcheck/` and `it/`.
    pub ledger: PathBuf,
    /// The main checkout; programs run in its `tools/pm`.
    pub repository: PathBuf,
}

/// What is to be checked before a request.
#[derive(Debug)]
pub struct Checks {
    at: Stamp,
    checks: Vec<Check>,
    task: String,
    input: Value,
    places: Places,
}

/// The step as it was when it was checked.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Stamp {
    step: String,
    version: i64,
    pass: bool,
}

/// The result: what is missing, in lines.
#[derive(Debug)]
pub struct Proof {
    at: Stamp,
    missing: Vec<String>,
}

fn asked(request: &Request) -> Option<(&str, At)> {
    match request {
        Request::Submit { step, .. } => Some((step, At::Submit)),
        Request::Pass { step, .. } => Some((step, At::Pass)),
        _ => None,
    }
}

/// The checks which a request needs; none for most.
pub(crate) fn of(tx: &Tx<'_>, request: &Request, places: &Places) -> Result<Option<Checks>> {
    let Some((step, at)) = asked(request) else {
        return Ok(None);
    };
    let place = Place::of(tx, step)?;
    let row = &place.steps[place.at];
    let checks: Vec<_> = place
        .template
        .step(place.key())
        .map(|s| s.check.iter().filter(|c| c.at == at).cloned().collect())
        .unwrap_or_default();
    if checks.is_empty() || waived(tx, step, Code::CheckFailed)? {
        return Ok(None);
    }
    let task = row["parent"].as_str().unwrap_or_default().to_owned();
    let shared = tx.query(
        "SELECT 1 AS x FROM task t JOIN item i ON i.id = t.item WHERE t.branch = ?1 AND i.id <> ?2 AND i.state NOT IN ('done', 'dropped')",
        &[&place.task["branch"].as_str(), &task],
    )?;
    let input = json!({
        "task": task, "step": step, "key": row["key"], "round": row["round"], "returns": returns_of(tx, step)?.len(),
        "small": place.task["small"] == json!(1), "branch": place.task["branch"], "branch_shared": !shared.is_empty(),
        "worktree": place.task["worktree"], "ledger": places.ledger, "repository": places.repository,
    });
    let at = Stamp {
        step: step.into(),
        version: row["version"].as_i64().unwrap_or(0),
        pass: at == At::Pass,
    };
    Ok(Some(Checks {
        at,
        checks,
        task,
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
            let file = file.replace("{task}", &self.task);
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

    fn program(&self, words: &[String]) -> std::io::Result<Vec<String>> {
        let (program, rest) = words
            .split_first()
            .ok_or_else(|| std::io::Error::other("no program"))?;
        let mut child = Command::new(program)
            .args(rest)
            .current_dir(self.places.repository.join("tools/pm"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        // A program which does not read its input is no fault.
        if let Some(mut input) = child.stdin.take() {
            let _ = input.write_all(self.input.to_string().as_bytes());
        }
        let read = |from: Option<Box<dyn Read + Send>>| {
            std::thread::spawn(move || {
                let mut bytes = Vec::new();
                if let Some(mut from) = from {
                    let _ = from.read_to_end(&mut bytes);
                }
                String::from_utf8_lossy(&bytes).into_owned()
            })
        };
        let out = read(child.stdout.take().map(|o| Box::new(o) as _));
        let err = read(child.stderr.take().map(|o| Box::new(o) as _));
        let begun = Instant::now();
        let status = loop {
            if let Some(status) = child.try_wait()? {
                break status;
            }
            if begun.elapsed() > LONGEST {
                child.kill()?;
                child.wait()?;
                return Err(std::io::Error::other("it took more than 30 seconds"));
            }
            std::thread::sleep(Duration::from_millis(20));
        };
        let lines = |t: std::thread::JoinHandle<String>| {
            t.join()
                .unwrap_or_default()
                .lines()
                .map(str::to_owned)
                .collect::<Vec<_>>()
        };
        let (out, err) = (lines(out), lines(err));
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

/// Refuses when a check found something, was not run, or saw another state of the step.
pub(crate) fn hold(needed: Option<&Checks>, proof: Option<&Proof>) -> Result<()> {
    let Some(needed) = needed else { return Ok(()) };
    let step = &needed.at.step;
    let refuse = |message: String, details: Vec<String>| {
        Err(Refusal {
            details,
            ..Refusal::new(Code::CheckFailed, message)
        })
    };
    match proof {
        None => refuse(format!("The checks of {step} were not run."), Vec::new()),
        Some(proof) if proof.at != needed.at => refuse(
            format!("{step} was changed while it was checked: try again."),
            Vec::new(),
        ),
        Some(proof) if !proof.missing.is_empty() => refuse(
            format!(
                "{step} is not {}:",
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
