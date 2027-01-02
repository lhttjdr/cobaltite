//! What the screens read: `GET /api/board`, `/api/backlog`, `/api/issues/<id>` and `/api/workflow` (DESIGN.md, 7.6).
//!
//! An issue is what is to be reached (`T1268`), a task one piece of work at it (`T1268-2`). A delivery is an issue as well, which
//! contains others. States, types and kinds stand as their ids; `/api/workflow` has the labels. Times are UTC seconds. What is not
//! known is null, never 0. `cargo test -p pm-api` writes these types for the screens, into `web/src/api/types.ts`.

use serde::{Deserialize, Serialize};

macro_rules! types {
    ($($(#[$doc:meta])* $name:ident { $($(#[$of:meta])* $field:ident: $type:ty),* $(,)? })*) => {
        $($(#[$doc])*
        #[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
        #[cfg_attr(test, derive(ts_rs::TS))]
        pub struct $name { $($(#[$of])* pub $field: $type),* })*
    };
}

macro_rules! words {
    ($($(#[$doc:meta])* $name:ident { $($(#[$of:meta])* $word:ident),* $(,)? })*) => {
        $($(#[$doc])*
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
        #[cfg_attr(test, derive(ts_rs::TS))]
        #[serde(rename_all = "snake_case")]
        pub enum $name { $($(#[$of])* $word),* })*
    };
}

words! {
    /// What a state counts as. Figures and rules ask only for this, never for the id of a state.
    Category { #[default] Todo, Doing, Review, Done,
        /// Left out: not on the board.
        Out }
    /// Between two issues.
    LinkKind {
        /// 包含: a delivery and what it carries.
        #[default] Contains,
        /// It has to be done before.
        WaitsFor,
        /// The same files, one after the other.
        After,
        /// Cut from it.
        PartOf,
        /// 发现于: seen while that one was worked at.
        FoundIn,
        Relates }
    /// On which side of the link the issue is that is shown: `contains` with `out` is 包含, with `in` 包含于.
    Direction { #[default] Out, In }
    /// Where the state of a task comes from.
    Source {
        /// `gates.tsv`
        Gates,
        /// An agent began it.
        Agent,
        /// The push of the delivery.
        Pushed,
        /// Left out by a rule of the ledger: a small task, a design from before there was a study.
        Exception,
        /// This service itself.
        Service,
        /// Nothing speaks of it.
        #[default] None }
    /// What does not fit in the files, or cannot be told from them. It is told, not repaired and not guessed.
    NoticeCode {
        /// The file says merge-queue, and a task has no pass.
        #[default] FileAhead,
        /// Everything has passed, or something was begun, and the file does not say so.
        FileBehind,
        /// The file says doing, and nothing is known of a task.
        NoTaskBegun,
        /// A task was begun, and one before it has no record.
        OutOfOrder,
        /// Work which the type of the issue does not have.
        UnknownKind,
        /// The issue was closed, and this task has no pass on record.
        NoPass,
        /// An open issue without a 大目标.
        NoEpic,
        /// A state in the file which nobody knows: the issue counts as 待办, and its tasks tell more.
        UnknownState,
        /// A task file, or a line of a table, which cannot be read: what it says is missing here.
        Unreadable,
        /// The files do not have it.
        NotRecorded }
    /// What a transition needs.
    Need { #[default] Reason, Own, OtherUser, Later, Free, BeforeDone, PartsDone, CarriedDone, Checks, Summary, For,
        /// The files of the ledger rule: nothing is changed here.
        Mirror }
}

types! {
    /// The same at the top of each answer.
    Head {
        /// Number of the last change.
        change: i64,
        /// `mirror`: the files of the ledger rule, and everything is only shown. Else `service`.
        mode: String,
        read_at: i64,
        /// Version of `workflow.toml` in force; 0: the one of the program.
        workflow: i64,
        /// What is wrong with a newer one, which is not in force.
        workflow_fault: Option<String>,
        /// What is wrong with `roles.toml` or `.claude/agents` on `main`; the roles before stay in force (2.7).
        roles_fault: Option<String>,
        /// So many issues are done and not pushed.
        not_pushed: i64,
        notices: Vec<Notice>,
    }
    Notice { item: String, code: NoticeCode, text: String }
    /// An id and what is shown for it.
    Named { id: String, label: String }

    Board {
        head: Head,
        scope: Scope,
        columns: Vec<Column>,
        /// Column after column, each in its order.
        cards: Vec<Card>,
    }
    Scope {
        /// The day; null: all open issues.
        sprint: Option<String>,
        /// Of the sprint: its end names it.
        version: Option<i64>,
        /// Why it is not what was asked for.
        why: Option<String>,
        goal: Option<String>,
        from: Option<i64>,
        to: Option<i64>,
        /// Without a sprint: open issues of which nothing was begun. They are not in the answer; `?all_tasks=1` gives them.
        waiting: i64,
    }
    Column {
        /// From 1 on.
        column: i64,
        label: String,
        states: Vec<String>,
        count: i64,
        /// So many of them are not in the answer: `?column=1&after=<id of the last card>` gives the next.
        more: i64,
        /// Tasks which cannot be begun, since one before them is open. Not in `count`; `?all_tasks=1` gives them.
        waiting_behind: i64,
    }
    /// A task, or with `show=issues` an issue with its tasks: a lane of the board.
    Card {
        /// `T1268-3`, or `T1268`.
        id: String,
        /// Of the task or issue: a change names it, and is refused when somebody was faster. Null: it has no row yet.
        version: Option<i64>,
        issue: String,
        /// Of the issue: the Chinese one when it has one.
        title: String,
        /// Of the issue: software, tool, docs, ops, audit, delivery.
        r#type: String,
        /// 大目标
        epic: Option<Named>,
        /// Null for an issue.
        kind: Option<Named>,
        state: String,
        category: Category,
        column: i64,
        /// In this state since.
        since: Option<i64>,
        /// So often it was returned; of an issue all of its tasks together.
        returned: i64,
        flag: Option<Flag>,
        /// high, medium, low
        priority: Option<String>,
        points: Option<f64>,
        /// Of the issue: the files do not share it out.
        estimate_h: Option<f64>,
        /// The issue which carries it to the push.
        delivery: Option<String>,
        holder: Option<Holder>,
        /// `not_recorded`: nobody can know.
        why_no_holder: Option<String>,
        source: Source,
        /// The word of the file for the issue: todo, running, ready-to-merge …
        file_state: String,
        /// Everything of the issue is done, and it is not pushed: 未推送.
        not_pushed: bool,
        /// Only of an issue: its tasks in their order.
        tasks: Vec<TaskRow>,
        notices: Vec<Notice>,
    }
    /// 受阻
    Flag {
        since: Option<i64>,
        reason: Option<String>,
        /// For what it waits; empty: not recorded.
        r#for: Vec<WaitsFor>,
        /// It stands at the issue, not at this task.
        of_issue: bool,
    }
    /// One of them.
    WaitsFor {
        item: Option<String>,
        /// Number of the comment which asks.
        comment: Option<i64>,
        user: Option<String>,
        /// Something outside.
        words: Option<String>,
    }
    /// Who is at it now.
    Holder {
        /// Of the team. Null while the files rule: they name none.
        user: Option<String>,
        role: String,
        role_label: String,
        /// Of Claude Code.
        agent: Option<String>,
        /// It wrote something within the last 30 minutes.
        alive: bool,
        seen: Option<i64>,
    }
    /// A task within its issue.
    TaskRow {
        id: String,
        version: Option<i64>,
        kind: Named,
        state: String,
        category: Category,
        since: Option<i64>,
        returned: i64,
        /// Its own, else that of the issue.
        flag: Option<Flag>,
        holder: Option<Holder>,
        /// `not_recorded`: nobody can know.
        why_no_holder: Option<String>,
        /// The role which handed it over last.
        handed_over_by: Option<Named>,
        source: Source,
        /// Null while the files rule: they have only that of the issue.
        estimate_h: Option<f64>,
    }

    Backlog {
        head: Head,
        /// The running day and the next one, also when they are empty; then the planned ones; with `closed=10` those of before.
        sprints: Vec<Sprint>,
        backlog: BacklogList,
    }
    Sprint {
        /// `2027-01-01`
        id: String,
        version: Option<i64>,
        /// running, next, planned, closed, cancelled
        state: String,
        /// False: nothing is stored of it yet.
        exists: bool,
        from: i64,
        to: i64,
        goal: Option<String>,
        issues: Vec<IssueRow>,
        /// Estimated, of those which have an estimate.
        hours: f64,
        done: i64,
    }
    BacklogList {
        count: i64,
        issues: Vec<IssueRow>,
        /// `?after=` for the next ones; null: these were the last.
        after: Option<String>,
        /// Done and not pushed, or blocked with everything passed: 未推送. Not in `count`.
        not_pushed: Vec<IssueRow>,
    }
    IssueRow {
        id: String,
        version: Option<i64>,
        r#type: String,
        epic: Option<Named>,
        title: String,
        state: String,
        category: Category,
        /// The word of the file: todo, running, ready-to-merge …
        file_state: String,
        not_pushed: bool,
        priority: Option<String>,
        points: Option<f64>,
        estimate_h: Option<f64>,
        flag: Option<Flag>,
        delivery: Option<String>,
        /// The last sprint which it left without being done.
        came_from: Option<String>,
        tasks: Vec<TaskRow>,
        notices: Vec<Notice>,
    }

    Issue {
        head: Head,
        id: String,
        version: Option<i64>,
        r#type: String,
        epic: Option<Named>,
        labels: Vec<String>,
        due: Option<i64>,
        pushed: Option<i64>,
        title: String,
        /// As the file has it, when `title` is the Chinese one.
        long_title: Option<String>,
        state: String,
        category: Category,
        /// The word of the file: todo, running, ready-to-merge …
        file_state: String,
        not_pushed: bool,
        priority: Option<String>,
        points: Option<f64>,
        estimate_h: Option<f64>,
        worked_h: Option<f64>,
        sprint: Option<String>,
        delivery: Option<String>,
        flag: Option<Flag>,
        branch: Option<String>,
        worktree: Option<String>,
        links: Vec<IssueLink>,
        /// Files, commits, pages, addresses.
        references: Vec<Reference>,
        claims: Vec<String>,
        /// Brief, Result and the others, in their order.
        sections: Vec<Text>,
        tasks: Vec<Task>,
        comments: Vec<Entry>,
        log: Vec<Entry>,
        /// A closed issue from before there were gates: 没有作业记录.
        without_record: bool,
        notices: Vec<Notice>,
        /// The public-surface notices of its tasks, every state, newest by number first.
        surface_notices: Vec<crate::notices::SurfaceNotice>,
        /// Accepted public-surface notices of other issues matching its claims, newest by number, at most 20.
        relevant_notices: Vec<crate::notices::SurfaceNotice>,
    }
    IssueLink {
        kind: LinkKind,
        direction: Direction,
        /// 包含, 包含于, 等待, 被等待 …
        label: String,
        /// It is meant to be so, and is not yet: an issue planned for a delivery.
        planned: bool,
        issue: String,
        title: String,
        state: String,
        category: Category,
    }
    Reference { kind: String, target: String, label: Option<String> }
    /// Markdown.
    Text { name: String, version: i64, text: String }
    Task {
        #[serde(flatten)]
        row: TaskRow,
        worked_h: Option<f64>,
        /// Why it was left out.
        left_out: Option<String>,
        /// Hand-overs and verdicts, the oldest first.
        events: Vec<Event>,
        /// Those from the state in which it is. A screen draws its buttons from them.
        transitions: Vec<Transition>,
    }
    Event {
        at: Option<i64>,
        /// submit, pass, return
        verb: String,
        /// A user, or the name which the files have.
        by: Option<String>,
        role: Option<Named>,
        round: Option<i64>,
        text: String,
        cause: Option<String>,
        /// The task at which the fault was, when it is another one.
        fault: Option<String>,
    }
    Transition {
        id: String,
        label: String,
        to: String,
        /// Roles of `roles.toml`, or `human`.
        roles: Vec<String>,
        needs: Vec<Need>,
        /// One more return at this task.
        counts: bool,
        /// What has to be confirmed with it: `confirm` of the move has these ids. Empty for most.
        confirm: Vec<Named>,
        /// To be read before it is done; nothing hangs on it.
        hint: Option<String>,
        /// `mirror`: nothing is changed here yet. Null: it can be done.
        refused: Option<Need>,
    }
    /// A line of the log, or a comment.
    Entry {
        number: i64,
        at: Option<i64>,
        by: Option<String>,
        /// The words of the user.
        of_user: bool,
        /// The issue or the task at which it stands.
        item: String,
        text: String,
        /// Of the comment to the report of an agent: the report, `D0412`. The word of an agent, never of the user.
        file: Option<String>,
    }

    /// `GET /api/workflow`: what is in force, and all labels.
    WorkflowAnswer {
        head: Head,
        states: Vec<StateRow>,
        columns: Vec<ColumnRow>,
        /// software 软件开发 …
        types: Vec<Named>,
        /// study 调查, design 设计 …
        kinds: Vec<Named>,
        roles: Vec<Named>,
        flags: Vec<Named>,
        workflows: Vec<WorkflowRow>,
        /// The file as it is in force.
        text: String,
    }
    StateRow { id: String, label: String, category: Category, column: Option<i64> }
    ColumnRow { column: i64, label: String, states: Vec<String> }
    WorkflowRow { name: String, label: String, kinds: Vec<String>, start: String, states: Vec<String>, transitions: Vec<TransitionRow> }
    TransitionRow { id: String, label: String, from: Vec<String>, to: String, roles: Vec<String>, needs: Vec<Need>, counts: bool }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ts_rs::{Config, TS};

    /// Writes the types of the screens. When the file in git is another, the test fails: commit it with the change.
    #[test]
    fn the_types_of_the_screens() {
        let config = Config::new().with_large_int("number");
        let mut all = String::from(
            "// Written by `cargo test -p pm-api` from api/src/board.rs: change that file, not this one.\n",
        );
        macro_rules! write {
            ($($name:ident)*) => { $(all.push_str(&format!("\n{}export {}\n", $name::docs().unwrap_or_default(), $name::decl(&config)));)* };
        }
        write!(Category LinkKind Direction Source NoticeCode Need Head Notice Named Board Scope Column Card Flag WaitsFor Holder TaskRow);
        write!(Backlog Sprint BacklogList IssueRow Issue IssueLink Reference Text Task Event Transition Entry WorkflowAnswer StateRow ColumnRow WorkflowRow TransitionRow);
        crate::chat::write_types(&mut all, &config);
        use crate::notices::{
            SurfaceNotice, SurfaceNoticeState, SurfaceNoticesAnswer, SurfaceNoticesQuestion,
            SurfaceUser,
        };
        write!(SurfaceNoticeState SurfaceUser SurfaceNotice SurfaceNoticesAnswer SurfaceNoticesQuestion);
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../web/src/api/types.ts");
        let before = std::fs::read_to_string(path).unwrap_or_default();
        if before != all {
            std::fs::create_dir_all(std::path::Path::new(path).parent().unwrap()).unwrap();
            std::fs::write(path, &all).unwrap();
            panic!("{path} was written anew: commit it");
        }
    }
}
