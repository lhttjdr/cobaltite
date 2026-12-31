//! What the disk tells of the agents of Claude Code (DESIGN.md, 2.3). Only reads; the form of these files is not documented.

use crate::words::token_in;
use crate::work::hash;
use serde_json::{Value, json};
use std::fs::{self, File};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

const PROJECT: &str = "-home-demo-Workspaces-koopa-rs";
/// The first message of an agent stands within the first lines, after what was handed to it.
const FIRST_LINES: usize = 400;

/// The folder of the transcripts, `~/.claude/projects`.
#[derive(Clone, Debug, Default)]
pub struct Agents(pub PathBuf);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Agent {
    pub finished: bool,
    pub last_write: i64,
}

fn changed(path: &Path) -> Option<i64> {
    let at = fs::metadata(path).ok()?.modified().ok()?;
    Some(at.duration_since(UNIX_EPOCH).ok()?.as_secs() as i64)
}

fn folders(of: &Path) -> impl Iterator<Item = PathBuf> {
    fs::read_dir(of)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
}

impl Agents {
    fn sessions(&self) -> impl Iterator<Item = PathBuf> {
        let ours = |p: &PathBuf| {
            p.file_name()
                .is_some_and(|n| n.to_string_lossy().starts_with(PROJECT))
        };
        folders(&self.0)
            .filter(ours)
            .flat_map(|p| folders(&p).collect::<Vec<_>>())
            .map(|s| s.join("subagents"))
            .filter(|s| s.is_dir())
    }

    /// An agent which went on in another session has a transcript in both: the newest one counts.
    pub fn find(&self, agent: &str) -> Option<Agent> {
        if agent.is_empty()
            || !agent
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        {
            return None;
        }
        let paths = self
            .sessions()
            .map(|s| s.join(format!("agent-{agent}.jsonl")));
        let (last_write, path) = paths.filter_map(|p| Some((changed(&p)?, p))).max()?;
        let meta = fs::read_to_string(path.with_extension("meta.json")).ok();
        let meta: Option<Value> = meta.and_then(|m| serde_json::from_str(&m).ok());
        Some(Agent {
            finished: meta.is_some_and(|m| m["finished"] == json!(true)),
            last_write,
        })
    }

    /// Finds the agents of runs which have none yet: `(run, hash of its token, start)`. The token stands in the first
    /// message of the agent.
    pub fn link(&self, runs: &[(String, String, i64)]) -> Vec<(String, String)> {
        let Some(earliest) = runs.iter().map(|r| r.2).min() else {
            return Vec::new();
        };
        let mut found = Vec::new();
        for path in self
            .sessions()
            .flat_map(|s| folders(&s).collect::<Vec<_>>())
        {
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            let Some(agent) = name
                .strip_prefix("agent-")
                .and_then(|n| n.strip_suffix(".jsonl"))
            else {
                continue;
            };
            if changed(&path).is_none_or(|at| at < earliest) {
                continue;
            }
            let Some(token) = first_token(&path) else {
                continue;
            };
            let hash = hash(&token);
            if let Some((run, ..)) = runs.iter().find(|r| r.1 == hash) {
                found.push((run.clone(), agent.to_owned()));
            }
        }
        found
    }
}

fn first_token(path: &Path) -> Option<String> {
    for line in BufReader::new(File::open(path).ok()?)
        .lines()
        .take(FIRST_LINES)
    {
        let entry: Value = serde_json::from_str(&line.ok()?).unwrap_or_default();
        if entry["type"] == json!("user") {
            let message = entry["message"]["content"].to_string();
            return token_in(&message).map(str::to_owned);
        }
    }
    None
}

/// What the PM has to see of a user at work. None: nothing is wrong.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sign {
    /// It ended before its hand-over, or was never started.
    Lost,
    /// The step was returned, and nobody told the agent.
    Returned,
    Quiet,
    Stale,
}

impl Sign {
    pub fn name(self) -> &'static str {
        match self {
            Sign::Lost => "LOST",
            Sign::Returned => "RETURNED",
            Sign::Quiet => "quiet",
            Sign::Stale => "STALE",
        }
    }
}

/// `since`: when the user got its work or the step last changed; `heard`: its last call, 0 when there was none.
pub fn sign(
    step_state: &str,
    duty: &str,
    linked: bool,
    agent: Option<Agent>,
    since: i64,
    heard: i64,
    now: i64,
) -> Option<Sign> {
    let its_turn = if duty == "reviewer" {
        step_state == "review"
    } else {
        matches!(step_state, "todo" | "doing" | "returned")
    };
    if !its_turn {
        return None;
    }
    if !linked {
        return (now - since > 600 && now - heard > 600).then_some(Sign::Lost);
    }
    let last = agent.map_or(0, |a| a.last_write).max(heard).max(since);
    if agent.is_some_and(|a| a.finished) {
        return Some(if step_state == "returned" {
            Sign::Returned
        } else {
            Sign::Lost
        });
    }
    match now - last {
        quiet if quiet > 120 * 60 => Some(Sign::Stale),
        quiet if quiet > 30 * 60 => Some(Sign::Quiet),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_line_of_the_table_of_ended_agents() {
        let agent = |finished, ago: i64| {
            Some(Agent {
                finished,
                last_write: 100_000 - ago,
            })
        };
        let of = |state, linked, agent, since: i64| {
            sign(state, "author", linked, agent, 100_000 - since, 0, 100_000)
        };
        // Finished: normal in review and after it.
        assert_eq!(of("review", true, agent(true, 9999), 9999), None);
        assert_eq!(of("done", true, agent(true, 9999), 9999), None);
        // Finished in work or returned.
        assert_eq!(of("doing", true, agent(true, 10), 9999), Some(Sign::Lost));
        assert_eq!(of("todo", true, agent(true, 10), 9999), Some(Sign::Lost));
        assert_eq!(
            of("returned", true, agent(true, 10), 10),
            Some(Sign::Returned)
        );
        assert_eq!(of("blocked", true, agent(true, 10), 10), None);
        // Quiet.
        assert_eq!(of("doing", true, agent(false, 1800), 9999), None);
        assert_eq!(
            of("doing", true, agent(false, 1801), 9999),
            Some(Sign::Quiet)
        );
        assert_eq!(
            of("doing", true, agent(false, 7201), 9999),
            Some(Sign::Stale)
        );
        // The transcript is gone: only its calls and the dispatch tell.
        assert_eq!(of("doing", true, None, 7201), Some(Sign::Stale));
        assert_eq!(
            sign("doing", "author", true, None, 0, 99_000, 100_000),
            None
        );
        // No agent 10 minutes after the dispatch.
        assert_eq!(of("todo", false, None, 600), None);
        assert_eq!(of("todo", false, None, 601), Some(Sign::Lost));
        assert_eq!(
            sign("doing", "author", false, None, 0, 99_900, 100_000),
            None,
            "it calls: it is there"
        );
        // A reviewer.
        assert_eq!(
            sign("review", "reviewer", true, agent(true, 10), 0, 0, 100_000),
            Some(Sign::Lost)
        );
        assert_eq!(
            sign("doing", "reviewer", true, agent(true, 10), 0, 0, 100_000),
            None,
            "not handed over yet"
        );
    }

    #[test]
    fn agents_are_found_by_the_token_of_their_first_message() {
        let folder = tempfile::tempdir().unwrap();
        let session = |name: &str| {
            let path = folder.path().join(PROJECT).join(name).join("subagents");
            fs::create_dir_all(&path).unwrap();
            path
        };
        let token = |run: &str, letter: &str| format!("{run}.{}", letter.repeat(24));
        let user =
            |text: &str| json!({ "type": "user", "message": { "content": text } }).to_string();
        let older =
            json!({ "type": "attachment", "attachment": { "prompt": token("R0009", "z") } })
                .to_string();
        let first = session("s1");
        fs::write(
            first.join("agent-aaa.jsonl"),
            format!(
                "{older}\n{}\n",
                user(&format!("Your token: {}.", token("R0001", "a")))
            ),
        )
        .unwrap();
        // The second message tells of another run: it is not its own.
        fs::write(
            first.join("agent-bbb.jsonl"),
            format!("{}\n{}\n", user("no token"), user(&token("R0002", "b"))),
        )
        .unwrap();
        fs::write(first.join("agent-ccc.jsonl"), user(&token("R0003", "x"))).unwrap();
        let agents = Agents(folder.path().to_owned());
        let runs = [
            ("R0001", "a"),
            ("R0002", "b"),
            ("R0003", "c"),
            ("R0009", "z"),
        ]
        .map(|(run, letter)| (run.to_owned(), hash(&token(run, letter)), 0));
        assert_eq!(agents.link(&runs), [("R0001".to_owned(), "aaa".to_owned())]);
        let later = [(runs[0].0.clone(), runs[0].1.clone(), i64::MAX)];
        assert_eq!(agents.link(&later), [], "a transcript older than the run");

        assert!(!agents.find("aaa").unwrap().finished, "no meta file");
        // It went on in another session.
        let second = session("s2");
        fs::write(second.join("agent-aaa.jsonl"), "").unwrap();
        fs::write(second.join("agent-aaa.meta.json"), r#"{"finished":true}"#).unwrap();
        let old = File::options()
            .write(true)
            .open(first.join("agent-aaa.jsonl"))
            .unwrap();
        old.set_modified(UNIX_EPOCH + std::time::Duration::from_secs(1000))
            .unwrap();
        assert!(agents.find("aaa").unwrap().finished);
        assert_eq!((agents.find("ddd"), agents.find("../aaa")), (None, None));
    }
}
