//! What the PM has to see now: `pm wake`, `pm next`, the figures of a sprint and of a delivery (DESIGN.md, 4.4, 6.1, 6.2).

use crate::agents::Agents;

use crate::delivery::number_of;
use crate::points::{self, Points};
use crate::rows::{Fields, field_versions, query};
use crate::spool::{LastRun, Spool};
use crate::templates::{Kind, Template};
use crate::work::{OVER, replaced, text};
use crate::{Reader, Result, bad};
use pm_api::{Code, Duty, Refusal};
use rusqlite::{Connection, ToSql};
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap};

/// An agent which did something so long after it asked for a run does not wait for it any more.
const MOVED_ON: i64 = 600;

/// How much is in work: figures for the PM, never a refusal.
pub(crate) struct Load {
    in_work: i64,
    through: i64,
    /// Role -> tasks which wait for a reviewer, and since when the first of them.
    reviews: BTreeMap<String, (i64, i64)>,
    now: i64,
}

pub(crate) fn load(connection: &Connection, now: i64) -> Result<Load> {
    let count = |sql: &str| -> Result<i64> {
        Ok(query(connection, sql, &[])?[0]["n"].as_i64().unwrap_or(0))
    };
    let mut reviews: BTreeMap<String, (i64, i64)> = BTreeMap::new();
    for owner in owners(connection)? {
        let Some(task) = owner.tasks.iter().find(|s| s.turn && waits_for_reviewer(s)) else {
            continue;
        };
        let role = task
            .definition
            .reviewer
            .first()
            .cloned()
            .unwrap_or_default();
        let entry = reviews.entry(role).or_insert((0, i64::MAX));
        *entry = (entry.0 + 1, entry.1.min(task.since));
    }
    Ok(Load {
        in_work: count(
            "SELECT count(*) AS n FROM item WHERE kind = 'issue' AND state IN ('doing', 'blocked')",
        )?,
        through: count(
            "SELECT count(*) AS n FROM item WHERE kind = 'issue' AND state = 'merge-queue'",
        )?,
        reviews,
        now,
    })
}

impl Load {
    pub fn warnings(&self) -> Vec<String> {
        let mut found = Vec::new();
        if self.in_work > 40 {
            found.push(format!(
                "{} issues in work: finish or drop before beginning",
                self.in_work
            ));
        }
        for (role, (count, since)) in &self.reviews {
            let minutes = (self.now - since) / 60;
            if *count > 3 || minutes > 60 {
                found.push(format!("{count} tasks wait for {role}, the first for {minutes} minutes: dispatch reviewers first"));
            }
        }
        if self.through > 5 {
            found.push(format!(
                "{} issues are through and not pushed: no new study or design; open a delivery",
                self.through
            ));
        }
        found
    }

    pub fn to_json(&self) -> Value {
        let reviews: BTreeMap<_, _> = self
            .reviews
            .iter()
            .map(|(role, (count, _))| (role, count))
            .collect();
        json!({ "in_work": self.in_work, "through": self.through, "reviews": reviews })
    }
}

/// An issue or delivery in work, with its tasks.
struct Owner {
    id: String,
    kind: String,
    state: String,
    row: Fields,
    since: i64,
    tasks: Vec<At>,
}

struct At {
    id: String,
    key: String,
    state: String,
    since: i64,
    author: Option<String>,
    reviewer: Option<String>,
    last_author: Option<String>,
    /// It is open, and all it builds on is done.
    turn: bool,
    definition: Kind,
}

impl Owner {
    fn next(&self) -> Option<&At> {
        self.tasks
            .iter()
            .find(|s| !OVER.contains(&s.state.as_str()))
    }

    /// The task before the next one, when it was passed.
    fn passed(&self) -> Option<&At> {
        let at = self
            .tasks
            .iter()
            .position(|s| !OVER.contains(&s.state.as_str()))?;
        self.tasks[..at].iter().rev().find(|s| s.state == "done")
    }
}

fn waits_for_reviewer(task: &At) -> bool {
    task.reviewer.is_none()
        && (task.state == "review"
            || (task.definition.author.is_empty() && task.state != "blocked"))
}

/// In the place of a reason which nobody gave.
pub(crate) const NO_REASON: &str = "no reason is told";

/// When a field of an item was set last.
pub(crate) fn set_at(connection: &Connection, item: &Fields, field: &str) -> Result<i64> {
    let seq = field_versions(item)?.get(field).and_then(|v| v[1].as_i64());
    let sql = "SELECT max(at) AS at FROM change WHERE seq = ?1 OR (?1 IS NULL AND item = ?2 AND verb IN ('new_issue', 'open_delivery'))";
    Ok(query(connection, sql, &[&seq, &text(item, "id")])?
        .first()
        .map_or(0, |r| number_of(r, "at")))
}

/// Everything whose tasks can be worked at now, and blocked issues.
fn owners(connection: &Connection) -> Result<Vec<Owner>> {
    let mut templates: HashMap<(String, i64), Template> = HashMap::new();
    for row in query(connection, "SELECT * FROM template", &[])? {
        templates.insert(
            (text(&row, "name").into(), number_of(&row, "version")),
            Template::parse(text(&row, "text"))?,
        );
    }
    let sql = "SELECT i.*, coalesce(t.template, i.kind) AS template, coalesce(t.template_version, d.template_version, 0) AS template_version,
            t.joined_commit, d.stop_at
        FROM item i LEFT JOIN issue t ON t.item = i.id LEFT JOIN delivery d ON d.item = i.id
        WHERE i.kind = 'issue' AND i.state IN ('doing', 'blocked', 'merge-queue') OR i.kind = 'delivery' AND i.state = 'open'
        ORDER BY i.kind, length(i.id), i.id";
    let tasks = "SELECT i.*, s.key, s.submitted_by, (SELECT user FROM assignment WHERE task = i.id AND duty = 'author' AND until IS NULL) AS author,
            (SELECT user FROM assignment WHERE task = i.id AND duty = 'reviewer' AND until IS NULL) AS reviewer,
            (SELECT user FROM assignment WHERE task = i.id AND duty = 'author' ORDER BY number DESC LIMIT 1) AS last_author
        FROM item i JOIN task s ON s.item = i.id WHERE i.parent = ?1 ORDER BY i.position";
    let mut found = Vec::new();
    for row in query(connection, sql, &[])? {
        let template = templates.get(&(
            text(&row, "template").to_owned(),
            number_of(&row, "template_version"),
        ));
        let mut own: Vec<At> = Vec::new();
        for task in query(connection, tasks, &[&text(&row, "id")])? {
            let word = |name: &str| task[name].as_str().map(str::to_owned);
            let key = text(&task, "key");
            let Some((template, definition)) = template.and_then(|t| Some((t, t.task(key)?)))
            else {
                continue;
            };
            if text(&row, "kind") == "delivery" && key == crate::delivery::PUSH {
                continue; // nobody is sent there
            }
            let is_over = |state: &str| OVER.contains(&state);
            let waits = |t: &At| !is_over(&t.state) && template.builds_on(key, &t.key);
            own.push(At {
                id: text(&task, "id").into(),
                key: key.into(),
                turn: !is_over(text(&task, "state")) && !own.iter().any(waits),
                state: text(&task, "state").into(),
                since: set_at(connection, &task, "state")?,
                author: word("author"),
                reviewer: word("reviewer"),
                last_author: word("last_author"),
                definition: definition.clone(),
            });
        }
        found.push(Owner {
            id: text(&row, "id").into(),
            kind: text(&row, "kind").into(),
            state: text(&row, "state").into(),
            since: set_at(connection, &row, "state")?,
            tasks: own,
            row,
        });
    }
    Ok(found)
}

/// The kinds of lines, the most urgent first. What waits on purpose comes last.
const KINDS: [&str; 37] = [
    "SWITCH", "FOREIGN", "BACKUP", "COPY", "FILES", "REPORTS", "SEARCH", "AGENTS",
    "TYPES", "WORKFLOW", "SURFACES", "PEOPLE", "AGENT", "EPICS", "TAKEOVER", "MACHINE",
    "BLOCKED", "RESUME", "CHAT", "CHAT-UNPLACED", "DEAD-RUN", "LOST", "STALE", "NO-REPORT",
    "UNPLACED", "BOX", "RED", "CAUSE", "RETURNED", "REVIEW", "NOBODY", "SURFACE",
    "CLOSE", "JOIN", "GOAL", "REPORT", "PAUSED",
];

struct Lines(Vec<Value>);

impl Lines {
    fn add(&mut self, kind: &str, item: &str, key: &str, since: i64, words: String) {
        self.0.push(json!({ "kind": kind, "item": item, "key": key, "since": (since > 0).then_some(since), "text": words }));
    }
}

impl Reader {
    fn rows(&self, sql: &str, parameters: &[&dyn ToSql]) -> Result<Vec<Fields>> {
        query(self.connection(), sql, parameters)
    }

    fn clock(&self, at: i64) -> Result<String> {
        let row = self.rows(
            "SELECT strftime('%H:%M', ?1, 'unixepoch', 'localtime') AS t",
            &[&at],
        )?;
        Ok(row
            .first()
            .map(|r| text(r, "t").to_owned())
            .unwrap_or_default())
    }

    /// Why the issue or task was blocked: the reason of that change.
    pub(crate) fn why_blocked(&self, item: &str) -> Result<String> {
        let flag = "SELECT reason FROM flag WHERE item = ?1 AND until IS NULL ORDER BY number DESC";
        if let Some(flag) = self.rows(flag, &[&item])?.first() {
            return Ok(text(flag, "reason").to_owned());
        }
        let sql = "SELECT reason FROM change WHERE item = ?1 AND verb IN ('set_state', 'block', 'import') AND reason IS NOT NULL ORDER BY seq DESC LIMIT 1";
        Ok(self
            .rows(sql, &[&item])?
            .first()
            .map(|r| text(r, "reason").to_owned())
            .filter(|r| !r.starts_with("git "))
            .unwrap_or_else(|| NO_REASON.into()))
    }

    /// What an issue waits for: open dependencies, and open issues which were cut from it. And whether something it waited
    /// for has ended since a moment.
    fn waits(&self, issue: &str, since: i64) -> Result<(Vec<String>, Vec<String>)> {
        let sql = "SELECT i.* FROM issue_link d JOIN item i ON i.id = d.\"to\" WHERE d.\"from\" = ?1 AND d.kind = 'waits_for' AND d.until IS NULL
            UNION SELECT i.* FROM item i WHERE i.kind = 'issue' AND (i.parent = ?1 OR i.parent IN (SELECT id FROM item WHERE parent = ?1 AND kind = 'task'))";
        let (mut open, mut ended) = (Vec::new(), Vec::new());
        for on in self.rows(sql, &[&issue])? {
            if !OVER.contains(&text(&on, "state")) {
                open.push(format!("{} ({})", text(&on, "id"), text(&on, "state")));
            } else if set_at(self.connection(), &on, "state")? >= since {
                ended.push(format!(
                    "{} is {}",
                    text(&on, "id"),
                    text(&on, "state").replace('_', " ")
                ));
            }
        }
        open.sort();
        Ok((open, ended))
    }

    /// `{at, lines, load, warnings}`: one line for each thing which waits for the PM, the most urgent first. `own`: what the
    /// service has to say of itself, kind and words.
    pub fn wake(
        &self,
        seen: &HashMap<String, i64>,
        agents: &Agents,
        spool: &Spool,
        own: &[(&str, String)],
        now: i64,
    ) -> Result<Value> {
        let _moment = self
            .connection()
            .unchecked_transaction()
            .map_err(crate::internal)?;
        let mut lines = Lines(Vec::new());
        for (kind, words) in own {
            lines.add(kind, "", "", 0, words.clone());
        }
        for row in replaced(self.connection(), now)? {
            let (at, words) = (
                row["at"].as_i64().unwrap_or(0),
                row["reason"].as_str().unwrap_or_default(),
            );
            lines.add(
                "TAKEOVER",
                "",
                "",
                at,
                format!("a session became the PM {words}. Was it you? If not, tell the user"),
            );
        }
        self.people_lines(&mut lines, now)?;
        self.chat_lines(&mut lines, now)?;
        let runs = spool.last_runs(now);
        for (task, since, words) in self.without_report(agents, now)? {
            lines.add("NO-REPORT", &task, "", since, words);
        }
        self.users_at_work(&mut lines, &runs, seen, agents, now)?;
        for owner in owners(self.connection())? {
            self.owner_lines(&mut lines, &owner, now)?;
        }
        self.flag_lines(&mut lines)?;
        for sprint in self.rows("SELECT i.id, s.\"from\" FROM item i JOIN sprint s ON s.item = i.id WHERE i.state = 'active' AND s.goal IS NULL", &[])? {
            lines.add("GOAL", text(&sprint, "id"), "", number_of(&sprint, "from"), "the running sprint has no goal: pm sprint goal".into());
        }
        let place = |line: &Value| {
            KINDS
                .iter()
                .position(|k| line["kind"] == *k)
                .unwrap_or(KINDS.len())
        };
        // A task which waits for its dispatch or review and has a notice which matches its claims (18.6).
        let waiting: Vec<(String, String)> = lines
            .0
            .iter()
            .filter(|l| matches!(l["kind"].as_str(), Some("RETURNED" | "REVIEW" | "NOBODY")))
            .map(|l| {
                (
                    l["item"].as_str().unwrap_or_default().to_owned(),
                    l["key"].as_str().unwrap_or_default().to_owned(),
                )
            })
            .collect();
        for (item, key) in waiting {
            let (notices, more) = crate::surface::relevant_conn(self.connection(), &item)?;
            let Some(first) = notices.first() else {
                continue;
            };
            let words = crate::surface::wake_words(first, notices.len(), more);
            let since = first.accepted.unwrap_or(0);
            lines.add("SURFACE", &item, &key, since, words);
        }
        lines.0.sort_by_key(place); // stable: within a kind as they were found
        let load = load(self.connection(), now)?;
        Ok(
            json!({ "at": now, "lines": lines.0, "load": load.to_json(), "warnings": load.warnings() }),
        )
    }

    /// The chat lines of 16.11: deliveries, the user's unheard words, mentions and asks waiting, mirrors, masks, flood.
    fn chat_lines(&self, lines: &mut Lines, now: i64) -> Result<()> {
        let conn = self.connection();
        let pm = crate::chat::pm_member(conn)?;
        let outside = crate::rows::Outside::default();
        let tx = crate::rows::Tx::look(conn, &outside, now)?;
        let groups = crate::chat::outbox_groups(&tx, now)?;
        for g in &groups {
            if g.why_not.is_some() {
                continue;
            }
            if g.user.id == pm {
                lines.add("CHAT", "", "", g.oldest, format!("CHAT {} for the PM: pm chat outbox", g.count));
                continue;
            }
            let reasons: Vec<String> = g.messages.iter().map(|m| m.reason.clone()).collect();
            let word = [
                ("mention", "mentioned"),
                ("ask", "asked"),
                ("answer", "answered"),
                ("reply", "in a thread"),
                ("direct", "direct"),
                ("user", "user"),
            ]
            .iter()
            .find(|(r, _)| reasons.iter().any(|x| x == r))
            .map_or("", |(_, w)| *w);
            let time = self.clock(g.oldest)?;
            let remedy = if g.run_open { format!("pm chat claim {}", g.user.id) } else { format!("pm resume {}", g.user.id) };
            let text = format!("CHAT for {} ({} messages since {time}, {word}): {remedy}", g.user.id, g.count);
            lines.add("CHAT", "", "", g.oldest, text);
        }
        // Human messages not heard by the PM.
        for (cid, display, count, first, since) in crate::chat::human_unheard(&tx, &pm, now)? {
            let text = format!("CHAT {count} from the user in #{display}: {first}; pm chat show {cid}");
            lines.add("CHAT", "", "", since, text);
        }
        // Role mentions waiting for the PM.
        for row in self.rows(
            "SELECT m.word, m.role, m.user, msg.number, msg.at FROM chat_mention m JOIN chat_message msg ON msg.number = m.message WHERE m.given_to IS NULL AND msg.withdrawn IS NULL AND (m.role IS NOT NULL OR m.user = 'human') ORDER BY m.number",
            &[],
        )? {
            let n = row["number"].as_i64().unwrap_or(0);
            let at = row["at"].as_i64().unwrap_or(0);
            if let Some(role) = row["role"].as_str() {
                let label = crate::chat::role_label(conn, role)?;
                lines.add("CHAT", "", "", at, format!("CHAT #m{n} names a {label}: pm chat give m{n} <member>"));
            } else if row["user"] == json!("human") {
                lines.add("CHAT", "", "", at, format!("CHAT #m{n} names the user: pm chat give m{n} user"));
            }
        }
        // Asks of a non-PM member waiting for the PM.
        for row in self.rows(
            "SELECT msg.number, msg.at FROM chat_message msg WHERE msg.kind = 'message' AND msg.asks IS NOT NULL AND msg.passed_on IS NULL AND msg.withdrawn IS NULL AND NOT EXISTS (SELECT 1 FROM chat_message d WHERE d.kind = 'decision' AND d.answers = msg.number) ORDER BY msg.number",
            &[],
        )? {
            let n = row["number"].as_i64().unwrap_or(0);
            let at = row["at"].as_i64().unwrap_or(0);
            lines.add("CHAT", "", "", at, format!("CHAT #m{n} asks the user: pm chat give m{n} user"));
        }
        // Unplaced SendMessage mirrors.
        let unplaced = self.rows("SELECT number, at, text FROM chat_message WHERE channel IS NULL AND kind = 'sendmessage' ORDER BY number", &[])?;
        if let Some(last) = unplaced.last() {
            let n = unplaced.len();
            let num = last["number"].as_i64().unwrap_or(0);
            let first = crate::chat::first_line_80(text(last, "text"));
            let at = last["at"].as_i64().unwrap_or(0);
            lines.add("CHAT-UNPLACED", "", "", at, format!("CHAT-UNPLACED {n}: {first}; pm chat move m{num} <channel>"));
        }
        // Failed deliveries.
        let failed = self.rows("SELECT number, message, to_user, why FROM chat_delivery WHERE state = 'failed' ORDER BY number", &[])?;
        if let Some(first) = failed.first() {
            let n = failed.len();
            let msg = first["message"].as_i64().unwrap_or(0);
            let why = first["why"].as_str().unwrap_or_default();
            lines.add("CHAT", "", "", 0, format!("CHAT {n} not delivered: {why}; pm chat retry m{msg}"));
        }
        // Masked mirrors in a channel (by masked_ack, not by the PM's cursor).
        let masked = self.rows("SELECT number, at FROM chat_message WHERE kind = 'sendmessage' AND channel IS NOT NULL AND hidden > 0 AND masked_ack IS NULL ORDER BY number", &[])?;
        if let Some(last) = masked.last() {
            let n = masked.len();
            let num = last["number"].as_i64().unwrap_or(0);
            let at = last["at"].as_i64().unwrap_or(0);
            lines.add("CHAT", "", "", at, format!("CHAT {n} mirrored messages had a private word, masked: pm chat read m{num}"));
        }
        // A member's flood of messages in a channel in the last minute.
        let recent = self.rows("SELECT number, channel, at, user, agent, run, kind FROM chat_message WHERE at > ?1 AND channel IS NOT NULL AND kind IN ('message', 'sendmessage')", &[&(now - 60)])?;
        let mut counts: std::collections::BTreeMap<(String, String), i64> = std::collections::BTreeMap::new();
        for row in &recent {
            let kind = text(row, "kind");
            if kind != "message" && kind != "sendmessage" { continue; }
            let cid = text(row, "channel").to_owned();
            let author = crate::chat::effective_author_pub(&tx, row)?;
            let Some(author) = author else { continue };
            if author == "human" { continue; }
            let Some(u) = crate::rows::query(conn, "SELECT kind FROM user WHERE id = ?1", &[&author])?.pop() else { continue };
            if u["kind"] != json!("agent") { continue; }
            *counts.entry((cid, author)).or_default() += 1;
        }
        for ((cid, user), n) in counts {
            let chan_kind = cid.split(':').next().unwrap_or("");
            let limit = crate::chat::limits::per_minute(chan_kind);
            if n > limit {
                lines.add("CHAT", "", "", 0, format!("CHAT {user} sent {n} messages in a minute in #{cid}"));
            }
        }
        Ok(())
    }

    /// 受阻. One which waits for an issue that is done does not go by itself: whoever looks at it takes it away.
    fn flag_lines(&self, lines: &mut Lines) -> Result<()> {
        let outside = crate::rows::Outside::default();
        let tx = crate::rows::Tx::look(self.connection(), &outside, 0)?;
        let sql = "SELECT f.*, i.state AS on_state, i.kind AS on_kind, o.state AS own_state FROM flag f JOIN item o ON o.id = f.item LEFT JOIN item i ON i.id = f.on_item WHERE f.until IS NULL ORDER BY f.number";
        for flag in self.rows(sql, &[])? {
            let (item, why, on) = (
                text(&flag, "item"),
                text(&flag, "reason"),
                text(&flag, "on_item"),
            );
            let over = crate::work::OVER.contains(&text(&flag, "on_state"))
                || text(&flag, "on_kind") == "issue" && crate::sprint::is_through(&tx, on)?;
            // The line of a blocked issue has the reason.
            if on.is_empty() && text(&flag, "own_state") == "blocked" {
                continue;
            }
            let since = number_of(&flag, "since");
            if !on.is_empty() && over {
                lines.add(
                    "RESUME",
                    item,
                    "",
                    since,
                    format!("{on} is done: 受阻 can be taken away ({why})"),
                );
                continue;
            }
            let comment = flag["comment"].as_i64().map(|n| format!("#{n}"));
            let waits = ["on_item", "user", "words"]
                .iter()
                .map(|n| text(&flag, n).to_owned());
            let waits = waits.chain(comment).find(|w| !w.is_empty());
            let words = waits.map_or_else(|| why.to_owned(), |w| format!("{why}; waits for {w}"));
            lines.add(
                if on.is_empty() { "BLOCKED" } else { "PAUSED" },
                item,
                "",
                since,
                words,
            );
        }
        Ok(())
    }

    /// The members whom a load of `people.toml` added or changed, for a day: the file can come to `main` with the branch of an agent.
    fn people_lines(&self, lines: &mut Lines, now: i64) -> Result<()> {
        let sql = "SELECT at, reason, answer FROM change WHERE verb = 'load_people' AND at > ?1 ORDER BY seq";
        for row in self.rows(sql, &[&(now - 24 * 3600)])? {
            let answer: Value = serde_json::from_str(text(&row, "answer")).unwrap_or_default();
            let mut words = Vec::new();
            for (name, what) in [
                ("added", "added"),
                ("changed", "changed"),
                ("left", "left as here, since the page changed it too"),
            ] {
                let all: Vec<_> = answer[name]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                    .collect();
                match all.as_slice() {
                    [] => {}
                    some if some.len() <= 5 => {
                        words.push(format!("{what}: {}", some.join(", ")));
                    }
                    many => words.push(format!("{} {what}", many.len())),
                }
            }
            if !words.is_empty() {
                let at = row["at"].as_i64().unwrap_or(0);
                let words = format!("{} ({})", words.join("; "), text(&row, "reason"));
                lines.add("PEOPLE", "", "", at, words);
            }
        }
        Ok(())
    }

    /// Agents which ended, are quiet, or wait for a test run which was killed.
    fn users_at_work(
        &self,
        lines: &mut Lines,
        runs: &BTreeMap<String, Vec<LastRun>>,
        seen: &HashMap<String, i64>,
        agents: &Agents,
        now: i64,
    ) -> Result<()> {
        let team = self.team(None, seen, agents, now)?;
        for user in team["users"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|u| u["state"] == "working")
        {
            // The PM has no agent to look at: what is its own is told as such.
            if user["role"] == "pm" {
                let task = user["task"].as_str().unwrap_or_default();
                lines.add(
                    "REPORT",
                    task,
                    "result",
                    user["since"].as_i64().unwrap_or(0),
                    format!("yours: pm start {task}, then the text and pm submit"),
                );
                continue;
            }
            let word = |name: &str| user[name].as_str().unwrap_or_default();
            let (id, task) = (word("id"), word("task"));
            let issue = crate::names::owner_of(task);
            let key = self
                .rows("SELECT key FROM task WHERE item = ?1", &[&task])?
                .first()
                .map(|r| text(r, "key").to_owned())
                .unwrap_or_default();
            let last = user["last_activity"].as_i64().unwrap_or(0);
            let since = user["since"].as_i64().unwrap_or(0);
            let own: Vec<_> = runs
                .get(issue)
                .into_iter()
                .flatten()
                .filter(|r| r.asked >= since)
                .collect();
            let turn = matches!(
                (word("duty"), word("task_state")),
                ("author", "doing") | ("reviewer", "review")
            );
            if let Some(run) = own
                .iter()
                .find(|r| turn && r.dead() && last - r.asked < MOVED_ON)
            {
                let on = run
                    .machine
                    .as_deref()
                    .map(|m| format!(" on {m}"))
                    .unwrap_or_default();
                let command: String = run
                    .command
                    .lines()
                    .next()
                    .unwrap_or_default()
                    .chars()
                    .take(60)
                    .collect();
                lines.add("DEAD-RUN", task, &key, run.asked, format!("{id} waits for a test run which was killed (\"{command}\", asked {}{on}): tell it to run it again", self.clock(run.asked)?));
                continue;
            }
            let minutes = (now - last) / 60;
            match word("sign") {
                "LOST" if user["agent_id"].is_null() => lines.add("LOST", task, &key, since, format!("{id}: no agent has taken it up since {}: start it, or pm resume {id} --new", self.clock(since)?)),
                "LOST" => lines.add("LOST", task, &key, last, format!("{id}: its agent ended without a hand-over: pm resume {id}")),
                "RETURNED" => lines.add("RETURNED", task, &key, since, format!("{id} was not told of the return: pm resume {id}")),
                // It waits for its tests, which go on.
                "STALE" if own.iter().any(|r| r.goes_on()) => {}
                "STALE" => lines.add("STALE", task, &key, last, format!("{id}, no activity for {minutes} minutes")),
                _ => {}
            }
        }
        Ok(())
    }

    fn owner_lines(&self, lines: &mut Lines, owner: &Owner, now: i64) -> Result<()> {
        let id = &owner.id;
        if owner.state == "blocked" {
            let why = self.why_blocked(id)?;
            let (open, ended) = self.waits(id, owner.since)?;
            if !open.is_empty() {
                lines.add(
                    "PAUSED",
                    id,
                    "",
                    owner.since,
                    format!("{why}; waits for {}", open.join(", ")),
                );
            } else if !ended.is_empty() {
                // How it ended counts: a delivery that was given up is no push.
                lines.add(
                    "RESUME",
                    id,
                    "",
                    owner.since,
                    format!("{}: pm state {id} doing ({why})", ended.join(", ")),
                );
            } else {
                lines.add("BLOCKED", id, "", owner.since, why);
            }
            return Ok(());
        }
        if owner.kind == "delivery" {
            let stop = number_of(&owner.row, "stop_at");
            if stop > 0 && now >= stop {
                lines.add(
                    "BOX",
                    id,
                    "",
                    stop,
                    format!(
                        "its hard stop was {}: take out what is not green",
                        self.clock(stop)?
                    ),
                );
            }
        }
        if owner.state == "merge-queue" {
            let red = "SELECT \"from\" AS delivery, red, cause FROM issue_link WHERE \"to\" = ?1 AND kind = 'contains' AND until IS NOT NULL AND red <> '' AND repeat <> '' ORDER BY \"from\" DESC LIMIT 1";
            if owner.row["joined_commit"].is_null()
                && let Some(red) = self.rows(red, &[id])?.first()
            {
                lines.add(
                    "RED",
                    id,
                    "",
                    owner.since,
                    format!(
                        "taken out of {}: {} ({}); repair it (pm reopen), then join it again",
                        text(red, "delivery"),
                        text(red, "red"),
                        text(red, "cause")
                    ),
                );
            } else if owner.row["joined_commit"].is_null() {
                lines.add(
                    "JOIN",
                    id,
                    "",
                    owner.since,
                    "through, and not joined into next".into(),
                );
            }
            return Ok(());
        }
        if owner.next().is_none() {
            if owner.kind == "issue" {
                let (open, _) = self.waits(id, 0)?;
                if open.is_empty() {
                    let since = owner.tasks.iter().map(|s| s.since).max().unwrap_or(0);
                    lines.add(
                        "CLOSE",
                        id,
                        "",
                        since,
                        "all tasks have passed, and it is still doing".into(),
                    );
                } else {
                    lines.add(
                        "PAUSED",
                        id,
                        "",
                        owner.since,
                        format!("all tasks have passed; waits for {}", open.join(", ")),
                    );
                }
            } else if owner.kind == "delivery" {
                lines.add(
                    "CLOSE",
                    id,
                    "",
                    0,
                    format!("all tasks have passed: push it, then pm delivery push {id}"),
                );
            }
        }
        let mut turns = owner.tasks.iter().filter(|t| t.turn);
        turns.try_for_each(|task| self.task_lines(lines, owner, task))
    }

    /// What the PM has to do at a task whose turn it is.
    fn task_lines(&self, lines: &mut Lines, owner: &Owner, task: &At) -> Result<()> {
        let id = &owner.id;
        let sql = "SELECT cause FROM review WHERE verdict = 'return' AND kind = 'task' AND coalesce(fault_task, item) = ?1 ORDER BY number";
        let returns = self.rows(sql, &[&task.id])?;
        if returns.len() > 1 && returns.last().is_some_and(|r| r["cause"].is_null()) {
            lines.add(
                "CAUSE",
                &task.id,
                &task.key,
                task.since,
                format!(
                    "{} returns and no common cause: pm cause {}",
                    returns.len(),
                    task.id
                ),
            );
        }
        let was = task
            .last_author
            .as_ref()
            .map(|u| format!("; was {u}"))
            .unwrap_or_default();
        if task.state == "blocked" {
            lines.add(
                "BLOCKED",
                &task.id,
                &task.key,
                task.since,
                format!(
                    "{}: {}",
                    task.author.as_deref().unwrap_or("nobody"),
                    self.why_blocked(&task.id)?
                ),
            );
        } else if waits_for_reviewer(task) {
            let mut free = Vec::new();
            for role in task.definition.roles(Duty::Reviewer) {
                let sql = "SELECT id FROM user u WHERE role = ?1 AND kind = 'agent' AND active = 1 AND NOT EXISTS (SELECT 1 FROM assignment WHERE user = u.id AND until IS NULL) ORDER BY length(id), id";
                free.extend(
                    self.rows(sql, &[role])?
                        .iter()
                        .map(|u| text(u, "id").to_owned()),
                );
            }
            let free = if free.is_empty() {
                "nobody is free".to_owned()
            } else {
                format!("free: {}", free.join(", "))
            };
            lines.add(
                "REVIEW",
                &task.id,
                &task.key,
                task.since,
                format!("waits for a reviewer; {free}"),
            );
        } else if task.author.is_none() && task.state == "returned" {
            lines.add(
                "RETURNED",
                &task.id,
                &task.key,
                task.since,
                format!("{} returns, nobody at it{was}", returns.len()),
            );
        } else if task.author.is_none() && matches!(task.state.as_str(), "todo" | "doing") {
            let (open, _) = if owner.kind == "issue" {
                self.waits(id, 0)?
            } else {
                (Vec::new(), Vec::new())
            };
            let passed = owner.passed();
            let since = passed
                .map_or(owner.since, |p| p.since)
                .max(if task.state == "doing" { task.since } else { 0 });
            if !open.is_empty() {
                lines.add(
                    "PAUSED",
                    &task.id,
                    &task.key,
                    since,
                    format!("nobody at it; the issue waits for {}", open.join(", ")),
                );
            } else {
                let after = passed
                    .map(|p| {
                        format!(
                            "; {} passed {}",
                            p.key,
                            self.clock(p.since).unwrap_or_default()
                        )
                    })
                    .unwrap_or_default();
                lines.add(
                    "NOBODY",
                    &task.id,
                    &task.key,
                    since,
                    format!(
                        "in work, and its next task has no author{after}{was}{}",
                        self.stands_in_the_way(&task.id)?
                    ),
                );
            }
        }
        Ok(())
    }

    /// Why nobody can be dispatched there now: `; not yet: crates/x/** is claimed by …`
    fn stands_in_the_way(&self, task: &str) -> Result<String> {
        let refused = self.refused(task)?;
        Ok(refused
            .map(|r| format!("; not yet: {}", r.message))
            .unwrap_or_default())
    }

    /// What the dispatch of an author would answer now, by the same rules.
    fn refused(&self, task: &str) -> Result<Option<Refusal>> {
        let outside = crate::rows::Outside::default();
        let tx = crate::rows::Tx::look(self.connection(), &outside, 0)?;
        let place = crate::work::Place::of(&tx, task)?;
        match crate::work::may_begin(&tx, &place) {
            Err(refusal) if refusal.error == Code::Internal => return Err(refusal),
            Err(refusal) => return Ok(Some(refusal)),
            Ok(()) => {}
        }
        // Then only somebody is missing who does it.
        let roles = crate::permissions::Roles::of(self.connection())?;
        let waits = crate::work::waits_for_a_member(&tx, &roles, task, Duty::Author)?;
        Ok(waits.map(|role| Refusal::new(Code::NobodyFree, format!("waits for a free {role}"))))
    }

    /// `{in_work, ready, refused, not_through}`: what is to be done next at each issue in work, which issues can start, and
    /// which a dispatch would refuse and why; all in the order of the points. With a delivery only its issues.
    pub fn next(&self, delivery: Option<&str>) -> Result<Value> {
        let _moment = self
            .connection()
            .unchecked_transaction()
            .map_err(crate::internal)?;
        let order = points::of(self.connection())?;
        let inside: Option<Vec<String>> = match delivery {
            None => None,
            Some(id) => {
                if self
                    .rows("SELECT 1 AS x FROM delivery WHERE item = ?1", &[&id])?
                    .is_empty()
                {
                    return Err(Refusal::new(
                        Code::NotFound,
                        format!("There is no delivery {id}."),
                    ));
                }
                let rows = self.rows("SELECT \"to\" AS issue FROM issue_link WHERE \"from\" = ?1 AND kind = 'contains' AND planned = 0 AND until IS NULL", &[&id])?;
                Some(rows.iter().map(|r| text(r, "issue").to_owned()).collect())
            }
        };
        let wanted = |id: &str| inside.as_ref().is_none_or(|i| i.iter().any(|t| t == id));
        let owners: HashMap<_, _> = owners(self.connection())?
            .into_iter()
            .map(|o| (o.id.clone(), o))
            .collect();
        let titles: HashMap<String, Fields> = self
            .rows(
                "SELECT id, title, short FROM item WHERE kind = 'issue'",
                &[],
            )?
            .into_iter()
            .map(|r| (text(&r, "id").to_owned(), r))
            .collect();
        let entry = |p: &Points, action: String| {
            let mut entry = crate::rows::fields(p.to_json());
            for name in ["title", "short"] {
                entry.insert(
                    name.into(),
                    titles.get(&p.id).map_or(Value::Null, |t| t[name].clone()),
                );
            }
            entry.insert("action".into(), json!(action));
            entry
        };
        let (mut in_work, mut ready, mut refused) = (Vec::new(), Vec::new(), Vec::new());
        let mut not_through = 0;
        for issue in order.iter().filter(|p| wanted(&p.id)) {
            if let Some(owner) = owners.get(&issue.id) {
                not_through += i64::from(owner.state != "merge-queue");
                in_work.push(entry(issue, action(owner)));
            } else if inside.is_none() {
                let sql = "SELECT id FROM item WHERE parent = ?1 AND kind = 'task' AND state NOT IN ('done', 'skipped') ORDER BY position LIMIT 1";
                let Some(task) = self.rows(sql, &[&issue.id])?.pop() else {
                    ready.push(entry(
                        issue,
                        "put it into work: all its tasks are over".into(),
                    ));
                    continue;
                };
                match self.refused(text(&task, "id"))? {
                    None => ready.push(entry(issue, "dispatch".into())),
                    Some(refusal) => {
                        let mut entry = entry(issue, refusal.message);
                        entry.insert("error".into(), json!(refusal.error));
                        refused.push(entry);
                    }
                }
            }
        }
        Ok(
            json!({ "in_work": in_work, "ready": ready, "refused": refused, "not_through": not_through }),
        )
    }

    /// Every open issue with its points, in the order of work.
    pub fn points(&self) -> Result<Value> {
        Ok(json!(
            points::of(self.connection())?
                .iter()
                .map(Points::to_json)
                .collect::<Vec<_>>()
        ))
    }

    /// A sprint with its figures. For one which is planned: what could be chosen, in the order of the points.
    pub fn sprint(&self, day: &str) -> Result<Value> {
        let _moment = self
            .connection()
            .unchecked_transaction()
            .map_err(crate::internal)?;
        let sql = "SELECT i.id, i.state, i.version, s.goal, s.\"from\", s.\"to\", s.reached, s.reason FROM item i JOIN sprint s ON s.item = i.id WHERE i.id = ?1";
        let mut sprint = self
            .rows(sql, &[&day])?
            .pop()
            .ok_or_else(|| Refusal::new(Code::NotFound, format!("There is no sprint {day}.")))?;
        let issues = self.rows("SELECT t.*, i.title, i.short, i.state FROM sprint_issue t JOIN item i ON i.id = t.issue WHERE t.sprint = ?1 ORDER BY t.issue", &[&day])?;
        sprint.insert("figures".into(), figures(&issues));
        sprint.insert("issues".into(), json!(issues));
        let pushed = self.rows(
            "SELECT item FROM delivery WHERE pushed >= ?1 AND pushed < ?2 ORDER BY pushed",
            &[&number_of(&sprint, "from"), &number_of(&sprint, "to")],
        )?;
        sprint.insert(
            "deliveries".into(),
            json!(pushed.iter().map(|d| text(d, "item")).collect::<Vec<_>>()),
        );
        if sprint["state"] == json!("planned") {
            self.proposal(day, &mut sprint)?;
        }
        Ok(Value::Object(sprint))
    }

    fn proposal(&self, day: &str, sprint: &mut Fields) -> Result<()> {
        let before = self.rows("SELECT id FROM item WHERE kind = 'sprint' AND state = 'closed' AND id < ?1 ORDER BY id DESC LIMIT 3", &[&day])?;
        let mut done = Vec::new();
        let mut last = None;
        for row in &before {
            let issues = self.rows(
                "SELECT * FROM sprint_issue WHERE sprint = ?1",
                &[&text(row, "id")],
            )?;
            let figures = figures(&issues);
            done.push(figures["done"].as_i64().unwrap_or(0));
            last.get_or_insert(figures["completion"].clone());
        }
        done.sort_unstable();
        let size = done.get(done.len() / 2).copied();
        let chosen = sprint["issues"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|t| t["issue"].clone())
            .collect::<Vec<_>>();
        let order = points::of(self.connection())?;
        let open = order
            .iter()
            .filter(|p| !chosen.contains(&json!(p.id)))
            .take(size.map_or(15, |s| s.max(1) as usize));
        sprint.insert("size".into(), json!(size));
        sprint.insert(
            "proposed".into(),
            json!(open.map(Points::to_json).collect::<Vec<_>>()),
        );
        let low = last.and_then(|c| c.as_i64()).filter(|c| *c < 60);
        let warning = low.map(|c| format!("the last sprint finished {c} % of what was chosen: no new work beyond what was begun"));
        sprint.insert(
            "warnings".into(),
            json!(warning.into_iter().collect::<Vec<_>>()),
        );
        Ok(())
    }

    /// A delivery with its issues and tasks.
    pub fn delivery(&self, id: &str) -> Result<Value> {
        let mut item = self.item(id, &["tasks", "links", "notices"])?;
        if item["kind"] != "delivery" {
            return Err(bad(format!("{id} is no delivery.")));
        }
        item["issues"] = json!(self.rows(crate::delivery::ISSUES, &[&id])?);
        Ok(item)
    }
}

/// What is to be done next at an issue in work.
fn action(owner: &Owner) -> String {
    match (owner.state.as_str(), owner.next()) {
        ("blocked", _) => "blocked: decide".into(),
        ("merge-queue", _) if owner.row["joined_commit"].is_null() => "join into next".into(),
        ("merge-queue", _) => "ready for a delivery".into(),
        (_, None) => "close: all tasks have passed".into(),
        (_, Some(task)) => {
            let key = &task.key;
            match task.state.as_str() {
                _ if waits_for_reviewer(task) => format!("dispatch a reviewer: {key}"),
                "review" => format!(
                    "{} reviews {key}",
                    task.reviewer.as_deref().unwrap_or_default()
                ),
                "blocked" => format!("{key} is blocked: decide"),
                state => match (&task.author, state) {
                    (Some(author), "returned") => format!("{author} corrects {key}"),
                    (Some(author), _) => format!("{author} writes {key}"),
                    (None, "returned") => format!("dispatch an author: {key}, returned"),
                    (None, _) => format!("dispatch an author: {key}"),
                },
            }
        }
    }
}

/// Completion is what was done of the issues chosen at the start; the rest are figures beside it.
fn figures(issues: &[Fields]) -> Value {
    let count = |chosen: &[&str], outcome: Option<&str>| {
        issues
            .iter()
            .filter(|t| {
                chosen.contains(&text(t, "chosen"))
                    && outcome.is_none_or(|o| text(t, "outcome") == o)
            })
            .count() as i64
    };
    let (chosen, done) = (count(&["start"], None), count(&["start"], Some("done")));
    json!({
        "chosen": chosen, "added": count(&["later"], None), "done": count(&["start", "later", "not"], Some("done")),
        "done_of_chosen": done, "done_of_added": count(&["later"], Some("done")), "done_not_chosen": count(&["not"], Some("done")),
        "back": count(&["start", "later"], Some("back")), "dropped": count(&["start", "later"], Some("dropped")),
        "completion": (chosen > 0).then(|| (done * 100 + chosen / 2) / chosen),
    })
}
