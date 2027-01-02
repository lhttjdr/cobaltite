//! What the user writes on the board (DESIGN.md, 4.1, 4.4, 7.4; slice B-3): a task moved by a transition of `workflow.toml`, 受阻,
//! an issue put into a sprint. The screens show these refusals as they are, so they are in Chinese.
//!
//! `workflow.toml` says which transitions there are and what each needs. What follows from one (who is free again, which later
//! tasks begin anew, what becomes of a delivery) is the matter of `work.rs`, as when an agent does it.

use crate::delivery::PUSH;
use crate::permissions::Roles;
use crate::requests::{Done, entry, of_item, the_item};
use crate::rows::{Fields, Outside, Tx, field_versions, fields, query};
use crate::work::{self, OVER, Place, refuse, text};
use crate::workflow::{Asked, HUMAN, Transition, Workflow, Workflows};
use crate::{Result, bad, delivery, sprint};
use pm_api::board::{Category, Flag, Need, WaitsFor};
use pm_api::change::{Move, SetFlag};
use pm_api::{Actor, Code, Duty, Refusal, Request};
use rusqlite::Connection;
use serde_json::{Value, json};
use std::collections::HashMap;

/// While the files of the ledger rule nothing is written on the board, the goal of a sprint neither. (The PM can write that one:
/// it is in no file.)
pub(crate) fn is_of_the_files(tx: &Tx<'_>, who: &Actor, request: &Request) -> Result<()> {
    if crate::chat::is_chat(request) {
        return Ok(());
    }
    let on_the_board = match request {
        Request::Move { .. }
        | Request::SetFlag { .. }
        | Request::TakeFlag { .. }
        | Request::StartSprint { .. }
        | Request::EndSprint { .. } => true,
        Request::SetGoal { .. }
        | Request::SetReached { .. }
        | Request::ChooseIssue { .. }
        | Request::UnchooseIssue { .. }
        | Request::Comment { .. } => who.user == HUMAN,
        _ => false,
    };
    if on_the_board && crate::ledger::mirrors(tx)? {
        return refuse(Code::Mirror, "现在以台账文件为准，切换后可用".into());
    }
    Ok(())
}

/// Refuses a change of a field which somebody changed after it was read (7.4).
pub(crate) fn is_as_read(tx: &Tx<'_>, id: &str, field: &str, read: Option<i64>) -> Result<()> {
    let (Some(read), Some(item)) = (read, tx.row("item", json!({ "id": id }))?) else {
        return Ok(());
    };
    let have = item["version"].as_i64().unwrap_or(0);
    if read > have {
        return Err(bad(format!(
            "{id} 现在是第 {have} 版，还没有第 {read} 版。"
        )));
    }
    let versions = field_versions(&item)?;
    let last = |n: usize| versions.get(field).and_then(|v| v[n].as_i64()).unwrap_or(0);
    if last(0) <= read {
        return Ok(());
    }
    let sql = "SELECT u.name, strftime('%H:%M', c.at, 'unixepoch', 'localtime') AS at FROM change c JOIN user u ON u.id = c.user WHERE c.seq = ?1";
    let by = tx.query(sql, &[&last(1)])?.pop().unwrap_or_default();
    let what = match field {
        "goal" => "目标",
        "sprint" => "Sprint",
        _ => "状态",
    };
    let now = if field == "sprint" {
        let sql = "SELECT t.sprint FROM sprint_issue t JOIN item i ON i.id = t.sprint
            WHERE t.issue = ?1 AND t.outcome IS NULL AND i.state IN ('active', 'planned') ORDER BY i.state LIMIT 1";
        let row = tx.query(sql, &[&id])?.pop();
        Some(row.map_or(Value::Null, |r| r["sprint"].clone()))
    } else {
        let row = tx.row("sprint", json!({ "item": id }))?;
        row.and_then(|s| s.get(field).cloned())
    };
    // A screen knows the states of `workflow.toml` only.
    let now = match tx.row("task", json!({ "item": id }))? {
        Some(task) if field == "state" => {
            let flows = Workflows::of(tx.connection())?;
            let flow = flows.for_kind(text(&task, "key"));
            let mut row = item.clone();
            row.extend(task);
            Some(json!(state_of(flow, &row)))
        }
        _ => now,
    };
    let mut current = fields(json!({ "version": have }));
    current.insert(field.into(), now.unwrap_or_else(|| item[field].clone()));
    Err(Refusal {
        current: Some(Value::Object(current)),
        ..Refusal::new(
            Code::VersionConflict,
            format!(
                "{id} 的{what}在 {} 被{}改过（现在第 {have} 版，您看到的是第 {read} 版）。请看过现在的内容再改。",
                text(&by, "at"),
                text(&by, "name")
            ),
        )
    })
}

// A task and its workflow

/// A task with all that its transitions ask for.
struct Desk {
    /// Its number on the board, for the messages.
    shown: String,
    place: Place,
    flows: Workflows,
    /// The state by the workflow.
    state: String,
    flags: Vec<String>,
    role: String,
    own: bool,
    worked: bool,
    later: bool,
    ended: bool,
    parts_open: bool,
    carried_open: bool,
}

/// The state in which a task is: the one which was kept for it, else that of `workflow.toml` for the state of its row.
pub(crate) fn state_of<'w>(flow: &'w Workflow, task: &Fields) -> &'w str {
    let kept = flow
        .states
        .iter()
        .find(|s| s.as_str() == text(task, "workflow_state"));
    kept.map_or_else(|| shown(flow, text(task, "state")), String::as_str)
}

/// The state of `workflow.toml` for that of a row.
pub(crate) fn shown<'w>(flow: &'w Workflow, row: &str) -> &'w str {
    let gates = &flow.gates;
    match row {
        "review" => &gates.submit,
        "done" | "unrecorded" => &gates.pass,
        "returned" => &gates.r#return,
        "doing" | "blocked" => &gates.begun,
        "skipped" => &gates.left_out,
        _ => &flow.start,
    }
}

fn place_of(tx: &Tx<'_>, task: &str) -> Result<Place> {
    match tx.row("item", json!({ "id": task }))? {
        Some(row) if row["kind"] == json!("task") => Place::of(tx, task),
        _ => refuse(Code::NotFound, format!("没有任务 {task}。")),
    }
}

/// The delivery whose 推送 this is.
fn push_of(tx: &Tx<'_>, task: &str) -> Result<Option<String>> {
    if !task.starts_with('B') {
        return Ok(None);
    }
    let place = place_of(tx, task)?;
    Ok(place.is_push().then(|| place.issue_id().to_owned()))
}

/// 受阻 at a delivery, at an issue which it carries or at a task of one: it is not pushed.
fn blocked_in(tx: &Tx<'_>, of: &str) -> Result<Option<Refusal>> {
    let mut inside = delivery::issues(tx, of)?;
    inside.extend(delivery::parts_of(tx, of)?.along);
    inside.push(of.to_owned());
    let flags = open_flags(tx.connection())?;
    let mut found: Vec<_> = flags
        .iter()
        .filter(|(item, _)| inside.iter().any(|i| i == crate::names::owner_of(item)))
        .map(|(item, f)| format!("{item} 受阻（{}）", f.reason.as_deref().unwrap_or_default()))
        .collect();
    found.sort();
    Ok((!found.is_empty()).then(|| {
        let words = format!("{of} 还不能推送：{}。", found.join("、"));
        Refusal::new(Code::Flagged, words)
    }))
}

/// The same for `pm delivery push`.
pub(crate) fn may_push(tx: &Tx<'_>, of: &str) -> Result<()> {
    blocked_in(tx, of)?.map_or(Ok(()), Err)
}

/// What a type asks to be confirmed, in words.
fn confirmed_as(id: &str) -> &str {
    match id {
        "docs-read" => "文档都读过，和改动一致",
        "precheck-clean" => "推送前的检查没有问题",
        "compile-check-rust" => "Rust 编译检查通过",
        "compile-check-java" => "Java 编译检查通过",
        "full-test-green" => "全部测试通过",
        "output-read" => "测试输出读过",
        _ => id,
    }
}

/// What has to be confirmed when a task is handed over, or a delivery is pushed.
pub(crate) fn confirms(connection: &Connection, task: &str) -> Result<Vec<pm_api::board::Named>> {
    let outside = Outside::default();
    let tx = Tx::look(connection, &outside, 0)?;
    let ids = if let Some(of) = push_of(&tx, task)? {
        Place::of_owner(&tx, &of)?.template.confirm
    } else {
        let place = place_of(&tx, task)?;
        place.definition(place.at)?.confirm.clone()
    };
    let one = |id: &String| crate::board::named(id, confirmed_as(id));
    Ok(ids.iter().map(one).collect())
}

/// Said with a push, and no reason against it: what was cut from its issues and is not done is work of its own.
pub(crate) fn hint(connection: &Connection, task: &str) -> Result<Option<String>> {
    let outside = Outside::default();
    let tx = Tx::look(connection, &outside, 0)?;
    let Some(of) = push_of(&tx, task)? else {
        return Ok(None);
    };
    let parts = delivery::parts_of(&tx, &of)?;
    let words: Vec<_> = [
        ("还没有完成的拆分", parts.open),
        (
            "完成了但没有合入 next、不会一起推送的拆分",
            parts.not_joined,
        ),
    ]
    .into_iter()
    .filter(|(_, ids)| !ids.is_empty())
    .map(|(what, ids)| format!("{what}：{}", ids.join("、")))
    .collect();
    Ok((!words.is_empty()).then(|| words.join("；")))
}

/// Refuses while one of them was not said.
fn all_confirmed(asked: &[String], given: &[String]) -> Result<()> {
    let missing: Vec<_> = asked.iter().filter(|a| !given.contains(a)).collect();
    if missing.is_empty() {
        return Ok(());
    }
    let words: Vec<_> = missing.iter().map(|m| confirmed_as(m)).collect();
    Err(Refusal {
        details: missing.into_iter().cloned().collect(),
        ..Refusal::new(
            Code::ConfirmMissing,
            format!("要先确认：{}。", words.join("；")),
        )
    })
}

/// What keeps a delivery from its push.
fn stops_push(tx: &Tx<'_>, of: &str) -> Result<Option<(Need, Refusal)>> {
    let place = Place::of_owner(tx, of)?;
    if let Some(refusal) = blocked_in(tx, of)? {
        return Ok(Some((Need::Free, refusal)));
    }
    let is_open = |t: &&Fields| {
        text(t, "key") != PUSH && !matches!(text(t, "state"), "done" | "skipped" | "unrecorded")
    };
    let open: Vec<_> = place.tasks.iter().filter(is_open).collect();
    if !open.is_empty() {
        let open: Vec<_> = open.iter().map(|t| text(t, "title")).collect();
        let words = format!("{of} 还不能推送：{}还没有完成。", open.join("、"));
        let refusal = Refusal::new(Code::DeliveryUnfinished, words);
        return Ok(Some((Need::BeforeDone, refusal)));
    }
    if let Err(refusal) = delivery::all_through(tx, of) {
        let words = format!("{of} 还不能推送：包含的事项还没有完成，或还没有并入 next。");
        let refusal = Refusal {
            message: words,
            ..refusal
        };
        return Ok(Some((Need::CarriedDone, refusal)));
    }
    Ok(None)
}

/// 推送 of a delivery: with its commit, or with the tip of `main`.
fn push(tx: &mut Tx<'_>, roles: &Roles, user: &Fields, of: &str, by: &Move) -> Result<Done> {
    let flows = Workflows::of(tx.connection())?;
    let place = Place::of_owner(tx, of)?;
    if text(&place.issue, "state") != "open" {
        return refuse(Code::BadTransition, format!("{of} 已经推送或已经放弃。"));
    }
    let way = flows
        .for_kind(PUSH)
        .transitions
        .iter()
        .find(|t| t.id == by.transition);
    let to = |c: Category| way.is_some_and(|t| flows.state(&t.to).is_some_and(|s| s.category == c));
    let Some(way) = way.filter(|_| to(Category::Done) || to(Category::Out)) else {
        return Err(bad(format!("{of} 的推送不能“{}”。", by.transition)));
    };
    let role = text(user, "role");
    if user["kind"] != json!("human") && !way.roles.contains(role) {
        return refuse(
            Code::NotAllowed,
            format!("{role} 不能对 {of} 的推送做“{}”。", way.label),
        );
    }
    if to(Category::Out) {
        // Without its push a delivery is given up.
        let why = by.why.as_deref().unwrap_or_default().trim();
        if why.is_empty() {
            return refuse(Code::ReasonMissing, format!("“{}”要写原因。", way.label));
        }
        return delivery::give_up(tx, roles, of, why);
    }
    if let Some((_, refusal)) = stops_push(tx, of)? {
        return Err(refusal);
    }
    all_confirmed(&place.template.confirm, &by.confirm)?;
    let given = by
        .commit
        .as_deref()
        .map(str::trim)
        .filter(|c| !c.is_empty());
    let commit = match given.map(str::to_owned).or_else(|| tx.tip_of_main()) {
        Some(commit) => commit,
        None => {
            return refuse(
                Code::SummaryMissing,
                "读不到 main 的最新提交：请写上推送的提交号。".into(),
            );
        }
    };
    let mut done = delivery::push(tx, of, &commit, &by.confirm, text(user, "id"))?;
    done.reason = Some(commit.clone());
    done.more.insert("commit".into(), json!(commit));
    done.more.insert("transition".into(), json!(way.id));
    done.more.insert("label".into(), json!(way.label));
    done.more.insert("state".into(), json!(way.to));
    done.more
        .entry("notices".to_owned())
        .or_insert_with(|| json!(0));
    Ok(done)
}

impl Desk {
    fn of(tx: &Tx<'_>, user: &Fields, task: &str) -> Result<Desk> {
        let (number, place) = (task.to_owned(), place_of(tx, task)?);
        let task = text(&place.tasks[place.at], "id");
        let flows = Workflows::of(tx.connection())?;
        let state = state_of(flows.for_kind(place.key()), &place.tasks[place.at]).to_owned();
        let me = text(user, "id");
        let human = user["kind"] == json!("human");
        let duty = |at: &Fields| -> Result<bool> {
            let sql =
                "SELECT 1 AS x FROM assignment WHERE user = ?1 AND task = ?2 AND until IS NULL";
            Ok(!tx.query(sql, &[&me, &text(at, "id")])?.is_empty())
        };
        // The human is bound to no task, and so has none which comes later.
        let mut later = human;
        for after in &place.tasks[place.at + 1..] {
            later |= duty(after)?;
        }
        let author = work::open_assignment(tx, task, Duty::Author)?;
        let ended = match &author {
            Some(author) => work::agent_has_ended(tx, text(author, "user"))?,
            None => false,
        };
        let parts = "SELECT id, state FROM item WHERE parent = ?1";
        let parts = tx.query(parts, &[&task])?;
        let worked = work::had_duty(tx, task, Duty::Author, me)?;
        let over = |p: &Fields| OVER.contains(&text(p, "state"));
        Ok(Desk {
            flags: flags_at(tx.connection(), &place)?,
            role: if human { HUMAN } else { text(user, "role") }.to_owned(),
            own: duty(&place.tasks[place.at])?,
            worked,
            shown: number,
            later,
            ended,
            parts_open: !parts.iter().all(over),
            carried_open: place.is("delivery")
                && delivery::all_through(tx, place.issue_id()).is_err(),
            place,
            flows,
            state,
        })
    }

    fn flow(&self) -> &Workflow {
        self.flows.for_kind(self.place.key())
    }

    fn asked(&self) -> Asked<'_> {
        Asked {
            kind: self.place.key(),
            state: &self.state,
            flags: &self.flags,
            role: &self.role,
            own: self.own,
            worked: self.worked,
            later: self.later,
            ended: self.ended,
            before_open: self.place.open_before().is_some(),
            parts_open: self.parts_open,
            carried_open: self.carried_open,
        }
    }

    fn missing(&self, transition: &Transition) -> Vec<Need> {
        self.flows.missing(&transition.needs, &self.asked())
    }

    fn label(&self, state: &str) -> String {
        let known = self.flows.state(state);
        known.map_or(state, |s| s.label.as_str()).to_owned()
    }

    fn category(&self, state: &str) -> Category {
        self.flows
            .state(state)
            .map_or(Category::Todo, |s| s.category)
    }

    /// The id of its row.
    fn row(&self) -> &str {
        text(&self.place.tasks[self.place.at], "id")
    }

    /// The transition which is asked for, when the user may do it now.
    fn judge(&self, tx: &Tx<'_>, by: &Move) -> Result<Transition> {
        let (id, state) = (&self.shown, self.label(&self.state));
        let flow = self.flow();
        let from_here = |t: &&Transition| t.from.contains(&self.state);
        let Some(found) = flow
            .transitions
            .iter()
            .filter(from_here)
            .find(|t| t.id == by.transition)
        else {
            let named = flow.transitions.iter().find(|t| t.id == by.transition);
            let there: Vec<_> = flow.transitions.iter().filter(from_here).collect();
            let there: Vec<_> = there.iter().map(|t| t.label.as_str()).collect();
            return refuse(
                Code::BadTransition,
                format!(
                    "{id} 现在是“{state}”，不能“{}”。可以做的：{}。",
                    named.map_or(&by.transition, |t| &t.label),
                    there.join("、")
                ),
            );
        };
        let label = &found.label;
        // The user may carry out every one.
        if self.role != HUMAN && !found.roles.contains(&self.role) {
            let may: Vec<_> = found.roles.iter().map(String::as_str).collect();
            return refuse(
                Code::NotAllowed,
                format!(
                    "{} 不能对 {id} 做“{label}”：可以做的是 {}。",
                    self.role,
                    may.join("、")
                ),
            );
        }
        if let Some(need) = self.missing(found).first() {
            let (code, why) = self.why(tx, *need)?;
            return refuse(code, format!("{id} 现在不能“{label}”：{why}。"));
        }
        let given = |words: &Option<String>| words.as_ref().is_some_and(|w| !w.trim().is_empty());
        if found.needs.contains(&Need::Reason) && !given(&by.why) {
            return refuse(Code::ReasonMissing, format!("“{label}”要写原因。"));
        }
        if found.needs.contains(&Need::Summary) && !given(&by.what) {
            return refuse(
                Code::SummaryMissing,
                format!("“{label}”要写要点：做了什么，几句话。"),
            );
        }
        Ok(found.clone())
    }

    /// Why it cannot be done now, as far as it is known.
    fn why(&self, tx: &Tx<'_>, need: Need) -> Result<(Code, String)> {
        Ok(match need {
            Need::Own => (Code::NotAssigned, "不是自己的任务".into()),
            Need::OtherUser => (Code::OwnWork, "是自己做的，要由别人评审".into()),
            Need::Later => (Code::NotAssigned, "只有后面任务的人可以退回".into()),
            Need::Free => {
                let flags = open_flags(tx.connection())?;
                let of = |item: &str| flags.get(item).map(|f| (item.to_owned(), f.clone()));
                let flag = of(self.row()).or_else(|| of(self.place.issue_id()));
                let words = flag
                    .map(|(item, f)| format!("{item} 受阻（{}）", f.reason.unwrap_or_default()));
                (Code::Flagged, words.unwrap_or_else(|| "受阻".into()))
            }
            Need::BeforeDone => {
                let open = self.place.open_before();
                let words = open.map(|s| {
                    let flow = self.flows.for_kind(text(s, "key"));
                    let state = self.label(state_of(flow, s));
                    format!("前面的 {} {} 是“{state}”", text(s, "id"), text(s, "title"))
                });
                (Code::TaskOrder, words.unwrap_or_default())
            }
            Need::PartsDone => (Code::OpenParts, "从它拆分出的事项还没有完成".into()),
            Need::CarriedDone => (Code::DeliveryUnfinished, "包含的事项还没有完成".into()),
            _ => (Code::BadRequest, "还缺少条件".into()),
        })
    }
}

/// What stops the user at each transition of a task, by its id. A button with one is grey and says so.
pub(crate) fn stops(
    connection: &Connection,
    task: &str,
    now: i64,
) -> Result<HashMap<String, Need>> {
    let outside = Outside::default();
    let tx = Tx::look(connection, &outside, now)?;
    let Some(user) = tx.row("user", json!({ "id": HUMAN }))? else {
        return Ok(HashMap::new());
    };
    if let Some(of) = push_of(&tx, task)? {
        let need = stops_push(&tx, &of)?.map(|n| n.0);
        let way = need.map(|n| (PUSH.to_owned(), n));
        return Ok(way.into_iter().collect());
    }
    let desk = Desk::of(&tx, &user, task)?;
    let first = |t: &Transition| Some((t.id.clone(), *desk.missing(t).first()?));
    Ok(desk.flow().transitions.iter().filter_map(first).collect())
}

/// Does this transition need the checks of the type? They run before the change.
pub(crate) fn needs_checks(tx: &Tx<'_>, task: &str, by: &Move) -> Result<bool> {
    if push_of(tx, task)?.is_some() {
        return Ok(false); // the push looks at itself
    }
    let place = place_of(tx, task)?;
    let flows = Workflows::of(tx.connection())?;
    let mut all = flows.for_kind(place.key()).transitions.iter();
    Ok(all.any(|t| t.id == by.transition && t.needs.contains(&Need::Checks)))
}

/// One transition of a task.
pub(crate) fn shift(
    tx: &mut Tx<'_>,
    roles: &Roles,
    user: &Fields,
    who: &Actor,
    task: &str,
    by: &Move,
) -> Result<Done> {
    if let Some(of) = push_of(tx, task)? {
        is_as_read(tx, task, "state", by.version)?;
        return push(tx, roles, user, &of, by);
    }
    let desk = Desk::of(tx, user, task)?;
    let number = task;
    let task = desk.row();
    is_as_read(tx, task, "state", by.version)?;
    let place = &desk.place;
    if place.is("delivery") && text(&place.issue, "state") != "open" {
        return refuse(
            Code::BadTransition,
            format!(
                "{} 已经推送或已经放弃，它的任务不能再改。",
                place.issue_id()
            ),
        );
    }
    let way = desk.judge(tx, by)?;
    if place.is("issue") && place.issue["state"] == json!("dropped") {
        return refuse(
            Code::BadTransition,
            format!("{} 是“不做”，先恢复事项。", place.issue_id()),
        );
    }
    let why = by.why.as_deref().unwrap_or_default().trim();
    let what = by.what.as_deref().unwrap_or_default().trim();
    use Category as C;
    // A verdict is that of the reviewer who was given it; the user is bound to none.
    let from = desk.category(&desk.state);
    if from == C::Review && way.needs.contains(&Need::OtherUser) && desk.role != HUMAN {
        work::may_judge(tx, roles, user, place)?;
    }
    let mut done = match (from, desk.category(&way.to)) {
        (C::Todo, to @ (C::Doing | C::Review)) => begin(tx, roles, user, who, &desk, by, to)?,
        (C::Doing, to @ (C::Review | C::Done)) => hand_over(tx, roles, &desk, who, by, to)?,
        (C::Review, C::Done) => {
            work::add_review(tx, &place.tasks[place.at], who, "pass", what, None)?;
            let accepted = crate::surface::accept(tx, task, tx.now)?;
            work::release_all(tx, roles, task, "passed")?;
            tx.set_item(task, json!({ "state": "done" }))?;
            let mut done = of_item(task, None);
            done.more.insert("notices".into(), json!(accepted));
            done
        }
        // A verdict counts at the task which is judged; a passed one was judged again.
        (C::Review, C::Doing | C::Todo) if way.counts => {
            work::finish_return(tx, roles, who, place, place.at, place.at, why)?
        }
        (C::Done, C::Doing | C::Review) if way.needs.contains(&Need::Later) => {
            work::finish_return(tx, roles, who, place, place.at, place.at, why)?
        }
        (C::Done, C::Doing | C::Review) => {
            if place.state() != "done" {
                return refuse(
                    Code::BadTransition,
                    format!("{task} 没有通过的记录，不能重新打开。"),
                );
            }
            work::reopen(tx, roles, who, task, why)?
        }
        (C::Doing | C::Review, C::Todo) => {
            work::release_all(tx, roles, task, "put back")?;
            tx.set_item(task, json!({ "state": "todo" }))?;
            of_item(task, None)
        }
        (C::Todo | C::Doing | C::Review, C::Out) => work::skip(tx, roles, user, task, why)?,
        (C::Out, C::Todo) => {
            tx.set_item(task, json!({ "state": "todo", "skipped_reason": null }))?;
            // One which was through or pushed has work again.
            work::back_to_work(tx, roles, place)?;
            of_item(task, None)
        }
        // From one state to another of the same kind: `workflow.toml` knows more of them than the rows.
        (from, to) if from == to => {
            if !what.is_empty() {
                entry(tx, who, task, "log", what)?;
            }
            of_item(task, None)
        }
        _ => {
            return Err(bad(format!(
                "“{}”从“{}”到“{}”，服务还不会做这种流转。",
                way.label,
                desk.label(&desk.state),
                desk.label(&way.to)
            )));
        }
    };
    let now = the_item(tx, task)?;
    let plain = shown(desk.flow(), text(&now, "state"));
    let kept = (plain != way.to).then_some(&way.to);
    tx.set_item(task, json!({ "workflow_state": kept }))?;
    done.id = number.into();
    done.item = Some(task.into());
    done.reason = [why, what]
        .into_iter()
        .find(|w| !w.is_empty())
        .map(Into::into);
    done.version = the_item(tx, task)?["version"].as_i64();
    done.more.insert("transition".into(), json!(way.id));
    done.more.insert("label".into(), json!(way.label));
    done.more.insert("state".into(), json!(way.to));
    done.more
        .entry("notices".to_owned())
        .or_insert_with(|| json!(0));
    Ok(done)
}

/// Somebody begins: whoever has the task, or the one who is named and gets it now.
fn begin(
    tx: &mut Tx<'_>,
    roles: &Roles,
    user: &Fields,
    who: &Actor,
    desk: &Desk,
    by: &Move,
    to: Category,
) -> Result<Done> {
    let (place, task) = (&desk.place, desk.row());
    let duty = if to == Category::Review {
        Duty::Reviewer
    } else {
        Duty::Author
    };
    let human = desk.role == HUMAN;
    if human {
        waits_for_nothing(tx, place)?;
        delivery::may_test(tx, place)?;
    } else if duty == Duty::Author {
        work::may_begin(tx, place)?;
    }
    let taken = work::open_assignment(tx, task, duty)?;
    let taken = taken.as_ref().map(|a| text(a, "user"));
    let named = by.user.as_deref().map(str::trim).filter(|u| !u.is_empty());
    let named = named
        .map(|u| crate::people::member(tx.connection(), u))
        .transpose()?;
    let named = named.as_deref();
    match (taken, named) {
        (Some(has), Some(new)) if has != new => {
            return refuse(
                Code::TaskTaken,
                format!("{task} 已经交给 {}，先退回待办。", name_of(tx, has)?),
            );
        }
        (Some(_), _) => {}
        (None, None) => return Err(bad(format!("{task} 还没有人：选一个成员来做。"))),
        (None, Some(new)) => {
            let found = work::named(tx, place, duty, new, None);
            let found = found.map_err(|r| in_chinese(tx, roles, desk, duty, new, r))?;
            let number = tx.next_number("assignment")?;
            tx.insert("assignment", json!({ "number": number, "user": found["id"], "task": task, "duty": duty.name(), "since": tx.now }))?;
        }
    }
    if place.is("issue") && place.issue["state"] == json!("todo") {
        let started = place.issue["started"].as_i64().unwrap_or(tx.now);
        tx.set_item(
            place.issue_id(),
            json!({ "state": "doing", "started": started }),
        )?;
    }
    let state = if to == Category::Review {
        "review"
    } else {
        "doing"
    };
    tx.set_item(task, json!({ "state": state }))?;
    let mut done = of_item(task, None);
    if taken.is_some_and(|t| t == who.user) && user["kind"] == json!("agent") {
        work::begin_session(tx, who, task)?;
    } else {
        done.for_user = taken.or(named).map(Into::into);
    }
    Ok(done)
}

/// The issue waits for another one, which is not done.
fn waits_for_nothing(tx: &Tx<'_>, place: &Place) -> Result<()> {
    let id = place.issue_id();
    if crate::permissions::waived(tx, id, Code::DependsOpen)? {
        return Ok(());
    }
    let sql = "SELECT i.id, i.state FROM issue_link d JOIN item i ON i.id = d.\"to\" WHERE d.\"from\" = ?1 AND d.kind = 'waits_for' AND d.until IS NULL ORDER BY i.id";
    let open: Vec<_> = tx
        .query(sql, &[&id])?
        .iter()
        .filter(|i| !OVER.contains(&text(i, "state")))
        .map(|i| text(i, "id").to_owned())
        .collect();
    if open.is_empty() {
        return Ok(());
    }
    refuse(
        Code::DependsOpen,
        format!("{id} 要等 {} 完成，现在不能开始。", open.join("、")),
    )
}

/// The work is handed over to its reviewer, or is done where nobody reviews it.
fn hand_over(
    tx: &mut Tx<'_>,
    roles: &Roles,
    desk: &Desk,
    who: &Actor,
    by: &Move,
    to: Category,
) -> Result<Done> {
    let what = by.what.as_deref().unwrap_or_default().trim();
    let (place, task) = (&desk.place, desk.row());
    let author = work::open_assignment(tx, task, Duty::Author)?;
    let author = author.as_ref().map(|a| text(a, "user").to_owned());
    let definition = place.definition(place.at)?;
    if definition.needs_issues_passed && desk.carried_open {
        return refuse(
            Code::NotThrough,
            format!("{} 包含的事项还没有完成。", place.issue_id()),
        );
    }
    if place.is("delivery") {
        all_confirmed(&definition.confirm, &by.confirm)?;
        delivery::confirm(tx, place.issue_id(), &definition.confirm, &by.confirm)?;
    }
    let parsed = crate::surface::check(tx, task)?;
    if let Some(author) = &author {
        work::end_session(tx, author, *author != who.user)?;
    }
    let state = if to == Category::Review {
        "review"
    } else {
        "done"
    };
    // Without an author it is not known who did the work: the one who moves the card did not say that it was he.
    tx.set_item(task, json!({ "state": state, "submitted_by": author }))?;
    let user = author.as_deref().unwrap_or(&who.user);
    let notices = crate::surface::record(tx, task, &parsed, user, &[], to == Category::Review)?;
    work::open_after(tx, roles, place, place.at)?;
    delivery::issue_changed(tx, roles, place)?;
    entry(tx, who, task, "log", &format!("Submitted: {what}"))?;
    if to == Category::Done {
        work::release_all(tx, roles, task, "the task is done")?;
    }
    let mut done = Done {
        for_user: author.filter(|a| *a != who.user),
        ..of_item(task, None)
    };
    done.more.insert("notices".into(), json!(notices));
    Ok(done)
}

fn name_of(tx: &Tx<'_>, user: &str) -> Result<String> {
    let row = tx.row("user", json!({ "id": user }))?;
    Ok(row.map_or(user.to_owned(), |r| text(&r, "name").to_owned()))
}

/// Why a user cannot have the task, in the words of the screen.
fn in_chinese(
    tx: &Tx<'_>,
    roles: &Roles,
    desk: &Desk,
    duty: Duty,
    user: &str,
    refusal: Refusal,
) -> Refusal {
    let name = name_of(tx, user).unwrap_or_else(|_| user.to_owned());
    let kind = text(&desk.place.tasks[desk.place.at], "title");
    let words = match refusal.error {
        Code::NotFound | Code::BadRequest => format!("没有成员 {user}。"),
        Code::UserRetired => format!("{name} 已经离队。"),
        Code::UserBusy => format!("{name} 正在做别的任务。"),
        Code::OwnWork | Code::RoleConflict => {
            format!("{name} 在这个事项里做过相关的工作，这个任务要由别人做。")
        }
        Code::NotAllowed => {
            let fitting = desk.place.definition(desk.place.at).map(|d| d.roles(duty));
            let label = |r: &String| roles.role.get(r).map_or(r.clone(), |r| r.label.clone());
            let fitting: Vec<_> = fitting.unwrap_or_default().iter().map(label).collect();
            format!("{name} 不做{kind}：可以选{}。", fitting.join("、"))
        }
        _ => return refusal,
    };
    Refusal {
        message: words,
        ..refusal
    }
}

// 受阻

/// The open flags, by item.
pub(crate) fn open_flags(connection: &Connection) -> Result<HashMap<String, Flag>> {
    let sql = "SELECT * FROM flag WHERE until IS NULL ORDER BY number";
    let one = |r: &Fields| {
        let word = |name: &str| r[name].as_str().map(str::to_owned);
        let on = WaitsFor {
            item: word("on_item"),
            comment: r["comment"].as_i64(),
            user: word("user"),
            words: word("words"),
        };
        let flag = Flag {
            since: r["since"].as_i64().filter(|at| *at > 0),
            reason: word("reason"),
            r#for: (on != WaitsFor::default())
                .then_some(on)
                .into_iter()
                .collect(),
            of_issue: false,
        };
        (text(r, "item").to_owned(), flag)
    };
    Ok(query(connection, sql, &[])?.iter().map(one).collect())
}

/// The ids of the flags at a task and at its issue.
fn flags_at(connection: &Connection, place: &Place) -> Result<Vec<String>> {
    let task = text(&place.tasks[place.at], "id");
    let sql = "SELECT flag FROM flag WHERE until IS NULL AND item IN (?1, ?2)";
    let rows = query(connection, sql, &[&task, &place.issue_id()])?;
    let mut found: Vec<_> = rows.iter().map(|r| text(r, "flag").to_owned()).collect();
    // As the ledger said it: a state of the issue, not a flag yet.
    if text(&place.issue, "state") == "blocked" || place.state() == "blocked" {
        found.push("blocked".into());
    }
    Ok(found)
}

/// The verbs of the agents are stopped by a flag as well, as `workflow.toml` says of the same transitions.
pub(crate) fn is_free(tx: &Tx<'_>, task: &str) -> Result<()> {
    let sql = "SELECT f.item, f.reason FROM flag f JOIN item i ON i.id = ?1 WHERE f.until IS NULL AND f.item IN (i.id, i.parent) LIMIT 1";
    match tx.query(sql, &[&task])?.pop() {
        None => Ok(()),
        Some(f) => refuse(
            Code::Flagged,
            format!(
                "{} 受阻（{}）：先取消受阻。",
                text(&f, "item"),
                text(&f, "reason")
            ),
        ),
    }
}

/// Whose flag it can be: that of the human and the PM anywhere, that of the others where they have a task.
fn may_flag(
    tx: &Tx<'_>,
    roles: &Roles,
    user: &Fields,
    item: &str,
    flag: &crate::workflow::Flag,
) -> Result<()> {
    if user["kind"] == json!("human") {
        return Ok(());
    }
    let role = text(user, "role");
    if !flag.roles.contains(role) {
        return refuse(
            Code::NotAllowed,
            format!("{role} 不能标记或取消“{}”。", flag.label),
        );
    }
    let own = "SELECT 1 AS x FROM assignment a JOIN item i ON i.id = a.task WHERE a.user = ?1 AND a.until IS NULL AND (a.task = ?2 OR i.parent = ?2)";
    if !roles.many(role) && tx.query(own, &[&text(user, "id"), &item])?.is_empty() {
        return Err(crate::permissions::not_assigned(
            tx,
            text(user, "id"),
            item,
        )?);
    }
    Ok(())
}

/// The one flag of `workflow.toml` which stops the work.
pub(crate) fn the_flag(tx: &Tx<'_>) -> Result<crate::workflow::Flag> {
    let flows = Workflows::of(tx.connection())?;
    let mut all = flows.flags.into_iter();
    all.find(|f| f.stops)
        .ok_or_else(|| bad("workflow.toml 里没有让工作停下的标记。"))
}

fn issue_or_task(tx: &Tx<'_>, id: &str) -> Result<Fields> {
    match tx.row("item", json!({ "id": id }))? {
        Some(item) if matches!(text(&item, "kind"), "issue" | "task" | "delivery") => Ok(item),
        _ => refuse(Code::NotFound, format!("没有事项或任务 {id}。")),
    }
}

/// `T0941`, `#5120`, a user, or words.
fn waits_on(tx: &Tx<'_>, item: &str, words: &str) -> Result<(&'static str, Value)> {
    let is_id = words.starts_with(['T', 'B'])
        && words.len() > 3
        && words[1..].bytes().all(|b| b.is_ascii_digit() || b == b'-');
    if is_id {
        if words == item {
            return Err(bad(format!("{item} 不能等自己。")));
        }
        issue_or_task(tx, words)?;
        return Ok(("on_item", json!(words)));
    }
    if let Some(number) = words.strip_prefix('#').and_then(|n| n.parse::<i64>().ok()) {
        let there = tx.row("entry", json!({ "number": number }))?;
        if there.is_none_or(|e| text(&e, "kind") != "comment") {
            return refuse(Code::NotFound, format!("没有评论 #{number}。"));
        }
        return Ok(("comment", json!(number)));
    }
    let member = crate::people::member(tx.connection(), words)?;
    let user = tx.row("user", json!({ "id": member }))?;
    if user.is_some_and(|u| u["kind"] != json!("old")) {
        return Ok(("user", json!(member)));
    }
    Ok(("words", json!(words)))
}

/// One of the old ledger can have none, and is in no delivery then.
fn has_template(tx: &Tx<'_>, issue: &str) -> Result<bool> {
    let row = tx.row("issue", json!({ "item": issue }))?;
    Ok(row.is_some_and(|r| !r["template_version"].is_null()))
}

pub(crate) fn set_flag(
    tx: &mut Tx<'_>,
    roles: &Roles,
    user: &Fields,
    who: &Actor,
    item: &str,
    set: &SetFlag,
) -> Result<Done> {
    let at = issue_or_task(tx, item)?;
    let flag = the_flag(tx)?;
    may_flag(tx, roles, user, item, &flag)?;
    let why = set.why.as_deref().unwrap_or_default().trim();
    if why.is_empty() {
        return refuse(
            Code::ReasonMissing,
            format!("标记“{}”要写原因。", flag.label),
        );
    }
    if OVER.contains(&text(&at, "state")) {
        return refuse(
            Code::BadTransition,
            format!("{item} 已经结束，不能标记“{}”。", flag.label),
        );
    }
    end_flag(tx, item, &flag.id, "written anew")?;
    let number = tx.next_number("flag")?;
    let mut row = fields(
        json!({ "number": number, "item": item, "flag": flag.id, "reason": why, "by": who.user, "since": tx.now }),
    );
    // Left out it is shown as not recorded; the refusal `wait_missing` comes with the questions (2a).
    if let Some(on) = set
        .r#for
        .as_deref()
        .map(str::trim)
        .filter(|w| !w.is_empty())
    {
        let (column, value) = waits_on(tx, item, on)?;
        row.insert(column.into(), value);
    }
    tx.insert("flag", row.into())?;
    // What a delivery carries has changed: its integration test is due again (4.5).
    let issue = crate::names::owner_of(item);
    if text(&issue_or_task(tx, issue)?, "kind") == "issue" && has_template(tx, issue)? {
        delivery::issue_changed(tx, roles, &Place::of_owner(tx, issue)?)?;
    }
    Ok(Done {
        reason: Some(why.into()),
        ..of_item(item, None)
    })
}

pub(crate) fn end_flag(tx: &mut Tx<'_>, item: &str, flag: &str, why: &str) -> Result<bool> {
    let sql = "SELECT number FROM flag WHERE item = ?1 AND flag = ?2 AND until IS NULL";
    let Some(open) = tx.query(sql, &[&item, &flag])?.pop() else {
        return Ok(false);
    };
    tx.update(
        "flag",
        json!({ "number": open["number"] }),
        json!({ "until": tx.now, "end_reason": why }),
    )
}

pub(crate) fn take_flag(
    tx: &mut Tx<'_>,
    roles: &Roles,
    user: &Fields,
    who: &Actor,
    item: &str,
    why: Option<&str>,
) -> Result<Done> {
    let at = issue_or_task(tx, item)?;
    let flag = the_flag(tx)?;
    may_flag(tx, roles, user, item, &flag)?;
    let mut there = end_flag(tx, item, &flag.id, why.unwrap_or_default())?;
    // As the ledger said it: a state.
    if text(&at, "state") == "blocked" {
        if text(&at, "kind") == "issue" {
            work::set_state(tx, roles, who, item, pm_api::IssueState::Doing, why, None)?;
        } else {
            tx.set_item(item, json!({ "state": "doing" }))?;
        }
        there = true;
    }
    if !there {
        return refuse(Code::NotFound, format!("{item} 没有标记“{}”。", flag.label));
    }
    Ok(Done {
        reason: why.map(Into::into),
        ..of_item(item, None)
    })
}

// An issue and its sprint

/// Once its goal stands, a running sprint asks why.
fn reason_for(tx: &Tx<'_>, who: &Actor, day: &str, why: Option<&str>) -> Result<()> {
    let fixed = "SELECT 1 AS x FROM item i JOIN sprint s ON s.item = i.id WHERE i.id = ?1 AND i.state = 'active' AND s.goal IS NOT NULL";
    // To an agent `sprint.rs` says it, with its command.
    if who.user != HUMAN
        || tx.query(fixed, &[&day])?.is_empty()
        || why.is_some_and(|w| !w.trim().is_empty())
    {
        return Ok(());
    }
    refuse(
        Code::SprintScope,
        format!("Sprint {day} 已经开始，目标已定：加入或移出事项要写原因。"),
    )
}

/// Into a sprint, and out of the one in which it was: on the board an issue stands in one place. The PM plans tomorrow while the
/// issue is still in the sprint of today, so for the team it stays there until 09:00.
pub(crate) fn choose(
    tx: &mut Tx<'_>,
    who: &Actor,
    day: &str,
    issue: &str,
    why: Option<&str>,
) -> Result<Done> {
    let others = "SELECT t.sprint FROM sprint_issue t JOIN item i ON i.id = t.sprint
        WHERE t.issue = ?1 AND t.sprint <> ?2 AND t.outcome IS NULL AND i.state IN ('active', 'planned')";
    let others = if who.user == HUMAN {
        tx.query(others, &[&issue, &day])?
    } else {
        Vec::new()
    };
    for other in others {
        unchoose(tx, who, text(&other, "sprint"), issue, why)?;
    }
    let there =
        "SELECT 1 AS x FROM sprint_issue WHERE sprint = ?1 AND issue = ?2 AND outcome IS NULL";
    if tx.query(there, &[&day, &issue])?.is_empty() {
        reason_for(tx, who, day, why)?;
    }
    let new = tx.query(there, &[&day, &issue])?.is_empty();
    let done = sprint::choose(tx, who, day, issue, why)?;
    if new {
        tx.count(issue, "sprint")?;
    }
    Ok(done)
}

pub(crate) fn unchoose(
    tx: &mut Tx<'_>,
    who: &Actor,
    day: &str,
    issue: &str,
    why: Option<&str>,
) -> Result<Done> {
    let there =
        "SELECT 1 AS x FROM sprint_issue WHERE sprint = ?1 AND issue = ?2 AND outcome IS NULL";
    if !tx.query(there, &[&day, &issue])?.is_empty() {
        reason_for(tx, who, day, why)?;
    }
    let done = sprint::unchoose(tx, day, issue, why)?;
    // A plan stands in no field of the issue; whoever read it before must see that it was moved.
    tx.count(issue, "sprint")?;
    Ok(done)
}

// What the screens show of it

/// Who has a task now, by task and duty: user, role and agent.
pub(crate) fn assigned(connection: &Connection) -> Result<HashMap<(String, String), Fields>> {
    let sql = "SELECT a.task AS of, a.duty, u.name, u.role, r.agent_id FROM assignment a JOIN user u ON u.id = a.user
        LEFT JOIN run r ON r.user = u.id AND r.ended IS NULL WHERE a.until IS NULL";
    let key = |r: &Fields| (text(r, "of").to_owned(), text(r, "duty").to_owned());
    Ok(query(connection, sql, &[])?
        .into_iter()
        .map(|r| (key(&r), r))
        .collect())
}

/// What was done with a task besides hand-overs and verdicts, which are records of their own.
pub(crate) fn events(
    connection: &Connection,
    flow: &Workflow,
    task: &str,
) -> Result<Vec<pm_api::board::Event>> {
    let sql = "SELECT c.at, c.verb, c.user, c.reason, c.answer, u.kind, u.role, r.label AS role_label, f.name AS for_name FROM change c
        JOIN user u ON u.id = c.user LEFT JOIN role r ON r.name = u.role LEFT JOIN user f ON f.id = c.for_user
        WHERE c.item = ?1 AND c.verb IN ('move', 'flag', 'unflag') AND c.fields <> '[]' ORDER BY c.seq";
    let recorded = |id: &str| {
        let way = flow.transitions.iter().find(|t| t.id == id);
        let needs = [Need::Summary, Need::OtherUser, Need::Later];
        way.is_some_and(|t| t.needs.iter().any(|n| needs.contains(n)))
    };
    let mut found = Vec::new();
    for row in query(connection, sql, &[&task])? {
        let answer: Value = serde_json::from_str(text(&row, "answer")).unwrap_or_default();
        if recorded(answer["transition"].as_str().unwrap_or_default()) {
            continue;
        }
        let verb = match text(&row, "verb") {
            "flag" => "受阻",
            "unflag" => "取消受阻",
            _ => answer["label"].as_str().unwrap_or_default(),
        };
        let given_to = row["for_name"].as_str().map(|n| format!("交给{n}"));
        let role = row["role"].as_str().zip(row["role_label"].as_str());
        found.push(pm_api::board::Event {
            at: row["at"].as_i64(),
            verb: verb.into(),
            by: row["user"].as_str().map(str::to_owned),
            role: role
                .or((text(&row, "user") == HUMAN).then_some((HUMAN, "用户")))
                .map(|(id, label)| crate::board::named(id, label)),
            text: row["reason"]
                .as_str()
                .map(str::to_owned)
                .or(given_to)
                .unwrap_or_default(),
            ..Default::default()
        });
    }
    Ok(found)
}
