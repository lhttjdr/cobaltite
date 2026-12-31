//! Takes up what the hook wrote of the agents: which text is a report, and whose (DESIGN.md, 4.9).

use crate::agents::Message;
use crate::files::{self, Contents};
use crate::rows::{Fields, query};
use crate::work::text;
use crate::{Agents, Reader, Result, Store, bad, internal};
use pm_api::{Actor, Heard, HeardBy, Request};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

/// The end of an agent stands so long before its last words count.
const SURE: i64 = 120;
/// Last words of an agent which never ended are given up after so long: its session was killed.
const GIVEN_UP: i64 = 24 * 3600;
/// So often what was undecided is looked at again.
const AGAIN: i64 = 60;
/// An agent which ended so long ago should have given its report.
const NO_REPORT: i64 = 600;

/// Undecided files, and when they were looked at last.
pub(crate) type Looked = HashMap<PathBuf, i64>;

/// One file of the hook.
#[derive(Clone, Debug)]
struct Told {
    path: PathBuf,
    by: HeardBy,
    at: i64,
    agent: String,
    agent_type: String,
    words: String,
}

fn read(path: &Path) -> Option<Told> {
    let value: Value = serde_json::from_slice(&fs::read(path).ok()?).ok()?;
    let word = |name: &str| value[name].as_str().map(str::to_owned);
    Some(Told {
        path: path.to_owned(),
        by: match value["event"].as_str()? {
            "PostToolUse" | "PreToolUse" => HeardBy::Handback,
            "SubagentStop" => HeardBy::Stop,
            _ => return None,
        },
        at: value["time"].as_i64()?,
        agent: word("agent_id").filter(|a| !a.is_empty())?,
        agent_type: word("agent_type").unwrap_or_default(),
        words: word("text").filter(|t| !t.trim().is_empty())?,
    })
}

/// What becomes of a file of the hook.
#[derive(Debug, PartialEq, Eq)]
enum Fate {
    /// Of this run, or of nobody known.
    Report(Option<String>),
    /// It goes away, and nothing is kept.
    Nothing,
    Undecided,
}

/// The files which wait, and those which could not be read.
fn waiting(folder: &Path) -> Vec<PathBuf> {
    let mut found: Vec<_> = fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.is_file()
                && p.file_name().is_some_and(|n| {
                    let name = n.to_string_lossy();
                    name.ends_with(".json") && !name.starts_with('.')
                })
        })
        .collect();
    found.sort();
    found
}

/// For `wake`: files of the hook which nobody can read.
fn unreadable(folder: &Path) -> Option<String> {
    let bad = waiting(&folder.join("bad"));
    let last = bad.last()?;
    Some(format!(
        "{} of the hook cannot be read, the last one {}: look at it, then take it away",
        if bad.len() == 1 {
            "a file".into()
        } else {
            format!("{} files", bad.len())
        },
        last.display()
    ))
}

/// The run whose agent this is, as the messages and the links tell it; `before`: which began not later.
fn run_before<'r>(
    runs: &'r [Fields],
    agent: &str,
    messages: &[Message],
    before: i64,
) -> Option<&'r Fields> {
    let by_token = |run: &Fields| {
        messages
            .iter()
            .any(|m| m.at <= before && is_token_of(m, run))
    };
    runs.iter()
        .filter(|r| r["started"].as_i64().unwrap_or(0) * 1000 <= before)
        .filter(|r| text(r, "agent_id") == agent || r["agent_id"].is_null() && by_token(r))
        .max_by_key(|r| (r["started"].as_i64(), text(r, "id").to_owned()))
}

fn is_token_of(message: &Message, run: &Fields) -> bool {
    message
        .token
        .as_ref()
        .is_some_and(|(id, hash)| text(run, "id") == id && text(run, "token_hash") == hash)
}

/// Whose a report is: by the last thing which somebody said to the agent before it (DESIGN.md, 4.9).
fn whose(runs: &[Fields], agent: &str, messages: &[Message], at: i64) -> Option<String> {
    let last = messages.iter().rev().find(|m| m.said && m.at <= at)?;
    let id = |run: &Fields| text(run, "id").to_owned();
    if let Some(run) = runs.iter().find(|r| is_token_of(last, r)) {
        let of_another = run["agent_id"].as_str().is_some_and(|a| a != agent);
        return (!of_another).then(|| id(run));
    }
    let run = run_before(runs, agent, messages, last.at)?;
    let open = run["ended"].as_i64().is_none_or(|e| e * 1000 > last.at);
    let issue = text(run, "issue");
    let of_this = last.issues.is_empty() || last.issues.iter().any(|t| t == issue);
    (open && of_this).then(|| id(run))
}

impl Store {
    /// Takes up what waits in the folder of the hook, in the order of its times. Gives how many reports came. A file goes away
    /// when its row is written, or when it is no report. While the files of the ledger rule, all of them wait.
    pub fn take_reports(&mut self, folder: &Path) -> Result<usize> {
        let paths = waiting(folder);
        let now = self.now();
        self.reports.retain(|p, _| paths.contains(p));
        let is_new = |looked: &Looked| paths.iter().any(|p| !looked.contains_key(p));
        let again = self.reports.values().any(|at| now - at >= AGAIN);
        if paths.is_empty() || !(is_new(&self.reports) || again) || self.mirrors()? {
            return Ok(0);
        }
        let mut told = Vec::new();
        for path in &paths {
            match read(path) {
                Some(one) => told.push(one),
                None => {
                    // Named in `wake`; those behind it go on.
                    let to = folder.join("bad");
                    files::private_folder(&to)?;
                    fs::rename(path, to.join(path.file_name().unwrap_or_default()))
                        .map_err(internal)?;
                }
            }
        }
        told.sort_by_key(|t| (t.at, t.by == HeardBy::Stop));
        let (agents, contents) = (self.agents().clone(), self.contents().clone());
        let reader = self.reader()?;
        let words = reader.private_words()?;
        let (mut count, mut failed) = (0, Vec::new());
        for one in &told {
            let fate = reader.fate(one, &told, &agents, now);
            match self.take(one, fate, &contents, &words, now) {
                Ok(true) => count += 1,
                Ok(false) => {}
                // It stays, and those behind it go on.
                Err(refusal) => {
                    self.reports.insert(one.path.clone(), now);
                    failed.push(format!("{}: {}", one.path.display(), refusal.message));
                }
            }
        }
        match failed.as_slice() {
            [] => Ok(count),
            [first, ..] => Err(bad(format!(
                "{} of the hook could not be taken in and stay there; {first}",
                match failed.len() {
                    1 => "a report".into(),
                    n => format!("{n} reports"),
                }
            ))),
        }
    }

    /// Did a report come of it?
    fn take(
        &mut self,
        one: &Told,
        fate: Result<Fate>,
        contents: &Contents,
        words: &[String],
        now: i64,
    ) -> Result<bool> {
        let came = {
            match fate? {
                Fate::Undecided => {
                    self.reports.insert(one.path.clone(), now);
                    return Ok(false);
                }
                Fate::Nothing => false,
                Fate::Report(run) => {
                    let file = files::lay_report(contents, &one.words, one.at / 1000, words)?;
                    let request = Request::AddReport {
                        file,
                        heard: Heard {
                            by: one.by,
                            agent: one.agent.clone(),
                            agent_type: one.agent_type.clone(),
                            at: one.at,
                        },
                        run,
                    };
                    let who = Actor {
                        user: "server".into(),
                        run: None,
                    };
                    self.change(&who, None, &request, None)?;
                    true
                }
            }
        };
        self.reports.remove(&one.path);
        fs::remove_file(&one.path).map_err(|e| bad(format!("{}: {e}", one.path.display())))?;
        Ok(came)
    }

    /// Does a file of the hook wait which could not be taken in, or not yet?
    pub fn reports_wait(&self) -> bool {
        !self.reports.is_empty()
    }
}

impl Reader {
    /// The runs which can be of an agent, each with the issue it was given for.
    fn runs_of_agent(&self, agent: &str, messages: &[Message]) -> Result<Vec<Fields>> {
        let tokens: Vec<_> = messages.iter().filter_map(|m| m.token.as_ref()).collect();
        let tokens = json!(tokens.iter().map(|t| &t.0).collect::<Vec<_>>()).to_string();
        let sql = "SELECT r.id, r.user, r.agent_id, r.token_hash, r.started, r.ended,
            (SELECT i.parent FROM assignment a JOIN item i ON i.id = a.task WHERE a.user = r.user AND a.since <= r.started
                AND (a.until IS NULL OR a.until >= r.started) ORDER BY a.number DESC LIMIT 1) AS issue
            FROM run r WHERE r.agent_id = ?1 OR r.id IN (SELECT value FROM json_each(?2))";
        query(self.connection(), sql, &[&agent, &tokens])
    }

    fn fate(&self, one: &Told, all: &[Told], agents: &Agents, now: i64) -> Result<Fate> {
        // Killed after the row and before the file went away.
        let kept = query(
            self.connection(),
            "SELECT by_hook, told_at FROM file WHERE agent = ?1 AND by_hook IS NOT NULL",
            &[&one.agent],
        )?;
        let told_at = |r: &Fields| r["told_at"].as_i64().unwrap_or(0);
        if kept
            .iter()
            .any(|r| told_at(r) == one.at && text(r, "by_hook") == one.by.name())
        {
            return Ok(Fate::Nothing);
        }
        // Of a hand-back whose agent is not there any more, nobody knows whose it is: it waited until the transcript was deleted.
        let agent = agents.find(&one.agent);
        if agent.is_none() && one.by == HeardBy::Handback {
            return Ok(Fate::Report(None));
        }
        // Helpers of Claude Code itself, and agents of agents, which report to these.
        let Some(agent) = agent.filter(|a| a.depth == Some(1)) else {
            return Ok(Fate::Nothing);
        };
        let messages = agents.messages(&one.agent);
        if one.by == HeardBy::Stop {
            let last = messages.iter().rev().find(|m| m.at <= one.at);
            let since = last.map_or(0, |m| m.at);
            let mine = || all.iter().filter(|t| t.agent == one.agent);
            let handed_back = mine()
                .any(|t| t.by == HeardBy::Handback && (since..=one.at).contains(&t.at))
                || kept.iter().any(|r| {
                    text(r, "by_hook") == "handback" && (since..=one.at).contains(&told_at(r))
                });
            let went_on = messages.iter().any(|m| m.at > one.at)
                || mine().any(|t| t.at > one.at)
                || kept.iter().any(|r| told_at(r) > one.at);
            if handed_back || went_on {
                return Ok(Fate::Nothing);
            }
            let since = agent.told.max(one.at / 1000);
            if !agent.finished || now - since < SURE {
                return Ok(if now - one.at / 1000 >= GIVEN_UP {
                    Fate::Nothing
                } else {
                    Fate::Undecided
                });
            }
        }
        let runs = self.runs_of_agent(&one.agent, &messages)?;
        Ok(Fate::Report(whose(&runs, &one.agent, &messages, one.at)))
    }

    /// For `wake`: files which have no place or cannot be read, and the room for them.
    pub fn file_lines(
        &self,
        contents: &Contents,
        folder: &Path,
    ) -> Result<Vec<(&'static str, String)>> {
        let mut lines: Vec<_> = files::nearly_full(self.connection(), contents.most())?
            .map(|w| ("FILES", w))
            .into_iter()
            .collect();
        lines.extend(self.unplaced(contents)?.map(|w| ("UNPLACED", w)));
        lines.extend(unreadable(folder).map(|w| ("UNPLACED", w)));
        Ok(lines)
    }

    /// Reports which have no place: how many, and of the last one who and what.
    fn unplaced(&self, contents: &Contents) -> Result<Option<String>> {
        let sql = "SELECT *, count(*) OVER () AS n FROM file WHERE item IS NULL AND withdrawn IS NULL ORDER BY number DESC LIMIT 1";
        let Some(last) = query(self.connection(), sql, &[])?.pop() else {
            return Ok(None);
        };
        let content = contents.read(text(&last, "sha256")).unwrap_or_default();
        let content = String::from_utf8_lossy(&content);
        let first = content.lines().find(|l| !l.trim().is_empty());
        let id = files::id(last["number"].as_i64().unwrap_or(0));
        let words = format!(
            "{} without a place, the last one {id} of {} {}: \"{}\". pm file move {id} <task>, or pm file withdraw {id}",
            match last["n"].as_i64() {
                Some(1) => "a report".into(),
                n => format!("{} reports", n.unwrap_or(0)),
            },
            text(&last, "agent_type"),
            text(&last, "agent"),
            first
                .unwrap_or("its content is not here")
                .chars()
                .take(100)
                .collect::<String>()
        );
        Ok(Some(words))
    }

    /// Agents which ended and gave no report since somebody last spoke to them: `(task, since, words)`.
    pub(crate) fn without_report(
        &self,
        agents: &Agents,
        now: i64,
    ) -> Result<Vec<(String, i64, String)>> {
        // The last run of each agent, while its work is open and for a day after its end.
        let sql = "SELECT r.id, r.user, r.agent_id, r.started,
            (SELECT a.task FROM assignment a WHERE a.user = r.user AND a.since <= r.started
                AND (a.until IS NULL OR a.until >= r.started) ORDER BY a.number DESC LIMIT 1) AS task
            FROM run r JOIN user u ON u.id = r.user WHERE r.agent_id IS NOT NULL AND (r.ended IS NULL OR r.ended > ?1)
            AND NOT EXISTS (SELECT 1 FROM run n WHERE n.agent_id = r.agent_id AND (n.started, n.id) > (r.started, r.id)) ORDER BY r.id";
        let mut found = Vec::new();
        for run in query(self.connection(), sql, &[&(now - 24 * 3600)])? {
            let id = text(&run, "agent_id");
            let Some(agent) = agents.find(id).filter(|a| a.finished) else {
                continue;
            };
            let messages = agents.messages(id);
            let Some(last) = messages.iter().rev().find(|m| m.said) else {
                continue;
            };
            let since = agent.last_write.max(agent.told).max(last.at / 1000);
            if run["task"].is_null() || now - since < NO_REPORT {
                continue;
            }
            let given = query(
                self.connection(),
                "SELECT 1 AS x FROM file WHERE agent = ?1 AND told_at >= ?2 LIMIT 1",
                &[&id, &last.at],
            )?;
            if given.is_empty() {
                let user = text(&run, "user");
                found.push((text(&run, "task").to_owned(), since, format!("{user}: agent {id} ended without a report. Ask it for one, or look whether the hook is in the settings")));
            }
        }
        Ok(found)
    }
}
