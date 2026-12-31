//! All files of the ledger at one moment, while others go on writing them.

use super::is_issue;
use crate::rows::Tx;
use crate::work::text;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::io::Result;
use std::path::Path;
use std::process::Command;
use std::time::{Duration, SystemTime};

/// The name under which it is kept, which no file has.
pub(crate) const BESIDE: &str = "(beside)";

/// `pm/switched`: this service rules the ledger.
pub const MARK: &str = "switched";

/// How often a reading is tried which others disturb.
const TRIES: usize = 8;

/// A change of the state of an issue, from the history of git.
#[derive(Clone, Debug, PartialEq)]
pub struct StateChange {
    pub issue: String,
    pub at: i64,
    pub state: String,
    pub commit: String,
}

#[derive(Clone, Debug, Default)]
pub struct Snapshot {
    /// Path below the ledger -> content.
    pub files: BTreeMap<String, Vec<u8>>,
    /// `T0001-code` -> the common causes which its self-check names.
    pub causes: BTreeMap<String, Vec<String>>,
    /// Oldest first. Only wanted for the first time.
    pub states: Vec<StateChange>,
}

type Stamps = BTreeMap<String, (u64, Option<SystemTime>)>;

/// The files which are followed: the issues, and the tables and texts beside them.
fn stamps(ledger: &Path) -> Result<Stamps> {
    let mut found = Stamps::new();
    for folder in ["", "tasks", "tasks/done", "pm"] {
        let entries = match std::fs::read_dir(ledger.join(folder)) {
            // Only after this service has written it.
            Err(error) if folder == "pm" && error.kind() == std::io::ErrorKind::NotFound => {
                continue;
            }
            entries => entries?,
        };
        for entry in entries {
            let entry = entry?;
            let name = entry.file_name().to_string_lossy().into_owned();
            // The mark of the switch says something about these files, and is none of them.
            if folder == "pm" && name == MARK {
                continue;
            }
            let wanted = !folder.is_empty() || name.ends_with(".tsv") || name.ends_with(".md");
            // What an editor or a script has just begun has another name, and is gone at once.
            let begun = name.starts_with('.')
                || name.ends_with(".new") && !name.ends_with(".md.new")
                || name.ends_with('~')
                || name.ends_with(".tmp");
            let Ok(meta) = entry.metadata() else { continue };
            if wanted && !begun && meta.is_file() {
                let path = if folder.is_empty() {
                    name
                } else {
                    format!("{folder}/{name}")
                };
                found.insert(path, (meta.len(), meta.modified().ok()));
            }
        }
    }
    Ok(found)
}

impl Snapshot {
    /// None: the files changed each time while they were read. The next pass takes them.
    pub fn read(ledger: &Path) -> Result<Option<Snapshot>> {
        for _ in 0..TRIES {
            let before = stamps(ledger)?;
            let mut files = BTreeMap::new();
            for path in before.keys() {
                // One that is gone meanwhile shows in the second look.
                if let Ok(content) = std::fs::read(ledger.join(path)) {
                    files.insert(path.clone(), content);
                }
            }
            if stamps(ledger)? == before && files.len() == before.len() {
                return Ok(Some(Snapshot {
                    files,
                    causes: causes(ledger),
                    states: Vec::new(),
                }));
            }
            std::thread::sleep(Duration::from_millis(200));
        }
        Ok(None)
    }

    /// Adds when each issue took which state, from the commits of the ledger.
    pub fn with_history(mut self, repository: &Path) -> Result<Snapshot> {
        let out = crate::programs::output(
            Command::new("git").arg("-C").arg(repository).args([
                "log",
                "--reverse",
                "--format=C %h %ct",
                "-p",
                "-U0",
                "-G^state:",
                "--no-renames",
                "--no-ext-diff",
                "--no-color",
                "HEAD",
                "--",
                ".claude/ledger/tasks",
            ]),
            b"",
            std::time::Duration::from_secs(120),
        )?;
        if !out.status.success() {
            return Err(std::io::Error::other(
                String::from_utf8_lossy(&out.stderr).trim().to_owned(),
            ));
        }
        let (mut commit, mut at, mut issue) = (String::new(), 0, String::new());
        for line in String::from_utf8_lossy(&out.stdout).lines() {
            if let Some((hash, time)) = line.strip_prefix("C ").and_then(|l| l.split_once(' ')) {
                (commit, at) = (hash.to_owned(), time.parse().unwrap_or(0));
            } else if let Some(path) = line.strip_prefix("+++ b/") {
                issue = path
                    .rsplit('/')
                    .next()
                    .and_then(|n| n.split('-').next())
                    .filter(|t| is_issue(t))
                    .unwrap_or_default()
                    .to_owned();
            } else if let Some(state) = line.strip_prefix("+state:").filter(|_| !issue.is_empty()) {
                let same = self
                    .states
                    .iter()
                    .rev()
                    .find(|s| s.issue == issue)
                    .is_some_and(|s| s.state == state.trim());
                if !same {
                    self.states.push(StateChange {
                        issue: issue.clone(),
                        at,
                        state: state.trim().to_owned(),
                        commit: commit.clone(),
                    });
                }
            }
        }
        Ok(self)
    }

    /// What a pass depends on besides the files of the ledger: the causes, and the day of the sprint.
    pub(crate) fn beside(&mut self, day: &str) {
        let text = serde_json::json!({ "causes": self.causes, "day": day }).to_string();
        self.files.insert(BESIDE.to_owned(), text.into_bytes());
    }

    pub(crate) fn sums(&self) -> BTreeMap<String, String> {
        let sum = |content: &Vec<u8>| {
            Sha256::digest(content)
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect()
        };
        self.files
            .iter()
            .map(|(path, content)| (path.clone(), sum(content)))
            .collect()
    }

    /// Has the last pass seen exactly these?
    pub(crate) fn is_kept(&self, tx: &Tx<'_>) -> crate::Result<bool> {
        let kept = tx.query("SELECT path, sha256 FROM import_file ORDER BY path", &[])?;
        Ok(kept.len() == self.files.len()
            && self
                .sums()
                .iter()
                .zip(&kept)
                .all(|(have, row)| text(row, "path") == have.0 && text(row, "sha256") == have.1))
    }

    pub(crate) fn text(&self, path: &str) -> String {
        self.files
            .get(path)
            .map(|b| String::from_utf8_lossy(b).into_owned())
            .unwrap_or_default()
    }

    /// The issue files: number -> path. One which is in both folders has just been moved: the one in `done/` counts.
    pub(crate) fn issues(&self) -> BTreeMap<String, String> {
        let mut found = BTreeMap::new();
        for path in self
            .files
            .keys()
            .filter(|p| p.starts_with("tasks/") && p.ends_with(".md"))
        {
            let id = path
                .rsplit('/')
                .next()
                .and_then(|n| n.split('-').next())
                .unwrap_or_default();
            if is_issue(id) {
                found.insert(id.to_owned(), path.clone()); // 'T' comes before 'd': done/ is the later one
            }
        }
        found
    }
}

/// The lines `cause` of the self-checks, `selfcheck/T0001-code.tsv`.
fn causes(ledger: &Path) -> BTreeMap<String, Vec<String>> {
    let mut found = BTreeMap::new();
    for entry in std::fs::read_dir(ledger.join("selfcheck"))
        .into_iter()
        .flatten()
        .flatten()
    {
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some(of) = name
            .strip_suffix(".tsv")
            .filter(|n| n.ends_with("-design") || n.ends_with("-code"))
        else {
            continue;
        };
        let text = std::fs::read(entry.path())
            .map(|b| String::from_utf8_lossy(&b).into_owned())
            .unwrap_or_default();
        let lines: Vec<_> = text
            .lines()
            .filter_map(|l| l.strip_prefix("cause\t"))
            .map(|l| l.replace('\t', " — "))
            .collect();
        if !lines.is_empty() {
            found.insert(of.to_owned(), lines);
        }
    }
    found
}
