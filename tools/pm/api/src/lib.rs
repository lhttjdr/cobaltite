//! What the service is asked and what it answers (DESIGN.md, sections 4.3 and 7). Fields have the names of the tables.

pub mod board;
pub mod change;
pub mod chat;
pub mod charts;
pub mod notices;
pub mod people;
pub mod reports;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// Who asks: always a user; the run stands beside it as a detail.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Actor {
    pub user: String,
    pub run: Option<String>,
}

/// A file of `.claude/agents` on `main`: its path and its whole text (DESIGN.md, 2.7).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AgentFile {
    pub path: String,
    pub text: String,
}

macro_rules! requests {
    ($($(#[$doc:meta])* $name:ident $verb:literal { $($(#[$of_field:meta])* $field:ident: $type:ty),* $(,)? })*) => {
        /// Each request that changes something. There is no other way to change anything.
        #[derive(Clone, Debug, PartialEq, Serialize)]
        #[serde(tag = "verb")]
        pub enum Request {
            $($(#[$doc])* #[serde(rename = $verb)] $name { $($(#[$of_field])* $field: $type),* },)*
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
    /// `roles.toml`, whole; `agents`: the top-level `.md` files of `.claude/agents` on `main` (2.7).
    LoadRoles "load_roles" { text: String, agents: Option<Vec<AgentFile>> }
    /// Something is done about a test machine (6.3). `delivery`: `b307`; `size`: cores.
    Machine "machine" { act: MachineAct, machine: Option<String>, delivery: Option<String>, size: Option<i64>, problem: Option<i64>, why: Option<String> }
    LoadTemplate "load_template" { text: String }
    /// `private-words.txt`, whole.
    LoadWords "load_words" { text: String }

    /// `workflow.toml`, whole.
    LoadWorkflow "load_workflow" { text: String }
    /// `design/interfaces.tsv`, whole: the catalog of public surfaces.
    LoadSurfaces "load_surfaces" { text: String }
        /// `mirror`: the files of the ledger rule, and only they change issues. `service`: this service does.
    SetMode "set_mode" { mode: Mode }

    /// The first request of a session of the PM: gives its token.
    Hello "hello" { take_over: bool, session: Option<String> }
    /// `people.toml`, whole; `why`: the commit which changed it.
    LoadPeople "load_people" { text: String, why: String }
    /// `epics.toml`, whole.
    LoadEpics "load_epics" { text: String }
    /// The server makes no member by itself (2.1).
    AddPerson "add_person" { person: NewPerson, why: String }
    SetPerson "set_person" { person: String, set: SetPerson, why: String }
    /// Leaves; only without an assignment.
    RetirePerson "retire_person" { person: String, version: Option<i64>, why: String }
    ActivatePerson "activate_person" { person: String, version: Option<i64>, why: String }
    /// Ends the open run of a user who has work, and gives a token for a new one.
    NewRun "new_run" { user: String }
    /// Which agent of Claude Code a run is.
    LinkRun "link_run" { run: String, agent: String }

    NewIssue "new_issue" { issue: NewIssue }
    /// Fields of an issue or a task.
    SetFields "set_fields" { item: String, set: SetFields }
    /// `until`: what a blocked issue waits for; then it is paused, and named again when that is over.
    SetState "set_state" { item: String, to: IssueState, why: Option<String>, until: Option<String> }
    SetMark "set_mark" { item: String, mark: Mark }
    /// Before all others, with the words of the user; without words no longer.
    SetFirst "set_first" { item: String, words: Option<String>, told: Option<String>, told_from: Option<String> }
    AddDepend "add_depend" { item: String, on: String, kind: DependKind }
    RemoveDepend "remove_depend" { item: String, on: String }
    AddClaim "add_claim" { item: String, pattern: String }
    RemoveClaim "remove_claim" { item: String, pattern: String }
    /// Exempts an issue or a task from one rule.
    Waive "waive" { item: String, rule: Code, why: String }

    Dispatch "dispatch" { dispatch: Dispatch }
    Withdraw "withdraw" { task: String, user: Option<String>, why: Option<String> }
    Start "start" { task: String }
    Stop "stop" { task: String }
    Block "block" { task: String, why: String }
    /// `logs`: those of the self-check which the service took in (4.9). What the disk has is no part of what was asked.
    Submit "submit" { task: String, submit: Submit, #[serde(skip)] logs: Vec<NewFile> }
    Pass "pass" { task: String, what: String }
    Return "return" { task: String, points: String, fault: Option<String> }
    Skip "skip" { task: String, why: String }
    /// Opens a passed task again: no verdict, only a reason. The later tasks are open too.
    Reopen "reopen" { task: String, why: String }
    /// The common cause of the returns of a task, from the second one on.
    Cause "cause" { task: String, text: String }

    /// What the time brings: the end of a sprint and the start of the next. Sent by the service itself.
    Clock "clock" {}
    /// `version`, here and below: that of the sprint when it was read, at an issue which is chosen or taken out that of the issue. What is
    /// changed was changed since: refused.
    SetGoal "set_goal" { sprint: String, goal: String, told: Option<String>, told_from: Option<String>, version: Option<i64> }
    ChooseIssue "choose_issue" { sprint: String, issue: String, why: Option<String>, version: Option<i64> }
    UnchooseIssue "unchoose_issue" { sprint: String, issue: String, why: Option<String>, version: Option<i64> }
    CancelSprint "cancel_sprint" { sprint: String, why: String, told: Option<String>, told_from: Option<String> }
    SetReached "set_reached" { sprint: String, reached: bool, why: Option<String> }

    // What the user writes on the board: `change.rs`.
    /// One transition of `workflow.toml`.
    Move "move" { task: String, by: change::Move }
    /// 受阻 at an issue or a task.
    SetFlag "flag" { item: String, set: change::SetFlag }
    TakeFlag "unflag" { item: String, why: Option<String> }
    /// By hand, before the clock does it.
    StartSprint "start_sprint" { sprint: String, version: Option<i64> }
    EndSprint "end_sprint" { sprint: String, reached: bool, why: Option<String>, version: Option<i64> }

    /// An issue which is through was joined into `next`.
    Join "join" { issue: String, commit: String }
    OpenDelivery "open_delivery" { open: OpenDelivery }
    AddToDelivery "add_to_delivery" { delivery: String, issue: String }
    TakeOutOfDelivery "take_out_of_delivery" { delivery: String, issue: String, taken: TakenOut }
    PushDelivery "push_delivery" { delivery: String, commit: String, confirm: Vec<String> }
    GiveUpDelivery "give_up_delivery" { delivery: String, why: String }

    /// One long text, whole.
    WriteSection "write_section" { item: String, name: String, write: WriteSection }
    /// To the end of a long text.
    AppendSection "append_section" { item: String, name: String, text: String }
    Log "log" { item: String, text: String }
    Comment "comment" { item: String, text: String }
    /// Its content is in the folder of the files already (4.9).
    AddFile "add_file" { item: String, file: NewFile }
    /// The report of an agent, which a hook laid down. Only the service itself. Without `run`: nobody knows whose it is.
    AddReport "add_report" { file: NewFile, heard: Heard, run: Option<String> }
    WithdrawFile "withdraw_file" { file: i64 }
    MoveFile "move_file" { file: i64, item: String }

    // The chat of the board (16.10).
    ChatMessage "chat_message" { post: chat::PostMessage }
    ChatEdit "chat_edit" { edit: chat::EditMessage }
    ChatWithdraw "chat_withdraw" { withdraw: chat::WithdrawMessage }
    ChatDecide "chat_decide" { decide: chat::DecideMessage }
    ChatGive "chat_give" { give: chat::GiveMention }
    ChatRead "chat_read" { read: chat::ReadChat }
    ChatSettings "chat_settings" { settings: chat::ChatSettings }
    ChatMove "chat_move" { r#move: chat::MoveMessage }
    ChatDelivery "chat_delivery" { delivery: chat::DeliveryAct }
    ChatHook "chat_hook" { hook: ChatHook }
    AddLink "add_link" { item: String, link: Link }
    RemoveLink "remove_link" { item: String, link: LinkKey }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct NewIssue {
    pub title: String,
    /// `software`: gives the tasks.
    pub template: String,
    #[serde(default)]
    pub short: Option<String>,
    /// A group, an issue, or the task in which it was cut.
    #[serde(default)]
    pub parent: Option<String>,
    /// The text of the section Brief.
    #[serde(default)]
    pub brief: Option<String>,
    /// Without the tasks which the template leaves out for a small issue.
    #[serde(default)]
    pub small: bool,
}

/// Without `role`: the one which the template names. Without `duty`: what the task waits for.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dispatch {
    pub task: String,
    #[serde(default)]
    pub role: Option<String>,
    #[serde(default)]
    pub duty: Option<Duty>,
    #[serde(default)]
    pub user: Option<String>,
    /// An agent which goes on with this as a second issue: its user gets the task, and the new run is linked at once.
    #[serde(default)]
    pub agent: Option<String>,
}

/// A file at a issue, a task or a delivery (DESIGN.md, 4.9), without its content.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct NewFile {
    pub kind: FileKind,
    pub name: String,
    pub size: i64,
    pub sha256: String,
    /// `text/plain`, or that of the picture.
    #[serde(rename = "type")]
    pub media: String,
    pub utf8: bool,
    /// When it was last written where it came from.
    pub made: i64,
    pub commit: Option<String>,
    /// Places in which something was taken out.
    pub masked: i64,
}

/// What a hook wrote of an agent.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Heard {
    pub by: HeardBy,
    pub agent: String,
    pub agent_type: String,
    /// In thousandths of a second, as the transcripts have it.
    pub at: i64,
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
    /// The points which the template asks to be confirmed.
    #[serde(default)]
    pub confirm: Vec<String>,
}

/// From 0 to 10 each, with the reason in one line.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mark {
    /// Consequence.
    pub c: i64,
    /// Met again.
    pub m: i64,
    /// Reach.
    pub r: i64,
    /// Grows if left.
    pub g: i64,
    /// Goal.
    pub u: i64,
    pub ground: String,
}

/// Without `issues`: those which are through and joined, in the order of the points, at most 15.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OpenDelivery {
    #[serde(default)]
    pub issues: Vec<String>,
    /// Hours until the hard stop, 4 to 6; 5 when it is left out.
    #[serde(default)]
    pub hours: Option<i64>,
}

/// One spool file of the SendMessage hook (16.4), internal only.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct ChatHook {
    pub at: Option<i64>,
    pub tool_use_id: Option<String>,
    pub agent_id: Option<String>,
    pub session_id: Option<String>,
    #[serde(rename = "to")]
    pub to: Option<String>,
    pub message: String,
}

/// What the next delivery starts from.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct TakenOut {
    pub red: String,
    pub cause: String,
    /// The command which shows it again.
    pub repeat: String,
}

/// A member who is added on the page or by `pm person add`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NewPerson {
    /// Given once, never changed and never given again.
    pub id: String,
    pub name: String,
    pub role: String,
    #[serde(default)]
    pub good_at: Vec<String>,
}

/// What changes of a member; what is left out stays.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct SetPerson {
    pub name: Option<String>,
    pub role: Option<String>,
    pub good_at: Option<Vec<String>>,
    /// That which was read.
    pub version: Option<i64>,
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

words!(
    /// What is done about a test machine. Nobody starts or ends one here: `propose` tells the PM that one more is needed.
    MachineAct { Hold "hold", Free "free", Drain "drain", Undrain "undrain", Tidy "tidy", Propose "propose", Take "take" }
);
words!(FileKind { Report "report", Log "log", Patch "patch", Picture "picture" });
words!(
    /// `handback`: the report as it was delivered. `stop`: the last words of an agent.
    HeardBy { Handback "handback", Stop "stop" }
);

impl FileKind {
    /// The largest, in bytes.
    pub fn most(self) -> usize {
        match self {
            FileKind::Report => 1 << 20,
            FileKind::Log | FileKind::Patch => 8 << 20,
            FileKind::Picture => 4 << 20,
        }
    }
}

words!(Mode { Mirror "mirror", Service "service" });
words!(Duty { Author "author", Reviewer "reviewer" });
words!(
    /// `finish`: must be done before. `order`: the same files, one after the other.
    DependKind { Finish "finish", Order "order" }
);
words!(IssueState { Todo "todo", Doing "doing", Blocked "blocked", MergeQueue "merge-queue", Done "done", Dropped "dropped" });
words!(LinkKind { File "file", Commit "commit", Branch "branch", Page "page", Url "url" });

/// `version` is that of the item which was read. It is refused only when one of the same fields was changed since.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SetFields {
    #[serde(default)]
    pub version: Option<i64>,
    #[serde(default)]
    pub why: Option<String>,
    /// The words of the user, when it is the user who names the priority.
    #[serde(default)]
    pub told: Option<String>,
    /// The chat message or comment the words are quoted from (16.7).
    #[serde(default)]
    pub told_from: Option<String>,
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
        UserBusy "user_busy", NobodyFree "nobody_free", PersonInvalid "person_invalid", AgentTaken "agent_taken", UserRetired "user_retired", BadTransition "bad_transition", ReasonMissing "reason_missing",
        DependsOpen "depends_open", DependsCircle "depends_circle", ClaimOverlap "claim_overlap", ClaimMissing "claim_missing",
        EstimateMissing "estimate_missing", TaskOrder "task_order", Flagged "flagged", SummaryMissing "summary_missing", TaskTaken "task_taken", SubmitFirst "submit_first",
        OwnWork "own_work", RoleConflict "role_conflict", CauseMissing "cause_missing", FaultMissing "fault_missing",
        CheckFailed "check_failed", OpenParts "open_parts", SprintScope "sprint_scope", GoalFixed "goal_fixed",
        DeliveryOpen "delivery_open", CarriedAlready "carried_already", NotThrough "not_through", DeliveryUnfinished "delivery_unfinished",
        ConfirmMissing "confirm_missing", RedMissing "red_missing", VersionMissing "version_missing",
        VersionConflict "version_conflict", PrivateText "private_text", Mirror "mirror",
        TooLarge "too_large", WrongKind "wrong_kind", FilesFull "files_full",
        ThreadOnly "thread_only", TooFast "too_fast", TooLong "too_long",
        SurfaceInvalid "surface_invalid",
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
            | Code::SummaryMissing
            | Code::ClaimMissing
            | Code::EstimateMissing
            | Code::CauseMissing
            | Code::FaultMissing
            | Code::ConfirmMissing
            | Code::RedMissing
            | Code::SprintScope
            | Code::CheckFailed
            | Code::SurfaceInvalid
            | Code::PrivateText => 422,
            Code::TooLarge => 413,
            Code::WrongKind => 415,
            Code::Mirror => 423,
            Code::ThreadOnly => 409,
            Code::TooFast => 429,
            Code::TooLong => 413,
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
    /// Seconds until a `too_fast` refusal may be tried again (16.6).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retry_after: Option<i64>,
}

impl Refusal {
    pub fn new(error: Code, message: impl Into<String>) -> Refusal {
        Refusal {
            error,
            message: message.into(),
            details: Vec::new(),
            change: None,
            current: None,
            retry_after: None,
        }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.error.name(), self.message)
    }
}

impl std::error::Error for Refusal {}
