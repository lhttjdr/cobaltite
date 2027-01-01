//! The answers of 成员: `web/src/api/people.ts` (DESIGN.md, 2.1 and 9.8).

use crate::Duty;
use crate::board::{Category, Head, Named};
use serde::Serialize;

/// A member and what he does now.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Member {
    pub id: String,
    pub name: String,
    pub role: Named,
    pub good_at: Vec<Named>,
    pub active: bool,
    pub version: Option<i64>,
    /// `free`, `working`, `waiting`, `retired`. None: only the ledger is read, which names no member.
    pub state: Option<String>,
    pub task: Option<String>,
    pub kind: Option<Named>,
    pub since: Option<i64>,
    pub sign: Option<String>,
    /// False: changed here, and not yet written into `people.toml`.
    pub in_file: bool,
}

/// What the agent of a role is, from `.claude/agents/<type>.md` on `main` (2.7, 7.10).
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct AgentInfo {
    /// The Claude Code agent type.
    #[serde(rename = "type")]
    pub kind: String,
    /// A Claude Code built-in: no file, and `path` and `description` are null.
    pub builtin: bool,
    pub path: Option<String>,
    pub description: Option<String>,
    /// Null: all tools; empty: no tools.
    pub tools: Option<Vec<String>>,
    /// Null: the model of the session.
    pub model: Option<String>,
    pub skills: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RoleRow {
    #[serde(flatten)]
    pub role: Named,
    pub agent: AgentInfo,
    /// Tasks at which somebody of the role works whose name nobody knows.
    pub at_work: Vec<String>,
}

/// `GET /api/roles/<role>` (7.10).
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RolePage {
    pub head: Head,
    pub role: Named,
    pub agent: AgentInfo,
    pub at_work: Vec<String>,
    /// All members of the role, free first.
    pub members: Vec<Member>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct People {
    pub head: Head,
    pub people: Vec<Member>,
    /// Also those without a member.
    pub roles: Vec<RoleRow>,
    pub epics: Vec<Named>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct MemberTask {
    pub task: String,
    pub title: String,
    pub kind: Named,
    pub duty: Duty,
    pub state: String,
    pub category: Category,
    pub at: i64,
}

/// What is not known is null.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Record {
    pub tasks: i64,
    pub returned: i64,
    pub reviews: i64,
    pub worked_h: Option<f64>,
    pub estimate_h: Option<f64>,
    pub tokens: Option<i64>,
}

/// A change of the entry.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct EntryChange {
    pub at: i64,
    pub by: Option<String>,
    pub text: String,
    pub why: Option<String>,
    pub commit: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Attendance {
    pub id: String,
    pub began: i64,
    pub ended: Option<i64>,
    pub task: Option<String>,
    pub tokens: Option<i64>,
    pub usd: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct MemberPage {
    pub head: Head,
    pub member: Member,
    /// The newest first.
    pub tasks: Option<Vec<MemberTask>>,
    pub record: Option<Record>,
    pub changes: Vec<EntryChange>,
    pub runs: Option<Vec<Attendance>>,
}
