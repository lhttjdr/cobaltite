//! What the disk tells of the agents of Claude Code (DESIGN.md, 2.3). Only reads; the form of these files is not documented.

use crate::words::token_in;
use crate::work::hash;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

const PROJECT: &str = "-home-demo-Workspaces-koopa-rs";
/// The brief of an agent stands within the first lines, after what was handed to it.
const FIRST_LINES: usize = 400;

/// Something that was said to an agent. Its words are looked at and not kept.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Message {
    /// In thousandths of a second.
    pub at: i64,
    /// Of the PM or another agent. Else the notice of a finished command.
    pub said: bool,
    /// The run whose token stands in it, and the hash of the token.
    pub token: Option<(String, String)>,
    /// The issues which its first two lines name.
    pub issues: Vec<String>,
}

/// What was read of a transcript, and how far. They only grow, and have up to 70 MB.
#[derive(Clone, Debug, Default)]
struct Known {
    to: u64,
    messages: Vec<Message>,
}

static READ: LazyLock<Mutex<HashMap<PathBuf, Known>>> = LazyLock::new(Mutex::default);

/// The folder of the transcripts, `~/.claude/projects`.
#[derive(Clone, Debug, Default)]
pub struct Agents(pub PathBuf);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Agent {
    pub finished: bool,
    pub last_write: i64,
    /// When Claude Code last wrote what it tells of the agent.
    pub told: i64,
    /// 1: the PM started it; more: another agent did. None: Claude Code says nothing of it.
    pub depth: Option<i64>,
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
        let (last_write, path) = self
            .transcripts(agent)
            .filter_map(|p| Some((changed(&p)?, p)))
            .max()?;
        let file = path.with_extension("meta.json");
        let meta = fs::read_to_string(&file).ok();
        let meta: Option<Value> = meta.and_then(|m| serde_json::from_str(&m).ok());
        Some(Agent {
            finished: meta.as_ref().is_some_and(|m| m["finished"] == json!(true)),
            last_write,
            told: changed(&file).unwrap_or(0),
            depth: meta.map(|m| m["spawnDepth"].as_i64().unwrap_or(1)),
        })
    }

    fn transcripts(&self, agent: &str) -> impl Iterator<Item = PathBuf> {
        let name = format!("agent-{agent}.jsonl");
        self.sessions().map(move |s| s.join(&name))
    }

    /// All that was said to an agent, the oldest first.
    pub(crate) fn messages(&self, agent: &str) -> Vec<Message> {
        let mut all: Vec<_> = self
            .transcripts(agent)
            .filter(|p| p.is_file())
            .flat_map(|p| messages(&p))
            .collect();
        all.sort_by_key(|m| m.at);
        all
    }

    /// The spawnDepth of the newest meta.json of an agent; None: no meta or no value.
    pub fn spawn_depth(&self, agent: &str) -> Option<i64> {
        if agent.is_empty()
            || !agent.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        {
            return None;
        }
        let paths = self
            .sessions()
            .map(|s| s.join(format!("agent-{agent}.meta.json")));
        let (_, path) = paths.filter_map(|p| Some((changed(&p)?, p))).max()?;
        let meta: Value = serde_json::from_str(&fs::read_to_string(path).ok()?).ok()?;
        meta.get("spawnDepth").and_then(Value::as_i64)
    }

    /// Finds the agents of runs which have none yet: `(run, hash of its token, start)`. The token stands in the first
    /// message of the agent.
    pub fn link(&self, runs: &[(String, String, i64)]) -> Vec<(String, String)> {
        let Some(earliest) = runs.iter().map(|r| r.2).min() else {
            return Vec::new();
        };
        let mut found: Vec<(String, String)> = Vec::new();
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
            for (id, hash) in messages(&path).into_iter().filter_map(|m| m.token) {
                if runs.iter().any(|r| r.0 == id && r.1 == hash) && !found.iter().any(|f| f.0 == id)
                {
                    found.push((id, agent.to_owned()));
                }
            }
        }
        found
    }
}

/// An agent and the issues for which it was started, in the order in which its description names them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct AtWork {
    pub agent: String,
    /// The role of the loaded roles which runs as this agent type; else the type itself (2.7).
    pub role: String,
    pub issues: Vec<String>,
    pub begun: i64,
    /// Its last write.
    pub seen: i64,
    pub finished: bool,
}

/// Of a transcript what does not change: when it began. There are thousands, and only a few new ones each day.
static BEGUN: LazyLock<Mutex<HashMap<PathBuf, i64>>> = LazyLock::new(Mutex::default);

type About = (SystemTime, Arc<Value>);
/// What stands beside a transcript, read again only when it changed.
static ABOUT: LazyLock<Mutex<HashMap<PathBuf, About>>> = LazyLock::new(Mutex::default);

fn about(path: &Path) -> Option<Arc<Value>> {
    let at = fs::metadata(path).and_then(|m| m.modified()).ok()?;
    let mut all = ABOUT.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some((_, known)) = all.get(path).filter(|k| k.0 == at) {
        return Some(known.clone());
    }
    let new: Value = serde_json::from_str(&fs::read_to_string(path).ok()?).ok()?;
    let new = Arc::new(new);
    all.insert(path.to_owned(), (at, new.clone()));
    Some(new)
}

fn begun(path: &Path) -> Option<i64> {
    let mut all = BEGUN.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(at) = all.get(path) {
        return Some(*at);
    }
    // What was handed to it from before stands first, with older times: it began with its brief.
    let lines = BufReader::new(File::open(path).ok()?)
        .lines()
        .take(FIRST_LINES);
    let at = lines.map_while(std::io::Result::ok).find_map(|l| {
        let entry: Value = serde_json::from_str(&l).ok()?;
        (entry["type"] == json!("user")).then(|| milliseconds(entry["timestamp"].as_str()?))?
    })?;
    let at = at / 1000;
    all.insert(path.to_owned(), at);
    Some(at)
}

/// `2026-12-31T06:24:50.214Z` in seconds since 1970.
pub(crate) fn seconds(at: &str) -> Option<i64> {
    milliseconds(at).map(|m| m / 1000)
}

impl Agents {
    /// Reads what is kept of all of them, thousands of files: at the start, so that the first page does not wait for it.
    pub fn warm(&self) {
        self.since(0, &crate::permissions::Roles::default());
    }

    /// The agents which wrote something since a moment and were started for an issue, the oldest first.
    pub(crate) fn since(&self, moment: i64, roles: &crate::permissions::Roles) -> Vec<AtWork> {
        let mut found: Vec<AtWork> = Vec::new();
        for path in self
            .sessions()
            .flat_map(|s| folders(&s).collect::<Vec<_>>())
        {
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            let agent = name
                .strip_prefix("agent-")
                .and_then(|n| n.strip_suffix(".jsonl"));
            let (Some(agent), Some(seen)) = (agent, changed(&path).filter(|at| *at >= moment))
            else {
                continue;
            };
            let Some(meta) = about(&path.with_extension("meta.json")) else {
                continue;
            };
            let mut issues: Vec<String> = Vec::new();
            let words = meta["description"].as_str().unwrap_or_default();
            for word in words.split(|c: char| !c.is_ascii_alphanumeric()) {
                let digits = word.strip_prefix('B').unwrap_or_default();
                let delivery = digits.len() == 3 && digits.bytes().all(|b| b.is_ascii_digit());
                if (crate::ledger::is_issue(word) || delivery) && !issues.iter().any(|i| i == word)
                {
                    issues.push(word.to_owned());
                }
            }
            if issues.is_empty() {
                continue;
            }
            let mut one = AtWork {
                agent: agent.to_owned(),
                role: {
                    let agent = meta["agentType"].as_str().unwrap_or_default();
                    roles.role_of_agent(agent).unwrap_or(agent).to_owned()
                },
                issues,
                begun: begun(&path).unwrap_or(seen),
                seen,
                finished: meta["finished"] == json!(true),
            };
            // One which went on in another session has a transcript in both: the newest one counts.
            if let Some(at) = found.iter().position(|a| a.agent == one.agent) {
                let old = found.remove(at);
                let begun = old.begun.min(one.begun);
                if old.seen > one.seen {
                    one = old;
                }
                one.begun = begun;
            }
            found.push(one);
        }
        found.sort_by_key(|a| a.begun);
        found
    }
}

/// Of a transcript, from where it was read last.
fn messages(path: &Path) -> Vec<Message> {
    let known = |to: Option<Known>| {
        let mut all = READ.lock().unwrap_or_else(PoisonError::into_inner);
        match to {
            Some(new) => all.insert(path.to_owned(), new),
            None => all.get(path).cloned(),
        }
    };
    let mut have = known(None).unwrap_or_default();
    let Ok(mut file) = File::open(path) else {
        return Vec::new();
    };
    let length = file.metadata().map_or(0, |m| m.len());
    if length < have.to {
        have = Known::default(); // another file of this name
    }
    if length == have.to {
        return have.messages;
    }
    let mut new = Vec::new();
    if file.seek(SeekFrom::Start(have.to)).is_err()
        || file.take(length - have.to).read_to_end(&mut new).is_err()
    {
        return have.messages;
    }
    // A line which is being written is read the next time, unless it is whole already.
    let whole = new.iter().rposition(|b| *b == b'\n').map_or(0, |n| n + 1);
    let rest = &new[whole..];
    let end = if serde_json::from_slice::<Value>(rest).is_ok() {
        new.len()
    } else {
        whole
    };
    for line in new[..end].split(|b| *b == b'\n') {
        let line = String::from_utf8_lossy(line);
        // Most lines are answers and results, some of them long: only these two kinds are taken apart.
        if !line.contains("\"user\"") && !line.contains("\"queued_command\"") {
            continue;
        }
        let entry: Value = serde_json::from_str(&line).unwrap_or_default();
        if let Some(message) = message(&entry) {
            have.messages.push(message);
        }
    }
    have.to += end as u64;
    known(Some(have.clone()));
    have.messages
}

/// What a line of a transcript tells of something said to the agent (DESIGN.md, 4.9).
fn message(entry: &Value) -> Option<Message> {
    let (words, of) = match entry["type"].as_str()? {
        "user" => (&entry["message"]["content"], entry),
        "attachment" if entry["attachment"]["type"] == "queued_command" => {
            (&entry["attachment"]["prompt"], &entry["attachment"])
        }
        _ => return None,
    };
    let parts = words.as_array().map(Vec::as_slice).unwrap_or_default();
    if parts.iter().any(|p| p["type"] == "tool_result") {
        return None;
    }
    let said = match of["origin"]["kind"].as_str() {
        Some("task-notification") => false,
        Some("unclassified") => return None,
        Some(_) => true,
        // A reminder, or the summary with which a long session goes on.
        None if of["isMeta"] == json!(true) || of["isCompactSummary"] == json!(true) => {
            return None;
        }
        // The brief.
        None => true,
    };
    let text = words.as_str().map(str::to_owned).unwrap_or_else(|| {
        let texts: Vec<_> = parts.iter().filter_map(|p| p["text"].as_str()).collect();
        texts.join("\n")
    });
    let at = entry["timestamp"]
        .as_str()
        .or(of["timestamp"].as_str())
        .and_then(milliseconds);
    Some(Message {
        // Without a time it is as old as anything: it does not take the place of one that has one.
        at: at.unwrap_or(0),
        said,
        token: said
            .then(|| token_in(&text))
            .flatten()
            .and_then(|t| Some((t.split_once('.')?.0.to_owned(), hash(t)))),
        issues: if said {
            issues_of(own_words(&text))
        } else {
            Vec::new()
        },
    })
}

/// Without what Claude Code puts before the words of the one who writes.
fn own_words(text: &str) -> &str {
    let mut text = text.trim_start();
    while text.starts_with("<system-reminder") {
        let Some(end) = text.find("</system-reminder") else {
            break;
        };
        let after = text[end..].find('>').map_or(text.len(), |n| end + n + 1);
        text = text[after..].trim_start();
    }
    match text.split_once('\n') {
        Some((first, rest)) if first.starts_with("The coordinator sent a message") => {
            rest.trim_start()
        }
        _ => text,
    }
}

/// `T1309` in the first two lines.
fn issues_of(text: &str) -> Vec<String> {
    let lines = text.lines().filter(|l| !l.trim().is_empty()).take(2);
    let mut found = Vec::new();
    for line in lines {
        for word in line.split(|c: char| !c.is_ascii_alphanumeric()) {
            if crate::ledger::is_issue(word) && !found.iter().any(|f| f == word) {
                found.push(word.to_owned());
            }
        }
    }
    found
}

/// `2026-12-31T06:24:50.214Z` in thousandths of a second since 1970.
fn milliseconds(at: &str) -> Option<i64> {
    let (date, time) = at.strip_suffix('Z')?.split_once('T')?;
    let whole = |words: &str| -> Option<Vec<i64>> {
        words.split(['-', ':']).map(|n| n.parse().ok()).collect()
    };
    let (time, part) = time.split_once('.').unwrap_or((time, "0"));
    let ([year, month, day], [hour, minute, second]) = (
        <[i64; 3]>::try_from(whole(date)?).ok()?,
        <[i64; 3]>::try_from(whole(time)?).ok()?,
    );
    let part: i64 = format!("{part:0<3}").get(..3)?.parse().ok()?;
    // Years begin in March here, so that a leap day is the last one.
    let (year, month) = if month > 2 {
        (year, month - 3)
    } else {
        (year - 1, month + 9)
    };
    let days = 365 * year + year.div_euclid(4) - year.div_euclid(100)
        + year.div_euclid(400)
        + (153 * month + 2) / 5
        + day
        - 719_469;
    Some((((days * 24 + hour) * 60 + minute) * 60 + second) * 1000 + part)
}

/// What the PM has to see of a user at work. None: nothing is wrong.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sign {
    /// It ended before its hand-over, or was never started.
    Lost,
    /// The task was returned, and nobody told the agent.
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

/// `since`: when the user got its work or the task last changed; `heard`: its last call, 0 when there was none.
/// An agent id of Claude Code: `a5cee3df765e500a6`.
pub(crate) fn is_id(word: &str) -> bool {
    word.len() >= 13
        && word.starts_with('a')
        && word
            .bytes()
            .all(|b| b.is_ascii_digit() || matches!(b, b'a'..=b'f'))
}

pub fn sign(
    task_state: &str,
    duty: &str,
    linked: bool,
    agent: Option<Agent>,
    since: i64,
    heard: i64,
    now: i64,
) -> Option<Sign> {
    let its_turn = if duty == "reviewer" {
        task_state == "review"
    } else {
        matches!(task_state, "todo" | "doing" | "returned")
    };
    if !its_turn {
        return None;
    }
    if !linked {
        return (now - since > 600 && now - heard > 600).then_some(Sign::Lost);
    }
    let last = agent.map_or(0, |a| a.last_write).max(heard).max(since);
    // It ended before it got this work, as one which goes on with a second issue: the message to it is still to come.
    let not_told = agent.is_some_and(|a| a.last_write < since) && heard < since;
    if task_state != "returned" && not_told && now - since <= 600 {
        return None;
    }
    if agent.is_some_and(|a| a.finished) {
        return Some(if task_state == "returned" {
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
                told: 0,
                depth: Some(1),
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
        // It ended before it was given this work: 10 minutes for the message to it.
        assert_eq!(of("todo", true, agent(true, 9999), 600), None);
        assert_eq!(of("todo", true, agent(true, 9999), 601), Some(Sign::Lost));
        assert_eq!(
            of("returned", true, agent(true, 9999), 10),
            Some(Sign::Returned)
        );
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
    fn each_kind_of_line_of_a_transcript() {
        let token = format!("R0412.{}", "k".repeat(24));
        let words = format!(
            "The coordinator sent a message while you were working:\nT1309: go on\n{token}\nT0001 is over"
        );
        let reminded =
            format!("<system-reminder id=\"a\">\nT0002\n</system-reminder id=\"a\">{words}");
        let time = "2026-12-31T06:24:50.214Z";
        let user = |more: Value, text: &str| {
            let mut line =
                json!({ "type": "user", "timestamp": time, "message": { "content": text } });
            line.as_object_mut()
                .unwrap()
                .extend(more.as_object().unwrap().clone());
            line
        };
        let queued = |more: Value| {
            let mut line = json!({ "type": "attachment", "timestamp": time, "attachment": { "type": "queued_command", "prompt": words } });
            line["attachment"]
                .as_object_mut()
                .unwrap()
                .extend(more.as_object().unwrap().clone());
            line
        };
        let of = |line: &Value| message(line);
        let told = Some(Message {
            at: 1_798_698_290_214,
            said: true,
            token: Some(("R0412".into(), hash(&token))),
            issues: vec!["T1309".into()],
        });
        let notice = told.clone().map(|m| Message {
            said: false,
            token: None,
            issues: vec![],
            ..m
        });
        for form in [&user as &dyn Fn(Value, &str) -> Value, &|more, _| {
            queued(more)
        }] {
            let origin = |kind: &str| json!({ "isMeta": true, "origin": { "kind": kind } });
            assert_eq!(of(&form(origin("coordinator"), &words)), told);
            assert_eq!(of(&form(origin("something-new"), &words)), told);
            assert_eq!(of(&form(json!({}), &words)), told);
            assert_eq!(of(&form(origin("task-notification"), &words)), notice);
            assert_eq!(of(&form(origin("unclassified"), &words)), None);
            assert_eq!(of(&form(json!({ "isMeta": true }), &words)), None);
        }
        assert_eq!(of(&user(json!({}), &reminded)), told);
        assert_eq!(
            of(&user(json!({ "isCompactSummary": true }), &words)),
            None,
            "the summary repeats old messages"
        );
        let result = json!({ "type": "user", "message": { "content": [{ "type": "tool_result", "content": words }] } });
        assert_eq!(of(&result), None);
        assert_eq!(of(&json!({ "type": "assistant", "message": {} })), None);
        // The brief can stand in parts.
        let parts = json!({ "type": "user", "timestamp": time, "message": { "content": [{ "type": "text", "text": words }] } });
        assert_eq!(of(&parts), told);
    }

    #[test]
    fn times() {
        for (words, at) in [
            ("1970-01-01T00:00:00.000Z", 0),
            ("2024-02-29T23:59:59.5Z", 1_709_251_199_500),
            ("2027-01-01T00:00:00Z", 1_798_761_600_000),
        ] {
            assert_eq!(milliseconds(words), Some(at), "{words}");
        }
        assert_eq!(milliseconds("yesterday"), None);
    }

    #[test]
    fn agents_are_found_by_a_token_in_a_message_to_them() {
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
        let second = first.join("agent-bbb.jsonl");
        fs::write(&second, format!("{}\n", user("no token"))).unwrap();
        fs::write(first.join("agent-ccc.jsonl"), user(&token("R0003", "x"))).unwrap();
        let agents = Agents(folder.path().to_owned());
        let runs = [
            ("R0001", "a"),
            ("R0002", "b"),
            ("R0003", "c"),
            ("R0009", "z"),
        ]
        .map(|(run, letter)| (run.to_owned(), hash(&token(run, letter)), 0));
        let of = |run: &str, agent: &str| (run.to_owned(), agent.to_owned());
        assert_eq!(agents.link(&runs), [of("R0001", "aaa")]);
        // It goes on with a second issue: the token comes later, in a message while it works. A line half written is read when it is whole.
        let later = json!({ "type": "attachment", "timestamp": "2026-12-31T06:24:50.214Z", "attachment": { "type": "queued_command", "prompt": token("R0002", "b"), "origin": { "kind": "coordinator" }, "isMeta": true } }).to_string();
        let write = |words: &str| {
            use std::io::Write;
            let mut file = File::options().append(true).open(&second).unwrap();
            file.write_all(words.as_bytes()).unwrap();
        };
        write(&later[..90]);
        assert_eq!(agents.link(&runs), [of("R0001", "aaa")]);
        write(&later[90..]);
        let mut both = agents.link(&runs);
        both.sort();
        assert_eq!(both, [of("R0001", "aaa"), of("R0002", "bbb")]);
        let too_late = [(runs[0].0.clone(), runs[0].1.clone(), i64::MAX)];
        assert_eq!(
            agents.link(&too_late),
            [],
            "a transcript older than the run"
        );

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
