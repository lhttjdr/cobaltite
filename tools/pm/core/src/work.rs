//! Issues, tasks, assignments and runs (DESIGN.md, 2.2, 2.3, 4.1 to 4.3).

use crate::claims::overlap;
use crate::permissions::{Permission, Roles, Scope, not_allowed, not_assigned, set_of, waived};
use crate::requests::{Done, entry, not_empty, of_item, one_line, reason, the_item};
use crate::rows::{Fields, Tx, fields};
use crate::templates::{Finish, Kind, Template, progress};
use crate::words::TOKEN_LETTERS;
use crate::{Result, bad, internal};
use pm_api::{Actor, Code, DependKind, Dispatch, Duty, IssueState, NewFile, Refusal, Submit};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet, VecDeque};

/// A PM who did nothing for so long is replaced without asking.
const PM_QUIET: i64 = 600;
/// Above this an issue is cut first.
const LARGEST_H: f64 = 12.0;

pub(crate) fn text<'f>(row: &'f Fields, name: &str) -> &'f str {
    row.get(name).and_then(Value::as_str).unwrap_or_default()
}

pub(crate) fn refuse<T>(code: Code, message: String) -> Result<T> {
    Err(Refusal::new(code, message))
}

/// States in which nothing more is to be done.
pub(crate) const OVER: [&str; 8] = [
    "done",
    "dropped",
    "skipped",
    "unrecorded",
    "pushed",
    "given_up",
    "closed",
    "cancelled",
];

/// A task with the issue or delivery it belongs to, the other tasks and the template.
pub(crate) struct Place {
    pub issue: Fields,
    pub tasks: Vec<Fields>,
    pub at: usize,
    pub template: Template,
}

impl Place {
    pub fn of(tx: &Tx<'_>, task: &str) -> Result<Place> {
        let item = the_item(tx, task)?;
        if item["kind"] != json!("task") {
            return Err(bad(format!(
                "{task} is no task. A task is called {task}-1."
            )));
        }
        let mut place = Place::of_owner(tx, text(&item, "parent"))?;
        place.at = place
            .tasks
            .iter()
            .position(|s| s["id"] == item["id"])
            .ok_or_else(|| internal("the task is not below its issue"))?;
        Ok(place)
    }

    pub fn of_issue(tx: &Tx<'_>, id: &str) -> Result<Place> {
        let place = Place::of_owner(tx, id)?;
        if place.is("issue") {
            Ok(place)
        } else {
            Err(bad(format!("{id} is no issue.")))
        }
    }

    pub fn of_owner(tx: &Tx<'_>, id: &str) -> Result<Place> {
        let mut issue = the_item(tx, id)?;
        let kind = text(&issue, "kind").to_owned();
        if !matches!(kind.as_str(), "issue" | "delivery") {
            return Err(bad(format!("{id} is a {kind} and has no tasks.")));
        }
        issue.extend(tx.row(&kind, json!({ "item": id }))?.unwrap_or_default());
        let sql = "SELECT i.*, s.* FROM item i JOIN task s ON s.item = i.id WHERE i.parent = ?1 ORDER BY i.position";
        let tasks = tx.query(sql, &[&id])?;
        // The template of a delivery is called like it.
        let name = if kind == "issue" {
            text(&issue, "template")
        } else {
            &kind
        };
        let Some(version) = issue["template_version"].as_i64() else {
            return Err(bad(format!(
                "{id} has no template and so no tasks: it comes from the old ledger, or has not come to its end."
            )));
        };
        let template = Template::load(tx, name, version)?;
        Ok(Place {
            issue,
            tasks,
            at: 0,
            template,
        })
    }

    pub fn is(&self, kind: &str) -> bool {
        text(&self.issue, "kind") == kind
    }

    /// May its tasks be worked at?
    fn in_work(&self) -> bool {
        matches!(
            (text(&self.issue, "kind"), text(&self.issue, "state")),
            ("issue", "doing") | ("delivery", "open")
        )
    }

    pub fn issue_id(&self) -> &str {
        text(&self.issue, "id")
    }

    fn id(&self) -> &str {
        text(&self.tasks[self.at], "id")
    }

    pub fn key(&self) -> &str {
        text(&self.tasks[self.at], "key")
    }

    pub fn state(&self) -> &str {
        text(&self.tasks[self.at], "state")
    }

    /// `T1213-3 code`
    pub fn name(&self) -> String {
        format!("{} {}", self.id(), self.key())
    }

    pub fn definition(&self, at: usize) -> Result<&Kind> {
        let key = text(&self.tasks[at], "key");
        self.template.task(key).ok_or_else(|| {
            internal(format!(
                "the template {} has no task {key}",
                self.template.name
            ))
        })
    }

    fn small(&self) -> bool {
        self.issue.get("small") == Some(&json!(1))
    }

    pub fn progress(&self) -> i64 {
        let tasks = self
            .tasks
            .iter()
            .map(|s| (text(s, "key").to_owned(), text(s, "state").to_owned()));
        progress(Some(&self.template), text(&self.issue, "state"), tasks)
    }

    /// The first task before this one which is neither done nor left out.
    pub fn open_before(&self) -> Option<&Fields> {
        let key = self.tasks.get(self.at).map(|t| text(t, "key"));
        self.tasks[..self.at]
            .iter()
            .filter(|s| key.is_none_or(|key| self.template.builds_on(key, text(s, "key"))))
            .find(|s| !matches!(text(s, "state"), "done" | "skipped" | "unrecorded"))
    }

    /// 推送 of a delivery: nobody works at it, it is done by the push.
    pub fn is_push(&self) -> bool {
        self.is("delivery") && self.key() == crate::delivery::PUSH
    }
}

// Assignments, runs and sessions

pub(crate) fn open_assignment(tx: &Tx<'_>, task: &str, duty: Duty) -> Result<Option<Fields>> {
    Ok(tx
        .query(
            "SELECT * FROM assignment WHERE task = ?1 AND duty = ?2 AND until IS NULL",
            &[&task, &duty.name()],
        )?
        .pop())
}

pub(crate) fn open_of_user(tx: &Tx<'_>, user: &str) -> Result<Vec<Fields>> {
    tx.query(
        "SELECT * FROM assignment WHERE user = ?1 AND until IS NULL ORDER BY number",
        &[&user],
    )
}

fn mine(tx: &Tx<'_>, who: &Actor, task: &str) -> Result<Fields> {
    let sql = "SELECT * FROM assignment WHERE user = ?1 AND task = ?2 AND until IS NULL ORDER BY number LIMIT 1";
    match tx.query(sql, &[&who.user, &task])?.pop() {
        Some(found) => Ok(found),
        None => Err(not_assigned(tx, &who.user, task)?),
    }
}

fn open_run(tx: &Tx<'_>, user: &str) -> Result<Option<Fields>> {
    Ok(tx
        .query(
            "SELECT * FROM run WHERE user = ?1 AND ended IS NULL",
            &[&user],
        )?
        .pop())
}

/// When the user was last heard of: a change, a call with its token, or the start of the run.
fn last_activity(tx: &Tx<'_>, run: &Fields) -> Result<i64> {
    let id = text(run, "id");
    let changed = tx.query("SELECT max(at) AS at FROM change WHERE run = ?1", &[&id])?[0]["at"]
        .as_i64()
        .unwrap_or(0);
    Ok(changed
        .max(run["started"].as_i64().unwrap_or(0))
        .max(tx.seen(id)))
}

/// Is the agent of the user known to have ended?
pub(crate) fn agent_has_ended(tx: &Tx<'_>, user: &str) -> Result<bool> {
    let agent = open_run(tx, user)?.and_then(|r| r["agent_id"].as_str().map(str::to_owned));
    Ok(agent.is_some_and(|a| tx.agent_ended(&a)))
}

pub(crate) fn end_run(tx: &mut Tx<'_>, user: &str, why: &str) -> Result<()> {
    if let Some(run) = open_run(tx, user)? {
        let last = last_activity(tx, &run)?;
        tx.update(
            "run",
            json!({ "id": run["id"] }),
            json!({ "ended": tx.now, "last_activity": last, "end_reason": why }),
        )?;
    }
    Ok(())
}

/// Ends the working time of a user. One which nobody ended is over with the last sign of life, not when it was noticed.
pub(crate) fn end_session(tx: &mut Tx<'_>, user: &str, noticed: bool) -> Result<bool> {
    let open = tx.query(
        "SELECT * FROM session WHERE user = ?1 AND \"to\" IS NULL",
        &[&user],
    )?;
    for session in &open {
        let from = session["from"].as_i64().unwrap_or(0);
        let to = match open_run(tx, user)? {
            Some(run) if noticed => last_activity(tx, &run)?.max(from),
            _ => tx.now,
        };
        tx.update(
            "session",
            json!({ "number": session["number"] }),
            json!({ "to": to, "minutes": (to - from + 30) / 60 }),
        )?;
    }
    Ok(!open.is_empty())
}

/// Ends the working time at a task whose work has to begin again; its people stay.
pub(crate) fn end_sessions_at(tx: &mut Tx<'_>, task: &str) -> Result<()> {
    for assignment in tx.query(
        "SELECT user FROM assignment WHERE task = ?1 AND until IS NULL",
        &[&task],
    )? {
        end_session(tx, text(&assignment, "user"), false)?;
    }
    Ok(())
}

pub(crate) fn begin_session(tx: &mut Tx<'_>, who: &Actor, task: &str) -> Result<()> {
    let number = tx.next_number("session")?;
    tx.insert("session", json!({ "number": number, "user": who.user, "run": who.run, "task": task, "from": tx.now, "source": "pm" }))
}

/// Ends an assignment, and with it the run and the token.
fn release(
    tx: &mut Tx<'_>,
    roles: &Roles,
    assignment: &Fields,
    why: &str,
    by_itself: bool,
) -> Result<()> {
    let user = text(assignment, "user");
    end_session(tx, user, !by_itself)?;
    tx.update(
        "assignment",
        json!({ "number": assignment["number"] }),
        json!({ "until": tx.now, "end_reason": why }),
    )?;
    let role = tx.row("user", json!({ "id": user }))?.unwrap_or_default();
    if !roles.many(text(&role, "role")) {
        end_run(tx, user, why)?;
    }
    Ok(())
}

pub(crate) fn release_all(tx: &mut Tx<'_>, roles: &Roles, task: &str, why: &str) -> Result<()> {
    for assignment in tx.query(
        "SELECT * FROM assignment WHERE task = ?1 AND until IS NULL",
        &[&task],
    )? {
        release(tx, roles, &assignment, why, true)?;
    }
    Ok(())
}

pub(crate) fn hash(token: &str) -> String {
    hash_of(token.as_bytes())
}

pub(crate) fn hash_of(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// Opens a run; the one before it ends, and its token is void. The token is told once and kept nowhere.
fn new_run(tx: &mut Tx<'_>, user: &str) -> Result<(String, String)> {
    end_run(tx, user, "a new run")?;
    let number = crate::backup::next_id(
        tx,
        'R',
        "SELECT max(CAST(substr(id, 2) AS INTEGER)) AS n FROM run",
    )?;
    let id = format!("R{number:04}");
    let mut random = [0u8; TOKEN_LETTERS];
    getrandom::fill(&mut random).map_err(internal)?;
    // 32 letters, so that each byte gives one without a preference.
    let letters: String = random
        .iter()
        .map(|b| char::from(b"abcdefghijkmnpqrstuvwxyz23456789"[usize::from(b % 32)]))
        .collect();
    let token = format!("{id}.{letters}");
    tx.insert(
        "run",
        json!({ "id": id, "user": user, "token_hash": hash(&token), "started": tx.now }),
    )?;
    Ok((id, token))
}

fn token_told(done: &mut Done, token: String) {
    done.more.insert("token".into(), Value::Null);
    done.more.insert("token_state".into(), json!("given once"));
    done.secret = Some(token);
}

// The team

/// Begins the reason of each `hello` which ended the run of another session. `pm wake` tells it for a day, and so does the
/// answer to the next `hello`: a PM which waits for its agents is quiet, and does not see that somebody took its place.
pub(crate) const REPLACED: &str = "in the place of";

pub(crate) fn hello(tx: &mut Tx<'_>, who: &Actor, take_over: bool, session: Option<&str>) -> Result<Done> {
    let mut before = None;
    if let Some(run) = open_run(tx, &who.user)? {
        let last = last_activity(tx, &run)?;
        let at_work = tx.now - last < PM_QUIET;
        if !take_over && at_work {
            let (since, last) = (
                tx.clock(run["started"].as_i64().unwrap_or(0))?,
                tx.clock(last)?,
            );
            return refuse(
                Code::PmActive,
                format!(
                    "{} is active since {since} (last act {last}), and there is one PM. An agent has a token of its own: it stands in the first line of its brief. When it is void, report to the PM.",
                    who.user
                ),
            );
        }
        before = Some(format!(
            "{REPLACED} {}, which was {}; last act {}",
            text(&run, "id"),
            if at_work { "at work" } else { "quiet" },
            tx.clock(last)?
        ));
        end_session(tx, &who.user, true)?;
    }
    let replaced = replaced(tx.connection(), tx.now)?;
    let (run, token) = new_run(tx, &who.user)?;
    if let Some(session) = session.map(str::trim).filter(|s| !s.is_empty()) {
        tx.update("run", json!({ "id": run }), json!({ "agent_id": session }))?;
    }
    let mut done = Done {
        id: who.user.clone(),
        reason: before,
        ..Done::default()
    };
    done.more.insert("run".into(), json!(run));
    done.more.insert("replaced".into(), json!(replaced));
    token_told(&mut done, token);
    Ok(done)
}

/// Each `hello` of the last day which ended the run of another session: time and words.
pub(crate) fn replaced(connection: &rusqlite::Connection, now: i64) -> Result<Vec<Value>> {
    let sql = "SELECT at, reason FROM change WHERE verb = 'hello' AND reason LIKE ?1 || '%' AND at > ?2 ORDER BY seq";
    let rows = crate::rows::query(connection, sql, &[&REPLACED, &(now - 24 * 3600)])?;
    Ok(rows.into_iter().map(Value::Object).collect())
}

fn the_agent(tx: &Tx<'_>, id: &str) -> Result<Fields> {
    let id = &crate::people::member(tx.connection(), id)?;
    let user = tx
        .row("user", json!({ "id": id }))?
        .ok_or_else(|| Refusal::new(Code::NotFound, format!("There is no user {id}.")))?;
    if user["kind"] == json!("agent") {
        Ok(user)
    } else {
        Err(bad(format!("{id} is no member.")))
    }
}

/// For a new agent which goes on with the work of a user.
///
/// The WBS planner is not dispatched to a task: this is how it gets its token.
pub(crate) fn resume(tx: &mut Tx<'_>, roles: &Roles, id: &str) -> Result<Done> {
    let user = the_agent(tx, id)?;
    let id = text(&user, "id");
    if user["role"] == json!("pm") {
        return Err(bad("The PM registers itself: pm hello pm."));
    }
    let work = open_of_user(tx, id)?.pop();
    if work.is_none() && !roles.many(text(&user, "role")) {
        return refuse(
            Code::NotAssigned,
            format!("{id} has no assignment: dispatch it, that gives a token."),
        );
    }
    end_session(tx, id, true)?;
    let (run, token) = new_run(tx, id)?;
    let task = work.map(|w| text(&w, "task").to_owned());
    let mut done = Done {
        id: id.into(),
        item: task.clone(),
        ..Done::default()
    };
    done.more.insert("run".into(), json!(run));
    done.more.insert("task".into(), json!(task));
    token_told(&mut done, token);
    Ok(done)
}

pub(crate) fn link_run(tx: &mut Tx<'_>, run: &str, agent: &str, by_hand: bool) -> Result<Done> {
    not_empty("agent", agent)?;
    let Some(row) = tx.row("run", json!({ "id": run }))? else {
        return refuse(Code::NotFound, format!("There is no run {run}."));
    };
    // Else one agent could review its own work under two names.
    let sql = "SELECT user FROM run WHERE agent_id = ?1 AND user <> ?2 ORDER BY id LIMIT 1";
    let user = text(&row, "user");
    if let Some(other) = tx.query(sql, &[&agent, &user])?.first() {
        let other = text(other, "user");
        let last = "SELECT task FROM assignment WHERE user = ?1 ORDER BY number DESC LIMIT 1";
        let task = tx.query(last, &[&other])?.pop();
        let task = task.map(|t| format!(" ({})", text(&t, "task")));
        return refuse(
            Code::AgentTaken,
            format!(
                "{agent} worked as {other}{}: send the token of {user} to a new agent.",
                task.unwrap_or_default()
            ),
        );
    }
    tx.update("run", json!({ "id": run }), json!({ "agent_id": agent }))?;
    if by_hand {
        crate::files::place_those_of(tx, &row, agent)?;
    }
    Ok(Done {
        id: run.into(),
        ..Done::default()
    })
}

// Dispatch

pub(crate) fn dispatch(tx: &mut Tx<'_>, roles: &Roles, wanted: &Dispatch) -> Result<Done> {
    let place = Place::of(tx, &wanted.task)?;
    let task = place.definition(place.at)?;
    if !place.in_work() && !(place.is("issue") && place.issue["state"] == json!("todo")) {
        return refuse(
            Code::BadTransition,
            format!(
                "{} is {}: a task of it cannot be dispatched.",
                place.issue_id(),
                text(&place.issue, "state")
            ),
        );
    }
    let duty = wanted
        .duty
        .unwrap_or(if place.state() == "review" || task.author.is_empty() {
            Duty::Reviewer
        } else {
            Duty::Author
        });
    let fitting = task.roles(duty);
    if fitting.is_empty() {
        return Err(bad(format!(
            "{} has no {}: the template {} names none.",
            place.name(),
            duty.name(),
            place.template.name
        )));
    }
    if matches!(place.state(), "done" | "skipped")
        || (duty == Duty::Author && place.state() == "review")
    {
        return refuse(
            Code::BadTransition,
            format!(
                "{} is {}: it has no work for an {}.",
                place.name(),
                place.state(),
                duty.name()
            ),
        );
    }
    if let Some(taken) = open_assignment(tx, place.id(), duty)? {
        let (user, since) = (
            text(&taken, "user"),
            tx.clock(taken["since"].as_i64().unwrap_or(0))?,
        );
        return refuse(
            Code::TaskTaken,
            format!(
                "{} has the {} {user} since {since}: pm withdraw {user} first.",
                place.id(),
                duty.name()
            ),
        );
    }
    if duty == Duty::Author {
        may_begin(tx, &place)?;
    }

    // The user
    let alone = |role: &str| {
        let words = format!("{role} works in its own session and is not dispatched.");
        Err(bad(words))
    };
    let (own, sent): (Vec<_>, Vec<_>) = fitting.iter().cloned().partition(|r| roles.many(r));
    let asked = wanted.role.as_ref().filter(|r| roles.many(r));
    if let Some(role) = asked.or(own.first().filter(|_| sent.is_empty())) {
        return alone(role);
    }
    let of_agent = wanted
        .agent
        .as_deref()
        .map(|a| user_of_agent(tx, a))
        .transpose()?;
    if let (Some(user), Some(agent)) = (&wanted.user, &of_agent)
        && user != agent
    {
        return Err(bad(format!(
            "This agent is {agent}, not {user}: leave out --user."
        )));
    }
    let (user, why) = match wanted.user.as_ref().or(of_agent.as_ref()) {
        Some(user) => {
            let user = named(tx, &place, duty, user, wanted.role.as_deref())?;
            if roles.many(text(&user, "role")) {
                return alone(text(&user, "id"));
            }
            let why = if of_agent.is_some() {
                "its agent goes on"
            } else {
                "named"
            };
            (user, why)
        }
        None => {
            let role = match (&wanted.role, sent.as_slice()) {
                (Some(role), _) => role,
                (None, [only]) => only,
                (None, several) => {
                    return Err(bad(format!(
                        "Name the role for the {} of {}: {}.",
                        duty.name(),
                        place.name(),
                        several.join(", ")
                    )));
                }
            };
            fits(&place, duty, role)?;
            choose(tx, &place, duty, role)?
        }
    };

    let number = tx.next_number("assignment")?;
    tx.insert("assignment", json!({ "number": number, "user": user["id"], "task": place.id(), "duty": duty.name(), "since": tx.now }))?;
    let (run, token) = new_run(tx, text(&user, "id"))?;
    if let Some(agent) = &wanted.agent {
        link_run(tx, &run, agent, false)?;
    }
    let warnings = warnings_in_issues(tx, &place, duty, text(&user, "id"))?;
    if place.is("issue") && place.issue["state"] == json!("todo") {
        let started = place.issue["started"].as_i64().unwrap_or(tx.now);
        tx.set_item(
            place.issue_id(),
            json!({ "state": "doing", "started": started }),
        )?;
    }
    let mut done = of_item(place.id(), None);
    done.more = fields(json!({
        "user": user["id"], "name": user["name"], "run": run, "task": place.id(), "duty": duty.name(),
        "agent": wanted.agent, "issue_state": the_item(tx, place.issue_id())?["state"], "why_this_user": why,
    }));
    let load = crate::wake::load(tx.connection(), tx.now)?;
    done.more.insert(
        "warnings".into(),
        json!(
            warnings
                .into_iter()
                .chain(load.warnings())
                .collect::<Vec<_>>()
        ),
    );
    done.more.insert("load".into(), load.to_json());
    let (notices, more) = crate::surface::relevant(tx, place.id())?;
    let term = crate::surface::term_of_issue(tx.connection(), place.issue_id())?;
    done.more.insert("notices".into(), json!(notices));
    done.more.insert("notices_more".into(), json!(more));
    done.more.insert("notices_term".into(), json!(term));
    token_told(&mut done, token);
    Ok(done)
}

/// Whose agent this is, by its last run.
fn user_of_agent(tx: &Tx<'_>, agent: &str) -> Result<String> {
    let sql = "SELECT user FROM run WHERE agent_id = ?1 ORDER BY started DESC, id DESC LIMIT 1";
    match tx.query(sql, &[&agent])?.first() {
        Some(run) => Ok(text(run, "user").to_owned()),
        None => refuse(
            Code::NotFound,
            format!(
                "No run had the agent {agent}: dispatch without --agent, and put the token into the message to it."
            ),
        ),
    }
}

/// A user goes on with what it did in the files, when this service takes over: what a dispatch gives, without asking whether
/// the work may begin, since it has. Gives its run and token.
pub(crate) fn adopt(
    tx: &mut Tx<'_>,
    roles: &Roles,
    task: &str,
    duty: &str,
    user: &str,
) -> Result<(String, String)> {
    let place = Place::of(tx, task)?;
    let duty = if duty == Duty::Author.name() {
        Duty::Author
    } else {
        Duty::Reviewer
    };
    if let Some(taken) = open_assignment(tx, task, duty)? {
        return refuse(
            Code::TaskTaken,
            format!("{task} has the {} {}.", duty.name(), text(&taken, "user")),
        );
    }
    let user = named(tx, &place, duty, user, None)?;
    if roles.many(text(&user, "role")) {
        return Err(bad(format!(
            "{} works in its own session.",
            text(&user, "id")
        )));
    }
    let number = tx.next_number("assignment")?;
    tx.insert("assignment", json!({ "number": number, "user": user["id"], "task": task, "duty": duty.name(), "since": tx.now }))?;
    new_run(tx, text(&user, "id"))
}

fn fits(place: &Place, duty: Duty, role: &str) -> Result<()> {
    let fitting = place.definition(place.at)?.roles(duty);
    if fitting.iter().any(|r| r == role) {
        return Ok(());
    }
    refuse(
        Code::NotAllowed,
        format!(
            "{role} is no {} of {}: the template {} names {}.",
            duty.name(),
            place.name(),
            place.template.name,
            fitting.join(", ")
        ),
    )
}

/// What must hold before anybody writes at a task.
pub(crate) fn may_begin(tx: &Tx<'_>, place: &Place) -> Result<()> {
    if place.is_push() {
        return Err(crate::delivery::by_the_push(place));
    }
    in_order(place, "begun")?;
    crate::delivery::may_test(tx, place)?;
    cause_is_known(tx, place)?;
    if !place.is("issue") {
        return Ok(());
    }
    let id = place.issue_id();
    if !waived(tx, id, Code::DependsOpen)? {
        for on in tx.query("SELECT i.* FROM issue_link d JOIN item i ON i.id = d.\"to\" WHERE d.\"from\" IN (?1, ?2) AND d.kind = 'waits_for' AND d.until IS NULL ORDER BY i.id", &[&id, &place.id()])? {
            if !OVER.contains(&text(&on, "state")) {
                let how_far = if on["kind"] == json!("issue") { format!(", {} %", Place::of_issue(tx, text(&on, "id"))?.progress()) } else { String::new() };
                return refuse(Code::DependsOpen, format!("{id} waits for {} ({}{how_far}).", text(&on, "id"), text(&on, "state")));
            }
        }
    }
    if !waived(tx, id, Code::EstimateMissing)? {
        match place.issue["estimate_h"].as_f64() {
            None => return refuse(Code::EstimateMissing, format!("{id} has no estimate: pm set {id} estimate_h=…")),
            Some(hours) if hours > LARGEST_H && tx.query("SELECT id FROM item WHERE kind = 'issue' AND (parent = ?1 OR parent IN (SELECT id FROM item WHERE parent = ?1))", &[&id])?.is_empty() => {
                return refuse(Code::EstimateMissing, format!("{id} has {hours} h: cut it (pm new --parent {id})."));
            }
            Some(_) => {}
        }
    }
    if place.template.change_files.iter().any(|k| k == place.key()) {
        claims_are_free(tx, place)?;
    }
    Ok(())
}

/// Does the workflow lead there from the state in which the task is? The states of the rows say less than it.
fn way_there(
    tx: &Tx<'_>,
    place: &Place,
    to: impl Fn(&crate::workflow::Gates) -> &String,
) -> Result<()> {
    let flows = crate::workflow::Workflows::of(tx.connection())?;
    let flow = flows.for_kind(place.key());
    let at = crate::change::state_of(flow, &place.tasks[place.at]);
    let to = to(&flow.gates);
    let from_here = |t: &&crate::workflow::Transition| t.from.iter().any(|f| f == at);
    let ways: Vec<_> = flow.transitions.iter().filter(from_here).collect();
    if at == to || ways.iter().any(|t| t.to == *to) {
        return Ok(());
    }
    let label = |id: &str| flows.state(id).map_or(id.to_owned(), |s| s.label.clone());
    let ways: Vec<_> = ways
        .iter()
        .map(|t| format!("{} ({})", t.id, t.label))
        .collect();
    refuse(
        Code::BadTransition,
        format!(
            "{} is {}, and no transition leads from there to {}. It is moved first, by one of {}.",
            place.name(),
            label(at),
            label(to),
            ways.join(", ")
        ),
    )
}

fn in_order(place: &Place, verb: &str) -> Result<()> {
    match place.open_before() {
        Some(open) => refuse(
            Code::TaskOrder,
            format!(
                "{} cannot be {verb}: {} is {}.",
                place.name(),
                text(open, "key"),
                words_of(text(open, "state"))
            ),
        ),
        None => Ok(()),
    }
}

fn words_of(state: &str) -> &str {
    if state == "review" {
        "in review"
    } else {
        state
    }
}

/// From the second return on, the PM writes the common cause before anybody begins again.
fn cause_is_known(tx: &Tx<'_>, place: &Place) -> Result<()> {
    let returns = returns_of(tx, place.id())?;
    if returns.len() < 2
        || !text(&returns[returns.len() - 1], "cause").is_empty()
        || waived(tx, place.id(), Code::CauseMissing)?
    {
        return Ok(());
    }
    let count = if returns.len() == 2 {
        "Second return".to_owned()
    } else {
        format!("{} returns", returns.len())
    };
    refuse(
        Code::CauseMissing,
        format!(
            "{count} of {}: the PM writes the common cause first (pm cause {} \"…\").",
            place.id(),
            place.id()
        ),
    )
}

/// The returns which sent work back to a task, oldest first.
pub(crate) fn returns_of(tx: &Tx<'_>, task: &str) -> Result<Vec<Fields>> {
    tx.query("SELECT * FROM review WHERE verdict = 'return' AND kind = 'task' AND coalesce(fault_task, item) = ?1 ORDER BY number", &[&task])
}

fn claims_are_free(tx: &Tx<'_>, place: &Place) -> Result<()> {
    let id = place.issue_id();
    let own = tx.query(
        "SELECT pattern FROM claim WHERE issue = ?1 ORDER BY pattern",
        &[&id],
    )?;
    if own.is_empty() && !waived(tx, id, Code::ClaimMissing)? {
        return refuse(
            Code::ClaimMissing,
            format!("{id} claims no path: pm set {id} claims=…"),
        );
    }
    if waived(tx, id, Code::ClaimOverlap)? {
        return Ok(());
    }
    let others = "SELECT c.issue, c.pattern FROM claim c JOIN item i ON i.id = c.issue WHERE i.state = 'doing' AND c.issue <> ?1 ORDER BY c.issue, c.pattern";
    for other in tx.query(others, &[&id])? {
        if own
            .iter()
            .any(|c| overlap(text(c, "pattern"), text(&other, "pattern")))
        {
            let issue = text(&other, "issue");
            let at_it = tx.query("SELECT a.user FROM assignment a JOIN item i ON i.id = a.task WHERE i.parent = ?1 AND a.until IS NULL AND a.duty = 'author' LIMIT 1", &[&issue])?;
            let by = at_it
                .first()
                .map(|a| format!(" ({})", text(a, "user")))
                .unwrap_or_default();
            return refuse(
                Code::ClaimOverlap,
                format!(
                    "{} is claimed by {issue}{by}. Wait for it, or exempt it: pm waive {id} claim_overlap --why \"…\".",
                    text(&other, "pattern")
                ),
            );
        }
    }
    Ok(())
}

/// A user whom the PM named.
pub(crate) fn named(
    tx: &Tx<'_>,
    place: &Place,
    duty: Duty,
    id: &str,
    role: Option<&str>,
) -> Result<Fields> {
    let user = the_agent(tx, id)?;
    let id = text(&user, "id");
    if user["active"] != json!(1) {
        return refuse(Code::UserRetired, format!("{id} is retired."));
    }
    if role.is_some_and(|r| r != text(&user, "role")) {
        return Err(bad(format!(
            "{id} is {}, not {}.",
            text(&user, "role"),
            role.unwrap_or_default()
        )));
    }
    fits(place, duty, text(&user, "role"))?;
    if let Some(work) = open_of_user(tx, id)?.first() {
        let state = the_item(tx, text(work, "task"))?;
        let since = tx.clock(work["since"].as_i64().unwrap_or(0))?;
        return refuse(
            Code::UserBusy,
            format!(
                "{id} has {} ({}, since {since}). Leave out --user, and a free one is taken.",
                text(work, "task"),
                words_of(text(&state, "state"))
            ),
        );
    }
    if let Some(refusal) = excluded(tx, place, duty, id)? {
        return Err(refusal);
    }
    Ok(user)
}

/// Why a user may not have this duty here: its own work, or a duty which the template keeps apart.
fn excluded(tx: &Tx<'_>, place: &Place, duty: Duty, user: &str) -> Result<Option<Refusal>> {
    if duty == Duty::Reviewer
        && had_duty(tx, place.id(), Duty::Author, user)?
        && !waived(tx, place.id(), Code::OwnWork)?
    {
        return Ok(Some(Refusal::new(
            Code::OwnWork,
            format!("{user} wrote {} and cannot review it.", place.id()),
        )));
    }
    if waived(tx, place.id(), Code::RoleConflict)? {
        return Ok(None);
    }
    let this = format!("{}:{}", place.key(), duty.name());
    for apart in place
        .template
        .apart
        .iter()
        .filter(|a| !(a.unless_small && place.small()))
    {
        let other = match &apart.duties {
            [a, b] if *a == this => b,
            [a, b] if *b == this => a,
            _ => continue,
        };
        let Some((key, had)) = other.split_once(':') else {
            continue;
        };
        let Some(task) = place.tasks.iter().find(|s| text(s, "key") == key) else {
            continue;
        };
        let had = if had == "author" {
            Duty::Author
        } else {
            Duty::Reviewer
        };
        if had_duty(tx, text(task, "id"), had, user)? {
            let did = if had == Duty::Author {
                "wrote"
            } else {
                "reviewed"
            };
            let needs = if duty == Duty::Author {
                "author"
            } else {
                "reviewer"
            };
            return Ok(Some(Refusal::new(
                Code::RoleConflict,
                format!(
                    "{user} {did} the {key} of {}; the {} needs another {needs}.",
                    place.issue_id(),
                    place.key()
                ),
            )));
        }
    }
    let in_issues = place.definition(place.at)?.apart_in_issues.of(duty);
    Ok(duty_in_issues(tx, place, in_issues, user)?.map(|found| {
        Refusal::new(
            Code::RoleConflict,
            format!(
                "{user} {found}; the {} needs another {}.",
                place.key(),
                duty.name()
            ),
        )
    }))
}

/// `wrote the code of T0001`, when the user had one of the duties in an issue of the delivery.
fn duty_in_issues(
    tx: &Tx<'_>,
    place: &Place,
    duties: &[String],
    user: &str,
) -> Result<Option<String>> {
    if duties.is_empty() {
        return Ok(None);
    }
    for issue in crate::delivery::issues(tx, place.issue_id())? {
        for (key, had) in duties.iter().filter_map(|d| d.split_once(':')) {
            let had = if had == "author" {
                Duty::Author
            } else {
                Duty::Reviewer
            };
            let task = tx.query("SELECT s.item FROM task s JOIN item i ON i.id = s.item WHERE i.parent = ?1 AND s.key = ?2", &[&issue, &key])?;
            if let Some(task) = task.first()
                && had_duty(tx, text(task, "item"), had, user)?
            {
                let did = if had == Duty::Author {
                    "wrote"
                } else {
                    "reviewed"
                };
                return Ok(Some(format!("{did} the {key} of {issue}")));
            }
        }
    }
    Ok(None)
}

fn warnings_in_issues(tx: &Tx<'_>, place: &Place, duty: Duty, user: &str) -> Result<Vec<String>> {
    let found = duty_in_issues(
        tx,
        place,
        place.definition(place.at)?.warn_in_issues.of(duty),
        user,
    )?;
    Ok(found
        .map(|f| {
            format!(
                "{user} {f}: better another {} for {}",
                duty.name(),
                place.name()
            )
        })
        .into_iter()
        .collect())
}

/// Did the user ever have this duty at the task? An assignment, a hand-over or a verdict.
pub(crate) fn had_duty(tx: &Tx<'_>, task: &str, duty: Duty, user: &str) -> Result<bool> {
    let sql = match duty {
        Duty::Author => {
            "SELECT 1 AS x FROM assignment WHERE task = ?1 AND user = ?2 AND duty = 'author' UNION ALL SELECT 1 FROM task WHERE item = ?1 AND submitted_by = ?2"
        }
        // The return of an earlier task by its later author is no review of it.
        Duty::Reviewer => {
            "SELECT 1 AS x FROM assignment WHERE task = ?1 AND user = ?2 AND duty = 'reviewer' UNION ALL SELECT 1 FROM review WHERE item = ?1 AND user = ?2 AND verdict = 'pass'"
        }
    };
    Ok(!tx.query(sql, &[&task, &user])?.is_empty())
}

/// A free user of the role: who worked at the task before, then at the issue, else the one free for longest; else a new one.
fn choose(tx: &Tx<'_>, place: &Place, duty: Duty, role: &str) -> Result<(Fields, &'static str)> {
    let sql = "SELECT u.*,
            EXISTS (SELECT 1 FROM assignment WHERE user = u.id AND task = ?2) AS at_task,
            EXISTS (SELECT 1 FROM assignment a JOIN item i ON i.id = a.task WHERE a.user = u.id AND i.parent = ?3) AS at_issue,
            coalesce((SELECT max(until) FROM assignment WHERE user = u.id), u.created) AS free_since
        FROM user u WHERE u.role = ?1 AND u.kind = 'agent' AND u.active = 1 AND NOT EXISTS (SELECT 1 FROM assignment WHERE user = u.id AND until IS NULL)
        ORDER BY free_since, u.rowid";
    let epics = crate::board::Epics::loaded(tx.connection())?;
    let epic = epics.id_of(place.issue_id()).map(|e| json!(e));
    let mut free = Vec::new();
    for user in tx.query(sql, &[&role, &place.id(), &place.issue_id()])? {
        let good: Vec<Value> = serde_json::from_str(text(&user, "good_at")).unwrap_or_default();
        let (order, why) = if user["at_task"] == json!(1) {
            (0, "worked at this task before")
        } else if user["at_issue"] == json!(1) {
            (1, "worked at this issue before")
        } else if epic.as_ref().is_some_and(|e| good.contains(e)) {
            (2, "is good at its 大目标")
        } else {
            (3, "free for the longest time")
        };
        free.push((order, why, user));
    }
    free.sort_by_key(|f| f.0);
    let mut kept_out = None;
    for (_, why, user) in free {
        match excluded(tx, place, duty, text(&user, "id"))? {
            None => return Ok((user, why)),
            Some(refusal) => kept_out = kept_out.or(Some(refusal)),
        }
    }
    let (busy, of) = (busy_with(tx, role)?, "Wait, or add one: pm person add");
    let mut words = vec![if busy.is_empty() {
        format!("No {role} is free")
    } else {
        format!("No {role} is free: {}", busy.join(", "))
    }];
    // One which is free and may not have it is a reason of its own.
    words.extend(kept_out.map(|r| r.message.trim_end_matches('.').to_owned()));
    refuse(
        Code::NobodyFree,
        format!(
            "{}. {of} <id> --name <name> --role {role} --why \"…\".",
            words.join("; ")
        ),
    )
}

/// `lin-zhou T1213-3 (in review, 20 min)`, of each member of a role who has something.
fn busy_with(tx: &Tx<'_>, role: &str) -> Result<Vec<String>> {
    let sql = "SELECT a.user, a.task, a.since, i.state FROM assignment a JOIN user u ON u.id = a.user JOIN item i ON i.id = a.task
        WHERE u.role = ?1 AND u.active = 1 AND a.until IS NULL ORDER BY a.since, a.user";
    let one = |r: &Fields| {
        let minutes = (tx.now - r["since"].as_i64().unwrap_or(tx.now)) / 60;
        let long = if minutes < 120 {
            format!("{minutes} min")
        } else {
            format!("{} h", minutes / 60)
        };
        let state = words_of(text(r, "state"));
        format!("{} {} ({state}, {long})", text(r, "user"), text(r, "task"))
    };
    Ok(tx.query(sql, &[&role])?.iter().map(one).collect())
}

/// Is nobody there who could be sent to this task now? Then the role for which it waits.
pub(crate) fn waits_for_a_member(
    tx: &Tx<'_>,
    roles: &Roles,
    task: &str,
    duty: Duty,
) -> Result<Option<String>> {
    let place = Place::of(tx, task)?;
    let own = place.definition(place.at)?.roles(duty);
    let sent: Vec<_> = own.iter().filter(|r| !roles.many(r)).collect();
    for role in &sent {
        match choose(tx, &place, duty, role) {
            Err(r) if r.error == Code::NobodyFree => {}
            Err(r) => return Err(r),
            Ok(_) => return Ok(None),
        }
    }
    let label = |r: &&String| roles.role.get(*r).map_or((*r).clone(), |r| r.label.clone());
    let labels: Vec<_> = sent.iter().map(label).collect();
    Ok((!labels.is_empty()).then(|| labels.join("、")))
}

pub(crate) fn withdraw(
    tx: &mut Tx<'_>,
    roles: &Roles,
    task: &str,
    user: Option<&str>,
    why: Option<&str>,
) -> Result<Done> {
    let place = Place::of(tx, task)?;
    let open = tx.query(
        "SELECT * FROM assignment WHERE task = ?1 AND until IS NULL ORDER BY duty",
        &[&task],
    )?;
    if let (None, [a, b, ..]) = (user, open.as_slice()) {
        let who = |a: &Fields| format!("{} ({})", text(a, "user"), text(a, "duty"));
        return Err(bad(format!(
            "{} has {} and {}: name the one to withdraw.",
            place.name(),
            who(a),
            who(b)
        )));
    }
    let found = match user {
        Some(user) => open.iter().find(|a| text(a, "user") == user),
        None => open.first(),
    };
    let Some(found) = found else {
        return Err(match user {
            Some(user) => not_assigned(tx, user, task)?,
            None => Refusal::new(Code::NotAssigned, format!("Nobody has {}.", place.name())),
        });
    };
    release(tx, roles, found, why.unwrap_or("withdrawn"), false)?;
    let mut done = Done {
        reason: why.map(Into::into),
        ..of_item(task, None)
    };
    done.more.insert("user".into(), found["user"].clone());
    Ok(done)
}

// Tasks

fn bad_task(place: &Place, wanted: &str) -> Refusal {
    Refusal::new(
        Code::BadTransition,
        format!("{} is {}: {wanted}.", place.name(), words_of(place.state())),
    )
}

/// A task is worked at only while its issue is in work.
fn issue_is_doing(place: &Place) -> Result<()> {
    if place.in_work() {
        return Ok(());
    }
    refuse(
        Code::BadTransition,
        format!(
            "{} is {}: ask the PM.",
            place.issue_id(),
            text(&place.issue, "state")
        ),
    )
}

pub(crate) fn start(tx: &mut Tx<'_>, who: &Actor, task: &str) -> Result<Done> {
    let place = Place::of(tx, task)?;
    let duty = mine(tx, who, task)?;
    issue_is_doing(&place)?;
    if duty["duty"] == json!("author") {
        match place.state() {
            "todo" | "returned" | "blocked" => {
                in_order(&place, "begun")?;
                crate::delivery::may_test(tx, &place)?;
                cause_is_known(tx, &place)?;
                tx.set_item(task, json!({ "state": "doing" }))?;
            }
            "doing" => {}
            _ => return Err(bad_task(&place, "it waits for its review")),
        }
    }
    if tx
        .query(
            "SELECT 1 AS x FROM session WHERE user = ?1 AND task = ?2 AND \"to\" IS NULL",
            &[&who.user, &task],
        )?
        .is_empty()
    {
        end_session(tx, &who.user, true)?;
        begin_session(tx, who, task)?;
    }
    Ok(of_item(task, None))
}

pub(crate) fn stop(tx: &mut Tx<'_>, who: &Actor, task: &str) -> Result<Done> {
    the_item(tx, task)?;
    mine(tx, who, task)?;
    end_session(tx, &who.user, false)?;
    Ok(of_item(task, None))
}

pub(crate) fn block(tx: &mut Tx<'_>, who: &Actor, task: &str, why: &str) -> Result<Done> {
    let place = Place::of(tx, task)?;
    let duty = mine(tx, who, task)?;
    reason(why)?;
    if duty["duty"] != json!("author") || !matches!(place.state(), "doing" | "returned") {
        return Err(bad_task(
            &place,
            "only its author blocks it, from doing or returned",
        ));
    }
    end_session(tx, &who.user, false)?;
    tx.set_item(task, json!({ "state": "blocked" }))?;
    entry(tx, who, task, "log", &format!("Blocked: {why}"))?;
    Ok(Done {
        reason: Some(why.into()),
        ..of_item(task, None)
    })
}

/// Sets every task after `at` to `todo`; whoever has one is free. What was left out stays so.
pub(crate) fn open_after(
    tx: &mut Tx<'_>,
    roles: &Roles,
    place: &Place,
    at: usize,
) -> Result<Vec<Value>> {
    let mut opened = Vec::new();
    let key = text(&place.tasks[at], "key");
    let later = place.tasks[at + 1..]
        .iter()
        .filter(|t| place.template.builds_on(text(t, "key"), key));
    for task in later {
        let id = text(task, "id");
        release_all(tx, roles, id, "an earlier task was opened again")?;
        if !matches!(text(task, "state"), "todo" | "skipped") {
            tx.set_item(id, json!({ "state": "todo" }))?;
            opened.push(json!(id));
        }
    }
    Ok(opened)
}

pub(crate) fn submit(
    tx: &mut Tx<'_>,
    roles: &Roles,
    who: &Actor,
    task: &str,
    submit: &Submit,
    logs: &[NewFile],
    scope: Option<Scope>,
) -> Result<Done> {
    let place = Place::of(tx, task)?;
    let author = match (&submit.for_user, scope) {
        (Some(user), Some(Scope::Ended)) => {
            let author = Actor {
                user: user.clone(),
                run: None,
            };
            mine(tx, &author, task)?;
            if !agent_has_ended(tx, user)? {
                return refuse(
                    Code::NotAllowed,
                    format!(
                        "{user} has not ended, as far as is known: it submits {} itself.",
                        place.name()
                    ),
                );
            }
            author
        }
        // The PM has tasks of its own: the report of a sprint.
        (None, Some(Scope::Ended)) if mine(tx, who, task).is_ok() => who.clone(),
        (None, Some(Scope::Ended)) => {
            return Err(bad("Name the user whose agent has ended: --for <user>."));
        }
        (Some(_), _) => {
            return refuse(
                Code::NotAllowed,
                format!("{} submits only its own task.", who.user),
            );
        }
        // The human is bound to no task: it hands over what its author has.
        (None, Some(Scope::All)) => {
            let author = open_assignment(tx, task, Duty::Author)?;
            Actor {
                user: author.map_or(who.user.clone(), |a| text(&a, "user").to_owned()),
                run: None,
            }
        }
        (None, _) => who.clone(),
    };
    if mine(tx, &author, task)?["duty"] != json!("author") {
        return Err(not_assigned(tx, &author.user, task)?);
    }
    not_empty("what", &submit.what)?;
    issue_is_doing(&place)?;
    in_order(&place, "submitted")?;
    if place.state() != "doing" {
        return Err(bad_task(&place, "it is submitted from doing (pm start)"));
    }
    way_there(tx, &place, |g| &g.submit)?;
    let definition = place.definition(place.at)?;
    if definition.needs_issues_passed {
        crate::delivery::all_through(tx, place.issue_id())?;
    }
    if place.is("delivery") {
        crate::delivery::confirm(tx, place.issue_id(), &definition.confirm, &submit.confirm)?;
    }
    let parsed = crate::surface::check(tx, task)?;
    end_session(tx, &author.user, submit.for_user.is_some())?;
    let reviewed = !place.definition(place.at)?.reviewer.is_empty();
    tx.set_item(
        task,
        json!({ "state": if reviewed { "review" } else { "done" }, "submitted_by": author.user }),
    )?;
    let notices =
        crate::surface::record(tx, task, &parsed, &author.user, &submit.commits, reviewed)?;
    open_after(tx, roles, &place, place.at)?;
    crate::delivery::issue_changed(tx, roles, &place)?;
    for commit in &submit.commits {
        not_empty("commit", commit)?;
        let key = json!({ "item": task, "kind": "commit", "target": commit });
        if tx.row("link", key.clone())?.is_none() {
            tx.insert("link", key)?;
        }
    }
    let round = place.tasks[place.at]["round"].clone();
    let counted = crate::files::count(tx, &author, task, &round, logs)?;
    entry(
        tx,
        &author,
        task,
        "log",
        &format!("Submitted: {}", submit.what),
    )?;
    if !reviewed {
        release_all(tx, roles, task, "the task is done")?;
    }
    let mut done = of_item(task, None);
    done.for_user = submit.for_user.clone();
    done.more.insert(
        "state".into(),
        json!(if reviewed { "review" } else { "done" }),
    );
    done.more.insert("round".into(), round);
    done.more.insert("files".into(), json!(counted));
    done.more.insert("notices".into(), json!(notices));
    Ok(done)
}

/// Checks that a verdict may be given on the task now, and by this user.
pub(crate) fn may_judge(tx: &Tx<'_>, roles: &Roles, user: &Fields, place: &Place) -> Result<()> {
    let id = text(user, "id");
    if roles.scope(set_of(roles, user), Permission::Verdict) != Some(Scope::All) {
        let has = tx.query("SELECT 1 AS x FROM assignment WHERE user = ?1 AND task = ?2 AND duty = 'reviewer' AND until IS NULL", &[&id, &place.id()])?;
        if has.is_empty() {
            return Err(not_assigned(tx, id, place.id())?);
        }
    }
    issue_is_doing(place)?;
    // A task without an author is there to be judged as soon as it is its turn.
    if place.definition(place.at)?.author.is_empty() && matches!(place.state(), "todo" | "returned")
    {
        in_order(place, "judged")?;
    } else if place.state() != "review" {
        return refuse(
            Code::SubmitFirst,
            format!(
                "{} was not submitted (it is {}).",
                place.name(),
                place.state()
            ),
        );
    }
    if text(&place.tasks[place.at], "submitted_by") == id && !waived(tx, place.id(), Code::OwnWork)?
    {
        return refuse(
            Code::OwnWork,
            format!("{id} wrote {} and cannot review it.", place.id()),
        );
    }
    Ok(())
}

pub(crate) fn add_review(
    tx: &mut Tx<'_>,
    task: &Fields,
    who: &Actor,
    verdict: &str,
    words: &str,
    fault: Option<&str>,
) -> Result<()> {
    let number = tx.next_number("review")?;
    tx.insert("review", json!({ "number": number, "item": task["id"], "round": task["round"], "user": who.user, "verdict": verdict, "text": words, "fault_task": fault, "at": tx.now }))
}

pub(crate) fn pass(
    tx: &mut Tx<'_>,
    roles: &Roles,
    user: &Fields,
    who: &Actor,
    task: &str,
    what: &str,
) -> Result<Done> {
    let place = Place::of(tx, task)?;
    may_judge(tx, roles, user, &place)?;
    not_empty("what", what)?;
    add_review(tx, &place.tasks[place.at], who, "pass", what, None)?;
    let accepted = crate::surface::accept(tx, task, tx.now)?;
    tx.set_item(task, json!({ "state": "done" }))?;
    release_all(tx, roles, task, "passed")?;
    let mut done = of_item(task, None);
    done.more
        .insert("round".into(), place.tasks[place.at]["round"].clone());
    done.more.insert("notices".into(), json!(accepted));
    Ok(done)
}

/// A return of the task under review, or of a passed one by whoever has a later task.
pub(crate) fn give_back(
    tx: &mut Tx<'_>,
    roles: &Roles,
    user: &Fields,
    who: &Actor,
    task: &str,
    points: &str,
    fault: Option<&str>,
) -> Result<Done> {
    let place = Place::of(tx, task)?;
    if !place.definition(place.at)?.fault_in_issues.is_empty() && place.state() == "review" {
        may_judge(tx, roles, user, &place)?;
        return give_back_issues(tx, roles, who, &place, points, fault.unwrap_or_default());
    }
    let fault_at = match fault {
        None => None,
        Some(name) => Some(
            place
                .tasks
                .iter()
                .position(|s| text(s, "key") == name || text(s, "id") == name)
                .ok_or_else(|| {
                    let keys: Vec<_> = place.tasks.iter().map(|s| text(s, "key")).collect();
                    bad(format!(
                        "{} has no task {name}. Its tasks: {}.",
                        place.issue_id(),
                        keys.join(", ")
                    ))
                })?,
        ),
    };
    let set = set_of(roles, user);
    let (verdict, earlier) = (
        roles.scope(set, Permission::Verdict),
        roles.scope(set, Permission::ReturnEarlier),
    );
    let duty = tx
        .query(
            "SELECT duty FROM assignment WHERE user = ?1 AND task = ?2 AND until IS NULL",
            &[&who.user, &task],
        )?
        .pop();
    let duty = duty.as_ref().map(|d| text(d, "duty")).unwrap_or_default();
    let open_verdict = place.state() == "review" || place.definition(place.at)?.author.is_empty();

    // Whose return is it?
    if verdict.is_some() && open_verdict && duty != "author" {
        may_judge(tx, roles, user, &place)?;
        let may = place.definition(place.at)?;
        if may.fault_required && fault.is_none() {
            let choice: Vec<_> = may.fault.iter().map(|f| format!("--fault {f}")).collect();
            return refuse(
                Code::FaultMissing,
                format!("Name where the fault is: {}.", choice.join(" or ")),
            );
        }
        // Those which the template names, or else the task itself; and every earlier one which may be opened again.
        let goes_to = |at: usize| {
            let named = if may.fault.is_empty() {
                at == place.at
            } else {
                may.fault.iter().any(|f| f == text(&place.tasks[at], "key"))
            };
            Ok::<_, Refusal>(named || (at < place.at && place.definition(at)?.reopen))
        };
        if let Some(at) = fault_at
            && !goes_to(at)?
        {
            let mut choice = Vec::new();
            for (at, task) in place.tasks[..=place.at].iter().enumerate() {
                if goes_to(at)? {
                    choice.push(text(task, "key"));
                }
            }
            return Err(bad(format!(
                "A return of {} goes to: {}.",
                place.name(),
                choice.join(", ")
            )));
        }
        return finish_return(
            tx,
            roles,
            who,
            &place,
            place.at,
            fault_at.unwrap_or(place.at),
            points,
        );
    }
    match earlier {
        None if verdict.is_none() => return Err(not_allowed(user, Permission::Verdict)),
        None => {
            return refuse(
                Code::SubmitFirst,
                format!(
                    "{} was not submitted (it is {}).",
                    place.name(),
                    place.state()
                ),
            );
        }
        Some(Scope::All) => {
            // The human returns any task which was passed.
            let at = fault_at.unwrap_or(place.at);
            if text(&place.tasks[at], "state") != "done" {
                return refuse(
                    Code::SubmitFirst,
                    format!(
                        "{} {} has not passed (it is {}).",
                        text(&place.tasks[at], "id"),
                        text(&place.tasks[at], "key"),
                        text(&place.tasks[at], "state")
                    ),
                );
            }
            return finish_return(tx, roles, who, &place, at, at, points);
        }
        Some(_) => {}
    }
    if duty.is_empty() {
        return Err(not_assigned(tx, &who.user, task)?);
    }
    let Some(at) = fault_at.filter(|at| *at < place.at) else {
        return if duty == "author" {
            refuse(
                Code::FaultMissing,
                format!(
                    "{} is the own task: name the earlier one which is wrong (--fault design).",
                    place.name()
                ),
            )
        } else {
            refuse(
                Code::SubmitFirst,
                format!(
                    "{} was not submitted (it is {}).",
                    place.name(),
                    place.state()
                ),
            )
        };
    };
    if !place.definition(at)?.reopen {
        return Err(bad(format!(
            "{} is not opened again from a later task: ask the PM.",
            text(&place.tasks[at], "key")
        )));
    }
    if text(&place.tasks[at], "state") != "done" {
        return refuse(
            Code::SubmitFirst,
            format!(
                "{} {} has not passed (it is {}).",
                text(&place.tasks[at], "id"),
                text(&place.tasks[at], "key"),
                text(&place.tasks[at], "state")
            ),
        );
    }
    issue_is_doing(&place)?;
    // Found from this task, but it is a return of the earlier one.
    finish_return(tx, roles, who, &place, place.at, at, points)
}

/// The return of an integration test: `T0001:code T0002:design join` names where each fault is.
fn give_back_issues(
    tx: &mut Tx<'_>,
    roles: &Roles,
    who: &Actor,
    place: &Place,
    points: &str,
    faults: &str,
) -> Result<Done> {
    let keys = &place.definition(place.at)?.fault_in_issues;
    let issues = crate::delivery::issues(tx, place.issue_id())?;
    let mut places = Vec::new();
    for fault in faults.split_whitespace().filter(|f| *f != "join") {
        let known = fault.split_once(':').filter(|(issue, key)| {
            issues.iter().any(|t| t == issue) && keys.iter().any(|k| k == key)
        });
        let Some((issue, key)) = known else {
            return Err(bad(format!(
                "{fault} is no fault: name issues of {} with {}, or join.",
                place.issue_id(),
                keys.join(" or ")
            )));
        };
        let of = Place::of_owner(tx, issue)?;
        let at = of
            .tasks
            .iter()
            .position(|s| text(s, "key") == key)
            .ok_or_else(|| bad(format!("{issue} has no task {key}.")))?;
        places.push((of, at));
    }
    if faults.trim().is_empty() {
        return refuse(
            Code::FaultMissing,
            format!(
                "Name where each fault is: --fault \"T0001:{} … join\".",
                keys.join(" T0002:")
            ),
        );
    }
    // First the test itself, so that the returns of the issues find it returned and leave its author at it.
    let mut done = finish_return(tx, roles, who, place, place.at, place.at, points)?;
    let number = tx.next_number("review")? - 1;
    tx.update(
        "review",
        json!({ "number": number }),
        json!({ "fault": faults.split_whitespace().collect::<Vec<_>>().join(" ") }),
    )?;
    let mut reopened = done.more["reopened"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    for (of, at) in &places {
        let words = format!("integration test of {}: {points}", place.issue_id());
        let one = finish_return(tx, roles, who, of, *at, *at, &words)?;
        reopened.extend(
            one.more["reopened"]
                .as_array()
                .into_iter()
                .flatten()
                .cloned(),
        );
    }
    done.more.insert("reopened".into(), json!(reopened));
    Ok(done)
}

/// `from`: the task at which the fault was found; `at`: the one which is at fault.
pub(crate) fn finish_return(
    tx: &mut Tx<'_>,
    roles: &Roles,
    who: &Actor,
    place: &Place,
    from: usize,
    at: usize,
    points: &str,
) -> Result<Done> {
    if points.trim().is_empty() {
        return refuse(
            Code::CauseMissing,
            format!(
                "Say what is wrong with {}: a return has its points.",
                place.name()
            ),
        );
    }
    let (from_task, fault) = (&place.tasks[from], &place.tasks[at]);
    let fault_id = text(fault, "id").to_owned();
    // A return of a task in review counts at that task, one from the desk of a later author only at the task at fault.
    let judged = from == at
        || matches!(text(from_task, "state"), "review")
        || place.definition(from)?.author.is_empty();
    add_review(
        tx,
        if judged { from_task } else { fault },
        who,
        "return",
        points,
        (from != at).then_some(&fault_id),
    )?;

    // Whoever wrote the task at fault and still sits at the later one goes on with it at once.
    let last_author = text(fault, "submitted_by").to_owned();
    let moves = match open_assignment(tx, text(from_task, "id"), Duty::Author)? {
        Some(author)
            if from != at && !last_author.is_empty() && text(&author, "user") == last_author =>
        {
            Some(author)
        }
        _ => None,
    };
    if let Some(author) = &moves {
        end_session(tx, &last_author, false)?;
        tx.update(
            "assignment",
            json!({ "number": author["number"] }),
            json!({ "until": tx.now, "end_reason": format!("goes on with {fault_id}") }),
        )?;
    }
    let mut reopened = vec![json!(fault_id)];
    reopened.extend(open_after(tx, roles, place, at)?);
    if let Some(reviewer) = open_assignment(tx, &fault_id, Duty::Reviewer)? {
        release(tx, roles, &reviewer, "returned", true)?;
    }
    if moves.is_some() {
        let number = tx.next_number("assignment")?;
        tx.insert("assignment", json!({ "number": number, "user": last_author, "task": fault_id, "duty": "author", "since": tx.now }))?;
    }
    let next = |task: &Fields| task["round"].as_i64().unwrap_or(1) + 1;
    tx.set_item(
        &fault_id,
        json!({ "state": "returned", "round": next(fault) }),
    )?;
    if from != at && judged {
        tx.set_item(text(from_task, "id"), json!({ "round": next(from_task) }))?;
    }
    back_to_work(tx, roles, place)?;
    let mut done = Done {
        reason: Some(points.into()),
        ..of_item(text(from_task, "id"), None)
    };
    done.more.insert(
        "round".into(),
        json!(if judged { next(from_task) } else { next(fault) }),
    );
    done.more.insert("reopened".into(), json!(reopened));
    done.more.insert(
        "goes_on".into(),
        match open_assignment(tx, &fault_id, Duty::Author)? {
            Some(author) => author["user"].clone(),
            None => Value::Null,
        },
    );
    Ok(done)
}

pub(crate) fn skip(
    tx: &mut Tx<'_>,
    roles: &Roles,
    user: &Fields,
    task: &str,
    why: &str,
) -> Result<Done> {
    let place = Place::of(tx, task)?;
    reason(why)?;
    if place.is_push() {
        return Err(crate::delivery::by_the_push(&place));
    }
    // A review or a test is not left out by the one who waits for it: the PM leaves out what the template names for a small
    // issue, and nothing of a delivery.
    if user["kind"] != json!("human") {
        if !(place.is("issue") && place.definition(place.at)?.skip_if_small && place.small()) {
            return refuse(
                Code::NotAllowed,
                format!(
                    "{} may not leave out {}: only the study of a small issue (pm set {} small=true), as the template says. The human may leave out any task.",
                    text(user, "id"),
                    place.name(),
                    place.issue_id()
                ),
            );
        }
        if place.state() != "todo" {
            return Err(bad_task(
                &place,
                "only a task in todo is left out; the human may leave out one which was begun",
            ));
        }
    } else if OVER.contains(&place.state()) {
        return Err(bad_task(&place, "it is over"));
    }
    release_all(tx, roles, task, "the task is left out")?;
    tx.set_item(task, json!({ "state": "skipped", "skipped_reason": why }))?;
    Ok(Done {
        reason: Some(why.into()),
        ..of_item(task, None)
    })
}

/// The way back of the PM, from work, `merge-queue` or `done`: a passed task is open again. It is no verdict and no return;
/// what was passed stays in the reviews.
pub(crate) fn reopen(
    tx: &mut Tx<'_>,
    roles: &Roles,
    who: &Actor,
    task: &str,
    why: &str,
) -> Result<Done> {
    let place = Place::of(tx, task)?;
    reason(why)?;
    if place.state() != "done" {
        return Err(bad_task(
            &place,
            "only a task which has passed is opened again",
        ));
    }
    let state = text(&place.issue, "state").to_owned();
    if !(place.in_work() || place.is("issue") && matches!(state.as_str(), "merge-queue" | "done")) {
        return refuse(
            Code::BadTransition,
            format!("{} is {state}: put it into work first.", place.issue_id()),
        );
    }
    let mut reopened = vec![json!(task)];
    reopened.extend(open_after(tx, roles, &place, place.at)?);
    let round = place.tasks[place.at]["round"].as_i64().unwrap_or(1) + 1;
    tx.set_item(task, json!({ "state": "returned", "round": round }))?;
    entry(tx, who, task, "log", &format!("Opened again: {why}"))?;
    let delivery = back_to_work(tx, roles, &place)?;
    let mut done = Done {
        reason: Some(why.into()),
        ..of_item(task, None)
    };
    done.more = fields(json!({ "round": round, "reopened": reopened, "delivery": delivery }));
    Ok(done)
}

/// A task of an issue was opened again: the issue is in work, what was joined is not what comes now, and the delivery which
/// holds the issue has to be tested again. Gives that delivery.
pub(crate) fn back_to_work(
    tx: &mut Tx<'_>,
    roles: &Roles,
    place: &Place,
) -> Result<Option<String>> {
    if !place.is("issue") {
        return Ok(None);
    }
    let mut new = fields(json!({ "joined_commit": null }));
    let state = text(&place.issue, "state");
    if matches!(state, "merge-queue" | "done") {
        new.insert("state".into(), json!("doing"));
        new.insert("finished".into(), Value::Null);
    }
    if state == "done" {
        new.insert("delivery".into(), Value::Null); // it was delivered; the next time it is another one
    }
    // It is work again: no more in the sprint which is over, where it was done.
    let has = text(&place.issue, "sprint");
    if !has.is_empty() && crate::sprint::running(tx)?.as_deref() != Some(has) {
        new.insert("sprint".into(), Value::Null);
    }
    tx.set_item(place.issue_id(), new.into())?;
    if state == "done" {
        crate::sprint::opened_again(tx, place.issue_id())?;
    }
    crate::delivery::issue_changed(tx, roles, place)
}

pub(crate) fn cause(tx: &mut Tx<'_>, task: &str, words: &str) -> Result<Done> {
    let place = Place::of(tx, task)?;
    not_empty("text", words)?;
    let Some(last) = returns_of(tx, task)?.pop() else {
        return Err(bad(format!("{} was not returned.", place.name())));
    };
    tx.update(
        "review",
        json!({ "number": last["number"] }),
        json!({ "cause": words }),
    )?;
    Ok(of_item(task, None))
}

pub(crate) fn waive(
    tx: &mut Tx<'_>,
    who: &Actor,
    item: &str,
    rule: Code,
    why: &str,
) -> Result<Done> {
    the_item(tx, item)?;
    reason(why)?;
    const WAIVABLE: [Code; 8] = [
        Code::DependsOpen,
        Code::EstimateMissing,
        Code::ClaimMissing,
        Code::ClaimOverlap,
        Code::RoleConflict,
        Code::OwnWork,
        Code::CauseMissing,
        Code::CheckFailed,
    ];
    if !WAIVABLE.contains(&rule) {
        let known: Vec<_> = WAIVABLE.iter().map(|c| c.name()).collect();
        return Err(bad(format!(
            "Nobody is exempted from {}. These can be: {}.",
            rule.name(),
            known.join(", ")
        )));
    }
    let number = tx.next_number("waiver")?;
    tx.insert("waiver", json!({ "number": number, "item": item, "rule": rule.name(), "reason": why, "user": who.user, "at": tx.now }))?;
    Ok(Done {
        reason: Some(why.into()),
        ..of_item(item, None)
    })
}

// Issues

/// Tasks and children which are not finished: `T1251 (doing)`.
pub(crate) fn open_parts(tx: &Tx<'_>, id: &str) -> Result<Vec<String>> {
    let sql = "SELECT id, state FROM item WHERE state NOT IN ('done', 'skipped', 'dropped', 'unrecorded')
        AND (parent = ?1 OR (kind = 'issue' AND parent IN (SELECT id FROM item WHERE parent = ?1 AND kind = 'task'))) ORDER BY length(id), id";
    Ok(tx
        .query(sql, &[&id])?
        .iter()
        .map(|p| format!("{} ({})", text(p, "id"), text(p, "state")))
        .collect())
}

pub(crate) fn set_state(
    tx: &mut Tx<'_>,
    roles: &Roles,
    who: &Actor,
    id: &str,
    to: IssueState,
    why: Option<&str>,
    until: Option<&str>,
) -> Result<Done> {
    if let Some(on) = until {
        if to != IssueState::Blocked {
            return Err(bad("--until says what a blocked issue waits for."));
        }
        add_depend(tx, &who.user, id, on, DependKind::Finish)?;
    }
    let place = Place::of_issue(tx, id)?;
    let from = IssueState::ALL
        .iter()
        .find(|s| s.name() == text(&place.issue, "state"))
        .copied()
        .ok_or_else(|| internal("unknown state"))?;
    use IssueState as S;
    let direct = place.template.finish == Finish::Direct;
    let next: &[IssueState] = match from {
        S::Todo => &[S::Doing, S::Dropped],
        S::Doing if direct => &[S::Blocked, S::Done, S::Dropped],
        S::Doing => &[S::Blocked, S::MergeQueue, S::Dropped],
        S::Blocked => &[S::Doing, S::Todo, S::Dropped],
        S::MergeQueue => &[S::Blocked, S::Dropped],
        S::Done => &[S::Todo],
        S::Dropped => &[],
    };
    if from == to {
        return Ok(of_item(id, place.issue["version"].as_i64()));
    }
    if !next.contains(&to) {
        let how = match next {
            [] => "nothing follows".to_owned(),
            _ => format!(
                "from there only {}",
                next.iter()
                    .map(|s| s.name())
                    .collect::<Vec<_>>()
                    .join(" or ")
            ),
        };
        let push = if to == S::Done && !direct {
            " It is done by the push of its delivery."
        } else {
            ""
        };
        return refuse(
            Code::BadTransition,
            format!("{id} is {}: {how}.{push}", from.name()),
        );
    }
    if matches!(to, S::Blocked | S::Dropped) || from == S::Done {
        reason(why.unwrap_or_default())?;
    }
    if matches!(to, S::MergeQueue | S::Done) {
        let open = open_parts(tx, id)?;
        if !open.is_empty() {
            return refuse(
                Code::OpenParts,
                format!("{id} has open parts: {}.", open.join(", ")),
            );
        }
    }
    if matches!(to, S::Blocked | S::Dropped) {
        for task in &place.tasks {
            release_all(
                tx,
                roles,
                text(task, "id"),
                if to == S::Blocked {
                    "the issue is blocked"
                } else {
                    "the issue is dropped"
                },
            )?;
        }
    }
    let mut new = fields(json!({ "state": to.name() }));
    if to == S::Doing && place.issue["started"].is_null() {
        new.insert("started".into(), json!(tx.now));
    }
    if matches!(to, S::Done | S::Dropped) {
        new.insert("finished".into(), json!(tx.now));
    } else if from == S::Done {
        new.insert("finished".into(), Value::Null);
    }
    tx.set_item(id, new.into())?;
    if to == S::Dropped {
        crate::surface::settle_issue(tx, id)?;
    }
    // A flag which the switch made of the old state ends with it.
    if from == S::Blocked {
        let flag = crate::change::the_flag(tx)?.id;
        crate::change::end_flag(tx, id, &flag, why.unwrap_or_default())?;
    }
    // The reason stands in the log too, as it does in the ledger.
    if let Some(why) = why.filter(|w| !w.trim().is_empty()) {
        entry(tx, who, id, "log", &format!("{}: {why}", to.name()))?;
    }
    if matches!(to, S::Done | S::Dropped) {
        crate::sprint::finished(tx, id, if to == S::Done { "done" } else { "dropped" }, None)?;
    } else if from == S::Done {
        crate::sprint::opened_again(tx, id)?;
    }
    let mut delivery = None;
    if from == S::MergeQueue && to == S::Blocked {
        delivery = crate::delivery::issue_changed(tx, roles, &place)?;
    }
    if from == S::Done {
        tx.set_item(id, json!({ "delivery": null, "joined_commit": null }))?;
    }
    if to == S::Dropped {
        crate::delivery::dropped(tx, roles, id, why.unwrap_or_default())?;
    }
    let version = the_item(tx, id)?["version"].as_i64();
    let mut done = Done {
        reason: why.map(Into::into),
        ..of_item(id, version)
    };
    if let Some(delivery) = delivery {
        done.more.insert("delivery".into(), json!(delivery));
    }
    Ok(done)
}

/// What an item waits for: its dependencies, and its parts, without which it cannot be closed.
fn waits_for(tx: &Tx<'_>, item: &str) -> Result<Vec<String>> {
    let sql = "SELECT \"to\" AS id FROM issue_link WHERE \"from\" = ?1 AND kind IN ('waits_for', 'after') AND until IS NULL UNION SELECT id FROM item WHERE parent = ?1";
    Ok(tx
        .query(sql, &[&item])?
        .iter()
        .map(|r| text(r, "id").to_owned())
        .collect())
}

/// Refuses that `item` should wait for `on` when `on` waits for it already.
pub(crate) fn no_circle(tx: &Tx<'_>, item: &str, on: &str) -> Result<()> {
    let (mut from, mut queue): (HashMap<String, String>, _) =
        (HashMap::new(), VecDeque::from([on.to_owned()]));
    let mut seen = HashSet::from([on.to_owned()]);
    while let Some(at) = queue.pop_front() {
        if at == item {
            let (mut way, mut back) = (vec![item.to_owned()], at);
            while let Some(before) = from.get(&back) {
                way.push(before.clone());
                back = before.clone();
            }
            way.push(item.to_owned());
            way.reverse();
            return refuse(
                Code::DependsCircle,
                format!("{} is a circle.", way.join(" -> ")),
            );
        }
        for next in waits_for(tx, &at)? {
            if seen.insert(next.clone()) {
                from.insert(next.clone(), at.clone());
                queue.push_back(next);
            }
        }
    }
    Ok(())
}

fn link_of(kind: DependKind) -> &'static str {
    match kind {
        DependKind::Finish => "waits_for",
        DependKind::Order => "after",
    }
}

/// The open links by which one waits for the other or comes after it.
fn waits_on(tx: &Tx<'_>, item: &str, on: &str) -> Result<Vec<String>> {
    let sql = "SELECT kind FROM issue_link WHERE \"from\" = ?1 AND \"to\" = ?2 AND kind IN ('waits_for', 'after') AND until IS NULL";
    let rows = tx.query(sql, &[&item, &on])?;
    Ok(rows.iter().map(|r| text(r, "kind").to_owned()).collect())
}

/// Makes a link, or opens the one again which was there.
pub(crate) fn link(tx: &mut Tx<'_>, by: &str, from: &str, to: &str, kind: &str) -> Result<()> {
    let key = json!({ "from": from, "to": to, "kind": kind });
    let mut row = fields(
        json!({ "planned": 0, "since": tx.now, "until": null, "reason": null, "by": by, "red": null, "cause": null, "repeat": null }),
    );
    if tx.row("issue_link", key.clone())?.is_some() {
        tx.update("issue_link", key, row.into())?;
    } else {
        row.extend(fields(key));
        tx.insert("issue_link", row.into())?;
    }
    Ok(())
}

/// Ends a link; it stays, and `why` says why.
pub(crate) fn unlink(tx: &mut Tx<'_>, from: &str, to: &str, kind: &str, why: Value) -> Result<()> {
    let mut row = fields(json!({ "until": tx.now }));
    row.extend(fields(why));
    let key = json!({ "from": from, "to": to, "kind": kind });
    tx.update("issue_link", key, row.into())?;
    Ok(())
}

pub(crate) fn add_depend(
    tx: &mut Tx<'_>,
    by: &str,
    item: &str,
    on: &str,
    kind: DependKind,
) -> Result<Done> {
    the_item(tx, item)?;
    the_item(tx, on)?;
    let (kind, have) = (link_of(kind), waits_on(tx, item, on)?);
    if have.is_empty() {
        no_circle(tx, item, on)?;
    }
    for other in have.iter().filter(|k| *k != kind) {
        unlink(tx, item, on, other, json!({ "reason": kind }))?;
    }
    if !have.iter().any(|k| k == kind) {
        link(tx, by, item, on, kind)?;
    }
    Ok(of_item(item, None))
}

pub(crate) fn remove_depend(tx: &mut Tx<'_>, item: &str, on: &str) -> Result<Done> {
    let have = waits_on(tx, item, on)?;
    if have.is_empty() {
        return refuse(Code::NotFound, format!("{item} does not wait for {on}."));
    }
    for kind in have {
        unlink(tx, item, on, &kind, json!({ "reason": "taken away" }))?;
    }
    Ok(of_item(item, None))
}

pub(crate) fn add_claim(tx: &mut Tx<'_>, item: &str, pattern: &str) -> Result<Done> {
    if the_item(tx, item)?["kind"] != json!("issue") {
        return Err(bad(format!("{item} is no issue: an issue claims paths.")));
    }
    not_empty("pattern", pattern)?;
    if pattern.starts_with('/') || pattern.split('/').any(|p| p == "..") {
        return Err(bad(
            "A claim is a path within the repository, such as crates/x/**.",
        ));
    }
    one_line("pattern", pattern)?;
    let patterns = crate::ledger::claims(pattern);
    if patterns
        .iter()
        .any(|p| p.contains([',', '[', ']', '{', '}', '(']))
    {
        return Err(bad(
            "One claim is one path: without commas, brackets or words behind it.",
        ));
    }
    // `docs/{,zh/}a.md` are two.
    for pattern in &patterns {
        let row = json!({ "issue": item, "pattern": pattern });
        if tx.row("claim", row.clone())?.is_none() {
            tx.insert("claim", row)?;
        }
    }
    let mut done = of_item(item, None);
    done.more.insert("patterns".into(), json!(patterns));
    Ok(done)
}

pub(crate) fn remove_claim(tx: &mut Tx<'_>, item: &str, pattern: &str) -> Result<Done> {
    let row = json!({ "issue": item, "pattern": pattern });
    if tx.row("claim", row.clone())?.is_none() {
        return refuse(Code::NotFound, format!("{item} does not claim {pattern}."));
    }
    tx.delete("claim", row)?;
    Ok(of_item(item, None))
}
