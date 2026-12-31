// Written by `cargo test -p pm-api` from api/src/reports.rs: change that file, not this one.
import type { Head } from "./types";

/**
 * To what a run or an agent belongs.
 */
export type Of = { 
/**
 * An issue or a delivery, else a name which it gave itself. Empty: nothing was named.
 */
id: string, 
/**
 * The same, when there is a page of it.
 */
issue: string | null, title: string | null, };

/**
 * A run on a test machine. Its command is not told: it can hold anything.
 */
export type Run = { request: string, 
/**
 * Its kind, by the command: 提交前检查, 测试 …
 */
what: string, machine: string | null, asked: number, began: number | null, ended: number | null, exit_code: number | null, 
/**
 * Its script is gone and reported no end.
 */
lost: boolean, 
/**
 * An issue or a delivery, else a name which it gave itself. Empty: nothing was named.
 */
id: string, 
/**
 * The same, when there is a page of it.
 */
issue: string | null, title: string | null, };

export type Machine = { id: string, cores: number, state: string, since: number, 
/**
 * When it ends itself.
 */
until: number, answers: boolean, 
/**
 * In percent. Null when it did not answer, as are the other measures.
 */
processor: number | null, load: number | null, 
/**
 * The load which fills it.
 */
most: number, places: number, memory_free_gb: number | null, disk_percent: number | null, 
/**
 * The delivery for which it is held. `drain`: it gets no more runs.
 */
held: string | null, runs: Array<Run>, 
/**
 * Time and load of the last two hours.
 */
history: Array<[number, number]>, };

/**
 * What has to be seen to, by its kind.
 */
export type Trouble = { number: number, kind: string, of: string, since: number, };

/**
 * What ran on a machine today, also on one which ended.
 */
export type MachineDay = { machine: string, runs: number, hours: number, };

/**
 * `GET /api/pool`
 */
export type Pool = { head: Head, 
/**
 * When the reporter sent the last measures.
 */
reported: number | null, 
/**
 * Where `history` begins.
 */
from: number, 
/**
 * USD of today.
 */
spent: number | null, limit: number, 
/**
 * So many machines at once.
 */
most: number, 
/**
 * So long a machine lives.
 */
hours: number, machines: Array<Machine>, queue: Array<Run>, problems: Array<Trouble>, 
/**
 * The last ones of the `ended` runs of an hour, the newest first.
 */
recent: Array<Run>, ended: number, today: Array<MachineDay>, };

export type CostDay = { day: string, usd: number | null, output: number | null, };

/**
 * Machines and agents of an issue. The money of the day is laid on the runs by their minutes: a share, no bill.
 */
export type CostItem = { hours: number | null, usd: number | null, output: number | null, cache_read: number | null, tool_uses: number | null, 
/**
 * An issue or a delivery, else a name which it gave itself. Empty: nothing was named.
 */
id: string, 
/**
 * The same, when there is a page of it.
 */
issue: string | null, title: string | null, };

export type CostRole = { id: string, label: string | null, agents: number, output: number, cache_read: number, tool_uses: number, };

/**
 * `GET /api/cost?day=2027-01-01`: of a day with a record; of another one, or without: today. Tokens are counts, never a price.
 */
export type Cost = { head: Head, day: string, today: boolean, 
/**
 * All days with a record.
 */
days: Array<CostDay>, limit: number, 
/**
 * USD of the machines.
 */
usd: number | null, hours: number | null, agents: number, input: number, output: number, cache_read: number, cache_write: number, tool_uses: number, 
/**
 * Counts which the transcripts do not show, and which the sums lack.
 */
unknown: number, 
/**
 * The sessions of the PM are in the sums, as the item and the role `pm`. Else nothing is recorded of them on this day. Those
 * which were not begun as the PM are the item and the role `session`.
 */
pm: boolean, items: Array<CostItem>, roles: Array<CostRole>, };

/**
 * What a stretch of time was spent on.
 */
export type What = "work" | "review";

export type Bar = { what: What, from: number, 
/**
 * Null: it goes on.
 */
to: number | null, };

export type PastTask = { id: string, kind: string, state: string, bars: Array<Bar>, returns: Array<number>, passed: number | null, };

/**
 * What is recorded of an open issue which was begun.
 */
export type Past = { id: string, title: string, state: string, blocked: boolean, 
/**
 * Something of it goes on.
 */
at_work: boolean, begin: number, last: number, 
/**
 * All is done but the push.
 */
over: boolean, tasks: Array<PastTask>, };

/**
 * Hours from the time of the forecast on.
 */
export type Coming = { id: string, title: string, state: string, hours: number, begin: number, end: number, 
/**
 * 0: on the critical path.
 */
slack: number, waits: Array<string>, };

/**
 * The shortest time, when nobody waits for machines or people.
 */
export type Forecast = { at: number, items: Array<Coming>, };

/**
 * `GET /api/time`
 */
export type Times = { head: Head, issues: Array<Past>, forecast: Forecast | null, };
