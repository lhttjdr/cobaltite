//! Deliveries: one joining of what is through, one full test, one push (DESIGN.md, 4.5).

use crate::permissions::Roles;
use crate::points;
use crate::requests::{Done, not_empty, of_item, reason, the_item};
use crate::rows::{Fields, Tx};
use crate::sprint::{self, release_steps};
use crate::templates::Template;
use crate::work::{Place, open_parts, refuse, release_all, text};
use crate::{Result, bad};
use pm_api::{Code, OpenDelivery, Refusal, TakenOut};
use serde_json::{Value, json};

const MOST_TASKS: usize = 15;

/// The tasks which are in a delivery now, in the order of their numbers.
pub(crate) fn tasks(tx: &Tx<'_>, delivery: &str) -> Result<Vec<String>> {
    let sql = "SELECT task FROM delivery_task WHERE delivery = ?1 AND coalesce(outcome, '') NOT IN ('taken_out', 'planned') ORDER BY length(task), task";
    Ok(tx
        .query(sql, &[&delivery])?
        .iter()
        .map(|r| text(r, "task").to_owned())
        .collect())
}

/// The delivery under way.
pub(crate) fn under_way(tx: &Tx<'_>) -> Result<Option<Fields>> {
    Ok(tx
        .query(
            "SELECT i.*, d.* FROM item i JOIN delivery d ON d.item = i.id WHERE i.state = 'open'",
            &[],
        )?
        .pop())
}

fn the_open(tx: &Tx<'_>, id: &str) -> Result<Place> {
    let place = Place::of_owner(tx, id)?;
    if !place.is("delivery") {
        return Err(bad(format!("{id} is no delivery.")));
    }
    if place.task["state"] != json!("open") {
        return refuse(
            Code::BadTransition,
            format!("{id} is {}.", text(&place.task, "state").replace('_', " ")),
        );
    }
    Ok(place)
}

/// Why a task cannot be in a delivery yet: `T1213 is not through: code is in review.`
fn not_through(tx: &Tx<'_>, id: &str) -> Result<Option<String>> {
    let mut place = Place::of_task(tx, id)?;
    place.at = place.steps.len();
    if let Some(step) = place.open_before() {
        let state = if step["state"] == json!("review") {
            "in review"
        } else {
            text(step, "state")
        };
        return Ok(Some(format!(
            "{id} is not through: {} is {state}.",
            text(step, "key")
        )));
    }
    if place.task["state"] != json!("merge-queue") {
        return Ok(Some(format!(
            "{id} is not through: it is {}.",
            text(&place.task, "state")
        )));
    }
    if place.task["joined_commit"].is_null() {
        return Ok(Some(format!("{id} is not joined into next.")));
    }
    Ok(None)
}

fn all_problems(tx: &Tx<'_>, delivery: &str) -> Result<Vec<String>> {
    let mut found = Vec::new();
    for task in tasks(tx, delivery)? {
        found.extend(not_through(tx, &task)?);
    }
    Ok(found)
}

/// One refusal for all of them: the first in the message, all in the details.
fn refuse_all<T>(code: Code, problems: Vec<String>) -> Result<T> {
    let message = problems.first().cloned().unwrap_or_default();
    Err(Refusal {
        details: if problems.len() > 1 {
            problems
        } else {
            Vec::new()
        },
        ..Refusal::new(code, message)
    })
}

pub(crate) fn all_through(tx: &Tx<'_>, delivery: &str) -> Result<()> {
    let problems = all_problems(tx, delivery)?;
    if problems.is_empty() {
        Ok(())
    } else {
        refuse_all(Code::NotThrough, problems)
    }
}

/// Keeps the points which were confirmed; refuses when one of those asked for is missing.
pub(crate) fn confirm(
    tx: &mut Tx<'_>,
    delivery: &str,
    asked: &[String],
    given: &[String],
) -> Result<()> {
    let missing: Vec<_> = asked
        .iter()
        .filter(|a| !given.contains(a))
        .map(|a| format!("--confirm {a}"))
        .collect();
    if !missing.is_empty() {
        return refuse(
            Code::ConfirmMissing,
            format!("Say that it was done: {}.", missing.join(" ")),
        );
    }
    if let Some(unknown) = given.iter().find(|g| !asked.contains(g)) {
        return Err(bad(format!(
            "{unknown} is not asked for here: {}.",
            asked.join(", ")
        )));
    }
    if given.is_empty() {
        return Ok(());
    }
    let row = tx
        .row("delivery", json!({ "item": delivery }))?
        .unwrap_or_default();
    let mut all: Vec<String> = row["confirmed"]
        .as_str()
        .and_then(|c| serde_json::from_str(c).ok())
        .unwrap_or_default();
    all.extend(given.iter().cloned());
    all.sort();
    all.dedup();
    tx.set_item(delivery, json!({ "confirmed": json!(all).to_string() }))?;
    Ok(())
}

pub(crate) fn join(tx: &mut Tx<'_>, task: &str, commit: &str) -> Result<Done> {
    not_empty("commit", commit)?;
    let mut place = Place::of_task(tx, task)?;
    place.at = place.steps.len();
    if place.open_before().is_some()
        || !matches!(text(&place.task, "state"), "doing" | "merge-queue")
    {
        let why = not_through(tx, task)?.unwrap_or_default();
        return refuse(Code::NotThrough, why);
    }
    tx.set_item(task, json!({ "joined_commit": commit }))?;
    Ok(of_item(task, None))
}

fn put_in(tx: &mut Tx<'_>, delivery: &str, task: &str) -> Result<()> {
    if let Some(why) = not_through(tx, task)? {
        return refuse(Code::NotThrough, why);
    }
    let key = json!({ "delivery": delivery, "task": task });
    if tx.row("delivery_task", key.clone())?.is_some() {
        tx.update(
            "delivery_task",
            key,
            json!({ "outcome": null, "red": null, "cause": null, "repeat": null }),
        )?;
    } else {
        tx.insert("delivery_task", key)?;
    }
    tx.set_item(task, json!({ "delivery": delivery }))?;
    Ok(())
}

pub(crate) fn open(tx: &mut Tx<'_>, wanted: &OpenDelivery) -> Result<Done> {
    if let Some(open) = under_way(tx)? {
        let since = tx.clock(open["opened"].as_i64().unwrap_or(0))?;
        return refuse(
            Code::DeliveryOpen,
            format!(
                "{} is under way since {since}: push it or give it up first.",
                text(&open, "id")
            ),
        );
    }
    let hours = wanted.hours.unwrap_or(5);
    if !(4..=6).contains(&hours) {
        return Err(bad("The hard stop is 4 to 6 hours after the opening."));
    }
    let chosen = if wanted.tasks.is_empty() {
        let through = tx.query("SELECT i.id FROM item i JOIN task t ON t.item = i.id WHERE i.state = 'merge-queue' AND t.joined_commit IS NOT NULL", &[])?;
        let through: Vec<_> = through.iter().map(|r| text(r, "id")).collect();
        let order = points::of(tx.connection())?;
        order
            .iter()
            .map(|p| p.id.clone())
            .filter(|id| through.contains(&id.as_str()))
            .take(MOST_TASKS)
            .collect()
    } else {
        wanted.tasks.clone()
    };
    if chosen.is_empty() {
        return refuse(
            Code::NotThrough,
            "No task is through and joined into next.".into(),
        );
    }
    let (template, version) = Template::newest(tx, "delivery")?;
    let number = crate::backup::next_id(
        tx,
        'B',
        "SELECT max(CAST(substr(id, 2) AS INTEGER)) AS n FROM item WHERE kind = 'delivery'",
    )?;
    let id = format!("B{number:03}");
    tx.insert("item", json!({ "id": id, "kind": "delivery", "position": number, "title": format!("Delivery {number}"), "state": "open" }))?;
    tx.insert("delivery", json!({ "item": id, "opened": tx.now, "stop_at": tx.now + hours * 3600, "template_version": version }))?;
    crate::requests::add_steps(tx, &id, &template, false)?;
    for task in &chosen {
        put_in(tx, &id, task)?;
    }
    let mut done = of_item(&id, Some(1));
    done.more.insert("tasks".into(), json!(chosen));
    done.more
        .insert("warnings".into(), json!(too_many(chosen.len())));
    Ok(done)
}

fn too_many(tasks: usize) -> Vec<String> {
    if tasks > MOST_TASKS {
        vec![format!(
            "{tasks} tasks: more than about {MOST_TASKS} make a full test hard to bring to an end"
        )]
    } else {
        Vec::new()
    }
}

/// What is in a delivery became another: a test which has passed, waits for its review or is under way has tested something
/// else. Who is at work at it stays, and begins again.
fn test_again(tx: &mut Tx<'_>, roles: &Roles, place: &Place, from: usize) -> Result<()> {
    for step in &place.steps[from..] {
        let id = text(step, "id");
        match text(step, "state") {
            "done" | "review" => release_all(tx, roles, id, "a task of the delivery was changed")?,
            "doing" => crate::work::end_sessions_at(tx, id)?,
            _ => continue,
        }
        tx.set_item(id, json!({ "state": "todo" }))?;
    }
    Ok(())
}

/// The first step which looks at all tasks: the integration test.
fn the_test(place: &Place) -> usize {
    let looks = |s: &Fields| {
        place
            .template
            .step(text(s, "key"))
            .is_some_and(|d| d.needs_tasks_passed)
    };
    place
        .steps
        .iter()
        .position(looks)
        .unwrap_or(place.steps.len())
}

/// After a change in a task: when it is in the open delivery, the integration test is due again. Gives that delivery.
pub(crate) fn task_changed(tx: &mut Tx<'_>, roles: &Roles, task: &Place) -> Result<Option<String>> {
    if !task.is("task") {
        return Ok(None);
    }
    let Some(delivery) = under_way(tx)? else {
        return Ok(None);
    };
    let id = text(&delivery, "id");
    if !tasks(tx, id)?.iter().any(|t| t == task.task_id()) {
        return Ok(None);
    }
    let place = Place::of_owner(tx, id)?;
    test_again(tx, roles, &place, the_test(&place))?;
    Ok(Some(id.to_owned()))
}

pub(crate) fn add(tx: &mut Tx<'_>, roles: &Roles, delivery: &str, task: &str) -> Result<Done> {
    let place = the_open(tx, delivery)?;
    the_item(tx, task)?;
    if tasks(tx, delivery)?.iter().any(|t| t == task) {
        return Ok(of_item(delivery, None));
    }
    put_in(tx, delivery, task)?;
    // Another task needs cases of its own.
    test_again(tx, roles, &place, 0)?;
    let mut done = of_item(delivery, None);
    done.more.insert(
        "warnings".into(),
        json!(too_many(tasks(tx, delivery)?.len())),
    );
    Ok(done)
}

pub(crate) fn take_out(
    tx: &mut Tx<'_>,
    roles: &Roles,
    delivery: &str,
    task: &str,
    taken: &TakenOut,
) -> Result<Done> {
    let place = the_open(tx, delivery)?;
    if !tasks(tx, delivery)?.iter().any(|t| t == task) {
        return refuse(Code::NotFound, format!("{task} is not in {delivery}."));
    }
    if [&taken.red, &taken.cause, &taken.repeat]
        .iter()
        .any(|t| t.trim().is_empty())
    {
        return refuse(
            Code::RedMissing,
            "Keep what the next delivery starts from: --red \"…\" --cause \"…\" --repeat \"…\"."
                .into(),
        );
    }
    leave(tx, delivery, task, taken)?;
    // It is red: before another delivery takes it, it is repaired and joined again.
    tx.set_item(task, json!({ "joined_commit": null }))?;
    test_again(tx, roles, &place, the_test(&place))?;
    Ok(Done {
        reason: Some(taken.red.clone()),
        ..of_item(delivery, None)
    })
}

fn leave(tx: &mut Tx<'_>, delivery: &str, task: &str, taken: &TakenOut) -> Result<()> {
    let row = json!({ "outcome": "taken_out", "red": taken.red, "cause": taken.cause, "repeat": taken.repeat });
    tx.update(
        "delivery_task",
        json!({ "delivery": delivery, "task": task }),
        row,
    )?;
    tx.set_item(task, json!({ "delivery": null }))?;
    Ok(())
}

/// A task which is dropped leaves the open delivery.
pub(crate) fn dropped(tx: &mut Tx<'_>, roles: &Roles, task: &str, why: &str) -> Result<()> {
    let Some(open) = under_way(tx)? else {
        return Ok(());
    };
    let id = text(&open, "id").to_owned();
    if tasks(tx, &id)?.iter().any(|t| t == task) {
        leave(
            tx,
            &id,
            task,
            &TakenOut {
                red: "dropped".into(),
                cause: why.into(),
                repeat: String::new(),
            },
        )?;
        let place = Place::of_owner(tx, &id)?;
        test_again(tx, roles, &place, the_test(&place))?;
    }
    Ok(())
}

/// What was only meant for a delivery (from the old ledger) is not meant for it any more when it has ended.
fn plan_is_over(tx: &mut Tx<'_>, id: &str) -> Result<()> {
    for row in tx.query(
        "SELECT task FROM delivery_task WHERE delivery = ?1 AND outcome = 'planned'",
        &[&id],
    )? {
        tx.delete(
            "delivery_task",
            json!({ "delivery": id, "task": row["task"] }),
        )?;
    }
    Ok(())
}

pub(crate) fn push(tx: &mut Tx<'_>, id: &str, commit: &str, confirmed: &[String]) -> Result<Done> {
    let place = the_open(tx, id)?;
    let mut problems = Vec::new();
    for step in place
        .steps
        .iter()
        .filter(|s| !matches!(text(s, "state"), "done" | "skipped"))
    {
        let state = if step["state"] == json!("review") {
            "in review"
        } else {
            text(step, "state")
        };
        problems.push(format!(
            "{id} cannot be pushed: {} {} is {state}.",
            text(step, "id"),
            text(step, "key")
        ));
    }
    if !problems.is_empty() {
        problems.extend(all_problems(tx, id)?);
        return refuse_all(Code::DeliveryUnfinished, problems);
    }
    all_through(tx, id)?;
    let inside = tasks(tx, id)?;
    if inside.is_empty() {
        return refuse(
            Code::DeliveryUnfinished,
            format!("{id} has no task any more: give it up."),
        );
    }
    for task in &inside {
        let open = open_parts(tx, task)?;
        if !open.is_empty() {
            return refuse(
                Code::OpenParts,
                format!("{task} has open parts: {}.", open.join(", ")),
            );
        }
    }
    confirm(tx, id, &place.template.confirm, confirmed)?;
    not_empty("commit", commit)?;
    tx.set_item(
        id,
        json!({ "state": "pushed", "pushed": tx.now, "commit": commit }),
    )?;
    for task in &inside {
        tx.set_item(task, json!({ "state": "done", "finished": tx.now }))?;
        tx.update(
            "delivery_task",
            json!({ "delivery": id, "task": task }),
            json!({ "outcome": "delivered" }),
        )?;
        sprint::finished(tx, task, "done", Some(id))?;
    }
    plan_is_over(tx, id)?;
    points::set_priorities(tx)?;
    let mut done = of_item(id, None);
    done.more.insert("tasks".into(), json!(inside));
    Ok(done)
}

pub(crate) fn give_up(tx: &mut Tx<'_>, roles: &Roles, id: &str, why: &str) -> Result<Done> {
    the_open(tx, id)?;
    reason(why)?;
    for task in tasks(tx, id)? {
        leave(
            tx,
            id,
            &task,
            &TakenOut {
                red: "the delivery was given up".into(),
                cause: why.into(),
                repeat: String::new(),
            },
        )?;
    }
    plan_is_over(tx, id)?;
    release_steps(tx, roles, id, "the delivery was given up")?;
    tx.set_item(id, json!({ "state": "given_up", "reason": why }))?;
    Ok(Done {
        reason: Some(why.into()),
        ..of_item(id, None)
    })
}

/// A delivery with its tasks, for reading.
pub(crate) const TASKS: &str = "SELECT t.task, i.title, i.short, i.state, t.outcome, t.red, t.cause, t.repeat, k.joined_commit
    FROM delivery_task t JOIN item i ON i.id = t.task JOIN task k ON k.item = t.task WHERE t.delivery = ?1 ORDER BY length(t.task), t.task";

pub(crate) fn number_of(row: &Fields, name: &str) -> i64 {
    row.get(name).and_then(Value::as_i64).unwrap_or(0)
}
