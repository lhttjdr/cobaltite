//! The switch from the files to this service, and who goes on with what (DESIGN.md, 11.2, 11.5, 11.8). The files themselves
//! are the matter of the server.

use crate::delivery;
use crate::permissions::Roles;
use crate::requests::keep_version;
use crate::rows::{Fields, Tx, fields};
use crate::work::{self, Place, text};
use crate::{Result, bad};
use pm_api::{Actor, Duty, Refusal};
use serde_json::{Value, json};
use std::collections::BTreeMap;

const HEAD: &str = "issue\ttask\tduty\told name\tstate\tuser\tcommit\tif nobody, a dispatch says";
/// The task waits for a dispatch.
const NOBODY: &str = "nobody";
/// The agent is gone, and only its past duty counts.
const OLD: &str = "old";

/// A line of the table which the PM fills: a duty at a task, or an issue which is through.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Line {
    /// `T0001-3`, or the issue when it is through.
    of: String,
    issue: String,
    key: String,
    duty: String,
    old: String,
    state: String,
    user: String,
    commit: String,
    /// What a dispatch of this task would refuse now. An agent which is at work is named, and is asked none of it.
    note: String,
}

impl Line {
    /// What has to be the same as when the table was written.
    fn place(&self) -> (&str, &str, &str, &str, &str) {
        (&self.issue, &self.key, &self.duty, &self.old, &self.state)
    }

    /// Is somebody to go on here?
    fn now(&self) -> bool {
        !matches!(self.state.as_str(), "over" | "through")
    }

    fn words(&self) -> String {
        [
            &self.issue,
            &self.key,
            &self.duty,
            &self.old,
            &self.state,
            &self.user,
            &self.commit,
            &self.note,
        ]
        .map(String::as_str)
        .join("\t")
    }
}

/// A user who goes on, with the token of its run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Given {
    pub user: String,
    pub task: String,
    pub duty: String,
    pub run: String,
    pub token: String,
}

fn lines(tx: &Tx<'_>) -> Result<Vec<Line>> {
    let mut found = Vec::new();
    for issue in tx.query("SELECT id, state FROM item WHERE kind = 'issue' AND state IN ('doing', 'blocked', 'merge-queue') ORDER BY length(id), id", &[])? {
        let (id, state) = (text(&issue, "id"), text(&issue, "state"));
        let line = |of: &str, key: &str, duty: &str, old: &str, state: &str, user: &str| Line {
            of: of.into(),
            issue: id.into(),
            key: key.into(),
            duty: duty.into(),
            old: old.into(),
            state: state.into(),
            user: user.into(),
            commit: String::new(),
            note: String::new(),
        };
        let place = Place::of_issue(tx, id)?;
        let next = place.tasks.iter().position(|s| !matches!(text(s, "state"), "done" | "skipped"));
        for (n, task) in place.tasks.iter().enumerate() {
            let (of, key) = (text(task, "id"), text(task, "key"));
            let old = tx.query("SELECT DISTINCT duty, user FROM assignment WHERE task = ?1 ORDER BY duty, user", &[&of])?;
            let old: Vec<_> = old.iter().map(|a| (text(a, "duty"), text(a, "user"))).collect();
            found.extend(old.iter().map(|(duty, user)| line(of, key, duty, user, "over", OLD)));
            if Some(n) != next {
                continue;
            }
            // Of a blocked issue nobody goes on before it is taken up again.
            let user = if state == "blocked" { NOBODY } else { "" };
            let definition = place.definition(n)?;
            let now = text(task, "state");
            if !definition.author.is_empty() {
                let mut author = line(of, key, Duty::Author.name(), "", now, user);
                if state != "blocked" && now != "review" {
                    let refused = work::may_begin(tx, &Place::of(tx, of)?).err();
                    author.note = refused.map(|r| r.message.replace(['\t', '\n'], " ")).unwrap_or_default();
                }
                found.push(author);
            }
            if now == "review" || definition.author.is_empty() {
                found.push(line(of, key, Duty::Reviewer.name(), "", now, user));
            }
        }
        if state == "merge-queue" {
            found.push(line(id, "", "", "", "through", ""));
        }
    }
    Ok(found)
}

/// The table for the PM, with what is known already.
pub(crate) fn table(tx: &Tx<'_>) -> Result<String> {
    let lines: Vec<_> = lines(tx)?.iter().map(Line::words).collect();
    Ok(format!("{HEAD}\n{}\n", lines.join("\n")))
}

fn filled(tx: &Tx<'_>, table: &str) -> Result<Vec<Line>> {
    let mut problems = Vec::new();
    let mut said: BTreeMap<String, (String, String)> = BTreeMap::new();
    for (n, line) in table.lines().enumerate().filter(|(_, l)| !l.is_empty()) {
        let cells: Vec<_> = line.split('\t').map(str::trim).collect();
        if n == 0 && line == HEAD {
            continue;
        }
        let [issue, key, duty, old, state, user, rest @ ..] = cells.as_slice() else {
            problems.push(format!("line {} has less than 6 columns", n + 1));
            continue;
        };
        let place = [*issue, *key, *duty, *old, *state].join("\t");
        let commit = rest.first().copied().unwrap_or_default();
        let twice = said.insert(place, ((*user).into(), commit.into()));
        if let Some((other, _)) = twice {
            let name = format!("{issue} {key} {duty} {old}");
            let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
            problems.push(format!(
                "line {}: {name} stands there twice, with {:?} and {user:?}",
                n + 1,
                other
            ));
        }
    }
    let mut all = lines(tx)?;
    for line in &mut all {
        let (a, b, c, d, e) = line.place();
        let name = format!("{a} {b} {c}").trim().to_owned();
        match said.remove(&[a, b, c, d, e].join("\t")) {
            None => problems.push(format!("{name} is {e} now: the table has no such line")),
            Some((user, commit)) => {
                if line.now() && user.is_empty() {
                    problems.push(format!(
                        "{name} ({e}): who goes on? A member, {NOBODY} or {OLD}"
                    ));
                }
                (line.user, line.commit) = (user, commit);
            }
        }
    }
    problems.extend(
        said.keys()
            .map(|l| format!("{} is not so any more", l.replace('\t', " ").trim())),
    );
    // One agent is one member.
    let mut agents: BTreeMap<&str, (&str, &Line)> = BTreeMap::new();
    for line in &all {
        let agent = line.old.split('@').next().unwrap_or_default();
        if !crate::agents::is_id(agent) || matches!(line.user.as_str(), "" | NOBODY | OLD) {
            continue;
        }
        let (user, first) = *agents.entry(agent).or_insert((&line.user, line));
        if user != line.user {
            problems.push(format!(
                "{} {} and {} {}: the agent {agent} is one member, not {user} and {}",
                first.of, first.duty, line.of, line.duty, line.user
            ));
        }
    }
    if problems.is_empty() {
        return Ok(all);
    }
    Err(Refusal {
        details: problems,
        ..bad("The table does not fit; nothing was changed:")
    })
}

/// All at once: the mode, who goes on, and which issues were joined. `in_next`: is this commit in the branch `next`?
pub(crate) fn switch(
    tx: &mut Tx<'_>,
    roles: &Roles,
    table: &str,
    in_next: &dyn Fn(&str) -> bool,
    ledger: &std::path::Path,
) -> Result<Vec<Given>> {
    if !crate::ledger::mirrors(tx)? {
        return Err(bad("The files do not rule: there is nothing to switch."));
    }
    if crate::people::of_single(tx, "pm")?.is_none() {
        return Err(bad(
            "There are no members yet: people.toml is not in force (pm wake: PEOPLE).",
        ));
    }
    let lines = filled(tx, table)?;
    let server = Actor {
        user: "server".into(),
        run: None,
    };
    let end = |tx: &mut Tx<'_>, verb: &str, item: Option<&str>, reason: String| {
        tx.end_change(fields(json!({ "user": "server", "verb": verb, "item": item, "reason": reason, "fingerprint": "", "answer": "{}" })))
    };
    keep_version(tx, &server, "setting", "mode", "service")?;
    end(tx, "set_mode", None, "the switch".into())?;
    for task in crate::facts::done_by_the_word(tx)? {
        tx.set_item(&task, json!({ "state": "done" }))?;
        let told = "the switch: the PM says that the issue waits for the merge".into();
        end(tx, "adopt", Some(&task), told)?;
    }
    for (task, state) in crate::facts::only_told(tx, ledger)? {
        tx.set_item(&task, json!({ "state": state }))?;
        let told = format!("the switch: the PM says {state}");
        end(tx, "adopt", Some(&task), told)?;
    }
    let (mut given, mut problems) = (Vec::new(), Vec::new());
    // The past first: who may go on at a task depends on who had which duty at all of them.
    let (now, past_ones): (Vec<_>, Vec<_>) = lines.iter().partition(|l| l.now());
    for line in past_ones.into_iter().chain(now) {
        let name = format!("{} {} {}", line.of, line.key, line.duty);
        let done = match (line.state.as_str(), line.user.as_str()) {
            ("through", _) if line.commit.is_empty() => Ok(()),
            ("through", _) if !in_next(&line.commit) => {
                Err(bad(format!("{} is not in next", line.commit)))
            }
            ("through", _) => delivery::join(tx, &line.issue, &line.commit).map(drop),
            (_, NOBODY | OLD | "") => Ok(()),
            ("over", user) => past(tx, line, user),
            (_, user) => work::adopt(tx, roles, &line.of, &line.duty, user).map(|(run, token)| {
                given.push(Given {
                    user: user.into(),
                    task: line.of.clone(),
                    duty: line.duty.clone(),
                    run,
                    token,
                });
            }),
        };
        match done {
            Ok(()) => end(
                tx,
                "adopt",
                Some(&line.of),
                format!(
                    "the switch: {}",
                    if line.old.is_empty() {
                        "goes on"
                    } else {
                        &line.old
                    }
                ),
            )?,
            Err(refusal) => problems.push(format!("{}: {}", name.trim(), refusal.message)),
        }
    }
    if problems.is_empty() {
        return Ok(given);
    }
    Err(Refusal {
        details: problems,
        ..bad("The table cannot be carried out; nothing was changed:")
    })
}

/// A user of the team had this duty under its old name: it counts for "not the own work".
fn past(tx: &mut Tx<'_>, line: &Line, user: &str) -> Result<()> {
    if tx.row("user", json!({ "id": user }))?.is_none() {
        return Err(bad(format!("there is no user {user}")));
    }
    let old: Vec<Fields> = tx.query(
        "SELECT * FROM assignment WHERE task = ?1 AND duty = ?2 AND user = ?3 ORDER BY number",
        &[&line.of, &line.duty, &line.old],
    )?;
    for mut row in old {
        row.insert("number".into(), json!(tx.next_number("assignment")?));
        row.insert("user".into(), json!(user));
        if row["until"].is_null() {
            row.insert("until".into(), json!(tx.now));
        }
        row.insert("end_reason".into(), Value::from("the switch"));
        tx.insert("assignment", row.into())?;
    }
    Ok(())
}
