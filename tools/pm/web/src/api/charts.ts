// Written by `cargo test -p pm-api` from api/src/charts.rs: change that file, not this one.
import type { Head, Named } from "./types";

/**
 * left = left of the first point + added - done - dropped, each of them since the first point.
 */
export type Sums = { left: number, added: number, done: number, dropped: number, };

/**
 * Issues by the state which their file says; `todo` has those which are blocked, `ready` waits for the push.
 */
export type StateCounts = { todo: number, doing: number, review: number, ready: number, done: number, dropped: number, };

/**
 * `hours`: of the estimate what is left by the progress.
 */
export type Counts = { count: Sums, hours: Sums, states: StateCounts, };

/**
 * `high`: the issues which had the priority high at that time.
 */
export type BurnPoint = { at: number, all: Counts, high: Counts, };

/**
 * Open issues which are not in the hours.
 */
export type WithoutEstimate = { all: number, high: number, };

/**
 * Issues and hours of a sprint which are left.
 */
export type SprintPoint = { at: number, count: number, hours: number, };

export type SprintBurn = { id: string, begin: number, end: number, goal: string | null, issues: number, without_estimate: number, 
/**
 * From its begin on.
 */
points: Array<SprintPoint>, };

/**
 * `GET /api/burn`: a point for each hour in which an issue or a task changed, and one for now.
 */
export type Burn = { head: Head, points: Array<BurnPoint>, without_estimate: WithoutEstimate, sprint: SprintBurn, };

export type WaitingTask = { id: string, 
/**
 * 设计 …
 */
kind: string, 
/**
 * `doing` or `review`
 */
state: string, since: number | null, 
/**
 * Somebody is at it now.
 */
held: boolean, };

export type Waiting = { id: string, title: string, high: boolean, 
/**
 * `todo`, `doing`, `review`, `ready` (waits for the push) or `blocked`.
 */
state: string, since: number, begun: number | null, 
/**
 * Since the data begins: it can be longer.
 */
at_least: boolean, task: WaitingTask | null, 
/**
 * Why it is blocked.
 */
reason: string | null, waits: Array<string>, };

/**
 * Hours from the begin of the work to the end, of the issues finished within 7 days.
 */
export type Took = { count: number, median: number, 
/**
 * 85 % of them took no longer.
 */
most: number, };

/**
 * `GET /api/ages`: how long each open issue stands in its state. `took` null: too few are finished to say.
 */
export type Ages = { head: Head, begin: number, items: Array<Waiting>, took: Took | null, };

export type KindVerdicts = { id: string, label: string, 
/**
 * Tasks which had a review.
 */
reviewed: number, 
/**
 * Of these, passed at the first one.
 */
first: number, returned: number, };

export type DayVerdicts = { day: string, reviewed: number, first: number, returned: number, };

export type Cause = { id: string, label: string, count: number, };

export type ReturnItem = { at: number, issue: string, task: string | null, title: string | null, kind: string, 
/**
 * Ids of what its words speak of.
 */
causes: Array<string>, text: string, };

/**
 * `GET /api/returns`: verdicts of the reviews. The causes come from words in the opinions, and one opinion can speak of several.
 */
export type Returns = { head: Head, begin: number | null, kinds: Array<KindVerdicts>, days: Array<DayVerdicts>, causes: Array<Cause>, 
/**
 * Returns which none of the causes fits.
 */
unnamed: number, 
/**
 * The newest first.
 */
items: Array<ReturnItem>, };

export type Estimated = { id: string, title: string | null, 
/**
 * Whose work it was, when the ledger names one role.
 */
role: Named | null, 
/**
 * XS, S, M, L, XL
 */
size: string | null, 
/**
 * Hours, as they stood last.
 */
estimate: number, 
/**
 * Hours which were worked at it.
 */
worked: number, 
/**
 * When it was finished.
 */
over: number, };

/**
 * `GET /api/estimates`: the finished issues which have both figures, the newest first.
 */
export type Estimates = { head: Head, items: Array<Estimated>, finished: number, without_estimate: number, without_hours: number, 
/**
 * Those finished before it count as finished then.
 */
begin: number, };

export type TaskRef = { id: string, title: string, kind: string, since: number | null, };

export type RoleLoad = { 
/**
 * Empty: tasks for which the ledger names no role.
 */
id: string, label: string, at_work: Array<TaskRef>, 
/**
 * Tasks whose turn it is, which are not blocked, and at which nobody is.
 */
write: number, write_high: number, 
/**
 * Handed over, and no reviewer is at it; the oldest first.
 */
review: Array<TaskRef>, };

/**
 * Where issues wait: `push`, `machine`, `user` or `review:<role>`.
 */
export type Station = { id: string, label: string, 
/**
 * Of all of them together, within the last 24 hours.
 */
hours: number, 
/**
 * So many are there now.
 */
now: number, };

/**
 * `GET /api/load`: the station at which issues waited longest stands first.
 */
export type Load = { head: Head, since: number, roles: Array<RoleLoad>, stations: Array<Station>, };

export type Step = { id: string, title: string, high: boolean, 
/**
 * As the board has it; `ready` waits for the push.
 */
state: string, blocked: boolean, 
/**
 * Hours of the estimate which are left.
 */
left: number, 
/**
 * Hours from now on, when nobody waits for machines or people.
 */
begin: number, end: number, 
/**
 * So much later it can end without holding up the whole.
 */
slack: number, critical: boolean, 
/**
 * Behind so many others at most.
 */
level: number, without_estimate: boolean, 
/**
 * Issues which have to be done before.
 */
waits: Array<string>, 
/**
 * Those which change the same files: one after the other.
 */
after: Array<string>, };

/**
 * `GET /api/path`: the open issues of high priority and those for which they wait; the critical ones first.
 */
export type Path = { head: Head, items: Array<Step>, 
/**
 * Null: there is no path, since the issues of `circle` wait for one another.
 */
hours: number | null, left: number, circle: Array<string>, };

/**
 * A subsystem or an area of `wbs.md`.
 */
export type WbsGroup = { id: string, title: string, parent: string | null, 
/**
 * So many issues stand there, and so many of them are over.
 */
listed: number, finished: number, };

export type WbsTask = { id: string, kind: string, state: string, };

export type WbsItem = { id: string, title: string, 
/**
 * Null: `wbs.md` does not have it.
 */
group: string | null, 
/**
 * The issue from which it was cut, when that one is open.
 */
parent: string | null, state: string, blocked: boolean, high: boolean, estimate: number | null, left: number | null, tasks: Array<WbsTask>, };

/**
 * `GET /api/wbs`: the tree of `wbs.md` with the open issues as they stand now.
 */
export type Wbs = { head: Head, made: number | null, groups: Array<WbsGroup>, items: Array<WbsItem>, };
