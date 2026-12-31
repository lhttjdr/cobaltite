//! Deliveries: one joining of what is through, one full test, one push (DESIGN.md, 4.5).

use crate::permissions::Roles;
use crate::points;
use crate::requests::{Done, not_empty, of_item, reason, the_item};
use crate::rows::{Fields, Tx};
use crate::sprint::{self, release_tasks};
use crate::templates::{Kind, Template};
use crate::work::{OVER, Place, refuse, release_all, text};
use crate::{Result, bad};
use pm_api::{Code, OpenDelivery, Refusal, TakenOut};
use serde_json::{Value, json};

const MOST_ISSUES: usize = 15;
/// The task which is done by the push.
pub(crate) const PUSH: &str = "push";

/// The issues which are in a delivery now, in the order of their numbers.
pub(crate) fn issues(tx: &Tx<'_>, delivery: &str) -> Result<Vec<String>> {
    let sql = "SELECT issue FROM delivery_issue WHERE delivery = ?1 AND coalesce(outcome, '') NOT IN ('taken_out', 'planned') ORDER BY length(issue), issue";
    Ok(tx
        .query(sql, &[&delivery])?
        .iter()
        .map(|r| text(r, "issue").to_owned())
        .collect())
}

/// The delivery which carries the issue now and is neither pushed nor given up; what is only planned counts for nothing.
fn carrier(tx: &Tx<'_>, issue: &str) -> Result<Option<String>> {
    let sql = "SELECT d.delivery FROM delivery_issue d JOIN item i ON i.id = d.delivery WHERE d.issue = ?1 AND i.state = 'open'
        AND coalesce(d.outcome, '') NOT IN ('taken_out', 'planned')";
    let row = tx.query(sql, &[&issue])?.pop();
    Ok(row.map(|r| text(&r, "delivery").to_owned()))
}

/// Several deliveries are under way, and one at a time in its full test.
pub(crate) fn may_test(tx: &Tx<'_>, place: &Place) -> Result<()> {
    if !place.is("delivery") || !place.definition(place.at)?.needs_issues_passed {
        return Ok(());
    }
    let sql = "SELECT i.*, t.key FROM item i JOIN task t ON t.item = i.id JOIN item d ON d.id = i.parent
        WHERE d.kind = 'delivery' AND d.state = 'open' AND d.id <> ?1 AND t.key = ?2 AND i.state IN ('doing', 'review') ORDER BY i.id";
    let Some(other) = tx.query(sql, &[&place.issue_id(), &place.key()])?.pop() else {
        return Ok(());
    };
    let since = tx.clock(crate::wake::set_at(tx.connection(), &other, "state")?)?;
    refuse(
        Code::DeliveryOpen,
        format!(
            "{} is under way since {since}: wait for it, or give {} up first.",
            text(&other, "id"),
            text(&other, "parent")
        ),
    )
}

/// Why nobody begins, hands over or leaves out this task.
pub(crate) fn by_the_push(place: &Place) -> Refusal {
    let id = place.issue_id();
    Refusal::new(
        Code::BadTransition,
        format!(
            "{} is done by the push itself: pm delivery push {id} (or give-up).",
            place.name()
        ),
    )
}

fn the_open(tx: &Tx<'_>, id: &str) -> Result<Place> {
    let place = Place::of_owner(tx, id)?;
    if !place.is("delivery") {
        return Err(bad(format!("{id} is no delivery.")));
    }
    if place.issue["state"] != json!("open") {
        return refuse(
            Code::BadTransition,
            format!("{id} is {}.", text(&place.issue, "state").replace('_', " ")),
        );
    }
    Ok(place)
}

/// Why an issue cannot be in a delivery yet: `T1213 is not through: code is in review.`
fn not_through(tx: &Tx<'_>, id: &str) -> Result<Option<String>> {
    let mut place = Place::of_issue(tx, id)?;
    place.at = place.tasks.len();
    if let Some(task) = place.open_before() {
        let state = if task["state"] == json!("review") {
            "in review"
        } else {
            text(task, "state")
        };
        return Ok(Some(format!(
            "{id} is not through: {} is {state}.",
            text(task, "key")
        )));
    }
    if place.issue["state"] != json!("merge-queue") {
        return Ok(Some(format!(
            "{id} is not through: it is {}.",
            text(&place.issue, "state")
        )));
    }
    if place.issue["joined_commit"].is_null() {
        return Ok(Some(format!("{id} is not joined into next.")));
    }
    Ok(None)
}

fn all_problems(tx: &Tx<'_>, delivery: &str) -> Result<Vec<String>> {
    let mut found = Vec::new();
    for issue in issues(tx, delivery)? {
        found.extend(not_through(tx, &issue)?);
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

pub(crate) fn join(tx: &mut Tx<'_>, issue: &str, commit: &str) -> Result<Done> {
    not_empty("commit", commit)?;
    let mut place = Place::of_issue(tx, issue)?;
    place.at = place.tasks.len();
    if place.open_before().is_some()
        || !matches!(text(&place.issue, "state"), "doing" | "merge-queue")
    {
        let why = not_through(tx, issue)?.unwrap_or_default();
        return refuse(Code::NotThrough, why);
    }
    tx.set_item(issue, json!({ "joined_commit": commit }))?;
    Ok(of_item(issue, None))
}

fn put_in(tx: &mut Tx<'_>, delivery: &str, issue: &str) -> Result<()> {
    if let Some(why) = not_through(tx, issue)? {
        return refuse(Code::NotThrough, why);
    }
    if let Some(other) = carrier(tx, issue)?.filter(|o| o != delivery) {
        return refuse(
            Code::CarriedAlready,
            format!("{issue} is carried by {other}: pm delivery remove {other} {issue} first."),
        );
    }
    let key = json!({ "delivery": delivery, "issue": issue });
    if tx.row("delivery_issue", key.clone())?.is_some() {
        tx.update(
            "delivery_issue",
            key,
            json!({ "outcome": null, "red": null, "cause": null, "repeat": null }),
        )?;
    } else {
        tx.insert("delivery_issue", key)?;
    }
    tx.set_item(issue, json!({ "delivery": delivery }))?;
    Ok(())
}

pub(crate) fn open(tx: &mut Tx<'_>, wanted: &OpenDelivery) -> Result<Done> {
    let hours = wanted.hours.unwrap_or(5);
    if !(4..=6).contains(&hours) {
        return Err(bad("The hard stop is 4 to 6 hours after the opening."));
    }
    let chosen = if wanted.issues.is_empty() {
        let through = tx.query("SELECT i.id FROM item i JOIN issue t ON t.item = i.id WHERE i.state = 'merge-queue' AND t.joined_commit IS NOT NULL
            AND NOT EXISTS (SELECT 1 FROM delivery_issue d JOIN item b ON b.id = d.delivery WHERE d.issue = i.id AND b.state = 'open' AND coalesce(d.outcome, '') NOT IN ('taken_out', 'planned'))", &[])?;
        let through: Vec<_> = through.iter().map(|r| text(r, "id")).collect();
        let order = points::of(tx.connection())?;
        order
            .iter()
            .map(|p| p.id.clone())
            .filter(|id| through.contains(&id.as_str()))
            .take(MOST_ISSUES)
            .collect()
    } else {
        wanted.issues.clone()
    };
    if chosen.is_empty() {
        return refuse(
            Code::NotThrough,
            "No issue is through and joined into next, and in no delivery yet.".into(),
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
    crate::requests::add_tasks(tx, &id, &template, false)?;
    for issue in &chosen {
        put_in(tx, &id, issue)?;
    }
    let mut done = of_item(&id, Some(1));
    done.more.insert("issues".into(), json!(chosen));
    done.more
        .insert("warnings".into(), json!(too_many(chosen.len())));
    Ok(done)
}

fn too_many(issues: usize) -> Vec<String> {
    if issues > MOST_ISSUES {
        vec![format!(
            "{issues} issues: more than about {MOST_ISSUES} make a full test hard to bring to an end"
        )]
    } else {
        Vec::new()
    }
}

/// What is in a delivery became another: a test which has passed, waits for its review or is under way has tested something
/// else. Who is at work at it stays, and begins again. `all`: the other tasks as well.
fn test_again(tx: &mut Tx<'_>, roles: &Roles, place: &Place, all: bool) -> Result<()> {
    for task in &place.tasks {
        let looks = |k: &Kind| k.needs_issues_passed;
        if !all && !place.template.task(text(task, "key")).is_some_and(looks) {
            continue;
        }
        let id = text(task, "id");
        match text(task, "state") {
            "done" | "review" => {
                release_all(tx, roles, id, "an issue of the delivery was changed")?
            }
            "doing" => crate::work::end_sessions_at(tx, id)?,
            _ => continue,
        }
        tx.set_item(id, json!({ "state": "todo" }))?;
    }
    Ok(())
}

/// After a change in an issue: when a delivery which is under way carries it, the integration test is due again. Gives that delivery.
pub(crate) fn issue_changed(
    tx: &mut Tx<'_>,
    roles: &Roles,
    issue: &Place,
) -> Result<Option<String>> {
    if !issue.is("issue") {
        return Ok(None);
    }
    let Some(id) = carrier(tx, issue.issue_id())? else {
        return Ok(None);
    };
    test_again(tx, roles, &Place::of_owner(tx, &id)?, false)?;
    Ok(Some(id))
}

pub(crate) fn add(tx: &mut Tx<'_>, roles: &Roles, delivery: &str, issue: &str) -> Result<Done> {
    let place = the_open(tx, delivery)?;
    the_item(tx, issue)?;
    if issues(tx, delivery)?.iter().any(|t| t == issue) {
        return Ok(of_item(delivery, None));
    }
    put_in(tx, delivery, issue)?;
    // Another issue needs cases of its own.
    test_again(tx, roles, &place, true)?;
    let mut done = of_item(delivery, None);
    done.more.insert(
        "warnings".into(),
        json!(too_many(issues(tx, delivery)?.len())),
    );
    Ok(done)
}

pub(crate) fn take_out(
    tx: &mut Tx<'_>,
    roles: &Roles,
    delivery: &str,
    issue: &str,
    taken: &TakenOut,
) -> Result<Done> {
    let place = the_open(tx, delivery)?;
    if !issues(tx, delivery)?.iter().any(|t| t == issue) {
        return refuse(Code::NotFound, format!("{issue} is not in {delivery}."));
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
    leave(tx, delivery, issue, taken)?;
    // It is red: before another delivery takes it, it is repaired and joined again.
    tx.set_item(issue, json!({ "joined_commit": null }))?;
    test_again(tx, roles, &place, false)?;
    Ok(Done {
        reason: Some(taken.red.clone()),
        ..of_item(delivery, None)
    })
}

fn leave(tx: &mut Tx<'_>, delivery: &str, issue: &str, taken: &TakenOut) -> Result<()> {
    let row = json!({ "outcome": "taken_out", "red": taken.red, "cause": taken.cause, "repeat": taken.repeat });
    tx.update(
        "delivery_issue",
        json!({ "delivery": delivery, "issue": issue }),
        row,
    )?;
    tx.set_item(issue, json!({ "delivery": null }))?;
    Ok(())
}

/// An issue which is dropped leaves its delivery.
pub(crate) fn dropped(tx: &mut Tx<'_>, roles: &Roles, issue: &str, why: &str) -> Result<()> {
    let Some(id) = carrier(tx, issue)? else {
        return Ok(());
    };
    let taken = TakenOut {
        red: "dropped".into(),
        cause: why.into(),
        repeat: String::new(),
    };
    leave(tx, &id, issue, &taken)?;
    test_again(tx, roles, &Place::of_owner(tx, &id)?, false)
}

/// What was only meant for a delivery (from the old ledger) is not meant for it any more when it has ended.
fn plan_is_over(tx: &mut Tx<'_>, id: &str) -> Result<()> {
    for row in tx.query(
        "SELECT issue FROM delivery_issue WHERE delivery = ?1 AND outcome = 'planned'",
        &[&id],
    )? {
        tx.delete(
            "delivery_issue",
            json!({ "delivery": id, "issue": row["issue"] }),
        )?;
    }
    Ok(())
}

/// `user`: who pushed.
/// What was cut from the issues of a delivery, at any depth.
#[derive(Default)]
pub(crate) struct Parts {
    /// 完成, 未推送 and in no delivery: pushed with their parent.
    pub along: Vec<String>,
    /// Not 完成: they stop the push.
    open: Vec<String>,
}

impl Parts {
    pub fn refusal(&self, delivery: &str) -> Option<Refusal> {
        let words = self.open.join("、");
        (!self.open.is_empty()).then(|| {
            Refusal::new(
                Code::OpenParts,
                format!("{delivery} 还不能推送：拆分出的 {words} 还没有完成。"),
            )
        })
    }
}

pub(crate) fn parts_of(tx: &Tx<'_>, delivery: &str) -> Result<Parts> {
    let carried = issues(tx, delivery)?;
    let (mut seen, mut look, mut parts) = (carried.clone(), carried, Parts::default());
    let sql =
        "SELECT i.id, i.state FROM item i LEFT JOIN item t ON t.id = i.parent AND t.kind = 'task'
        WHERE i.kind = 'issue' AND (i.parent = ?1 OR t.parent = ?1) ORDER BY length(i.id), i.id";
    while let Some(of) = look.pop() {
        for part in tx.query(sql, &[&of])? {
            let id = text(&part, "id").to_owned();
            if seen.contains(&id) {
                continue;
            }
            seen.push(id.clone());
            look.push(id.clone());
            if OVER.contains(&text(&part, "state")) {
                continue;
            }
            if !sprint::is_through(tx, &id)? || sprint::is_red(tx, &id)? {
                parts.open.push(id);
            } else if carrier(tx, &id)?.is_none() {
                parts.along.push(id);
            }
        }
    }
    parts.along.sort();
    parts.open.sort();
    Ok(parts)
}

/// The part stands in the delivery which pushed it.
fn put_along(tx: &mut Tx<'_>, delivery: &str, part: &str) -> Result<()> {
    let key = json!({ "delivery": delivery, "issue": part });
    // It can have been in this one before, and out of it.
    if tx.row("delivery_issue", key.clone())?.is_none() {
        tx.insert("delivery_issue", key)?;
    }
    tx.set_item(part, json!({ "delivery": delivery }))?;
    Ok(())
}

pub(crate) fn push(
    tx: &mut Tx<'_>,
    id: &str,
    commit: &str,
    confirmed: &[String],
    user: &str,
) -> Result<Done> {
    let place = the_open(tx, id)?;
    let mut problems = Vec::new();
    for task in place
        .tasks
        .iter()
        .filter(|s| text(s, "key") != PUSH && !matches!(text(s, "state"), "done" | "skipped"))
    {
        let state = if task["state"] == json!("review") {
            "in review"
        } else {
            text(task, "state")
        };
        problems.push(format!(
            "{id} cannot be pushed: {} {} is {state}.",
            text(task, "id"),
            text(task, "key")
        ));
    }
    if !problems.is_empty() {
        problems.extend(all_problems(tx, id)?);
        return refuse_all(Code::DeliveryUnfinished, problems);
    }
    all_through(tx, id)?;
    let inside = issues(tx, id)?;
    if inside.is_empty() {
        return refuse(
            Code::DeliveryUnfinished,
            format!("{id} has no issue any more: give it up."),
        );
    }
    let parts = parts_of(tx, id)?;
    if let Some(refusal) = parts.refusal(id) {
        return Err(refusal);
    }
    confirm(tx, id, &place.template.confirm, confirmed)?;
    not_empty("commit", commit)?;
    tx.set_item(
        id,
        json!({ "state": "pushed", "pushed": tx.now, "commit": commit }),
    )?;
    if let Some(task) = place.tasks.iter().find(|t| text(t, "key") == PUSH) {
        tx.set_item(
            text(task, "id"),
            json!({ "state": "done", "submitted_by": user }),
        )?;
    }
    for part in &parts.along {
        put_along(tx, id, part)?;
    }
    for issue in inside.iter().chain(&parts.along) {
        tx.set_item(issue, json!({ "state": "done", "finished": tx.now }))?;
        tx.update(
            "delivery_issue",
            json!({ "delivery": id, "issue": issue }),
            json!({ "outcome": "delivered" }),
        )?;
        sprint::finished(tx, issue, "done", Some(id))?;
    }
    plan_is_over(tx, id)?;
    points::set_priorities(tx)?;
    let mut done = of_item(id, None);
    done.more.insert("issues".into(), json!(inside));
    if !parts.along.is_empty() {
        done.more.insert("parts".into(), json!(parts.along));
    }
    Ok(done)
}

pub(crate) fn give_up(tx: &mut Tx<'_>, roles: &Roles, id: &str, why: &str) -> Result<Done> {
    the_open(tx, id)?;
    reason(why)?;
    for issue in issues(tx, id)? {
        leave(
            tx,
            id,
            &issue,
            &TakenOut {
                red: "the delivery was given up".into(),
                cause: why.into(),
                repeat: String::new(),
            },
        )?;
    }
    plan_is_over(tx, id)?;
    release_tasks(tx, roles, id, "the delivery was given up")?;
    tx.set_item(id, json!({ "state": "given_up", "reason": why }))?;
    Ok(Done {
        reason: Some(why.into()),
        ..of_item(id, None)
    })
}

/// A delivery with its issues, for reading.
pub(crate) const ISSUES: &str = "SELECT t.issue, i.title, i.short, i.state, t.outcome, t.red, t.cause, t.repeat, k.joined_commit
    FROM delivery_issue t JOIN item i ON i.id = t.issue JOIN issue k ON k.item = t.issue WHERE t.delivery = ?1 ORDER BY length(t.issue), t.issue";

pub(crate) fn number_of(row: &Fields, name: &str) -> i64 {
    row.get(name).and_then(Value::as_i64).unwrap_or(0)
}
