//! Roles, words and templates, only as they are committed on `main`: what an agent writes in its worktree has no effect.

use pm_api::{Code, Refusal, Request};
use pm_core::machines::Limits;
use std::path::Path;
use std::process::Command;

const FOLDER: &str = "tools/pm";

fn git(repository: &Path, words: &[&str]) -> Result<String, Refusal> {
    let failed = |why: String| {
        Refusal::new(
            Code::BadRequest,
            format!("git {} in {}: {why}", words.join(" "), repository.display()),
        )
    };
    let out = pm_core::programs::output(
        Command::new("git").arg("-C").arg(repository).args(words),
        b"",
        std::time::Duration::from_secs(30),
    )
    .map_err(|e| failed(e.to_string()))?;
    if !out.status.success() {
        return Err(failed(
            String::from_utf8_lossy(&out.stderr).trim().to_owned(),
        ));
    }
    String::from_utf8(out.stdout).map_err(|e| failed(e.to_string()))
}

/// The limits of the test machines; None when `main` has no such file yet.
pub fn limits(repository: &Path, revision: &str) -> Result<Option<Limits>, Refusal> {
    let path = format!("{FOLDER}/machines.toml");
    if git(repository, &["ls-tree", "--name-only", revision, &path])?.is_empty() {
        return Ok(None);
    }
    Limits::parse(&git(repository, &["show", &format!("{revision}:{path}")])?).map(Some)
}

/// The roles first: templates name them.
pub fn from(repository: &Path, revision: &str) -> Result<Vec<Request>, Refusal> {
    let show = |path: &str| git(repository, &["show", &format!("{revision}:{path}")]);
    let mut requests = vec![
        Request::LoadRoles {
            text: show(&format!("{FOLDER}/roles.toml"))?,
        },
        Request::LoadWords {
            text: show(&format!("{FOLDER}/private-words.txt"))?,
        },
    ];
    for path in git(
        repository,
        &[
            "ls-tree",
            "--name-only",
            revision,
            &format!("{FOLDER}/templates/"),
        ],
    )?
    .lines()
    .filter(|p| p.ends_with(".toml"))
    {
        requests.push(Request::LoadTemplate { text: show(path)? });
    }
    Ok(requests)
}
