//! What each request does. The rules of the tasks (DESIGN.md, 4) are not here yet.

use crate::permissions::{self, Permission, Roles, set_of};
use crate::rows::{Fields, Tx, field_versions};
use crate::templates::Template;
use crate::workflow::Workflows;
use crate::{Result, bad, change, delivery, files, people, points, sprint, work};
use pm_api::{Actor, Code, MachineAct, Mode, NewIssue, Refusal, Request, SetFields};
use serde_json::{Map, Value, json};

/// What the answer and the row of history say.
#[derive(Default)]
pub(crate) struct Done {
    pub id: String,
    pub version: Option<i64>,
    pub number: Option<i64>,
    pub item: Option<String>,
    pub reason: Option<String>,
    pub for_user: Option<String>,
    pub more: Fields,
    /// A token: only in the first answer, never in the database.
    pub secret: Option<String>,
    /// Notices of the change, written in the same transaction (16.4).
    pub notices: Vec<crate::chat::Notice>,
}

pub(crate) fn apply(
    tx: &mut Tx<'_>,
    roles: &Roles,
    user: &Fields,
    who: &Actor,
    request: &Request,
) -> Result<Done> {
    let before = crate::chat::notice_before(tx, request)?;
    let mut done = apply_inner(tx, roles, user, who, request)?;
    if tx.changed() {
        crate::chat::notice_after(tx, roles, user, who, request, &before, &mut done)?;
        for notice in &done.notices {
            crate::chat::write_notice(tx, notice)?;
        }
    }
    Ok(done)
}

fn apply_inner(
    tx: &mut Tx<'_>,
    roles: &Roles,
    user: &Fields,
    who: &Actor,
    request: &Request,
) -> Result<Done> {
    match request {
        Request::LoadRoles { text, agents } => {
            permissions::load(tx, text, agents.as_deref())?;
            keep_version(tx, who, "setting", "roles", text)
        }
        Request::LoadTemplate { text } => load_template(tx, who, text),
        Request::LoadWords { text } => keep_version(tx, who, "setting", "private-words", text),
        Request::LoadWorkflow { text } => {
            crate::workflow::load(tx, text)?;
            let before = Workflows::of(tx.connection()).ok();
            let done = keep_version(tx, who, "setting", crate::workflow::SETTING, text)?;
            crate::workflow::move_along(tx, before.as_ref())?;
            Ok(done)
        }
        Request::LoadSurfaces { text } => {
            crate::surface::load(text)?;
            keep_version(tx, who, "setting", crate::surface::SETTING, text)
        }
        Request::SetMode { mode } => {
            // The next pass over the files would undo what they do not have.
            if *mode == Mode::Mirror && crate::ledger::waits(tx)? {
                return Err(bad(
                    "The files do not have all changes yet: they are written within a minute, but not over a file which somebody changed by hand (pm wake: FOREIGN).",
                ));
            }
            if *mode == Mode::Service && crate::ledger::mirrors(tx)? {
                for task in crate::facts::done_by_the_word(tx)? {
                    tx.set_item(&task, json!({ "state": "done" }))?;
                }
            }
            keep_version(tx, who, "setting", "mode", mode.name())
        }
        Request::Machine {
            act,
            machine,
            delivery,
            size,
            problem,
            why,
        } => {
            let said = [
                ("machine", machine.is_some()),
                ("delivery", delivery.is_some()),
                ("size", size.is_some()),
            ];
            let needed: &[&str] = match act {
                MachineAct::Hold => &["machine", "delivery"],
                MachineAct::Propose => &["size"],
                MachineAct::Take => &[],
                _ => &["machine"],
            };
            if let Some((name, _)) = said
                .iter()
                .find(|(name, there)| needed.contains(name) != *there)
            {
                let (verb, name) = (act.name(), *name);
                return Err(bad(if needed.contains(&name) {
                    format!("{verb} needs a {name}.")
                } else {
                    format!("{verb} has no {name}.")
                }));
            }
            if problem.is_none() {
                reason(why.as_deref().unwrap_or_default())?;
            }
            let number = tx.next_number("machine_action")?;
            tx.insert(
                "machine_action",
                json!({ "number": number, "at": tx.now, "user": who.user, "run": who.run, "action": act.name(), "machine": machine, "delivery": delivery, "size": size, "problem": problem, "why": why }),
            )?;
            Ok(Done {
                id: act.name().into(),
                number: Some(number),
                reason: why.clone(),
                ..Done::default()
            })
        }
        Request::Hello { take_over, session } => work::hello(tx, who, *take_over, session.as_deref()),
        Request::LoadPeople { text, why } => people::load(tx, who, roles, text, why),
        Request::LoadEpics { text } => {
            crate::board::Epics::parse(text)?;
            keep_version(tx, who, "setting", "epics", text)
        }
        Request::AddPerson { person, why } => people::add_person(tx, roles, person, why),
        Request::SetPerson { person, set, why } => people::set_person(tx, roles, person, set, why),
        Request::RetirePerson {
            person,
            version,
            why,
        } => people::set_active(tx, roles, person, false, *version, why),
        Request::ActivatePerson {
            person,
            version,
            why,
        } => people::set_active(tx, roles, person, true, *version, why),
        Request::NewRun { user } => work::resume(tx, roles, user),
        Request::LinkRun { run, agent } => {
            work::link_run(tx, run, agent, user["kind"] != json!("system"))
        }
        Request::NewIssue { issue } => new_issue(tx, issue),
        Request::SetFields { item, set } => set_fields(tx, who, item, set),
        Request::SetState {
            item,
            to,
            why,
            until,
        } => work::set_state(tx, roles, who, item, *to, why.as_deref(), until.as_deref()),
        Request::SetMark { item, mark } => points::set_mark(tx, who, item, mark),
        Request::SetFirst { item, words, told, .. } => {
            points::set_first(tx, item, words.as_deref(), told.as_deref())
        }
        Request::Clock {} if user["kind"] == json!("system") => sprint::clock(tx, roles),
        Request::Clock {} => Err(Refusal::new(
            Code::NotAllowed,
            "Only the service itself has a clock.",
        )),
        Request::SetGoal {
            sprint,
            goal,
            told,
            version,
            ..
        } => {
            change::is_as_read(tx, sprint, "goal", *version)?;
            sprint::set_goal(tx, user, sprint, goal, told.as_deref())
        }
        Request::ChooseIssue {
            sprint,
            issue,
            why,
            version,
        } => {
            change::is_as_read(tx, issue, "sprint", *version)?;
            change::choose(tx, who, sprint, issue, why.as_deref())
        }
        Request::UnchooseIssue {
            sprint,
            issue,
            why,
            version,
        } => {
            change::is_as_read(tx, issue, "sprint", *version)?;
            change::unchoose(tx, who, sprint, issue, why.as_deref())
        }
        Request::CancelSprint { sprint, why, told, .. } => {
            sprint::cancel(tx, roles, sprint, why, told.as_deref())
        }
        Request::SetReached {
            sprint,
            reached,
            why,
        } => sprint::set_reached(tx, sprint, *reached, why.as_deref()),
        Request::Move { task, by } => change::shift(tx, roles, user, who, task, by),
        Request::SetFlag { item, set } => change::set_flag(tx, roles, user, who, item, set),
        Request::TakeFlag { item, why } => {
            change::take_flag(tx, roles, user, who, item, why.as_deref())
        }
        Request::StartSprint { sprint, version } => {
            change::is_as_read(tx, sprint, "state", *version)?;
            sprint::start_by_hand(tx, sprint)
        }
        Request::EndSprint {
            sprint,
            reached,
            why,
            version,
        } => {
            change::is_as_read(tx, sprint, "state", *version)?;
            sprint::end_by_hand(tx, roles, sprint, *reached, why.as_deref())
        }
        Request::Join { issue, commit } => delivery::join(tx, issue, commit),
        Request::OpenDelivery { open } => delivery::open(tx, &who.user, open),
        Request::AddToDelivery { delivery, issue } => {
            delivery::add(tx, roles, &who.user, delivery, issue)
        }
        Request::TakeOutOfDelivery {
            delivery,
            issue,
            taken,
        } => delivery::take_out(tx, roles, delivery, issue, taken),
        Request::PushDelivery {
            delivery,
            commit,
            confirm,
        } => {
            change::may_push(tx, delivery)?;
            delivery::push(tx, delivery, commit, confirm, &who.user)
        }
        Request::GiveUpDelivery { delivery, why } => delivery::give_up(tx, roles, delivery, why),
        Request::AddDepend { item, on, kind } => work::add_depend(tx, &who.user, item, on, *kind),
        Request::RemoveDepend { item, on } => work::remove_depend(tx, item, on),
        Request::AddClaim { item, pattern } => work::add_claim(tx, item, pattern),
        Request::RemoveClaim { item, pattern } => work::remove_claim(tx, item, pattern),
        Request::Waive { item, rule, why } => work::waive(tx, who, item, *rule, why),
        Request::Dispatch { dispatch } => work::dispatch(tx, roles, dispatch),
        Request::Withdraw { task, user, why } => {
            work::withdraw(tx, roles, task, user.as_deref(), why.as_deref())
        }
        Request::Start { task } => {
            change::is_free(tx, task)?;
            work::start(tx, who, task)
        }
        Request::Stop { task } => work::stop(tx, who, task),
        Request::Block { task, why } => work::block(tx, who, task, why),
        Request::Submit { task, submit, logs } => {
            change::is_free(tx, task)?;
            let scope = roles.scope(set_of(roles, user), Permission::Submit);
            work::submit(tx, roles, who, task, submit, logs, scope)
        }
        Request::Pass { task, what } => {
            change::is_free(tx, task)?;
            work::pass(tx, roles, user, who, task, what)
        }
        Request::Return {
            task,
            points,
            fault,
        } => work::give_back(tx, roles, user, who, task, points, fault.as_deref()),
        Request::Skip { task, why } => work::skip(tx, roles, user, task, why),
        Request::Reopen { task, why } => work::reopen(tx, roles, who, task, why),
        Request::Cause { task, text } => work::cause(tx, task, text),
        Request::WriteSection { item, name, write } => {
            write_section(tx, item, name.trim(), write.version, &write.text)
        }
        Request::AppendSection { item, name, text } => append_section(tx, item, name.trim(), text),
        Request::Log { item, text } => entry(tx, who, item, "log", text),
        Request::Comment { item, text } => entry(tx, who, item, "comment", text),
        Request::AddFile { item, file } => files::add(tx, who, item, file),
        Request::AddReport { .. } if user["kind"] != json!("system") => Err(Refusal::new(
            Code::NotAllowed,
            "A report comes from the hook alone.",
        )),
        Request::AddReport { file, heard, run } => {
            files::add_report(tx, file, heard, run.as_deref())
        }
        Request::WithdrawFile { file } => {
            let scope = roles.scope(set_of(roles, user), Permission::File);
            files::withdraw(tx, who, *file, scope == Some(permissions::Scope::All))
        }
        Request::MoveFile { file, item } => files::place(tx, *file, item),
        Request::AddLink { item, link } => {
            the_item(tx, item)?;
            not_empty("target", &link.target)?;
            let key = json!({ "item": item, "kind": link.kind.name(), "target": link.target });
            if tx.row("link", key.clone())?.is_some() {
                tx.update("link", key, json!({ "label": link.label }))?;
            } else {
                tx.insert("link", json!({ "item": item, "kind": link.kind.name(), "target": link.target, "label": link.label }))?;
            }
            Ok(of_item(item, None))
        }
        Request::RemoveLink { item, link } => {
            the_item(tx, item)?;
            let key = json!({ "item": item, "kind": link.kind.name(), "target": link.target });
            if tx.row("link", key.clone())?.is_none() {
                return Err(Refusal::new(
                    Code::NotFound,
                    format!("{item} has no link {} {}.", link.kind.name(), link.target),
                ));
            }
            tx.delete("link", key)?;
            Ok(of_item(item, None))
        }
        Request::ChatMessage { post } => crate::chat::post(tx, who, post),
        Request::ChatEdit { edit } => crate::chat::edit(tx, who, edit),
        Request::ChatWithdraw { withdraw } => crate::chat::withdraw(tx, who, withdraw),
        Request::ChatDecide { decide } => crate::chat::decide(tx, who, decide),
        Request::ChatGive { give } => crate::chat::give(tx, who, give),
        Request::ChatRead { read } => crate::chat::read_change(tx, &who.user, read),
        Request::ChatSettings { settings } => crate::chat::settings(tx, settings),
        Request::ChatMove { r#move } => crate::chat::move_msg(tx, who, r#move),
        Request::ChatDelivery { delivery } => crate::chat::delivery_act(tx, who, delivery),
        Request::ChatHook { hook } => crate::chat::take_hook(tx, who, hook),
    }
}

/// A new version of a text which is loaded whole, when it is another.
pub(crate) fn keep_version(
    tx: &mut Tx<'_>,
    who: &Actor,
    table: &str,
    name: &str,
    text: &str,
) -> Result<Done> {
    let sql =
        format!("SELECT version, text FROM {table} WHERE name = ?1 ORDER BY version DESC LIMIT 1");
    let last = tx.query(&sql, &[&name])?.pop();
    let mut version = last
        .as_ref()
        .and_then(|r| r["version"].as_i64())
        .unwrap_or(0);
    if last.is_none_or(|r| r["text"] != json!(text)) {
        version += 1;
        tx.insert(table, json!({ "name": name, "version": version, "text": text, "accepted_by": who.user, "at": tx.now }))?;
    }
    Ok(Done {
        id: name.into(),
        version: Some(version),
        ..Done::default()
    })
}

fn load_template(tx: &mut Tx<'_>, who: &Actor, text: &str) -> Result<Done> {
    let template = Template::parse(text)?;
    for role in template
        .task
        .iter()
        .flat_map(|s| s.author.iter().chain(&s.reviewer))
    {
        if tx.row("role", json!({ "name": role }))?.is_none() {
            let line = text
                .lines()
                .position(|l| l.contains(&format!("\"{role}\"")))
                .map_or(1, |n| n + 1);
            return Err(bad(format!(
                "The template {}, line {line}: there is no role {role}.",
                template.name
            )));
        }
    }
    keep_version(tx, who, "template", &template.name, text)
}

pub(crate) fn of_item(item: &str, version: Option<i64>) -> Done {
    Done {
        id: item.into(),
        item: Some(item.into()),
        version,
        ..Done::default()
    }
}

/// Refuses an empty reason.
pub(crate) fn reason(why: &str) -> Result<()> {
    if why.trim().is_empty() {
        return Err(Refusal::new(Code::ReasonMissing, "Say why: --why \"…\"."));
    }
    Ok(())
}

pub(crate) fn not_empty(field: &str, value: &str) -> Result<()> {
    if value.trim().is_empty() {
        Err(bad(format!("{field} is empty.")))
    } else {
        Ok(())
    }
}

pub(crate) fn the_item(tx: &Tx<'_>, id: &str) -> Result<Fields> {
    tx.row("item", json!({ "id": id }))?
        .ok_or_else(|| Refusal::new(Code::NotFound, format!("There is no {id}.")))
}

/// The tasks of an issue, delivery or sprint, as its template has them.
pub(crate) fn add_tasks(tx: &mut Tx<'_>, of: &str, template: &Template, small: bool) -> Result<()> {
    for (n, task) in (1..).zip(&template.task) {
        let id = crate::names::task_id(of, n);
        let left_out = small && task.skip_if_small;
        tx.insert("item", json!({
            "id": id, "kind": "task", "parent": of, "position": n, "title": task.label, "state": if left_out { "skipped" } else { "todo" },
        }))?;
        tx.insert("task", json!({ "item": id, "key": task.key, "skipped_reason": left_out.then_some("a small issue") }))?;
    }
    Ok(())
}

pub(crate) fn new_issue(tx: &mut Tx<'_>, issue: &NewIssue) -> Result<Done> {
    not_empty("title", &issue.title)?;
    one_line("title", &issue.title)?;
    one_line("short", issue.short.as_deref().unwrap_or_default())?;
    if let Some(parent) = &issue.parent {
        the_item(tx, parent)?;
    }
    let (template, template_version) = Template::newest(tx, &issue.template)?;
    let first = |rows: Vec<Fields>| rows.first().and_then(|r| r["n"].as_i64()).unwrap_or(1);
    let number = crate::backup::next_id(
        tx,
        'T',
        "SELECT max(CAST(substr(id, 2) AS INTEGER)) AS n FROM item WHERE kind = 'issue'",
    )?;
    let position = first(tx.query(
        "SELECT coalesce(max(position), 0) + 1 AS n FROM item WHERE parent IS ?1",
        &[&issue.parent],
    )?);
    let id = format!("T{number:04}");
    tx.insert("item", json!({ "id": id, "kind": "issue", "parent": issue.parent, "position": position, "title": issue.title, "short": issue.short, "state": "todo" }))?;
    tx.insert("issue", json!({ "item": id, "template": template.name, "template_version": template_version, "small": issue.small }))?;
    add_tasks(tx, &id, &template, issue.small)?;
    if let Some(brief) = issue.brief.as_deref().filter(|b| !b.is_empty()) {
        write_section(tx, &id, "Brief", None, brief)?;
    }
    Ok(of_item(&id, Some(1)))
}

enum Form {
    /// Never empty.
    Title,
    Text,
    Hours,
    YesNo,
    OneOf(&'static [&'static str]),
    /// An item which does not lie below this one, nor waits for it.
    Parent,
}

const OF_ALL: [(&str, Form); 2] = [("title", Form::Title), ("short", Form::Text)];
/// The other fields of an issue are set by requests of their own, with their rules.
const OF_ISSUES: [(&str, Form); 11] = [
    ("parent", Form::Parent),
    ("role_wanted", Form::Text),
    ("priority", Form::OneOf(&["high", "medium", "low"])),
    ("small", Form::YesNo),
    ("size", Form::OneOf(&["XS", "S", "M", "L", "XL"])),
    ("estimate_raw_h", Form::Hours),
    ("estimate_h", Form::Hours),
    ("estimate_low_h", Form::Hours),
    ("estimate_high_h", Form::Hours),
    ("worktree", Form::Text),
    ("branch", Form::Text),
];

fn set_fields(tx: &mut Tx<'_>, who: &Actor, id: &str, set: &SetFields) -> Result<Done> {
    let item = the_item(tx, id)?;
    if !matches!(item["kind"].as_str(), Some("issue" | "task" | "group")) {
        return Err(bad(format!(
            "{id} is no issue and no task: it has requests of its own."
        )));
    }
    let own: &[(&str, Form)] = if item["kind"] == json!("issue") {
        &OF_ISSUES
    } else {
        &[]
    };
    let mut new = Map::new();
    for (name, value) in &set.fields {
        let Some((_, form)) = OF_ALL.iter().chain(own).find(|(n, _)| n == name) else {
            let known: Vec<_> = OF_ALL.iter().chain(own).map(|(n, _)| *n).collect();
            return Err(bad(format!(
                "{name} of {id} cannot be set here. These can: {}.",
                known.join(", ")
            )));
        };
        let wanted = match (form, value) {
            (Form::Title, Value::String(s)) if !s.trim().is_empty() => None,
            (Form::Title, _) => Some("a text which is not empty".to_owned()),
            (Form::YesNo, Value::Bool(_)) => None,
            (Form::YesNo, _) => Some("true or false".to_owned()),
            (_, Value::Null) | (Form::Text | Form::Parent, Value::String(_)) => None,
            (Form::Text | Form::Parent, _) => Some("a text or null".to_owned()),
            (Form::Hours, v) => v
                .as_f64()
                .is_none_or(|h| h < 0.0)
                .then(|| "hours, 0 or more, or null".to_owned()),
            (Form::OneOf(words), v) => (!words.iter().any(|w| v == w))
                .then(|| format!("one of {}, or null", words.join(", "))),
        };
        if let Some(words) = value.as_str() {
            one_line(name, words)?;
        }
        if let Some(wanted) = wanted {
            return Err(bad(format!("{name} is {wanted}, not {value}.")));
        }
        new.insert(name.clone(), value.clone());
    }
    if new.is_empty() {
        return Err(bad("No field is named."));
    }
    let have = item["version"].as_i64().unwrap_or(0);
    let Some(read) = set.version else {
        return Err(Refusal::new(
            Code::VersionMissing,
            format!("{id} has version {have}: read it, then give the version which you read."),
        ));
    };
    if read > have {
        return Err(bad(format!(
            "{id} has version {have}, there is no {read} yet."
        )));
    }
    let versions = field_versions(&item)?;
    for name in new.keys() {
        let last = |n: usize| versions.get(name).and_then(|v| v[n].as_i64()).unwrap_or(0);
        if last(0) > read {
            let now = match tx.row("issue", json!({ "item": id }))? {
                Some(issue) if !item.contains_key(name) => issue[name].clone(),
                _ => item[name].clone(),
            };
            return Err(conflict(
                tx,
                name,
                id,
                last(1),
                have,
                read,
                json!({ "version": have, name: now }),
            )?);
        }
    }
    if let Some(parent) = new.get("parent").and_then(Value::as_str) {
        the_item(tx, parent)?;
        // The parent waits for its parts.
        work::no_circle(tx, parent, id)?;
    }
    if new.contains_key("priority") {
        // Named by the user: by the human itself, or told to the PM.
        let told = set.told.clone().filter(|t| !t.trim().is_empty());
        let told = told.or_else(|| (who.user == "human").then(|| "用户".to_owned()));
        new.insert("priority_told".into(), json!(told));
    }
    tx.set_item(id, Value::Object(new))?;
    let version = the_item(tx, id)?["version"].as_i64();
    Ok(Done {
        reason: set.why.clone(),
        ..of_item(id, version)
    })
}

/// `Result of T1213 was changed by runtime-a at 14:50 (version 7, yours 6).`
fn conflict(
    tx: &Tx<'_>,
    what: &str,
    id: &str,
    change: i64,
    have: i64,
    read: i64,
    current: Value,
) -> Result<Refusal> {
    let row = tx.query("SELECT user, strftime('%H:%M', at, 'unixepoch', 'localtime') AS at FROM change WHERE seq = ?1", &[&change])?.pop();
    let by = row
        .map(|r| {
            format!(
                " by {} at {}",
                r["user"].as_str().unwrap_or(""),
                r["at"].as_str().unwrap_or("")
            )
        })
        .unwrap_or_default();
    let message = format!("{what} of {id} was changed{by} (version {have}, yours {read}).");
    Ok(Refusal {
        current: Some(current),
        ..Refusal::new(Code::VersionConflict, message)
    })
}

/// An old issue can have a name twice: the first one is meant.
fn the_section(tx: &Tx<'_>, item: &str, name: &str) -> Result<Option<Fields>> {
    Ok(tx
        .query(
            "SELECT * FROM section WHERE item = ?1 AND name = ?2 ORDER BY position LIMIT 1",
            &[&item, &name],
        )?
        .pop())
}

/// A text of one line, for the head of a file: a break in it would begin another field there.
pub(crate) fn one_line(field: &str, value: &str) -> Result<()> {
    if value.contains(char::is_control) {
        return Err(bad(format!("{field} is one line.")));
    }
    Ok(())
}

fn write_section(
    tx: &mut Tx<'_>,
    item: &str,
    name: &str,
    read: Option<i64>,
    text: &str,
) -> Result<Done> {
    the_item(tx, item)?;
    not_empty("The name of the text", name)?;
    crate::ledger::name_of_text(name)?;
    let Some(section) = the_section(tx, item, name)? else {
        if let Some(read) = read.filter(|v| *v != 0) {
            return Err(bad(format!(
                "{item} has no text {name} yet, and so no version {read}: leave the version out."
            )));
        }
        return put_section(tx, item, name, None, text);
    };
    let have = section["version"].as_i64().unwrap_or(0);
    match read {
        None if section["text"] != json!("") => Err(Refusal::new(
            Code::VersionMissing,
            format!(
                "{name} of {item} exists (version {have}): read it, then give version {have}, or add to its end."
            ),
        )),
        Some(read) if read != have => {
            let change = section["changed"].as_i64().unwrap_or(0);
            Err(conflict(
                tx,
                name,
                item,
                change,
                have,
                read,
                json!({ "version": have, "text": section["text"] }),
            )?)
        }
        _ => put_section(tx, item, name, Some(&section), text),
    }
}

fn append_section(tx: &mut Tx<'_>, item: &str, name: &str, text: &str) -> Result<Done> {
    the_item(tx, item)?;
    not_empty("The name of the text", name)?;
    crate::ledger::name_of_text(name)?;
    not_empty("text", text)?;
    let section = the_section(tx, item, name)?;
    let before = section
        .as_ref()
        .and_then(|s| s["text"].as_str())
        .unwrap_or("");
    let between = if before.is_empty() || before.ends_with('\n') {
        ""
    } else {
        "\n"
    };
    let whole = format!("{before}{between}{text}");
    put_section(tx, item, name, section.as_ref(), &whole)
}

fn put_section(
    tx: &mut Tx<'_>,
    item: &str,
    name: &str,
    section: Option<&Fields>,
    text: &str,
) -> Result<Done> {
    let Some(section) = section else {
        let position = tx.query(
            "SELECT coalesce(max(position), 0) + 1 AS n FROM section WHERE item = ?1",
            &[&item],
        )?[0]["n"]
            .clone();
        tx.insert("section", json!({ "item": item, "name": name, "position": position, "text": text, "changed": tx.seq }))?;
        return Ok(of_item(item, Some(1)));
    };
    let mut version = section["version"].as_i64().unwrap_or(0);
    if section["text"] != json!(text) {
        version += 1;
        tx.update(
            "section",
            json!({ "item": item, "position": section["position"] }),
            json!({ "text": text, "version": version, "changed": tx.seq }),
        )?;
    }
    Ok(of_item(item, Some(version)))
}

pub(crate) fn entry(
    tx: &mut Tx<'_>,
    who: &Actor,
    item: &str,
    kind: &str,
    text: &str,
) -> Result<Done> {
    the_item(tx, item)?;
    not_empty("text", text)?;
    crate::chat::before_entry(tx, item)?;
    let number = tx.next_number("entry")?;
    tx.insert("entry", json!({ "number": number, "item": item, "at": tx.now, "user": who.user, "run": who.run, "kind": kind, "text": text }))?;
    Ok(Done {
        number: Some(number),
        ..of_item(item, None)
    })
}
