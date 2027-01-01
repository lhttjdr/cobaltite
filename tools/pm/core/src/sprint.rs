//! Sprints: one day, one goal, the issues chosen for it (DESIGN.md, 4.4). They begin and end by the clock.

use crate::permissions::Roles;
use crate::requests::{Done, not_empty, of_item, reason, the_item};
use crate::rows::{Fields, Tx};
use crate::templates::Template;
use crate::work::{OVER, refuse, release_all, text};
use crate::{Result, bad, internal};
use pm_api::{Actor, Code, Refusal};
use serde_json::{Value, json};

/// A sprint goes from 09:00 to 09:00, in the zone of the machine.
const BEGINS: &str = "09:00";

/// The day of the sprint in which a moment lies.
pub(crate) fn day_of(tx: &Tx<'_>, at: i64) -> Result<String> {
    let row = tx
        .query(
            "SELECT date(?1, 'unixepoch', 'localtime', '-9 hours') AS day",
            &[&at],
        )?
        .pop();
    row.and_then(|r| r["day"].as_str().map(str::to_owned))
        .ok_or_else(|| internal("no day"))
}

/// `2027-01-20`
pub(crate) fn date_of(tx: &Tx<'_>, at: i64) -> Result<String> {
    let sql = "SELECT date(?1, 'unixepoch', 'localtime') AS day";
    let row = tx.query(sql, &[&at])?.pop().unwrap_or_default();
    Ok(text(&row, "day").to_owned())
}

/// Start and end of a day; None when it is no date.
fn times(tx: &Tx<'_>, day: &str) -> Result<Option<(i64, i64)>> {
    let sql = "SELECT date(?1) AS day, unixepoch(?1 || ' ' || ?2, 'utc') AS start, unixepoch(date(?1, '+1 day') || ' ' || ?2, 'utc') AS stop";
    let Some(row) = tx.query(sql, &[&day, &BEGINS])?.pop() else {
        return Ok(None);
    };
    Ok(
        match (
            row["day"].as_str(),
            row["start"].as_i64(),
            row["stop"].as_i64(),
        ) {
            (Some(same), Some(from), Some(to)) if same == day => Some((from, to)),
            _ => None,
        },
    )
}

pub(crate) fn running(tx: &Tx<'_>) -> Result<Option<String>> {
    let row = tx
        .query(
            "SELECT id FROM item WHERE kind = 'sprint' AND state = 'active'",
            &[],
        )?
        .pop();
    Ok(row.map(|r| text(&r, "id").to_owned()))
}

fn the_sprint(tx: &Tx<'_>, id: &str) -> Result<Fields> {
    let mut item = the_item(tx, id).map_err(|r| {
        if times(tx, id).ok().flatten().is_some() {
            Refusal::new(
                r.error,
                format!("There is no sprint {id} yet: write its goal first."),
            )
        } else {
            r
        }
    })?;
    if item["kind"] != json!("sprint") {
        return Err(bad(format!(
            "{id} is no sprint: it is called by its day, such as 2027-01-01."
        )));
    }
    item.extend(tx.row("sprint", json!({ "item": id }))?.unwrap_or_default());
    Ok(item)
}

fn over(sprint: &Fields) -> Result<()> {
    if OVER.contains(&text(sprint, "state")) {
        return refuse(
            Code::BadTransition,
            format!(
                "The sprint {} is {}.",
                text(sprint, "id"),
                text(sprint, "state")
            ),
        );
    }
    Ok(())
}

fn add(tx: &mut Tx<'_>, day: &str, goal: Option<&str>) -> Result<()> {
    let (from, to) = times(tx, day)?.ok_or_else(|| {
        bad(format!(
            "{day} is no day: a sprint is called by the day it starts, such as 2027-01-01."
        ))
    })?;
    let position = tx.query(
        "SELECT coalesce(max(position), 0) + 1 AS n FROM item WHERE kind = 'sprint'",
        &[],
    )?[0]["n"]
        .clone();
    tx.insert("item", json!({ "id": day, "kind": "sprint", "position": position, "title": format!("Sprint {day}"), "state": "planned" }))?;
    tx.insert(
        "sprint",
        json!({ "item": day, "goal": goal, "from": from, "to": to }),
    )
}

/// A new sprint, not for a day which is over.
fn plan(tx: &mut Tx<'_>, day: &str, goal: Option<&str>) -> Result<()> {
    let today = day_of(tx, tx.now)?;
    if times(tx, day)?.is_some() && *day < *today {
        return Err(bad(format!("{day} is over; today's sprint is {today}.")));
    }
    add(tx, day, goal)
}

pub(crate) fn set_goal(
    tx: &mut Tx<'_>,
    user: &Fields,
    day: &str,
    goal: &str,
    told: Option<&str>,
) -> Result<Done> {
    not_empty("goal", goal)?;
    if tx.row("item", json!({ "id": day }))?.is_none() {
        plan(tx, day, Some(goal))?;
        return Ok(of_item(day, Some(1)));
    }
    let sprint = the_sprint(tx, day)?;
    over(&sprint)?;
    let told = told.filter(|t| !t.trim().is_empty());
    let new = !sprint["goal"].is_null() && sprint["goal"] != json!(goal);
    if new && sprint["state"] == json!("active") && user["kind"] != json!("human") && told.is_none()
    {
        let ends = tx.clock(sprint["to"].as_i64().unwrap_or(0))?;
        return refuse(
            Code::GoalFixed,
            format!(
                "The goal stands until {ends}. Only the user changes it or cancels the sprint (--told \"…\")."
            ),
        );
    }
    tx.set_item(day, json!({ "goal": goal }))?;
    Ok(Done {
        reason: told.map(told_words),
        ..of_item(day, None)
    })
}

/// How the history shows what the user said to the PM: not as an act of the human.
pub(crate) fn told_words(told: &str) -> String {
    format!("told to the PM: {told}")
}

/// How a sprint takes a change of its issues.
enum Scope {
    /// Planned: it is only a plan.
    Plan,
    /// It runs, and its goal is not written yet: still a free choice.
    Free,
    /// It runs: with a reason.
    Runs,
}

fn scope(tx: &Tx<'_>, sprint: &Fields, why: Option<&str>) -> Result<Scope> {
    over(sprint)?;
    if sprint["state"] != json!("active") {
        return Ok(Scope::Plan);
    }
    if sprint["goal"].is_null() {
        return Ok(Scope::Free);
    }
    if why.is_none_or(|w| w.trim().is_empty()) {
        let since = tx.clock(sprint["from"].as_i64().unwrap_or(0))?;
        let next = day_of(tx, sprint["to"].as_i64().unwrap_or(0))?;
        return refuse(
            Code::SprintScope,
            format!(
                "Sprint {} runs since {since}: --why \"…\", or choose it for {next}.",
                text(sprint, "id")
            ),
        );
    }
    Ok(Scope::Runs)
}

pub(crate) fn choose(
    tx: &mut Tx<'_>,
    who: &Actor,
    day: &str,
    issue: &str,
    why: Option<&str>,
) -> Result<Done> {
    // The issues can be chosen before the goal is written.
    if tx.row("item", json!({ "id": day }))?.is_none() {
        plan(tx, day, None)?;
    }
    let sprint = the_sprint(tx, day)?;
    let item = the_item(tx, issue)?;
    if item["kind"] != json!("issue") {
        return Err(bad(format!("{issue} is no issue.")));
    }
    if OVER.contains(&text(&item, "state")) {
        return refuse(
            Code::BadTransition,
            format!(
                "{issue} is {}: there is nothing to choose.",
                text(&item, "state")
            ),
        );
    }
    let row = tx.row("sprint_issue", json!({ "sprint": day, "issue": issue }))?;
    if row.as_ref().is_some_and(|r| r["outcome"].is_null()) {
        return Ok(of_item(issue, None)); // chosen already
    }
    let scope = scope(tx, &sprint, why)?;
    if row.is_some() {
        // Taken out before, and in again.
        tx.update(
            "sprint_issue",
            json!({ "sprint": day, "issue": issue }),
            json!({ "outcome": null, "reason": why }),
        )?;
    } else {
        let chosen = if matches!(scope, Scope::Runs) {
            "later"
        } else {
            "start"
        };
        tx.insert(
            "sprint_issue",
            json!({ "sprint": day, "issue": issue, "chosen": chosen, "by": who.user, "reason": why }),
        )?;
    }
    if !matches!(scope, Scope::Plan) {
        tx.set_item(issue, json!({ "sprint": day }))?;
    }
    Ok(Done {
        reason: why.map(Into::into),
        ..of_item(issue, None)
    })
}

pub(crate) fn unchoose(tx: &mut Tx<'_>, day: &str, issue: &str, why: Option<&str>) -> Result<Done> {
    let sprint = the_sprint(tx, day)?;
    let key = json!({ "sprint": day, "issue": issue });
    if tx
        .row("sprint_issue", key.clone())?
        .is_none_or(|r| !r["outcome"].is_null())
    {
        return refuse(Code::NotFound, format!("{issue} is not chosen for {day}."));
    }
    let scope = scope(tx, &sprint, why)?;
    if matches!(scope, Scope::Runs) {
        tx.update(
            "sprint_issue",
            key,
            json!({ "outcome": "back", "reason": why }),
        )?;
    } else {
        tx.delete("sprint_issue", key)?;
    }
    if !matches!(scope, Scope::Plan) {
        tx.set_item(issue, json!({ "sprint": null }))?;
    }
    Ok(Done {
        reason: why.map(Into::into),
        ..of_item(issue, None)
    })
}

pub(crate) fn set_reached(
    tx: &mut Tx<'_>,
    day: &str,
    reached: bool,
    why: Option<&str>,
) -> Result<Done> {
    let sprint = the_sprint(tx, day)?;
    if !OVER.contains(&text(&sprint, "state")) {
        return refuse(
            Code::BadTransition,
            format!(
                "The sprint {day} is {}: whether its goal was reached is said after its end.",
                text(&sprint, "state")
            ),
        );
    }
    tx.set_item(day, json!({ "reached": reached }))?;
    Ok(Done {
        reason: why.map(Into::into),
        ..of_item(day, None)
    })
}

pub(crate) fn cancel(
    tx: &mut Tx<'_>,
    roles: &Roles,
    day: &str,
    why: &str,
    told: Option<&str>,
) -> Result<Done> {
    let sprint = the_sprint(tx, day)?;
    reason(why)?;
    over(&sprint)?;
    end(tx, roles, &sprint, "cancelled")?;
    tx.set_item(day, json!({ "reason": why }))?;
    let reason = told
        .filter(|t| !t.trim().is_empty())
        .map_or(why.to_owned(), |t| format!("{why} ({})", told_words(t)));
    Ok(Done {
        reason: Some(reason),
        ..of_item(day, None)
    })
}

/// Ends the sprint whose time is over, and begins that of today. Without any sprint there is nothing to begin: the first
/// one is planned by its goal.
pub(crate) fn clock(tx: &mut Tx<'_>, roles: &Roles) -> Result<Done> {
    let due = "SELECT i.id FROM item i JOIN sprint s ON s.item = i.id WHERE i.state IN ('active', 'planned') AND s.\"to\" <= ?1 ORDER BY i.id";
    let mut last = None;
    let mut notices: Vec<crate::chat::Notice> = Vec::new();
    for row in tx.query(due, &[&tx.now])? {
        let day = text(&row, "id").to_owned();
        let sprint = the_sprint(tx, &day)?;
        let reached = sprint["reached"] == json!(1);
        end(tx, roles, &sprint, "closed")?;
        let short = day.get(5..).unwrap_or(&day);
        notices.push(crate::chat::Notice::new(
            format!("sprint:{day}"),
            format!("Sprint {short} 结束：{}", if reached { "达到目标" } else { "未达到目标" }),
        ));
        last = Some(day);
    }
    // By its day: one which was begun by hand, before that, begins none for the day before it.
    let today = day_of(tx, tx.now)?;
    let begun = tx.query(
        "SELECT 1 AS x FROM sprint WHERE item <= ?1 LIMIT 1",
        &[&today],
    )?;
    // One which was begun by hand goes on.
    if !begun.is_empty() && running(tx)?.is_none() {
        if tx.row("item", json!({ "id": today }))?.is_none() {
            add(tx, &today, None)?;
        }
        if the_item(tx, &today)?["state"] == json!("planned") {
            begin(tx, &today)?;
            let goal = the_sprint(tx, &today)?.get("goal").and_then(|v| v.as_str()).unwrap_or_default().to_owned();
            let short = today.get(5..).unwrap_or(&today);
            notices.push(crate::chat::Notice::new(
                format!("sprint:{today}"),
                if goal.is_empty() {
                    format!("Sprint {short} 开始（还没有目标）")
                } else {
                    format!("Sprint {short} 开始，目标：{goal}")
                },
            ));
            last = Some(today);
        }
    }
    Ok(match last {
        Some(day) => {
            let mut done = of_item(&day, None);
            done.notices = notices;
            done
        }
        None => Done {
            id: "clock".into(),
            notices,
            ..Done::default()
        },
    })
}

fn begin(tx: &mut Tx<'_>, day: &str) -> Result<()> {
    tx.set_item(day, json!({ "state": "active" }))?;
    for row in tx.query("SELECT t.issue, i.state FROM sprint_issue t JOIN item i ON i.id = t.issue WHERE t.sprint = ?1 ORDER BY t.issue", &[&day])? {
        if OVER.contains(&text(&row, "state")) {
            // Finished before the sprint began: it was a plan, and is no work of this sprint.
            tx.delete("sprint_issue", json!({ "sprint": day, "issue": row["issue"] }))?;
        } else {
            tx.set_item(text(&row, "issue"), json!({ "sprint": day }))?;
        }
    }
    Ok(())
}

/// Is every task of an issue done or left out, so that it is 完成 on the board, also before its push?
pub(crate) fn is_through(tx: &Tx<'_>, issue: &str) -> Result<bool> {
    let sql = "SELECT count(*) AS n, sum(state = 'done') AS done, sum(state IN ('done', 'skipped', 'unrecorded')) AS over
        FROM item WHERE parent = ?1 AND kind = 'task'";
    let tasks = tx.query(sql, &[&issue])?.pop().unwrap_or_default();
    let number = |name: &str| tasks[name].as_i64().unwrap_or(0);
    if number("done") == 0 || number("over") < number("n") {
        return Ok(false);
    }
    if crate::workflow::Workflows::of(tx.connection())?.done_before_push {
        return Ok(true);
    }
    let place = crate::work::Place::of_owner(tx, issue)?;
    Ok(place.template.finish == crate::templates::Finish::Direct)
}

/// Taken out of a delivery with its red, and not joined again: it waits for its repair, whatever its tasks say.
pub(crate) fn is_red(tx: &Tx<'_>, issue: &str) -> Result<bool> {
    let sql = "SELECT 1 AS x FROM issue_link d JOIN issue i ON i.item = d.\"to\"
        WHERE d.\"to\" = ?1 AND d.kind = 'contains' AND d.until IS NOT NULL AND d.red <> '' AND d.repeat <> '' AND i.joined_commit IS NULL";
    Ok(!tx.query(sql, &[&issue])?.is_empty())
}

/// What is not done goes back to the backlog: a change of place, not of state.
fn end(tx: &mut Tx<'_>, roles: &Roles, sprint: &Fields, state: &str) -> Result<()> {
    let day = text(sprint, "id").to_owned();
    for row in tx.query(
        "SELECT issue FROM sprint_issue WHERE sprint = ?1 AND outcome IS NULL ORDER BY issue",
        &[&day],
    )? {
        let issue = text(&row, "issue");
        if is_through(tx, issue)? && !is_red(tx, issue)? {
            // 完成, 未推送: it was done here, and stays here until the push.
            let key = json!({ "sprint": day, "issue": issue });
            tx.update("sprint_issue", key, json!({ "outcome": "done" }))?;
            continue;
        }
        let (red, cause) = last_red(tx, issue)?;
        tx.update(
            "sprint_issue",
            json!({ "sprint": day, "issue": issue }),
            json!({ "outcome": "back", "red": red, "cause": cause }),
        )?;
        if tx
            .row("issue", json!({ "item": issue }))?
            .is_some_and(|t| t["sprint"] == json!(day))
        {
            tx.set_item(issue, json!({ "sprint": null }))?;
        }
    }
    tx.set_item(&day, json!({ "state": state }))?;
    close(tx, roles, &day)
}

/// Report and retrospective are the work of an issue of their own: the sprint has no tasks.
fn close(tx: &mut Tx<'_>, roles: &Roles, day: &str) -> Result<()> {
    let Ok((template, _)) = Template::newest(tx, "sprint") else {
        return Ok(()); // before `main` has given the types
    };
    let title = format!("Sprint {} 收尾", day.get(5..).unwrap_or(day));
    let issue = pm_api::NewIssue {
        title,
        template: template.name.clone(),
        ..Default::default()
    };
    let id = crate::requests::new_issue(tx, &issue)?.id;
    tx.set_item(
        &id,
        json!({ "state": "doing", "started": tx.now, "size": "S", "estimate_h": 1 }),
    )?;
    crate::work::link(tx, "server", &id, day, "relates")?;
    // The report is the PM's own, without a dispatch; the coach follows.
    let first = template.task.first().and_then(|s| s.author.first());
    let Some(role) = first.filter(|r| roles.many(r)) else {
        return Ok(());
    };
    if let Some(user) = crate::people::of_single(tx, role)? {
        let number = tx.next_number("assignment")?;
        let task = crate::names::task_id(&id, 1);
        tx.insert("assignment", json!({ "number": number, "user": user, "task": task, "duty": "author", "since": tx.now }))?;
    }
    Ok(())
}

/// The last thing that was wrong with an issue: from the delivery it was taken out of, or its last return, whichever is later.
fn last_red(tx: &Tx<'_>, issue: &str) -> Result<(Value, Value)> {
    let taken = tx.query(
        "SELECT t.red, t.cause, d.opened AS at FROM issue_link t JOIN delivery d ON d.item = t.\"from\" WHERE t.\"to\" = ?1 AND t.kind = 'contains' AND t.until IS NOT NULL ORDER BY d.opened DESC LIMIT 1",
        &[&issue],
    )?;
    let returned = tx.query(
        "SELECT text AS red, cause, at FROM review WHERE verdict = 'return' AND item IN (SELECT id FROM item WHERE parent = ?1) ORDER BY number DESC LIMIT 1",
        &[&issue],
    )?;
    let last = taken
        .into_iter()
        .chain(returned)
        .max_by_key(|r| r["at"].as_i64());
    Ok(last.map_or((Value::Null, Value::Null), |r| {
        (r["red"].clone(), r["cause"].clone())
    }))
}

/// An issue was finished: it counts in the running sprint, also when nobody chose it.
pub(crate) fn finished(
    tx: &mut Tx<'_>,
    issue: &str,
    outcome: &str,
    delivery: Option<&str>,
) -> Result<()> {
    let Some(day) = running(tx)? else {
        return Ok(());
    };
    let key = json!({ "sprint": day, "issue": issue });
    if tx.row("sprint_issue", key.clone())?.is_some() {
        tx.update(
            "sprint_issue",
            key,
            json!({ "outcome": outcome, "delivery": delivery }),
        )?;
    } else if outcome == "done" && !was_done(tx, issue, delivery)? {
        tx.insert("sprint_issue", json!({ "sprint": day, "issue": issue, "chosen": "not", "outcome": outcome, "delivery": delivery }))?;
    }
    Ok(())
}

/// It counts in the sprint in which its tasks were done, not once more in that of its push: that one is told there.
fn was_done(tx: &mut Tx<'_>, issue: &str, delivery: Option<&str>) -> Result<bool> {
    let sql = "SELECT t.sprint FROM sprint_issue t JOIN issue i ON i.item = t.issue WHERE t.issue = ?1 AND t.outcome = 'done' AND i.sprint = t.sprint";
    let Some(row) = tx.query(sql, &[&issue])?.pop() else {
        return Ok(false);
    };
    let key = json!({ "sprint": row["sprint"], "issue": issue });
    tx.update("sprint_issue", key, json!({ "delivery": delivery }))?;
    Ok(true)
}

/// A finished issue goes on: in the running sprint it is not done any more.
pub(crate) fn opened_again(tx: &mut Tx<'_>, issue: &str) -> Result<()> {
    let Some(day) = running(tx)? else {
        return Ok(());
    };
    let key = json!({ "sprint": day, "issue": issue });
    match tx.row("sprint_issue", key.clone())? {
        Some(row) if row["chosen"] == json!("not") => tx.delete("sprint_issue", key)?,
        Some(_) => {
            tx.update(
                "sprint_issue",
                key,
                json!({ "outcome": null, "delivery": null }),
            )?;
        }
        None => {}
    }
    Ok(())
}

/// Frees whoever has a task below an item.
pub(crate) fn release_tasks(tx: &mut Tx<'_>, roles: &Roles, of: &str, why: &str) -> Result<()> {
    for task in tx.query(
        "SELECT id FROM item WHERE parent = ?1 AND kind = 'task' ORDER BY position",
        &[&of],
    )? {
        release_all(tx, roles, text(&task, "id"), why)?;
    }
    Ok(())
}

/// Mirror mode: a sprint for each day which the files name, in the state which the clock gives. Goals are not touched, and
/// no tasks are made. Gives the days which were changed one after the other; the caller ends each change.
pub(crate) fn mirror(
    tx: &mut Tx<'_>,
    days: &std::collections::BTreeSet<String>,
) -> Result<Vec<String>> {
    let today = day_of(tx, tx.now)?;
    let mut all: std::collections::BTreeSet<String> = days
        .iter()
        .filter(|d| times(tx, d).is_ok_and(|t| t.is_some()))
        .cloned()
        .collect();
    all.extend(
        tx.query("SELECT id FROM item WHERE kind = 'sprint'", &[])?
            .iter()
            .map(|r| text(r, "id").to_owned()),
    );
    let mut changed = Vec::new();
    for day in all {
        let state = if *day < *today {
            "closed"
        } else if day == today {
            "active"
        } else {
            "planned"
        };
        let have = tx.row("item", json!({ "id": day }))?;
        if have.is_none() {
            add(tx, &day, None)?;
        }
        if have.is_none_or(|h| h["state"] != json!(state) && h["state"] != json!("cancelled")) {
            tx.set_item(&day, json!({ "state": state }))?;
            changed.push(day);
        }
    }
    Ok(changed)
}

fn told(code: Code, message: String) -> Refusal {
    Refusal::new(code, message)
}

/// 开始 Sprint: what the clock does at 09:00, at most a day before it.
pub(crate) fn start_by_hand(tx: &mut Tx<'_>, day: &str) -> Result<Done> {
    let no = |words: String| told(Code::BadTransition, words);
    if tx.row("item", json!({ "id": day }))?.is_none() {
        return Err(told(
            Code::SprintScope,
            format!("Sprint {day} 还没有事项，不能开始。"),
        ));
    }
    let sprint = the_sprint(tx, day)?;
    match text(&sprint, "state") {
        "planned" => {}
        "active" => return Ok(of_item(day, None)),
        _ => return Err(no(format!("Sprint {day} 已经结束，不能再开始。"))),
    }
    if let Some(other) = running(tx)? {
        return Err(no(format!("Sprint {other} 还在进行，先结束它。")));
    }
    let from = sprint["from"].as_i64().unwrap_or(0);
    // A later one would keep those of the days before it from beginning.
    if from - tx.now > 24 * 3600 {
        return Err(no(format!("Sprint {day} 最早可以提前一天开始。")));
    }
    let open = "SELECT 1 AS x FROM sprint_issue t JOIN item i ON i.id = t.issue WHERE t.sprint = ?1 AND t.outcome IS NULL AND i.state NOT IN ('done', 'dropped')";
    if tx.query(open, &[&day])?.is_empty() {
        return Err(told(
            Code::SprintScope,
            format!("Sprint {day} 还没有事项，不能开始。"),
        ));
    }
    begin(tx, day)?;
    if from > tx.now {
        tx.set_item(day, json!({ "from": tx.now }))?;
    }
    Ok(of_item(day, None))
}

/// 结束 Sprint: what the clock does at 09:00, earlier; and whether the goal was reached.
pub(crate) fn end_by_hand(
    tx: &mut Tx<'_>,
    roles: &Roles,
    day: &str,
    reached: bool,
    why: Option<&str>,
) -> Result<Done> {
    let why = why.filter(|w| !w.trim().is_empty());
    if running(tx)?.as_deref() != Some(day) {
        return Err(told(
            Code::BadTransition,
            format!("Sprint {day} 没有在进行，不能结束。"),
        ));
    }
    let sprint = the_sprint(tx, day)?;
    end(tx, roles, &sprint, "closed")?;
    tx.set_item(
        day,
        json!({ "reached": reached, "reason": why, "to": tx.now }),
    )?;
    Ok(Done {
        reason: why.map(Into::into),
        ..of_item(day, None)
    })
}
