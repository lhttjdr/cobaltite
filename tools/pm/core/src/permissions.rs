//! Who may do what: `roles.toml` (DESIGN.md, 2.6).

use crate::rows::{Fields, Tx, query};
use crate::{Result, bad, internal};
use pm_api::{AgentFile, Code, Refusal, Request};
use rusqlite::Connection;
use serde::Deserialize;
use serde_json::json;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Permission {
    Create,
    State,
    Assign,
    /// Goal and issues of a sprint; deliveries.
    Plan,
    CancelSprint,
    Submit,
    Verdict,
    ReturnEarlier,
    Write,
    Comment,
    Mark,
    First,
    Waive,
    Load,
    /// Upload a file.
    File,
    /// Hold, drain and tidy test machines.
    Machines,
}

/// Where a permission holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    All,
    Own,
    /// For a user whose agent has ended.
    Ended,
    /// With the words of the user.
    Told,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
struct Set {
    all: Vec<Permission>,
    own: Vec<Permission>,
    ended: Vec<Permission>,
    told: Vec<Permission>,
    not_waive: Vec<Code>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Role {
    pub label: String,
    pub short: String,
    pub set: String,
    #[serde(default)]
    pub single: bool,
    #[serde(default)]
    pub many: bool,
    /// The Claude Code agent type; None: the name of the role (2.7).
    #[serde(default)]
    pub agent: Option<String>,
    /// True: a Claude Code built-in, with no agent file.
    #[serde(default)]
    pub builtin: bool,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Roles {
    set: BTreeMap<String, Set>,
    pub role: BTreeMap<String, Role>,
    /// The member whom the word `pm` of the old ledger means; None: there is none yet.
    #[serde(skip)]
    pub(crate) pm: Option<String>,
}

impl Roles {
    pub fn parse(text: &str) -> Result<Roles> {
        let roles: Roles = toml::from_str(text).map_err(|e| bad(format!("roles.toml: {e}")))?;
        for (name, role) in &roles.role {
            if !roles.set.contains_key(&role.set) {
                return Err(bad(format!(
                    "roles.toml: the set {} of {name} is not there.",
                    role.set
                )));
            }
            if role.short.is_empty()
                || !role
                    .short
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
            {
                return Err(bad(format!(
                    "roles.toml: short of {name} has only small letters and digits: it begins the ids of users."
                )));
            }
        }
        Ok(roles)
    }

    /// The newest which were loaded; empty before.
    pub(crate) fn of(connection: &Connection) -> Result<Roles> {
        match query(
            connection,
            "SELECT text FROM setting WHERE name = 'roles' ORDER BY version DESC LIMIT 1",
            &[],
        )?
        .pop()
        {
            Some(row) => {
                let mut roles = Roles::parse(row["text"].as_str().unwrap_or_default())?;
                roles.pm = Some(crate::people::member(connection, "pm")?).filter(|m| m != "pm");
                Ok(roles)
            }
            None => Ok(Roles::default()),
        }
    }

    pub fn scope(&self, set: &str, permission: Permission) -> Option<Scope> {
        let set = self.set.get(set)?;
        [
            (&set.all, Scope::All),
            (&set.own, Scope::Own),
            (&set.ended, Scope::Ended),
            (&set.told, Scope::Told),
        ]
        .into_iter()
        .find(|(list, _)| list.contains(&permission))
        .map(|(_, scope)| scope)
    }

    fn not_waived(&self, set: &str, rule: Code) -> bool {
        self.set
            .get(set)
            .is_some_and(|s| s.not_waive.contains(&rule))
    }

    /// Not bound to one issue.
    pub(crate) fn many(&self, role: &str) -> bool {
        self.role.get(role).is_some_and(|r| r.many)
    }

    /// The role which runs as this Claude Code agent type; None: no role of the team is it (2.7).
    pub fn role_of_agent(&self, agent: &str) -> Option<&str> {
        self.role.iter().find_map(|(name, role)| {
            (role.agent.as_deref().unwrap_or(name) == agent).then_some(name.as_str())
        })
    }
}

/// The set of a user: that of its role; the human and the system users have one of their kind.
pub(crate) fn set_of<'r>(roles: &'r Roles, user: &'r Fields) -> &'r str {
    let role = user["role"].as_str().and_then(|r| roles.role.get(r));
    role.map_or(user["kind"].as_str().unwrap_or_default(), |r| &r.set)
}

/// What a request needs. `None`: anybody (`Hello`), or the assignment itself is what it needs.
pub(crate) fn needed(request: &Request) -> Option<Permission> {
    Some(match request {
        Request::LoadRoles { .. }
        | Request::LoadTemplate { .. }
        | Request::LoadWords { .. }
        | Request::LoadWorkflow { .. }
        | Request::LoadSurfaces { .. }
        | Request::LoadPeople { .. }
        | Request::LoadEpics { .. }
        | Request::SetMode { .. } => Permission::Load,
        Request::Machine { .. } => Permission::Machines,
        Request::Hello { .. }
        | Request::Start { .. }
        | Request::Stop { .. }
        | Request::Block { .. } => return None,
        Request::AddPerson { .. }
        | Request::SetPerson { .. }
        | Request::RetirePerson { .. }
        | Request::ActivatePerson { .. }
        | Request::NewRun { .. }
        | Request::LinkRun { .. }
        | Request::Dispatch { .. }
        | Request::Withdraw { .. } => Permission::Assign,
        Request::NewIssue { .. }
        | Request::SetFields { .. }
        | Request::AddDepend { .. }
        | Request::RemoveDepend { .. }
        | Request::AddClaim { .. }
        | Request::RemoveClaim { .. } => Permission::Create,
        Request::SetState { .. }
        | Request::Skip { .. }
        | Request::Cause { .. }
        | Request::Reopen { .. } => Permission::State,
        Request::Waive { .. } => Permission::Waive,
        Request::Submit { .. } => Permission::Submit,
        Request::Pass { .. } => Permission::Verdict,
        // A verdict on the own review, or the return of an earlier task: decided where the task is known.
        Request::Return { .. } => return None,
        // The brief is the PM's; the author writes the other texts.
        Request::WriteSection { name, .. } | Request::AppendSection { name, .. }
            if name.trim() == "Brief" =>
        {
            Permission::Create
        }
        Request::WriteSection { .. }
        | Request::AppendSection { .. }
        | Request::Log { .. }
        | Request::AddLink { .. }
        | Request::RemoveLink { .. } => Permission::Write,
        Request::AddFile { .. } => Permission::File,
        Request::MoveFile { .. } => Permission::Assign,
        // The own one: looked at where the file is known. A report comes from the service itself.
        Request::WithdrawFile { .. } | Request::AddReport { .. } => return None,
        Request::Comment { .. } | Request::ChatMessage { .. } => Permission::Comment,
        Request::SetMark { .. } => Permission::Mark,
        Request::SetFirst { .. } => Permission::First,
        Request::CancelSprint { .. } => Permission::CancelSprint,
        // The clock is the service's own: looked at where it is done.
        Request::Clock {} => return None,
        // `workflow.toml` says who may: looked at where the task is known.
        Request::Move { .. } | Request::SetFlag { .. } | Request::TakeFlag { .. } => return None,
        Request::ChatEdit { .. }
        | Request::ChatWithdraw { .. }
        | Request::ChatDecide { .. }
        | Request::ChatGive { .. }
        | Request::ChatRead { .. }
        | Request::ChatSettings { .. }
        | Request::ChatMove { .. }
        | Request::ChatDelivery { .. }
        | Request::ChatHook { .. } => return None,
        Request::SetGoal { .. }
        | Request::SetReached { .. }
        | Request::StartSprint { .. }
        | Request::EndSprint { .. }
        | Request::ChooseIssue { .. }
        | Request::UnchooseIssue { .. }
        | Request::Join { .. }
        | Request::OpenDelivery { .. }
        | Request::AddToDelivery { .. }
        | Request::TakeOutOfDelivery { .. }
        | Request::PushDelivery { .. }
        | Request::GiveUpDelivery { .. } => Permission::Plan,
    })
}

/// "may not …", and what to do instead.
fn words(permission: Permission) -> (&'static str, &'static str) {
    match permission {
        Permission::Create => (
            "create issues or change their fields, dependencies, claims or brief",
            "the PM does. Write what is needed: pm comment \"…\"",
        ),
        Permission::State => (
            "change the state of an issue",
            "the PM does. Use: pm block \"<reason>\"",
        ),
        Permission::Assign => ("assign, withdraw, add or retire users", "the PM does"),
        Permission::Plan => ("plan a sprint or a delivery", "the PM does"),
        Permission::CancelSprint => ("cancel a sprint", "the user does"),
        Permission::First => ("put an issue before all others", "the user does"),
        Permission::Submit => ("submit a task", "its author does"),
        Permission::Verdict => ("pass or return a task", "its reviewer does"),
        Permission::ReturnEarlier => (
            "return an earlier task",
            "the author or reviewer of a later task does",
        ),
        Permission::Write => ("write here", "use: pm comment \"…\""),
        Permission::File => ("upload a file here", "ask the PM"),
        Permission::Comment => ("comment", "ask the PM"),
        Permission::Mark => ("set marks", "the PM does"),
        Permission::Waive => ("exempt from a rule", "ask the PM"),
        Permission::Machines => ("hold, drain or tidy test machines", "the dispatcher does"),
        Permission::Load => ("load templates, roles or words", "the PM does"),
    }
}

/// The user with its role, for messages: `java-b (java-engineer)`.
fn called(user: &Fields) -> String {
    let id = user["id"].as_str().unwrap_or_default();
    match user["role"].as_str() {
        Some(role) if role != id => format!("{id} ({role})"),
        _ => id.to_owned(),
    }
}

pub(crate) fn not_allowed(user: &Fields, permission: Permission) -> Refusal {
    let (what, instead) = words(permission);
    Refusal::new(
        Code::NotAllowed,
        format!("{} may not {what}: {instead}.", called(user)),
    )
}

/// Refuses what the role may not do. Where it may only do it with the assignment, that is looked up for the item.
pub(crate) fn check(tx: &Tx<'_>, roles: &Roles, user: &Fields, request: &Request) -> Result<()> {
    let set = set_of(roles, user);
    // Before there are roles which can be read, the service itself or the human has to load them.
    if roles.role.is_empty()
        && matches!(user["kind"].as_str(), Some("system" | "human"))
        && needed(request) == Some(Permission::Load)
    {
        return Ok(());
    }
    if let Some(permission) = needed(request) {
        match roles.scope(set, permission) {
            None => return Err(not_allowed(user, permission)),
            Some(Scope::Own) => assigned(tx, user, item_of(request).unwrap_or_default())?,
            Some(Scope::Told) if !told(request) => {
                return Err(Refusal::new(
                    Code::NotAllowed,
                    format!(
                        "{} does this only as the user told: --told \"<words of the user>\".",
                        called(user)
                    ),
                ))
            }
            Some(Scope::All | Scope::Ended | Scope::Told) => {
                if let Request::Waive { rule, .. } = request {
                    if roles.not_waived(set, *rule) {
                        return Err(Refusal::new(
                            Code::NotAllowed,
                            format!(
                                "{} exempts nobody from {}: only the human can.",
                                called(user),
                                rule.name()
                            ),
                        ));
                    }
                }
            }
        }
    }
    if crate::chat::is_chat(request) {
        crate::chat::may(tx, user, request)?;
    }
    Ok(())
}

/// Does the request have the words of the user?
fn told(request: &Request) -> bool {
    match request {
        Request::SetFirst { told, .. } | Request::CancelSprint { told, .. } => {
            told.as_deref().is_some_and(|t| !t.trim().is_empty())
        }
        _ => false,
    }
}

fn item_of(request: &Request) -> Option<&str> {
    match request {
        Request::Submit { task, .. } | Request::Pass { task, .. } => Some(task),
        Request::WriteSection { item, .. }
        | Request::AppendSection { item, .. }
        | Request::Log { item, .. }
        | Request::AddFile { item, .. }
        | Request::AddLink { item, .. }
        | Request::RemoveLink { item, .. } => Some(item),
        _ => None,
    }
}

/// Own: the user has the assignment at the task, or, for the issue itself, at one of its tasks.
fn assigned(tx: &Tx<'_>, user: &Fields, item: &str) -> Result<()> {
    let id = user["id"].as_str().unwrap_or_default();
    let sql = "SELECT 1 AS x FROM assignment a JOIN item i ON i.id = a.task WHERE a.user = ?1 AND a.until IS NULL AND (a.task = ?2 OR i.parent = ?2)";
    if tx.query(sql, &[&id, &item])?.is_empty() {
        Err(not_assigned(tx, id, item)?)
    } else {
        Ok(())
    }
}

/// `java-b has no assignment at T1213-3 (author: runtime-a).`
pub(crate) fn not_assigned(tx: &Tx<'_>, user: &str, item: &str) -> Result<Refusal> {
    if tx.row("item", json!({ "id": item }))?.is_none() {
        return Ok(Refusal::new(Code::NotFound, format!("There is no {item}.")));
    }
    let sql = "SELECT duty, user FROM assignment WHERE task = ?1 AND until IS NULL ORDER BY duty";
    let have: Vec<_> = tx
        .query(sql, &[&item])?
        .iter()
        .map(|a| {
            format!(
                "{}: {}",
                a["duty"].as_str().unwrap_or(""),
                a["user"].as_str().unwrap_or("")
            )
        })
        .collect();
    let have = if have.is_empty() {
        String::new()
    } else {
        format!(" ({})", have.join(", "))
    };
    Ok(Refusal::new(
        Code::NotAssigned,
        format!("{user} has no assignment at {item}{have}."),
    ))
}

/// Exempted by a waiver, for the item or its issue?
pub(crate) fn waived(tx: &Tx<'_>, item: &str, rule: Code) -> Result<bool> {
    let sql = "SELECT 1 AS x FROM waiver WHERE rule = ?2 AND item IN (?1, (SELECT parent FROM item WHERE id = ?1 AND kind = 'task'))";
    Ok(!tx.query(sql, &[&item, &rule.name()])?.is_empty())
}

/// The roles which hold for a request. When those in the database cannot be read (a newer program may be stricter), good
/// ones can still be loaded, and nothing else is done.
pub(crate) fn roles_of(tx: &Tx<'_>, request: &Request) -> Result<Roles> {
    match Roles::of(tx.connection()) {
        Err(_) if matches!(request, Request::LoadRoles { .. }) => Ok(Roles::default()),
        Err(refusal) => Err(bad(format!(
            "The roles in the database cannot be read, load good ones first (pm template load): {}",
            refusal.message
        ))),
        good => good,
    }
}

/// The role of names of the old ledger, from before they were a kind of their own.
const FORMER: &str = "former";

/// Nobody has it any more.
fn without_former(tx: &mut Tx<'_>) -> Result<()> {
    if tx.row("role", json!({ "name": FORMER }))?.is_none() {
        return Ok(());
    }
    for user in tx.query("SELECT id FROM user WHERE role = ?1", &[&FORMER])? {
        let new = json!({ "kind": "old", "role": null, "active": 0 });
        tx.update("user", json!({ "id": user["id"] }), new)?;
    }
    tx.delete("role", json!({ "name": FORMER }))?;
    Ok(())
}

/// Loads `roles.toml` and, when given, the agent files of `.claude/agents` as one set (DESIGN.md, 2.7). It makes no member.
pub(crate) fn load(tx: &mut Tx<'_>, text: &str, agents: Option<&[AgentFile]>) -> Result<()> {
    let roles = Roles::parse(text)?;
    if !roles.role.contains_key(FORMER) {
        without_former(tx)?;
    }
    let missing: Vec<String> = tx
        .query("SELECT name FROM role", &[])?
        .iter()
        .filter_map(|r| r["name"].as_str())
        .filter(|name| !roles.role.contains_key(*name))
        .map(str::to_owned)
        .collect();
    let new_agents = match agents {
        None => {
            if !missing.is_empty() {
                let mut lines: Vec<String> = missing
                    .iter()
                    .map(|name| {
                        format!(
                            "roles.toml: the role {name} is missing. It has users or a history: leave it in, and retire them."
                        )
                    })
                    .collect();
                lines.sort();
                lines.dedup();
                let mut refusal = bad(lines[0].clone());
                refusal.details = lines;
                return Err(refusal);
            }
            None
        }
        Some(files) => Some(crate::roles_check::check(text, &roles, files, &missing)?),
    };
    for (name, role) in &roles.role {
        let row = json!({
            "label": role.label, "short": role.short, "single": role.single, "permission_set": role.set,
            "agent": role.agent, "builtin": role.builtin,
        });
        if tx.row("role", json!({ "name": name }))?.is_some() {
            tx.update("role", json!({ "name": name }), row)?;
        } else {
            let mut row = crate::rows::fields(row);
            row.insert("name".into(), json!(name));
            tx.insert("role", row.into())
                .map_err(|e| internal(format!("{name}: {}", e.message)))?;
        }
    }
    if let Some(agents) = new_agents {
        let keep: std::collections::BTreeSet<&str> =
            agents.iter().map(|a| a.name.as_str()).collect();
        for row in tx.query("SELECT name FROM agent", &[])? {
            let name = row["name"].as_str().unwrap_or_default().to_owned();
            if !keep.contains(name.as_str()) {
                tx.delete("agent", json!({ "name": name }))?;
            }
        }
        for agent in &agents {
            let row = json!({
                "path": agent.path,
                "description": agent.description,
                "tools": agent.tools.as_ref().map(|t| serde_json::to_string(t).unwrap_or_default()),
                "model": agent.model,
                "skills": serde_json::to_string(&agent.skills).unwrap_or_default(),
            });
            if tx.row("agent", json!({ "name": agent.name }))?.is_some() {
                tx.update("agent", json!({ "name": agent.name }), row)?;
            } else {
                let mut row = crate::rows::fields(row);
                row.insert("name".into(), json!(agent.name));
                tx.insert("agent", row.into())
                    .map_err(|e| internal(format!("{}: {}", agent.name, e.message)))?;
            }
        }
    }
    Ok(())
}
