// Answers of dev/ledger_charts.py. They become types of the service when it gives them.
import type { Head } from "./types";

/** left = left of the first point + added - done - dropped, each since the first point. */
export type Sums = { left: number; added: number; done: number; dropped: number };
export type StateCounts = { todo: number; doing: number; review: number; ready: number; done: number; dropped: number };
export type Counts = { count: Sums; hours: Sums; states: StateCounts };
export type BurnPoint = { at: number; all: Counts; high: Counts };

export type Burn = {
  head: Head; points: BurnPoint[];
  /** Open issues which are not in the hours. */
  without_estimate: { all: number; high: number };
  /** `points`: hours and issues of it which are left, from its begin on. */
  sprint: { id: string; begin: number; end: number; goal: string | null; issues: number; without_estimate: number; points: { at: number; count: number; hours: number }[] };
};

export type Waiting = {
  id: string; title: string; high: boolean; state: "todo" | "doing" | "review" | "ready" | "blocked"; since: number; begun: number | null;
  /** Since the data begins; it can be longer. */
  at_least: boolean;
  task: { id: string; kind: string; state: string; since: number | null; held: boolean } | null; reason: string | null; waits: string[];
};
/** `took`: hours from the begin of the work to the end, of the issues finished within 7 days; `most`: 85 % of them took no longer. */
export type Ages = { head: Head; begin: number; items: Waiting[]; took: { count: number; median: number; most: number } | null };

export type Verdicts = { reviewed: number; first: number; returned: number };
export type Returns = {
  head: Head; begin: number | null; kinds: (Verdicts & { id: string; label: string })[]; days: (Verdicts & { day: string })[];
  causes: { id: string; label: string; count: number }[]; unnamed: number;
  items: { at: number; issue: string; task: string | null; title: string | null; kind: string; causes: string[]; text: string }[];
};
