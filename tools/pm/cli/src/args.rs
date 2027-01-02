//! The commands (DESIGN.md, 8.1).

use clap::{Args, Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "pm",
    version,
    about = "The issues of this project. Without -t it only reads."
)]
pub struct Cli {
    /// The token of your run, as the PM gave it. It is read from nowhere else.
    #[arg(short = 't', global = true, value_name = "TOKEN")]
    pub token: Option<String>,
    /// The answer of the service as JSON.
    #[arg(long, global = true)]
    pub json: bool,
    /// All lines, not only the first 40.
    #[arg(long, global = true)]
    pub all: bool,
    /// Another service than the one of this machine, for a trial.
    #[arg(
        long,
        global = true,
        default_value = "127.0.0.1:8766",
        value_name = "HOST:PORT"
    )]
    pub server: String,
    /// So many seconds an answer is waited for; 30.
    #[arg(long, global = true, value_name = "SECONDS", hide = true)]
    pub patience: Option<u64>,
    /// Only when a command got no answer: the key it named, so that nothing is done twice.
    #[arg(long, global = true, hide = true)]
    pub key: Option<String>,
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Args)]
pub struct Task {
    /// T1213-3, T1213.code or T1213 code
    #[arg(num_args = 1..=2, required = true, value_name = "TASK")]
    pub task: Vec<String>,
}

#[derive(Subcommand)]
pub enum Command {
    /// All you need to know of your work: read it first
    Brief,
    /// Begins to work at your task
    Start,
    /// Adds a line to the log of your issue
    Log { text: String },
    /// Your task cannot go on: the PM decides
    Block { reason: String },
    /// Hands your task over
    Submit {
        /// Commit, counts, logs
        what: String,
        /// A commit of this task; can be given several times
        #[arg(long)]
        commit: Vec<String>,
        /// A point which the template asks for
        #[arg(long)]
        confirm: Vec<String>,
        /// Only shows what the checks would find
        #[arg(long = "try")]
        only_try: bool,
        /// By the PM, for a user whose agent has ended
        #[arg(long = "for", value_name = "USER", requires = "task")]
        for_user: Option<String>,
        /// With --for: the task
        #[arg(long)]
        task: Option<String>,
    },
    /// Ends the working time; `start` goes on
    Stop,
    /// Writes the result of your issue: `-` reads it from the standard input
    Result {
        text: String,
        /// The version you read; needed to write over a text
        #[arg(long, conflicts_with = "append")]
        version: Option<i64>,
        /// Adds to its end
        #[arg(long)]
        append: bool,
        /// Another text than the result
        #[arg(long, default_value = "Result", value_name = "NAME")]
        section: String,
        /// Of another issue than your own
        #[arg(long, value_name = "ID")]
        item: Option<String>,
    },
    /// Writes where the work stands: what is done, what is not, what comes next
    Stands { text: String },
    /// Writes a comment, to your issue or another one
    Comment {
        #[arg(num_args = 1..=2, required = true, value_name = "[ID] TEXT")]
        words: Vec<String>,
    },
    /// Adds a file, commit, branch, page or address to your issue
    Link {
        target: String,
        /// file, commit, branch, page or url; guessed when it is left out
        #[arg(long)]
        kind: Option<String>,
        #[arg(long)]
        label: Option<String>,
        #[arg(long, value_name = "ID")]
        item: Option<String>,
    },
    /// Passes the task you review
    Pass {
        /// What you read
        what: String,
        #[arg(long)]
        task: Option<String>,
    },
    /// Returns the task you review, or a passed earlier one
    Return {
        /// What is wrong
        points: String,
        /// Where: an earlier task, or for an integration test "T0001:code join"
        #[arg(long)]
        fault: Option<String>,
        #[arg(long)]
        task: Option<String>,
    },
    /// One issue, task, sprint or delivery
    Show { id: String },
    /// Issues: --state doing --user java-b --sprint 2027-01-01 --delivery B307
    List {
        #[arg(long)]
        state: Option<String>,
        #[arg(long)]
        user: Option<String>,
        #[arg(long)]
        sprint: Option<String>,
        #[arg(long)]
        delivery: Option<String>,
        /// issue, task, sprint, delivery
        #[arg(long, default_value = "issue")]
        kind: String,
        #[arg(long)]
        parent: Option<String>,
    },
    /// Where words stand, in issues, logs, reviews, studies, docs, designs: `SELEC` finds SELECT too
    Find {
        #[arg(required = true)]
        words: Vec<String>,
        /// issue, task or page; or log, comment, review, sprint, study, integration, finding, cases, estimates, record, doc, evidence, design, row, rule
        #[arg(long)]
        kind: Option<String>,
        /// project, research, design or manual; an id; a path. In one text each place is told
        #[arg(long = "in", value_name = "WHERE")]
        within: Option<String>,
        /// Of the docs: en, zh, ja
        #[arg(long)]
        lang: Option<String>,
        /// Changed on this day or later: 2026-12-30
        #[arg(long, value_name = "DAY")]
        since: Option<String>,
    },
    /// Where an issue, task, file or row of a table is named
    Named { id: String },
    /// A doc, study, issue or task: its headings; the text below one of them; some lines; with --all everything
    Page {
        /// docs/using/input/README.md, studies/T1213.md, T1213
        page: String,
        /// Or the id of a row in a table of cases
        #[arg(conflicts_with = "lines")]
        heading: Option<String>,
        /// 40-90
        #[arg(long)]
        lines: Option<String>,
    },
    /// The files of an issue or a task: reports of agents, logs, patches, pictures
    Files {
        id: String,
        /// report, log, patch or picture
        #[arg(long)]
        kind: Option<String>,
        /// Only the newest of each name
        #[arg(long)]
        newest: bool,
    },
    /// Files of the service
    #[command(subcommand)]
    File(File),
    /// What was changed and why: of an item, or by a user
    History { of: String },
    /// The comments of an item
    Comments { id: String },
    /// Who works at what
    Team {
        #[arg(long)]
        role: Option<String>,
        /// The retired too, and those of the old ledger
        #[arg(long)]
        retired: bool,
    },
    /// Figures for a progress report: issues and hours left, in work, through, waiting
    Report { delivery: Option<String> },
    /// Charts and statistics: burn, flow, returns, cost
    #[command(subcommand)]
    Stats(Stats),
    /// The critical path of the high issues and those they wait for
    Path,
    /// The tree of wbs.md, with the open issues and the hours left
    Tree { id: Option<String> },
    /// What waits for the PM now
    Wake,
    /// What changed for what you claim: a path, a glob, a surface id or a code
    Notices {
        /// A path, a glob, a surface id or a message/UCA code; all have to match
        #[arg(value_name = "TERM")]
        terms: Vec<String>,
        /// accepted (default), pending, superseded or all
        #[arg(long)]
        state: Option<String>,
        #[arg(long)]
        task: Option<String>,
        #[arg(long)]
        issue: Option<String>,
        #[arg(long)]
        after: Option<String>,
        /// 1 to 200, default 50
        #[arg(long)]
        limit: Option<String>,
    },
    /// What comes next: at the issues in work, and which can be begun
    Next {
        delivery: Option<String>,
        /// The parts of the points
        #[arg(long)]
        points: bool,
    },
    /// Is a delivery through? With --push: would the push be refused? Ends with 1 when not
    Check {
        delivery: String,
        #[arg(long)]
        push: bool,
        #[arg(long, requires = "push")]
        confirm: Vec<String>,
    },
    /// Runs which wait for a test machine, run, or are over: --state waiting
    Tests {
        #[arg(long)]
        state: Option<String>,
    },
    /// The test machines: how full, what runs there, what is wrong
    Machines,
    /// Something is done about a test machine
    #[command(subcommand)]
    Machine(Machine),
    /// A new issue
    New {
        title: String,
        #[arg(long, default_value = "software")]
        template: String,
        /// Chinese, for the screens
        #[arg(long)]
        short: Option<String>,
        #[arg(long)]
        parent: Option<String>,
        /// The brief in its six fixed sections (pm template brief); `-` reads it from the standard input
        #[arg(long)]
        brief: Option<String>,
        #[arg(long)]
        small: bool,
    },
    /// Fields: title= short= priority= size= estimate_h= small= parent= branch= worktree= role_wanted= claims= depends=
    Set {
        id: String,
        #[arg(required = true, value_name = "FIELD=VALUE")]
        fields: Vec<String>,
        /// The version you read; without it the fields are read and written in one go
        #[arg(long)]
        version: Option<i64>,
        #[arg(long)]
        why: Option<String>,
        /// The words of the user who named the priority
        #[arg(long)]
        told: Option<String>,
        /// The chat message or comment the words are quoted from (16.7)
        #[arg(long)]
        told_from: Option<String>,
    },
    /// The first is done after the second: they change the same files
    After { id: String, on: String },
    /// todo, doing, blocked, merge-queue, done, dropped
    State {
        id: String,
        to: String,
        #[arg(long)]
        why: Option<String>,
        /// What a blocked issue waits for
        #[arg(long, value_name = "ID")]
        until: Option<String>,
    },
    /// Gives a task to a user; tells the token for its agent
    Dispatch {
        #[command(flatten)]
        task: Task,
        #[arg(long)]
        role: Option<String>,
        #[arg(long)]
        user: Option<String>,
        /// author or reviewer; what the task waits for when it is left out
        #[arg(long)]
        duty: Option<String>,
        /// An agent which goes on with this as a second task: its user gets it, and its run is linked at once
        #[arg(long, value_name = "ID", conflicts_with = "user")]
        agent: Option<String>,
    },
    /// Takes the work from a user
    Withdraw {
        user: String,
        #[arg(long)]
        why: Option<String>,
    },
    /// The agent of a user, to ask it to go on; with --new a token for a new one
    Resume {
        user: String,
        #[arg(long)]
        new: bool,
    },
    /// The common cause of the returns of a task
    Cause {
        #[arg(num_args = 2..=3, required = true, value_name = "TASK TEXT")]
        words: Vec<String>,
    },
    /// Opens a passed task again
    Reopen {
        #[command(flatten)]
        task: Task,
        #[arg(long)]
        why: String,
    },
    /// Leaves out the study of a small issue; the human any task
    Skip {
        #[command(flatten)]
        task: Task,
        #[arg(long)]
        why: String,
    },
    /// Exempts an issue or task from a rule, such as claim_overlap
    Waive {
        id: String,
        rule: String,
        #[arg(long)]
        why: String,
    },
    /// The five marks, 0 to 10, and their ground
    Mark {
        id: String,
        c: i64,
        m: i64,
        r: i64,
        g: i64,
        u: i64,
        ground: String,
    },
    /// Before all others, with the words of the user; with --told back into its order
    First {
        id: String,
        words: Option<String>,
        /// The words with which the user took it back
        #[arg(long, conflicts_with = "words")]
        told: Option<String>,
        /// The chat message or comment the words are quoted from
        #[arg(long)]
        told_from: Option<String>,
    },
    /// An issue which is through was joined into `next`
    Joined { id: String, commit: String },
    /// Members: made, changed and retired only by the PM or the user, with a reason
    #[command(subcommand)]
    Person(Person),
    /// Runs of agents
    #[command(subcommand)]
    Run(Run),
    /// A day with one goal
    #[command(subcommand)]
    Sprint(Sprint),
    /// One joining, full test and push
    #[command(subcommand)]
    Delivery(Delivery),
    /// The first command of a session of the PM: pm hello pm
    Hello {
        who: String,
        #[arg(long, hide = true)]
        take_over: bool,
    },
    /// Files of the service
    #[command(subcommand)]
    Template(Template),
    /// The chat of the board (DESIGN.md 16.11): list, show, unread need no token
    #[command(subcommand)]
    Chat(Chat),
}

#[derive(Subcommand)]
pub enum Chat {
    /// Channels, grouped: direct, sprint, delivery, issues
    List {
        #[arg(long)]
        all: bool,
        #[arg(long)]
        q: Option<String>,
    },
    /// A channel or a thread: key m77/e5120
    Show {
        what: String,
        #[arg(long)]
        thread: Option<String>,
        #[arg(long)]
        after: Option<String>,
    },
    /// unread N, mentions M, and one line a channel
    Unread,
    /// Post a message to a channel, or --to a member, pm or user
    Send {
        #[arg(num_args = 1..=2, required = true, value_name = "CHANNEL|TEXT")]
        words: Vec<String>,
        #[arg(long)]
        to: Option<String>,
        #[arg(long)]
        thread: Option<String>,
        #[arg(long = "option", value_name = "TEXT")]
        options: Vec<String>,
        #[arg(long)]
        recommend: Option<String>,
    },
    /// A reply in the thread of a key
    Reply { key: String, text: String },
    /// Your unread messages: at most 8, or all with --all
    Inbox {
        #[arg(long)]
        all: bool,
    },
    /// Marks your unread read: all, or up to the keys
    Read { keys: Vec<String> },
    /// Changes your own message
    Edit {
        key: String,
        text: String,
        #[arg(long)]
        version: i64,
    },
    /// Withdraws your own message
    Withdraw {
        key: String,
        #[arg(long)]
        version: i64,
    },
    /// Gives a role or user mention, or an ask, to a member or the user
    Give { key: String, to: String },
    /// Places an unplaced SendMessage mirror
    Move { key: String, channel: String },
    /// 仅线程回复 and 慢速秒数 of a channel
    Settings {
        channel: String,
        #[arg(long = "thread-only", value_name = "on|off|default")]
        thread_only: Option<String>,
        #[arg(long, value_name = "SECONDS|default")]
        slow: Option<String>,
    },
    /// Deliveries waiting for delivery by hand
    Outbox,
    /// Claims the pending deliveries of a member
    Claim { member: String },
    /// Marks claimed deliveries sent: --how session, wake or manual
    Sent {
        keys: Vec<String>,
        #[arg(long)]
        how: Option<String>,
    },
    /// Marks claimed deliveries failed with a reason
    Failed { key: String, why: String },
    /// Puts failed deliveries back to pending
    Retry { key: String },
    /// Drops pending, claimed or failed deliveries with a reason
    Drop { key: String, why: String },
}

#[derive(Subcommand)]
pub enum Stats {
    /// Issues and hours left over time
    Burn,
    /// Ages, waits and load: how the work flows
    Flow,
    /// Reviews, first passes, returns and what they speak of
    Returns,
    /// Machines and tokens of a day
    Cost {
        /// YYYY-MM-DD; today when left out
        day: Option<String>,
    },
}

#[derive(Subcommand)]
pub enum Person {
    /// One more: pm person add wei-lan --name 魏澜 --role runtime-engineer --why "…"
    Add {
        id: String,
        #[arg(long)]
        name: String,
        #[arg(long)]
        role: String,
        /// Ids of 大目标, with commas
        #[arg(long, value_delimiter = ',')]
        good_at: Vec<String>,
        #[arg(long)]
        why: String,
    },
    /// What is left out stays
    Set {
        id: String,
        #[arg(long)]
        name: Option<String>,
        #[arg(long)]
        role: Option<String>,
        #[arg(long, value_delimiter = ',')]
        good_at: Option<Vec<String>>,
        #[arg(long)]
        why: String,
    },
    /// Has left; only without work
    Retire {
        id: String,
        #[arg(long)]
        why: String,
    },
    /// Back again
    Activate {
        id: String,
        #[arg(long)]
        why: String,
    },
    /// Its work and its run
    Show { id: String },
}

/// Why something is done: the problem it answers, or a reason.
#[derive(Args)]
pub struct Ground {
    /// The number of the problem
    #[arg(long, required_unless_present = "why")]
    pub problem: Option<i64>,
    #[arg(long)]
    pub why: Option<String>,
}

#[derive(Subcommand)]
pub enum File {
    /// Puts files at your task: logs, patches, pictures. A report comes by itself when an agent ends
    Add {
        #[arg(required = true)]
        paths: Vec<std::path::PathBuf>,
        /// Another issue or task than your own
        #[arg(long, value_name = "ID")]
        at: Option<String>,
        /// log, patch or picture; from the ending when it is left out
        #[arg(long)]
        kind: Option<String>,
    },
    /// Its text, of a long one the last 200 lines; with --all everything
    Get {
        /// D0412
        file: String,
        /// Writes it into a new file, as it is
        #[arg(long, value_name = "PATH")]
        to: Option<std::path::PathBuf>,
        /// 1-200, or -50 for the last ones
        #[arg(long, allow_hyphen_values = true, conflicts_with = "to")]
        lines: Option<String>,
    },
    /// Lays a file or a report where it belongs
    Move { file: String, id: String },
    /// Takes the own one out of the lists; its number stays
    Withdraw { file: String },
}

#[derive(Subcommand)]
pub enum Machine {
    /// Waits for the next problem of the dispatcher and ends with it: let it run in the background
    Watch {
        /// Whose problems
        #[arg(long = "for", default_value = "dispatcher", value_name = "USER")]
        owner: String,
        /// Ends after so many minutes without one, with 1
        #[arg(long, value_name = "MINUTES")]
        minutes: Option<u64>,
    },
    /// What is wrong and waits for somebody
    Problems {
        #[arg(long = "for", value_name = "USER")]
        owner: Option<String>,
    },
    /// You see to a problem: nobody else is woken
    Take { problem: i64 },
    /// Keeps a machine for a delivery: b307
    Hold {
        machine: String,
        delivery: String,
        #[command(flatten)]
        ground: Ground,
    },
    /// Gives a held machine back to all
    Free {
        machine: String,
        #[command(flatten)]
        ground: Ground,
    },
    /// It gets nothing new; what runs there ends by itself
    Drain {
        machine: String,
        #[command(flatten)]
        ground: Ground,
    },
    /// It gets runs again
    Undrain {
        machine: String,
        #[command(flatten)]
        ground: Ground,
    },
    /// Takes away the folders of issues which run elsewhere now
    Tidy {
        machine: String,
        #[command(flatten)]
        ground: Ground,
    },
    /// Tells the PM that one more machine is needed: propose up 32
    Propose {
        #[arg(value_parser = ["up"])]
        what: String,
        /// Cores: 32, 16 or 8
        #[arg(default_value_t = 32)]
        size: i64,
        #[command(flatten)]
        ground: Ground,
    },
}

#[derive(Subcommand)]
pub enum Run {
    /// Which agent of Claude Code a run is, when the service did not find it: R0412 a5cee3df765e500a6
    Link { run: String, agent: String },
}

#[derive(Subcommand)]
pub enum Sprint {
    /// Writes the goal
    Goal {
        day: String,
        goal: String,
        #[arg(long)]
        told: Option<String>,
        /// The chat message or comment the words are quoted from
        #[arg(long)]
        told_from: Option<String>,
    },
    /// Chooses issues for it
    Choose {
        day: String,
        #[arg(required = true)]
        issues: Vec<String>,
        #[arg(long)]
        why: Option<String>,
    },
    /// Takes an issue out
    Remove {
        day: String,
        issue: String,
        #[arg(long)]
        why: Option<String>,
    },
    /// Was the goal reached? yes or no
    Reached {
        day: String,
        reached: String,
        #[arg(long)]
        why: Option<String>,
    },
    /// Only as the user told
    Cancel {
        day: String,
        #[arg(long)]
        why: String,
        #[arg(long)]
        told: Option<String>,
        /// The chat message or comment the words are quoted from
        #[arg(long)]
        told_from: Option<String>,
    },
    /// Goal, issues and figures
    Show { day: String },
}

#[derive(Subcommand)]
pub enum Delivery {
    /// Without issues: those which are through and joined
    Open {
        issues: Vec<String>,
        /// Hours until the hard stop, 4 to 6
        #[arg(long)]
        hours: Option<i64>,
    },
    /// Takes an issue in
    Add { delivery: String, issue: String },
    /// Takes out a red issue
    Remove {
        delivery: String,
        issue: String,
        /// What is red
        #[arg(long, default_value = "")]
        red: String,
        #[arg(long, default_value = "")]
        cause: String,
        /// The command which shows it again
        #[arg(long, default_value = "")]
        repeat: String,
    },
    /// Records the push which was made
    Push {
        delivery: String,
        #[arg(long)]
        commit: String,
        #[arg(long)]
        confirm: Vec<String>,
    },
    /// Its issues stay through
    GiveUp {
        delivery: String,
        #[arg(long)]
        why: String,
    },
    /// Tasks and issues
    Show { delivery: String },
}

#[derive(Subcommand)]
pub enum Template {
    /// Takes up roles, words and templates as they are committed on main
    Load,
    /// Prints the six fixed sections of a task brief (DESIGN.md, 5.1)
    Brief,
}
