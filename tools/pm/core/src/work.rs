//! Tasks, steps, assignments and runs (DESIGN.md, 2.2, 2.3, 4.1 to 4.3).

use crate::claims::overlap;
use crate::permissions::{Permission, Roles, Scope, not_allowed, not_assigned, set_of, waived};
use crate::requests::{Done, entry, not_empty, of_item, reason, the_item};
use crate::rows::{Fields, Tx, fields};
use crate::templates::{Finish, Step, Template, progress};
use crate::words::TOKEN_LETTERS;
use crate::{Result, bad, internal, names};
use pm_api::{Actor, Code, DependKind, Dispatch, Duty, Refusal, Submit, TaskState};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet, VecDeque};

/// A PM who did nothing for so long is replaced without asking.
const PM_QUIET: i64 = 600;
/// Above this a task is cut first.
const LARGEST_H: f64 = 12.0;

fn text<'f>(row: &'f Fields, name: &str) -> &'f str {
    row.get(name).and_then(Value::as_str).unwrap_or_default()
}

fn refuse<T>(code: Code, message: String) -> Result<T> {
    Err(Refusal::new(code, message))
}

/// A step with its task, the other steps and the template.
pub(crate) struct Place {
    pub task: Fields,
    pub steps: Vec<Fields>,
    pub at: usize,
    pub template: Template,
}

impl Place {
    pub fn of(tx: &Tx<'_>, step: &str) -> Result<Place> {
        let item = the_item(tx, step)?;
        if item["kind"] != json!("step") {
            return Err(bad(format!(
                "{step} is no step. A step is called {step}.1."
            )));
        }
        let mut place = Place::of_task(tx, text(&item, "parent"))?;
        place.at = place
            .steps
            .iter()
            .position(|s| s["id"] == item["id"])
            .ok_or_else(|| internal("the step is not below its task"))?;
        Ok(place)
    }

    pub fn of_task(tx: &Tx<'_>, id: &str) -> Result<Place> {
        let mut task = the_item(tx, id)?;
        if task["kind"] != json!("task") {
            return Err(bad(format!("{id} is no task.")));
        }
        task.extend(tx.row("task", json!({ "item": id }))?.unwrap_or_default());
        let sql = "SELECT i.*, s.* FROM item i JOIN step s ON s.item = i.id WHERE i.parent = ?1 ORDER BY i.position";
        let steps = tx.query(sql, &[&id])?;
        let template = Template::load(
            tx,
            text(&task, "template"),
            task["template_version"].as_i64().unwrap_or(0),
        )?;
        Ok(Place {
            task,
            steps,
            at: 0,
            template,
        })
    }

    fn task_id(&self) -> &str {
        text(&self.task, "id")
    }

    fn id(&self) -> &str {
        text(&self.steps[self.at], "id")
    }

    pub fn key(&self) -> &str {
        text(&self.steps[self.at], "key")
    }

    fn state(&self) -> &str {
        text(&self.steps[self.at], "state")
    }

    /// `T1213.3 code`
    pub fn name(&self) -> String {
        format!("{} {}", self.id(), self.key())
    }

    fn definition(&self, at: usize) -> Result<&Step> {
        let key = text(&self.steps[at], "key");
        self.template.step(key).ok_or_else(|| {
            internal(format!(
                "the template {} has no step {key}",
                self.template.name
            ))
        })
    }

    fn small(&self) -> bool {
        self.task["small"] == json!(1)
    }

    fn progress(&self) -> i64 {
        let steps = self
            .steps
            .iter()
            .map(|s| (text(s, "key").to_owned(), text(s, "state").to_owned()));
        progress(Some(&self.template), text(&self.task, "state"), steps)
    }

    /// The first step before this one which is neither done nor left out.
    fn open_before(&self) -> Option<&Fields> {
        self.steps[..self.at]
            .iter()
            .find(|s| !matches!(text(s, "state"), "done" | "skipped" | "unrecorded"))
    }
}

// Assignments, runs and sessions

pub(crate) fn open_assignment(tx: &Tx<'_>, step: &str, duty: Duty) -> Result<Option<Fields>> {
    Ok(tx
        .query(
            "SELECT * FROM assignment WHERE step = ?1 AND duty = ?2 AND until IS NULL",
            &[&step, &duty.name()],
        )?
        .pop())
}

fn open_of_user(tx: &Tx<'_>, user: &str) -> Result<Vec<Fields>> {
    tx.query(
        "SELECT * FROM assignment WHERE user = ?1 AND until IS NULL ORDER BY number",
        &[&user],
    )
}

fn mine(tx: &Tx<'_>, who: &Actor, step: &str) -> Result<Fields> {
    let sql = "SELECT * FROM assignment WHERE user = ?1 AND step = ?2 AND until IS NULL ORDER BY number LIMIT 1";
    match tx.query(sql, &[&who.user, &step])?.pop() {
        Some(found) => Ok(found),
        None => Err(not_assigned(tx, &who.user, step)?),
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

fn end_run(tx: &mut Tx<'_>, user: &str, why: &str) -> Result<()> {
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
fn end_session(tx: &mut Tx<'_>, user: &str, noticed: bool) -> Result<bool> {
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

fn begin_session(tx: &mut Tx<'_>, who: &Actor, step: &str) -> Result<()> {
    let number = tx.next_number("session")?;
    tx.insert("session", json!({ "number": number, "user": who.user, "run": who.run, "step": step, "from": tx.now, "source": "pm" }))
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

fn release_all(tx: &mut Tx<'_>, roles: &Roles, step: &str, why: &str) -> Result<()> {
    for assignment in tx.query(
        "SELECT * FROM assignment WHERE step = ?1 AND until IS NULL",
        &[&step],
    )? {
        release(tx, roles, &assignment, why, true)?;
    }
    Ok(())
}

pub(crate) fn hash(token: &str) -> String {
    Sha256::digest(token.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// Opens a run; the one before it ends, and its token is void. The token is told once and kept nowhere.
fn new_run(tx: &mut Tx<'_>, user: &str) -> Result<(String, String)> {
    end_run(tx, user, "a new run")?;
    let number = tx.query(
        "SELECT coalesce(max(CAST(substr(id, 2) AS INTEGER)), 0) + 1 AS n FROM run",
        &[],
    )?[0]["n"]
        .as_i64()
        .unwrap_or(1);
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

pub(crate) fn hello(tx: &mut Tx<'_>, who: &Actor, take_over: bool) -> Result<Done> {
    if let Some(run) = open_run(tx, &who.user)? {
        let last = last_activity(tx, &run)?;
        if !take_over && tx.now - last < PM_QUIET {
            let (since, last) = (
                tx.clock(run["started"].as_i64().unwrap_or(0))?,
                tx.clock(last)?,
            );
            return refuse(
                Code::PmActive,
                format!(
                    "{} is active since {since} (last act {last}). Take over: pm hello pm --take-over.",
                    who.user
                ),
            );
        }
        end_session(tx, &who.user, true)?;
    }
    let (run, token) = new_run(tx, &who.user)?;
    let mut done = Done {
        id: who.user.clone(),
        ..Done::default()
    };
    done.more.insert("run".into(), json!(run));
    token_told(&mut done, token);
    Ok(done)
}

pub(crate) fn new_user(tx: &mut Tx<'_>, role_name: &str) -> Result<Done> {
    let role = tx
        .row("role", json!({ "name": role_name }))?
        .ok_or_else(|| Refusal::new(Code::NotFound, format!("There is no role {role_name}.")))?;
    let (short, label) = (text(&role, "short"), text(&role, "label"));
    let free =
        |tx: &Tx<'_>, id: &str| Ok::<_, Refusal>(tx.row("user", json!({ "id": id }))?.is_none());
    let (id, name) = if role["single"] == json!(1) {
        if !free(tx, short)? {
            return Err(bad(format!(
                "The role {role_name} has one worker only, {short}."
            )));
        }
        (short.to_owned(), label.to_owned())
    } else {
        // Nobody is ever deleted, so the first free letter was never given to another.
        let mut number = 0;
        while !free(tx, &format!("{short}-{}", names::letters(number)))? {
            number += 1;
        }
        (
            format!("{short}-{}", names::letters(number)),
            format!("{label}{}", names::sign(number)),
        )
    };
    tx.insert(
        "user",
        json!({ "id": id, "kind": "agent", "name": name, "role": role_name, "created": tx.now }),
    )?;
    let mut done = Done {
        id,
        ..Done::default()
    };
    done.more.insert("name".into(), json!(name));
    Ok(done)
}

fn the_agent(tx: &Tx<'_>, id: &str) -> Result<Fields> {
    let user = tx
        .row("user", json!({ "id": id }))?
        .ok_or_else(|| Refusal::new(Code::NotFound, format!("There is no user {id}.")))?;
    if user["kind"] == json!("agent") {
        Ok(user)
    } else {
        Err(bad(format!("{id} is no agent.")))
    }
}

pub(crate) fn retire(tx: &mut Tx<'_>, id: &str, why: &str) -> Result<Done> {
    let user = the_agent(tx, id)?;
    reason(why)?;
    if user["active"] != json!(1) {
        return refuse(Code::UserRetired, format!("{id} is retired."));
    }
    if let Some(work) = open_of_user(tx, id)?.first() {
        return refuse(
            Code::UserRetired,
            format!("{id} has {}: withdraw it first.", text(work, "step")),
        );
    }
    end_run(tx, id, "retired")?;
    tx.update(
        "user",
        json!({ "id": id }),
        json!({ "active": false, "retired": tx.now, "retire_reason": why }),
    )?;
    Ok(Done {
        id: id.into(),
        reason: Some(why.into()),
        ..Done::default()
    })
}

pub(crate) fn activate(tx: &mut Tx<'_>, id: &str) -> Result<Done> {
    the_agent(tx, id)?;
    tx.update(
        "user",
        json!({ "id": id }),
        json!({ "active": true, "retired": null, "retire_reason": null }),
    )?;
    Ok(Done {
        id: id.into(),
        ..Done::default()
    })
}

/// For a new agent which goes on with the work of a user.
///
/// The WBS planner is not dispatched to a step: this is how it gets its token.
pub(crate) fn resume(tx: &mut Tx<'_>, roles: &Roles, id: &str) -> Result<Done> {
    let user = the_agent(tx, id)?;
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
    let step = work.map(|w| text(&w, "step").to_owned());
    let mut done = Done {
        id: id.into(),
        item: step.clone(),
        ..Done::default()
    };
    done.more.insert("run".into(), json!(run));
    done.more.insert("step".into(), json!(step));
    token_told(&mut done, token);
    Ok(done)
}

pub(crate) fn link_run(tx: &mut Tx<'_>, run: &str, agent: &str) -> Result<Done> {
    not_empty("agent", agent)?;
    if tx.row("run", json!({ "id": run }))?.is_none() {
        return refuse(Code::NotFound, format!("There is no run {run}."));
    }
    tx.update("run", json!({ "id": run }), json!({ "agent_id": agent }))?;
    Ok(Done {
        id: run.into(),
        ..Done::default()
    })
}

// Dispatch

pub(crate) fn dispatch(tx: &mut Tx<'_>, roles: &Roles, wanted: &Dispatch) -> Result<Done> {
    let place = Place::of(tx, &wanted.step)?;
    let step = place.definition(place.at)?;
    if !matches!(text(&place.task, "state"), "todo" | "doing") {
        return refuse(
            Code::BadTransition,
            format!(
                "{} is {}: a step of it cannot be dispatched.",
                place.task_id(),
                text(&place.task, "state")
            ),
        );
    }
    let duty = wanted
        .duty
        .unwrap_or(if place.state() == "review" || step.author.is_empty() {
            Duty::Reviewer
        } else {
            Duty::Author
        });
    let fitting = step.roles(duty);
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
            Code::StepTaken,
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
    if let Some(role) = fitting.iter().find(|r| roles.many(r)) {
        return Err(bad(format!(
            "{role} works in its own session and is not dispatched."
        )));
    }
    let (user, why, new) = match &wanted.user {
        Some(user) => (
            named(tx, &place, duty, user, wanted.role.as_deref())?,
            "named",
            false,
        ),
        None => {
            let role = match (&wanted.role, fitting) {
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
            choose(tx, roles, &place, duty, role)?
        }
    };

    let number = tx.next_number("assignment")?;
    tx.insert("assignment", json!({ "number": number, "user": user["id"], "step": place.id(), "duty": duty.name(), "since": tx.now }))?;
    let (run, token) = new_run(tx, text(&user, "id"))?;
    if place.task["state"] == json!("todo") {
        let started = place.task["started"].as_i64().unwrap_or(tx.now);
        tx.set_item(
            place.task_id(),
            json!({ "state": "doing", "started": started }),
        )?;
    }
    let mut done = of_item(place.id(), None);
    done.more = fields(json!({
        "user": user["id"], "name": user["name"], "run": run, "step": place.id(), "duty": duty.name(), "task_state": "doing",
        "why_this_user": why, "user_is_new": new,
    }));
    token_told(&mut done, token);
    Ok(done)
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

/// What must hold before anybody writes at a step.
fn may_begin(tx: &Tx<'_>, place: &Place) -> Result<()> {
    in_order(place, "begun")?;
    cause_is_known(tx, place)?;
    let id = place.task_id();
    if !waived(tx, id, Code::DependsOpen)? {
        for on in tx.query("SELECT i.* FROM depends d JOIN item i ON i.id = d.on_item WHERE d.item IN (?1, ?2) AND d.kind = 'finish' ORDER BY i.id", &[&id, &place.id()])? {
            if !matches!(text(&on, "state"), "done" | "dropped" | "skipped") {
                let how_far = if on["kind"] == json!("task") { format!(", {} %", Place::of_task(tx, text(&on, "id"))?.progress()) } else { String::new() };
                return refuse(Code::DependsOpen, format!("{id} waits for {} ({}{how_far}).", text(&on, "id"), text(&on, "state")));
            }
        }
    }
    if !waived(tx, id, Code::EstimateMissing)? {
        match place.task["estimate_h"].as_f64() {
            None => return refuse(Code::EstimateMissing, format!("{id} has no estimate: pm set {id} estimate_h=…")),
            Some(hours) if hours > LARGEST_H && tx.query("SELECT id FROM item WHERE kind = 'task' AND (parent = ?1 OR parent IN (SELECT id FROM item WHERE parent = ?1))", &[&id])?.is_empty() => {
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

fn in_order(place: &Place, verb: &str) -> Result<()> {
    match place.open_before() {
        Some(open) => refuse(
            Code::StepOrder,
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

/// The returns which sent work back to a step, oldest first.
pub(crate) fn returns_of(tx: &Tx<'_>, step: &str) -> Result<Vec<Fields>> {
    tx.query("SELECT * FROM review WHERE verdict = 'return' AND kind = 'step' AND coalesce(fault_step, item) = ?1 ORDER BY number", &[&step])
}

fn claims_are_free(tx: &Tx<'_>, place: &Place) -> Result<()> {
    let id = place.task_id();
    let own = tx.query(
        "SELECT pattern FROM claim WHERE task = ?1 ORDER BY pattern",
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
    let others = "SELECT c.task, c.pattern FROM claim c JOIN item i ON i.id = c.task WHERE i.state = 'doing' AND c.task <> ?1 ORDER BY c.task, c.pattern";
    for other in tx.query(others, &[&id])? {
        if own
            .iter()
            .any(|c| overlap(text(c, "pattern"), text(&other, "pattern")))
        {
            let task = text(&other, "task");
            let at_it = tx.query("SELECT a.user FROM assignment a JOIN item i ON i.id = a.step WHERE i.parent = ?1 AND a.until IS NULL AND a.duty = 'author' LIMIT 1", &[&task])?;
            let by = at_it
                .first()
                .map(|a| format!(" ({})", text(a, "user")))
                .unwrap_or_default();
            return refuse(
                Code::ClaimOverlap,
                format!(
                    "{} is claimed by {task}{by}. Wait for it, or: pm after {id} {task}.",
                    text(&other, "pattern")
                ),
            );
        }
    }
    Ok(())
}

/// A user whom the PM named.
fn named(tx: &Tx<'_>, place: &Place, duty: Duty, id: &str, role: Option<&str>) -> Result<Fields> {
    let user = the_agent(tx, id)?;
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
        let state = the_item(tx, text(work, "step"))?;
        let since = tx.clock(work["since"].as_i64().unwrap_or(0))?;
        return refuse(
            Code::UserBusy,
            format!(
                "{id} has {} ({}, since {since}). Leave out --user, and a free or new one is taken.",
                text(work, "step"),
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
        let Some(step) = place.steps.iter().find(|s| text(s, "key") == key) else {
            continue;
        };
        let had = if had == "author" {
            Duty::Author
        } else {
            Duty::Reviewer
        };
        if had_duty(tx, text(step, "id"), had, user)? {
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
                    place.task_id(),
                    place.key()
                ),
            )));
        }
    }
    Ok(None)
}

/// Did the user ever have this duty at the step? An assignment, a hand-over or a verdict.
fn had_duty(tx: &Tx<'_>, step: &str, duty: Duty, user: &str) -> Result<bool> {
    let sql = match duty {
        Duty::Author => {
            "SELECT 1 AS x FROM assignment WHERE step = ?1 AND user = ?2 AND duty = 'author' UNION ALL SELECT 1 FROM step WHERE item = ?1 AND submitted_by = ?2"
        }
        // The return of an earlier step by its later author is no review of it.
        Duty::Reviewer => {
            "SELECT 1 AS x FROM assignment WHERE step = ?1 AND user = ?2 AND duty = 'reviewer' UNION ALL SELECT 1 FROM review WHERE item = ?1 AND user = ?2 AND verdict = 'pass'"
        }
    };
    Ok(!tx.query(sql, &[&step, &user])?.is_empty())
}

/// A free user of the role: who worked at the step before, then at the task, else the one free for longest; else a new one.
fn choose(
    tx: &mut Tx<'_>,
    roles: &Roles,
    place: &Place,
    duty: Duty,
    role: &str,
) -> Result<(Fields, &'static str, bool)> {
    let sql = "SELECT u.*,
            EXISTS (SELECT 1 FROM assignment WHERE user = u.id AND step = ?2) AS at_step,
            EXISTS (SELECT 1 FROM assignment a JOIN item i ON i.id = a.step WHERE a.user = u.id AND i.parent = ?3) AS at_task,
            coalesce((SELECT max(until) FROM assignment WHERE user = u.id), u.created) AS free_since
        FROM user u WHERE u.role = ?1 AND u.active = 1 AND NOT EXISTS (SELECT 1 FROM assignment WHERE user = u.id AND until IS NULL)
        ORDER BY at_step DESC, at_task DESC, free_since, length(u.id), u.id";
    for user in tx.query(sql, &[&role, &place.id(), &place.task_id()])? {
        if excluded(tx, place, duty, text(&user, "id"))?.is_none() {
            let why = if user["at_step"] == json!(1) {
                "worked at this step before"
            } else if user["at_task"] == json!(1) {
                "worked at this task before"
            } else {
                "free for the longest time"
            };
            return Ok((user, why, false));
        }
    }
    if roles.role.get(role).is_some_and(|r| r.single) {
        let id = &roles.role[role].short;
        return Err(named(tx, place, duty, id, None)
            .err()
            .unwrap_or_else(|| internal(format!("{id} is not free"))));
    }
    let id = new_user(tx, role)?.id;
    Ok((the_agent(tx, &id)?, "nobody of this role was free", true))
}

pub(crate) fn withdraw(
    tx: &mut Tx<'_>,
    roles: &Roles,
    step: &str,
    user: Option<&str>,
    why: Option<&str>,
) -> Result<Done> {
    let place = Place::of(tx, step)?;
    let open = tx.query(
        "SELECT * FROM assignment WHERE step = ?1 AND until IS NULL ORDER BY duty",
        &[&step],
    )?;
    let found = match user {
        Some(user) => open.iter().find(|a| text(a, "user") == user),
        None => open.first(),
    };
    let Some(found) = found else {
        return Err(match user {
            Some(user) => not_assigned(tx, user, step)?,
            None => Refusal::new(Code::NotAssigned, format!("Nobody has {}.", place.name())),
        });
    };
    release(tx, roles, found, why.unwrap_or("withdrawn"), false)?;
    let mut done = Done {
        reason: why.map(Into::into),
        ..of_item(step, None)
    };
    done.more.insert("user".into(), found["user"].clone());
    Ok(done)
}

// Steps

fn bad_step(place: &Place, wanted: &str) -> Refusal {
    Refusal::new(
        Code::BadTransition,
        format!("{} is {}: {wanted}.", place.name(), words_of(place.state())),
    )
}

/// A step is worked at only while its task is in work.
fn task_is_doing(place: &Place) -> Result<()> {
    let state = text(&place.task, "state");
    if state == "doing" {
        Ok(())
    } else {
        refuse(
            Code::BadTransition,
            format!("{} is {state}: ask the PM.", place.task_id()),
        )
    }
}

pub(crate) fn start(tx: &mut Tx<'_>, who: &Actor, step: &str) -> Result<Done> {
    let place = Place::of(tx, step)?;
    let duty = mine(tx, who, step)?;
    task_is_doing(&place)?;
    if duty["duty"] == json!("author") {
        match place.state() {
            "todo" | "returned" | "blocked" => {
                in_order(&place, "begun")?;
                cause_is_known(tx, &place)?;
                tx.set_item(step, json!({ "state": "doing" }))?;
            }
            "doing" => {}
            _ => return Err(bad_step(&place, "it waits for its review")),
        }
    }
    if tx
        .query(
            "SELECT 1 AS x FROM session WHERE user = ?1 AND step = ?2 AND \"to\" IS NULL",
            &[&who.user, &step],
        )?
        .is_empty()
    {
        end_session(tx, &who.user, true)?;
        begin_session(tx, who, step)?;
    }
    Ok(of_item(step, None))
}

pub(crate) fn stop(tx: &mut Tx<'_>, who: &Actor, step: &str) -> Result<Done> {
    the_item(tx, step)?;
    mine(tx, who, step)?;
    end_session(tx, &who.user, false)?;
    Ok(of_item(step, None))
}

pub(crate) fn block(tx: &mut Tx<'_>, who: &Actor, step: &str, why: &str) -> Result<Done> {
    let place = Place::of(tx, step)?;
    let duty = mine(tx, who, step)?;
    reason(why)?;
    if duty["duty"] != json!("author") || !matches!(place.state(), "doing" | "returned") {
        return Err(bad_step(
            &place,
            "only its author blocks it, from doing or returned",
        ));
    }
    end_session(tx, &who.user, false)?;
    tx.set_item(step, json!({ "state": "blocked" }))?;
    entry(tx, who, step, "log", &format!("Blocked: {why}"))?;
    Ok(Done {
        reason: Some(why.into()),
        ..of_item(step, None)
    })
}

/// Sets every step after `at` to `todo`; whoever has one is free. What was left out stays so.
fn open_after(tx: &mut Tx<'_>, roles: &Roles, place: &Place, at: usize) -> Result<Vec<Value>> {
    let mut opened = Vec::new();
    for step in &place.steps[at + 1..] {
        let id = text(step, "id");
        release_all(tx, roles, id, "an earlier step was opened again")?;
        if !matches!(text(step, "state"), "todo" | "skipped") {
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
    step: &str,
    submit: &Submit,
    scope: Option<Scope>,
) -> Result<Done> {
    let place = Place::of(tx, step)?;
    let author = match (&submit.for_user, scope) {
        (Some(user), Some(Scope::Ended)) => {
            let author = Actor {
                user: user.clone(),
                run: None,
            };
            mine(tx, &author, step)?;
            let agent = open_run(tx, user)?.and_then(|r| r["agent_id"].as_str().map(str::to_owned));
            if !agent.is_some_and(|a| tx.agent_ended(&a)) {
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
        (None, Some(Scope::Ended)) => {
            return Err(bad("Name the user whose agent has ended: --for <user>."));
        }
        (Some(_), _) => {
            return refuse(
                Code::NotAllowed,
                format!("{} submits only its own step.", who.user),
            );
        }
        (None, _) => who.clone(),
    };
    if mine(tx, &author, step)?["duty"] != json!("author") {
        return Err(not_assigned(tx, &author.user, step)?);
    }
    not_empty("what", &submit.what)?;
    task_is_doing(&place)?;
    in_order(&place, "submitted")?;
    if place.state() != "doing" {
        return Err(bad_step(&place, "it is submitted from doing (pm start)"));
    }
    end_session(tx, &author.user, submit.for_user.is_some())?;
    let reviewed = !place.definition(place.at)?.reviewer.is_empty();
    tx.set_item(
        step,
        json!({ "state": if reviewed { "review" } else { "done" }, "submitted_by": author.user }),
    )?;
    open_after(tx, roles, &place, place.at)?;
    for commit in &submit.commits {
        not_empty("commit", commit)?;
        let key = json!({ "item": step, "kind": "commit", "target": commit });
        if tx.row("link", key.clone())?.is_none() {
            tx.insert("link", key)?;
        }
    }
    entry(
        tx,
        &author,
        step,
        "log",
        &format!("Submitted: {}", submit.what),
    )?;
    if !reviewed {
        release_all(tx, roles, step, "the step is done")?;
    }
    let mut done = of_item(step, None);
    done.for_user = submit.for_user.clone();
    done.more.insert(
        "state".into(),
        json!(if reviewed { "review" } else { "done" }),
    );
    done.more
        .insert("round".into(), place.steps[place.at]["round"].clone());
    Ok(done)
}

/// Checks that a verdict may be given on the step now, and by this user.
fn may_judge(tx: &Tx<'_>, roles: &Roles, user: &Fields, place: &Place) -> Result<()> {
    let id = text(user, "id");
    if roles.scope(set_of(roles, user), Permission::Verdict) != Some(Scope::All) {
        let has = tx.query("SELECT 1 AS x FROM assignment WHERE user = ?1 AND step = ?2 AND duty = 'reviewer' AND until IS NULL", &[&id, &place.id()])?;
        if has.is_empty() {
            return Err(not_assigned(tx, id, place.id())?);
        }
    }
    task_is_doing(place)?;
    // A step without an author is there to be judged as soon as it is its turn.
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
    if text(&place.steps[place.at], "submitted_by") == id && !waived(tx, place.id(), Code::OwnWork)?
    {
        return refuse(
            Code::OwnWork,
            format!("{id} wrote {} and cannot review it.", place.id()),
        );
    }
    Ok(())
}

fn add_review(
    tx: &mut Tx<'_>,
    step: &Fields,
    who: &Actor,
    verdict: &str,
    words: &str,
    fault: Option<&str>,
) -> Result<()> {
    let number = tx.next_number("review")?;
    tx.insert("review", json!({ "number": number, "item": step["id"], "round": step["round"], "user": who.user, "verdict": verdict, "text": words, "fault_step": fault, "at": tx.now }))
}

pub(crate) fn pass(
    tx: &mut Tx<'_>,
    roles: &Roles,
    user: &Fields,
    who: &Actor,
    step: &str,
    what: &str,
) -> Result<Done> {
    let place = Place::of(tx, step)?;
    may_judge(tx, roles, user, &place)?;
    not_empty("what", what)?;
    add_review(tx, &place.steps[place.at], who, "pass", what, None)?;
    tx.set_item(step, json!({ "state": "done" }))?;
    release_all(tx, roles, step, "passed")?;
    let mut done = of_item(step, None);
    done.more
        .insert("round".into(), place.steps[place.at]["round"].clone());
    Ok(done)
}

/// A return of the step under review, or of a passed one by whoever has a later step.
pub(crate) fn give_back(
    tx: &mut Tx<'_>,
    roles: &Roles,
    user: &Fields,
    who: &Actor,
    step: &str,
    points: &str,
    fault: Option<&str>,
) -> Result<Done> {
    let place = Place::of(tx, step)?;
    let fault_at = match fault {
        None => None,
        Some(name) => Some(
            place
                .steps
                .iter()
                .position(|s| text(s, "key") == name || text(s, "id") == name)
                .ok_or_else(|| {
                    let keys: Vec<_> = place.steps.iter().map(|s| text(s, "key")).collect();
                    bad(format!(
                        "{} has no step {name}. Its steps: {}.",
                        place.task_id(),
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
            "SELECT duty FROM assignment WHERE user = ?1 AND step = ?2 AND until IS NULL",
            &[&who.user, &step],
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
        // Those which the template names, or else the step itself; and every earlier one which may be opened again.
        let goes_to = |at: usize| {
            let named = if may.fault.is_empty() {
                at == place.at
            } else {
                may.fault.iter().any(|f| f == text(&place.steps[at], "key"))
            };
            Ok::<_, Refusal>(named || (at < place.at && place.definition(at)?.reopen))
        };
        if let Some(at) = fault_at
            && !goes_to(at)?
        {
            let mut choice = Vec::new();
            for (at, step) in place.steps[..=place.at].iter().enumerate() {
                if goes_to(at)? {
                    choice.push(text(step, "key"));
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
            // The human returns any step which was passed.
            let at = fault_at.unwrap_or(place.at);
            if text(&place.steps[at], "state") != "done" {
                return refuse(
                    Code::SubmitFirst,
                    format!(
                        "{} {} has not passed (it is {}).",
                        text(&place.steps[at], "id"),
                        text(&place.steps[at], "key"),
                        text(&place.steps[at], "state")
                    ),
                );
            }
            return finish_return(tx, roles, who, &place, at, at, points);
        }
        Some(_) => {}
    }
    if duty.is_empty() {
        return Err(not_assigned(tx, &who.user, step)?);
    }
    let Some(at) = fault_at.filter(|at| *at < place.at) else {
        return if duty == "author" {
            refuse(
                Code::FaultMissing,
                format!(
                    "{} is the own step: name the earlier one which is wrong (--fault design).",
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
            "{} is not opened again from a later step: ask the PM.",
            text(&place.steps[at], "key")
        )));
    }
    if text(&place.steps[at], "state") != "done" {
        return refuse(
            Code::SubmitFirst,
            format!(
                "{} {} has not passed (it is {}).",
                text(&place.steps[at], "id"),
                text(&place.steps[at], "key"),
                text(&place.steps[at], "state")
            ),
        );
    }
    task_is_doing(&place)?;
    // Found from this step, but it is a return of the earlier one.
    finish_return(tx, roles, who, &place, place.at, at, points)
}

/// `from`: the step at which the fault was found; `at`: the one which is at fault.
fn finish_return(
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
    let (from_step, fault) = (&place.steps[from], &place.steps[at]);
    let fault_id = text(fault, "id").to_owned();
    // A return of a step in review counts at that step, one from the desk of a later author only at the step at fault.
    let judged = from == at
        || matches!(text(from_step, "state"), "review")
        || place.definition(from)?.author.is_empty();
    add_review(
        tx,
        if judged { from_step } else { fault },
        who,
        "return",
        points,
        (from != at).then_some(&fault_id),
    )?;

    // Whoever wrote the step at fault and still sits at the later one goes on with it at once.
    let last_author = text(fault, "submitted_by").to_owned();
    let moves = match open_assignment(tx, text(from_step, "id"), Duty::Author)? {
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
        tx.insert("assignment", json!({ "number": number, "user": last_author, "step": fault_id, "duty": "author", "since": tx.now }))?;
    }
    let next = |step: &Fields| step["round"].as_i64().unwrap_or(1) + 1;
    tx.set_item(
        &fault_id,
        json!({ "state": "returned", "round": next(fault) }),
    )?;
    if from != at && judged {
        tx.set_item(text(from_step, "id"), json!({ "round": next(from_step) }))?;
    }
    if place.task["state"] == json!("merge-queue") || place.task["state"] == json!("done") {
        tx.set_item(
            place.task_id(),
            json!({ "state": "doing", "finished": null }),
        )?;
    }
    let mut done = Done {
        reason: Some(points.into()),
        ..of_item(text(from_step, "id"), None)
    };
    done.more.insert(
        "round".into(),
        json!(if judged { next(from_step) } else { next(fault) }),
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

pub(crate) fn skip(tx: &mut Tx<'_>, roles: &Roles, step: &str, why: &str) -> Result<Done> {
    let place = Place::of(tx, step)?;
    reason(why)?;
    if place.state() != "todo" {
        return Err(bad_step(&place, "only a step in todo is left out"));
    }
    release_all(tx, roles, step, "the step is left out")?;
    tx.set_item(step, json!({ "state": "skipped", "skipped_reason": why }))?;
    Ok(Done {
        reason: Some(why.into()),
        ..of_item(step, None)
    })
}

pub(crate) fn cause(tx: &mut Tx<'_>, step: &str, words: &str) -> Result<Done> {
    let place = Place::of(tx, step)?;
    not_empty("text", words)?;
    let Some(last) = returns_of(tx, step)?.pop() else {
        return Err(bad(format!("{} was not returned.", place.name())));
    };
    tx.update(
        "review",
        json!({ "number": last["number"] }),
        json!({ "cause": words }),
    )?;
    Ok(of_item(step, None))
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

// Tasks

/// Steps and children which are not finished: `T1251 (doing)`.
fn open_parts(tx: &Tx<'_>, id: &str) -> Result<Vec<String>> {
    let sql = "SELECT id, state FROM item WHERE state NOT IN ('done', 'skipped', 'dropped', 'unrecorded')
        AND (parent = ?1 OR (kind = 'task' AND parent IN (SELECT id FROM item WHERE parent = ?1 AND kind = 'step'))) ORDER BY length(id), id";
    Ok(tx
        .query(sql, &[&id])?
        .iter()
        .map(|p| format!("{} ({})", text(p, "id"), text(p, "state")))
        .collect())
}

pub(crate) fn set_state(
    tx: &mut Tx<'_>,
    roles: &Roles,
    id: &str,
    to: TaskState,
    why: Option<&str>,
) -> Result<Done> {
    let place = Place::of_task(tx, id)?;
    let from = TaskState::ALL
        .iter()
        .find(|s| s.name() == text(&place.task, "state"))
        .copied()
        .ok_or_else(|| internal("unknown state"))?;
    use TaskState as S;
    let direct = place.template.finish == Finish::Direct;
    let next: &[TaskState] = match from {
        S::Todo => &[S::Doing, S::Dropped],
        S::Doing if direct => &[S::Blocked, S::Done, S::Dropped],
        S::Doing => &[S::Blocked, S::MergeQueue, S::Dropped],
        S::Blocked => &[S::Doing, S::Todo, S::Dropped],
        S::MergeQueue => &[S::Dropped],
        S::Done => &[S::Todo],
        S::Dropped => &[],
    };
    if from == to {
        return Ok(of_item(id, place.task["version"].as_i64()));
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
        for step in &place.steps {
            release_all(
                tx,
                roles,
                text(step, "id"),
                if to == S::Blocked {
                    "the task is blocked"
                } else {
                    "the task is dropped"
                },
            )?;
        }
    }
    let mut new = fields(json!({ "state": to.name() }));
    if to == S::Doing && place.task["started"].is_null() {
        new.insert("started".into(), json!(tx.now));
    }
    if matches!(to, S::Done | S::Dropped) {
        new.insert("finished".into(), json!(tx.now));
    } else if from == S::Done {
        new.insert("finished".into(), Value::Null);
    }
    tx.set_item(id, new.into())?;
    let version = the_item(tx, id)?["version"].as_i64();
    Ok(Done {
        reason: why.map(Into::into),
        ..of_item(id, version)
    })
}

/// What an item waits for: its dependencies, and its parts, without which it cannot be closed.
fn waits_for(tx: &Tx<'_>, item: &str) -> Result<Vec<String>> {
    let sql = "SELECT on_item AS id FROM depends WHERE item = ?1 UNION SELECT id FROM item WHERE parent = ?1";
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

pub(crate) fn add_depend(tx: &mut Tx<'_>, item: &str, on: &str, kind: DependKind) -> Result<Done> {
    the_item(tx, item)?;
    the_item(tx, on)?;
    let key = json!({ "item": item, "on_item": on });
    if tx.row("depends", key.clone())?.is_some() {
        tx.update("depends", key, json!({ "kind": kind.name() }))?;
    } else {
        no_circle(tx, item, on)?;
        tx.insert(
            "depends",
            json!({ "item": item, "on_item": on, "kind": kind.name() }),
        )?;
    }
    Ok(of_item(item, None))
}

pub(crate) fn remove_depend(tx: &mut Tx<'_>, item: &str, on: &str) -> Result<Done> {
    let key = json!({ "item": item, "on_item": on });
    if tx.row("depends", key.clone())?.is_none() {
        return refuse(Code::NotFound, format!("{item} does not wait for {on}."));
    }
    tx.delete("depends", key)?;
    Ok(of_item(item, None))
}

pub(crate) fn add_claim(tx: &mut Tx<'_>, item: &str, pattern: &str) -> Result<Done> {
    if the_item(tx, item)?["kind"] != json!("task") {
        return Err(bad(format!("{item} is no task: a task claims paths.")));
    }
    not_empty("pattern", pattern)?;
    if pattern.starts_with('/') || pattern.split('/').any(|p| p == "..") {
        return Err(bad(
            "A claim is a path within the repository, such as crates/x/**.",
        ));
    }
    let row = json!({ "task": item, "pattern": pattern.trim() });
    if tx.row("claim", row.clone())?.is_none() {
        tx.insert("claim", row)?;
    }
    Ok(of_item(item, None))
}

pub(crate) fn remove_claim(tx: &mut Tx<'_>, item: &str, pattern: &str) -> Result<Done> {
    let row = json!({ "task": item, "pattern": pattern });
    if tx.row("claim", row.clone())?.is_none() {
        return refuse(Code::NotFound, format!("{item} does not claim {pattern}."));
    }
    tx.delete("claim", row)?;
    Ok(of_item(item, None))
}
