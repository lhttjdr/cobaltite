//! Roles, words and templates, only as they are committed on `main`: what an agent writes in its worktree has no effect.

use pm_api::{AgentFile, Code, Refusal, Request};
use pm_core::Template;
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

/// Changes with every file of the folder on `main`, the agent files of `.claude/agents` (2.7) and `design/interfaces.tsv` (18.3).
pub fn state(repository: &Path, revision: &str) -> Result<String, Refusal> {
    let tools = git(repository, &["rev-parse", &format!("{revision}:{FOLDER}")])?;
    // Not on `main`: no error, just another id than any good load.
    let agents = git(
        repository,
        &["rev-parse", &format!("{revision}:.claude/agents")],
    )
    .unwrap_or_else(|_| "-".into());
    let path = "design/interfaces.tsv";
    let blob = if git(repository, &["ls-tree", "--name-only", revision, path])?.is_empty() {
        "absent".to_owned()
    } else {
        git(repository, &["rev-parse", &format!("{revision}:{path}")])?
    };
    Ok(format!("{} {} {}", tools.trim(), agents.trim(), blob.trim()))
}

/// The top-level `.md` files of `.claude/agents` on `main`; none when the folder is absent (2.7).
fn agent_files(repository: &Path, revision: &str) -> Result<Vec<AgentFile>, Refusal> {
    // An absent folder is an empty listing with exit 0; a git fault is the refusal before any item (C24).
    let listing = git(repository, &["ls-tree", revision, ".claude/agents/"])?;
    let mut paths: Vec<String> = Vec::new();
    for line in listing.lines() {
        let Some((meta, path)) = line.split_once('\t') else {
            continue;
        };
        let kind = meta.split_whitespace().nth(1);
        if kind != Some("blob") {
            continue;
        }
        let Some(name) = path.strip_prefix(".claude/agents/") else {
            continue;
        };
        if !name.contains('/') && name.ends_with(".md") && name.len() > 3 {
            paths.push(path.to_owned());
        }
    }
    paths.sort();
    let mut files = Vec::new();
    for path in paths {
        let text = git(repository, &["show", &format!("{revision}:{path}")])?;
        files.push(AgentFile { path, text });
    }
    Ok(files)
}

/// The catalog of public surfaces, whole; None when `main` has no such file yet.
pub fn surfaces(repository: &Path, revision: &str) -> Result<Option<String>, Refusal> {
    let path = "design/interfaces.tsv";
    if git(repository, &["ls-tree", "--name-only", revision, path])?.is_empty() {
        return Ok(None);
    }
    git(repository, &["show", &format!("{revision}:{path}")]).map(Some)
}

/// 大目标 and the issues of each, as text; None when `main` has no such file yet.
pub fn epics(repository: &Path, revision: &str) -> Result<Option<String>, Refusal> {
    let path = format!("{FOLDER}/epics.toml");
    if git(repository, &["ls-tree", "--name-only", revision, &path])?.is_empty() {
        return Ok(None);
    }
    git(repository, &["show", &format!("{revision}:{path}")]).map(Some)
}

/// The members, with the commit which changed the file last as the reason; None when `main` has no such file yet.
pub fn people(repository: &Path, revision: &str) -> Result<Option<Request>, Refusal> {
    let path = format!("{FOLDER}/people.toml");
    if git(repository, &["ls-tree", "--name-only", revision, &path])?.is_empty() {
        return Ok(None);
    }
    let text = git(repository, &["show", &format!("{revision}:{path}")])?;
    let why = git(
        repository,
        &["log", "-1", "--format=%h %s", revision, "--", &path],
    )?;
    let why = why.trim().to_owned();
    Ok(Some(Request::LoadPeople { text, why }))
}

/// States and transitions; None when `main` has no such file yet.
pub fn workflow(repository: &Path, revision: &str) -> Result<Option<Request>, Refusal> {
    let path = format!("{FOLDER}/workflow.toml");
    if git(repository, &["ls-tree", "--name-only", revision, &path])?.is_empty() {
        return Ok(None);
    }
    let text = git(repository, &["show", &format!("{revision}:{path}")])?;
    Ok(Some(Request::LoadWorkflow { text }))
}

/// The roles first: templates name them.
pub fn from(repository: &Path, revision: &str) -> Result<Vec<Request>, Refusal> {
    let show = |path: &str| git(repository, &["show", &format!("{revision}:{path}")]);
    let mut requests = vec![
        Request::LoadRoles {
            text: show(&format!("{FOLDER}/roles.toml"))?,
            agents: Some(agent_files(repository, revision)?),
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

/// Are the types which every ledger needs on `main`, in the form which this program reads?
pub fn types_are_there(repository: &Path, revision: &str) -> Result<(), Refusal> {
    let mut missing = vec!["software", "delivery", "sprint"];
    let mut faults = Vec::new();
    for request in from(repository, revision)? {
        let Request::LoadTemplate { text } = request else {
            continue;
        };
        match Template::parse(&text) {
            Ok(template) => missing.retain(|m| *m != template.name),
            Err(refusal) => faults.push(refusal.message),
        }
    }
    if missing.is_empty() && faults.is_empty() {
        return Ok(());
    }
    if !missing.is_empty() {
        faults.push(format!("missing: {}", missing.join(", ")));
    }
    Err(Refusal::new(
        Code::BadRequest,
        format!(
            "The types of {revision} cannot be read by this program, so the database stays as it is: first bring {FOLDER} of the same version to {revision}. {}",
            faults.join("; ")
        ),
    ))
}
