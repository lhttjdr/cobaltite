//! What the service is asked and what it answers (DESIGN.md, sections 4.3 and 7). Fields have the names of the tables.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// Who asks: always a user; the run stands beside it as a detail.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Actor {
    pub user: String,
    pub run: Option<String>,
}

macro_rules! requests {
    ($($(#[$doc:meta])* $name:ident $verb:literal { $($field:ident: $type:ty),* $(,)? })*) => {
        /// Each request that changes something. There is no other way to change anything.
        #[derive(Clone, Debug, PartialEq, Serialize)]
        #[serde(tag = "verb")]
        pub enum Request {
            $($(#[$doc])* #[serde(rename = $verb)] $name { $($field: $type),* },)*
        }

        impl Request {
            pub const VERBS: &[&str] = &[$($verb),*];

            /// The verb as it stands in the history.
            pub fn verb(&self) -> &'static str {
                match self { $(Request::$name { .. } => $verb,)* }
            }
        }
    };
}

requests! {
    /// `roles.toml`, whole.
    LoadRoles "load_roles" { text: String }
    LoadTemplate "load_template" { text: String }
    /// `private-words.txt`, whole.
    LoadWords "load_words" { text: String }

    /// The first request of a session of the PM: gives its token.
    Hello "hello" { take_over: bool }
    NewUser "new_user" { role: String }
    RetireUser "retire_user" { user: String, why: String }
    ActivateUser "activate_user" { user: String }
    /// Ends the open run of a user who has work, and gives a token for a new one.
    NewRun "new_run" { user: String }
    /// Which agent of Claude Code a run is.
    LinkRun "link_run" { run: String, agent: String }

    NewTask "new_task" { task: NewTask }
    /// Fields of a task or a step.
    SetFields "set_fields" { item: String, set: SetFields }
    SetState "set_state" { item: String, to: TaskState, why: Option<String> }
    AddDepend "add_depend" { item: String, on: String, kind: DependKind }
    RemoveDepend "remove_depend" { item: String, on: String }
    AddClaim "add_claim" { item: String, pattern: String }
    RemoveClaim "remove_claim" { item: String, pattern: String }
    /// Exempts a task or a step from one rule.
    Waive "waive" { item: String, rule: Code, why: String }

    Dispatch "dispatch" { dispatch: Dispatch }
    Withdraw "withdraw" { step: String, user: Option<String>, why: Option<String> }
    Start "start" { step: String }
    Stop "stop" { step: String }
    Block "block" { step: String, why: String }
    Submit "submit" { step: String, submit: Submit }
    Pass "pass" { step: String, what: String }
    Return "return" { step: String, points: String, fault: Option<String> }
    Skip "skip" { step: String, why: String }
    /// The common cause of the returns of a step, from the second one on.
    Cause "cause" { step: String, text: String }

    /// One long text, whole.
    WriteSection "write_section" { item: String, name: String, write: WriteSection }
    /// To the end of a long text.
    AppendSection "append_section" { item: String, name: String, text: String }
    Log "log" { item: String, text: String }
    Comment "comment" { item: String, text: String }
    AddLink "add_link" { item: String, link: Link }
    RemoveLink "remove_link" { item: String, link: LinkKey }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NewTask {
    pub title: String,
    /// `software`: gives the steps.
    pub template: String,
    #[serde(default)]
    pub short: Option<String>,
    /// A group, a task, or the step in which it was cut.
    #[serde(default)]
    pub parent: Option<String>,
    /// The text of the section Brief.
    #[serde(default)]
    pub brief: Option<String>,
    /// Without the steps which the template leaves out for a small task.
    #[serde(default)]
    pub small: bool,
}

/// Without `role`: the one which the template names. Without `duty`: what the step waits for.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dispatch {
    pub step: String,
    #[serde(default)]
    pub role: Option<String>,
    #[serde(default)]
    pub duty: Option<Duty>,
    #[serde(default)]
    pub user: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Submit {
    /// What is handed over: commit, counts, logs.
    pub what: String,
    #[serde(default)]
    pub commits: Vec<String>,
    /// By the PM, for a user whose agent has ended.
    #[serde(default)]
    pub for_user: Option<String>,
}

macro_rules! words {
    ($(#[$doc:meta])* $type:ident { $($name:ident $word:literal),* $(,)? }) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
        pub enum $type { $(#[serde(rename = $word)] $name),* }

        impl $type {
            pub const ALL: &[$type] = &[$($type::$name),*];

            pub fn name(self) -> &'static str {
                match self { $($type::$name => $word),* }
            }
        }
    };
}

words!(Duty { Author "author", Reviewer "reviewer" });
words!(
    /// `finish`: must be done before. `order`: the same files, one after the other.
    DependKind { Finish "finish", Order "order" }
);
words!(TaskState { Todo "todo", Doing "doing", Blocked "blocked", MergeQueue "merge-queue", Done "done", Dropped "dropped" });
words!(LinkKind { File "file", Commit "commit", Branch "branch", Page "page", Url "url" });

/// `version` is that of the item which was read. It is refused only when one of the same fields was changed since.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SetFields {
    #[serde(default)]
    pub version: Option<i64>,
    #[serde(default)]
    pub why: Option<String>,
    #[serde(flatten)]
    pub fields: Map<String, Value>,
}

/// `version` is that of the text which was read; not needed while there is none.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WriteSection {
    #[serde(default)]
    pub version: Option<i64>,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Link {
    pub kind: LinkKind,
    pub target: String,
    #[serde(default)]
    pub label: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LinkKey {
    pub kind: LinkKind,
    pub target: String,
}

/// `change` is the number of the row in the history; none when everything was already as asked.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Answer {
    /// The item, user or role which was made or changed.
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<i64>,
    /// Of a log line or a comment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<i64>,
    pub change: Option<i64>,
    /// What only some requests answer: the user, run and token of a dispatch.
    #[serde(flatten)]
    pub more: Map<String, Value>,
}

words!(
    /// The codes of section 4.3 which are there so far, and three which every request can get.
    Code {
        BadRequest "bad_request", NotFound "not_found", Internal "internal",
        NoUser "no_user", PmActive "pm_active", NotAllowed "not_allowed", NotAssigned "not_assigned",
        UserBusy "user_busy", UserRetired "user_retired", BadTransition "bad_transition", ReasonMissing "reason_missing",
        DependsOpen "depends_open", DependsCircle "depends_circle", ClaimOverlap "claim_overlap", ClaimMissing "claim_missing",
        EstimateMissing "estimate_missing", StepOrder "step_order", StepTaken "step_taken", SubmitFirst "submit_first",
        OwnWork "own_work", RoleConflict "role_conflict", CauseMissing "cause_missing", FaultMissing "fault_missing",
        CheckFailed "check_failed", OpenParts "open_parts", VersionMissing "version_missing",
        VersionConflict "version_conflict", PrivateText "private_text",
    }
);

impl Code {
    pub fn status(self) -> u16 {
        match self {
            Code::BadRequest => 400,
            Code::NoUser => 401,
            Code::NotAllowed | Code::NotAssigned => 403,
            Code::NotFound => 404,
            Code::ReasonMissing
            | Code::ClaimMissing
            | Code::EstimateMissing
            | Code::CauseMissing
            | Code::FaultMissing
            | Code::CheckFailed
            | Code::PrivateText => 422,
            Code::Internal => 500,
            _ => 409,
        }
    }
}

/// The body of every refusal. The message says what is wrong and what to do.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Refusal {
    pub error: Code,
    pub message: String,
    #[serde(default)]
    pub details: Vec<String>,
    /// Always null: nothing was changed.
    pub change: Option<i64>,
    /// What is there now, after a conflict of versions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub current: Option<Value>,
}

impl Refusal {
    pub fn new(error: Code, message: impl Into<String>) -> Refusal {
        Refusal {
            error,
            message: message.into(),
            details: Vec::new(),
            change: None,
            current: None,
        }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.error.name(), self.message)
    }
}

impl std::error::Error for Refusal {}
