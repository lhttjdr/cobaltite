// Written by `cargo test -p pm-api` from api/src/board.rs: change that file, not this one.

/**
 * What a state counts as. Figures and rules ask only for this, never for the id of a state.
 */
export type Category = "todo" | "doing" | "review" | "done" | "out";

/**
 * Between two issues.
 */
export type LinkKind = "contains" | "waits_for" | "after" | "part_of" | "found_in" | "relates";

/**
 * On which side of the link the issue is that is shown: `contains` with `out` is 包含, with `in` 包含于.
 */
export type Direction = "out" | "in";

/**
 * Where the state of a task comes from.
 */
export type Source = "gates" | "agent" | "pushed" | "exception" | "service" | "none";

/**
 * What does not fit in the files, or cannot be told from them. It is told, not repaired and not guessed.
 */
export type NoticeCode = "file_ahead" | "file_behind" | "no_task_begun" | "out_of_order" | "unknown_kind" | "no_pass" | "no_epic" | "unknown_state" | "unreadable" | "not_recorded";

/**
 * What a transition needs.
 */
export type Need = "reason" | "own" | "other_user" | "later" | "free" | "before_done" | "parts_done" | "carried_done" | "checks" | "summary" | "for" | "mirror";

/**
 * The same at the top of each answer.
 */
export type Head = { 
/**
 * Number of the last change.
 */
change: number, 
/**
 * `mirror`: the files of the ledger rule, and everything is only shown. Else `service`.
 */
mode: string, read_at: number, 
/**
 * Version of `workflow.toml` in force; 0: the one of the program.
 */
workflow: number, 
/**
 * What is wrong with a newer one, which is not in force.
 */
workflow_fault: string | null, 
/**
 * What is wrong with `roles.toml` or `.claude/agents` on `main`; the roles before stay in force (2.7).
 */
roles_fault: string | null, 
/**
 * So many issues are done and not pushed.
 */
not_pushed: number, notices: Array<Notice>, };

export type Notice = { item: string, code: NoticeCode, text: string, };

/**
 * An id and what is shown for it.
 */
export type Named = { id: string, label: string, };

export type Board = { head: Head, scope: Scope, columns: Array<Column>, 
/**
 * Column after column, each in its order.
 */
cards: Array<Card>, };

export type Scope = { 
/**
 * The day; null: all open issues.
 */
sprint: string | null, 
/**
 * Of the sprint: its end names it.
 */
version: number | null, 
/**
 * Why it is not what was asked for.
 */
why: string | null, goal: string | null, from: number | null, to: number | null, 
/**
 * Without a sprint: open issues of which nothing was begun. They are not in the answer; `?all_tasks=1` gives them.
 */
waiting: number, };

export type Column = { 
/**
 * From 1 on.
 */
column: number, label: string, states: Array<string>, count: number, 
/**
 * So many of them are not in the answer: `?column=1&after=<id of the last card>` gives the next.
 */
more: number, 
/**
 * Tasks which cannot be begun, since one before them is open. Not in `count`; `?all_tasks=1` gives them.
 */
waiting_behind: number, };

/**
 * A task, or with `show=issues` an issue with its tasks: a lane of the board.
 */
export type Card = { 
/**
 * `T1268-3`, or `T1268`.
 */
id: string, 
/**
 * Of the task or issue: a change names it, and is refused when somebody was faster. Null: it has no row yet.
 */
version: number | null, issue: string, 
/**
 * Of the issue: the Chinese one when it has one.
 */
title: string, 
/**
 * Of the issue: software, tool, docs, ops, audit, delivery.
 */
type: string, 
/**
 * 大目标
 */
epic: Named | null, 
/**
 * Null for an issue.
 */
kind: Named | null, state: string, category: Category, column: number, 
/**
 * In this state since.
 */
since: number | null, 
/**
 * So often it was returned; of an issue all of its tasks together.
 */
returned: number, flag: Flag | null, 
/**
 * high, medium, low
 */
priority: string | null, points: number | null, 
/**
 * Of the issue: the files do not share it out.
 */
estimate_h: number | null, 
/**
 * The issue which carries it to the push.
 */
delivery: string | null, holder: Holder | null, 
/**
 * `not_recorded`: nobody can know.
 */
why_no_holder: string | null, source: Source, 
/**
 * The word of the file for the issue: todo, running, ready-to-merge …
 */
file_state: string, 
/**
 * Everything of the issue is done, and it is not pushed: 未推送.
 */
not_pushed: boolean, 
/**
 * Only of an issue: its tasks in their order.
 */
tasks: Array<TaskRow>, notices: Array<Notice>, };

/**
 * 受阻
 */
export type Flag = { since: number | null, reason: string | null, 
/**
 * For what it waits; empty: not recorded.
 */
for: Array<WaitsFor>, 
/**
 * It stands at the issue, not at this task.
 */
of_issue: boolean, };

/**
 * One of them.
 */
export type WaitsFor = { item: string | null, 
/**
 * Number of the comment which asks.
 */
comment: number | null, user: string | null, 
/**
 * Something outside.
 */
words: string | null, };

/**
 * Who is at it now.
 */
export type Holder = { 
/**
 * Of the team. Null while the files rule: they name none.
 */
user: string | null, role: string, role_label: string, 
/**
 * Of Claude Code.
 */
agent: string | null, 
/**
 * It wrote something within the last 30 minutes.
 */
alive: boolean, seen: number | null, };

/**
 * A task within its issue.
 */
export type TaskRow = { id: string, version: number | null, kind: Named, state: string, category: Category, since: number | null, returned: number, 
/**
 * Its own, else that of the issue.
 */
flag: Flag | null, holder: Holder | null, 
/**
 * `not_recorded`: nobody can know.
 */
why_no_holder: string | null, 
/**
 * The role which handed it over last.
 */
handed_over_by: Named | null, source: Source, 
/**
 * Null while the files rule: they have only that of the issue.
 */
estimate_h: number | null, };

export type Backlog = { head: Head, 
/**
 * The running day and the next one, also when they are empty; then the planned ones; with `closed=10` those of before.
 */
sprints: Array<Sprint>, backlog: BacklogList, };

export type Sprint = { 
/**
 * `2027-01-01`
 */
id: string, version: number | null, 
/**
 * running, next, planned, closed, cancelled
 */
state: string, 
/**
 * False: nothing is stored of it yet.
 */
exists: boolean, from: number, to: number, goal: string | null, issues: Array<IssueRow>, 
/**
 * Estimated, of those which have an estimate.
 */
hours: number, done: number, };

export type BacklogList = { count: number, issues: Array<IssueRow>, 
/**
 * `?after=` for the next ones; null: these were the last.
 */
after: string | null, 
/**
 * Done and not pushed, or blocked with everything passed: 未推送. Not in `count`.
 */
not_pushed: Array<IssueRow>, };

export type IssueRow = { id: string, version: number | null, type: string, epic: Named | null, title: string, state: string, category: Category, 
/**
 * The word of the file: todo, running, ready-to-merge …
 */
file_state: string, not_pushed: boolean, priority: string | null, points: number | null, estimate_h: number | null, flag: Flag | null, delivery: string | null, 
/**
 * The last sprint which it left without being done.
 */
came_from: string | null, tasks: Array<TaskRow>, notices: Array<Notice>, };

export type Issue = { head: Head, id: string, version: number | null, type: string, epic: Named | null, labels: Array<string>, due: number | null, pushed: number | null, title: string, 
/**
 * As the file has it, when `title` is the Chinese one.
 */
long_title: string | null, state: string, category: Category, 
/**
 * The word of the file: todo, running, ready-to-merge …
 */
file_state: string, not_pushed: boolean, priority: string | null, points: number | null, estimate_h: number | null, worked_h: number | null, sprint: string | null, delivery: string | null, flag: Flag | null, branch: string | null, worktree: string | null, links: Array<IssueLink>, 
/**
 * Files, commits, pages, addresses.
 */
references: Array<Reference>, claims: Array<string>, 
/**
 * Brief, Result and the others, in their order.
 */
sections: Array<Text>, tasks: Array<Task>, comments: Array<Entry>, log: Array<Entry>, 
/**
 * A closed issue from before there were gates: 没有作业记录.
 */
without_record: boolean, notices: Array<Notice>, 
/**
 * The public-surface notices of its tasks, every state, newest by number first.
 */
surface_notices: Array<SurfaceNotice>, 
/**
 * Accepted public-surface notices of other issues matching its claims, newest by number, at most 20.
 */
relevant_notices: Array<SurfaceNotice>, };

export type IssueLink = { kind: LinkKind, direction: Direction, 
/**
 * 包含, 包含于, 等待, 被等待 …
 */
label: string, 
/**
 * It is meant to be so, and is not yet: an issue planned for a delivery.
 */
planned: boolean, issue: string, title: string, state: string, category: Category, };

export type Reference = { kind: string, target: string, label: string | null, };

/**
 * Markdown.
 */
export type Text = { name: string, version: number, text: string, };

export type Task = { worked_h: number | null, 
/**
 * Why it was left out.
 */
left_out: string | null, 
/**
 * Hand-overs and verdicts, the oldest first.
 */
events: Array<Event>, 
/**
 * Those from the state in which it is. A screen draws its buttons from them.
 */
transitions: Array<Transition>, id: string, version: number | null, kind: Named, state: string, category: Category, since: number | null, returned: number, 
/**
 * Its own, else that of the issue.
 */
flag: Flag | null, holder: Holder | null, 
/**
 * `not_recorded`: nobody can know.
 */
why_no_holder: string | null, 
/**
 * The role which handed it over last.
 */
handed_over_by: Named | null, source: Source, 
/**
 * Null while the files rule: they have only that of the issue.
 */
estimate_h: number | null, };

export type Event = { at: number | null, 
/**
 * submit, pass, return
 */
verb: string, 
/**
 * A user, or the name which the files have.
 */
by: string | null, role: Named | null, round: number | null, text: string, cause: string | null, 
/**
 * The task at which the fault was, when it is another one.
 */
fault: string | null, };

export type Transition = { id: string, label: string, to: string, 
/**
 * Roles of `roles.toml`, or `human`.
 */
roles: Array<string>, needs: Array<Need>, 
/**
 * One more return at this task.
 */
counts: boolean, 
/**
 * What has to be confirmed with it: `confirm` of the move has these ids. Empty for most.
 */
confirm: Array<Named>, 
/**
 * To be read before it is done; nothing hangs on it.
 */
hint: string | null, 
/**
 * `mirror`: nothing is changed here yet. Null: it can be done.
 */
refused: Need | null, };

/**
 * A line of the log, or a comment.
 */
export type Entry = { number: number, at: number | null, by: string | null, 
/**
 * The words of the user.
 */
of_user: boolean, 
/**
 * The issue or the task at which it stands.
 */
item: string, text: string, 
/**
 * Of the comment to the report of an agent: the report, `D0412`. The word of an agent, never of the user.
 */
file: string | null, };

/**
 * `GET /api/workflow`: what is in force, and all labels.
 */
export type WorkflowAnswer = { head: Head, states: Array<StateRow>, columns: Array<ColumnRow>, 
/**
 * software 软件开发 …
 */
types: Array<Named>, 
/**
 * study 调查, design 设计 …
 */
kinds: Array<Named>, roles: Array<Named>, flags: Array<Named>, workflows: Array<WorkflowRow>, 
/**
 * The file as it is in force.
 */
text: string, };

export type StateRow = { id: string, label: string, category: Category, column: number | null, };

export type ColumnRow = { column: number, label: string, states: Array<string>, };

export type WorkflowRow = { name: string, label: string, kinds: Array<string>, start: string, states: Array<string>, transitions: Array<TransitionRow>, };

export type TransitionRow = { id: string, label: string, from: Array<string>, to: string, roles: Array<string>, needs: Array<Need>, counts: boolean, };

/**
 * Who wrote a message.
 */
export type Author = { kind: string, id: string, name: string, role: Named | null, };

/**
 * The newest message of a channel.
 */
export type ChatLast = { key: string, at: number, author: Author, text: string, };

/**
 * One chat channel as the list and the header show it.
 */
export type ChatChannel = { id: string, kind: string, title: string, subtitle: string | null, item: string | null, with: Array<Named>, state: string | null, state_label: string | null, closed: boolean, thread_only: boolean, muted: boolean, unread: number, mentions_unread: number, last: ChatLast | null, };

export type Replies = { count: number, last_at: number | null, last_author: Author | null, unread: number, following: boolean, };

/**
 * A question to the user in a message.
 */
export type AskView = { options: Array<string>, recommend: string | null, passed_on: boolean, state: string, answer: string | null, chosen: number | null, chosen_text: string | null, };

/**
 * One message, chat row or entry mirror.
 */
export type ChatMessage = { key: string, number: number | null, entry: number | null, channel: string, root: string | null, at: number, author: Author, kind: string, text: string, source: string, file: string | null, to_label: string | null, edited: number | null, withdrawn: number | null, truncated: boolean, hidden: number, replies: Replies, ask: AskView | null, answers: string | null, option: number | null, told: boolean, version: number, };

export type Cursor = { chat: number, entry: number, };

export type IssueChannel = { channel: ChatChannel, tasks: Array<ChatChannel>, };

export type ChannelsAnswer = { head: Head, me: Named, unread_total: number, more: boolean, direct: Array<ChatChannel>, sprint: Array<ChatChannel>, delivery: Array<ChatChannel>, issues: Array<IssueChannel>, };

export type ChannelAnswer = { head: Head, channel: ChatChannel, };

export type MessagesAnswer = { head: Head, channel: ChatChannel, messages: Array<ChatMessage>, cursor: Cursor, more: boolean, };

export type ThreadAnswer = { head: Head, channel: ChatChannel, root: ChatMessage, replies: Array<ChatMessage>, cursor: Cursor, };

export type UnreadChannel = { id: string, unread: number, mentions_unread: number, };

export type UnreadAnswer = { head: Head, total: number, mentions: number, channels: Array<UnreadChannel>, };

export type InboxAnswer = { head: Head, messages: Array<ChatMessage>, count: number, more: boolean, };

export type DeliveryItem = { key: string, channel: string | null, at: number, author: Author, text: string, reason: string, };

export type DeliveryGroup = { user: Named, agent: string | null, run_open: boolean, task: string | null, ready: boolean, why_not: string | null, ready_at: number | null, oldest: number, count: number, messages: Array<DeliveryItem>, };

export type OutboxAnswer = { head: Head, groups: Array<DeliveryGroup>, };

export type UnplacedAnswer = { head: Head, messages: Array<ChatMessage>, };

export type ChatAsk = { options: Array<string> | null, recommend: string | null, };

export type PostMessage = { channel: string | null, to: string | null, thread: string | null, text: string, ask: ChatAsk | null, };

export type EditMessage = { key: string, text: string, version: number, };

export type WithdrawMessage = { key: string, version: number, };

export type DecideMessage = { key: string, option: number | null, words: string | null, };

export type GiveMention = { key: string, to: string, };

export type ReadChat = { channel: string | null, thread: string | null, keys: Array<string> | null, following: boolean | null, up_to_chat: number | null, up_to_entry: number | null, muted: boolean | null, };

export type MoveMessage = { key: string, channel: string, };

export type DeliveryAct = { act: string, user: string | null, keys: Array<string> | null, how: How | null, why: string | null, };

/**
 * How a delivery was handed to the member.
 */
export type How = "session" | "wake" | "manual";

/**
 * `ChatSettings` with absent against null (DESIGN.md, 16.10).
 */
export type ChatSettings = { channel: string, thread_only?: boolean | null, slow_seconds?: number | null, };

/**
 * State of a hand-over and of its notices.
 */
export type SurfaceNoticeState = "pending" | "accepted" | "superseded";

/**
 * Who made the hand-over: an id and the name shown.
 */
export type SurfaceUser = { id: string, name: string, };

/**
 * One changed surface of a hand-over, as a task announces it in its Result.
 */
export type SurfaceNotice = { number: number, task: string, issue: string, state: SurfaceNoticeState, round: number, user: SurfaceUser, commits: Array<string>, surface: string, files: Array<string>, codes: Array<string>, fronts: Array<string>, dialects: Array<string>, consumers: Array<string>, text: string, submitted: number, accepted: number | null, };

/**
 * `GET /api/notices`: the head of the screens, the notices newest by number, and where the next page begins.
 */
export type SurfaceNoticesAnswer = { head: Head, notices: Array<SurfaceNotice>, next: number | null, };

/**
 * The question of `GET /api/notices`: `q` may be given more than once, and all terms must match.
 */
export type SurfaceNoticesQuestion = { q: Array<string>, task: string | null, issue: string | null, state: string | null, after: number | null, limit: number | null, };
