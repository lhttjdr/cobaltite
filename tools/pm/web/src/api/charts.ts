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
  /** `issues` null: nobody wrote down which ones it has. `points`: hours and issues of it which are left. */
  sprint: { id: string; begin: number; end: number; issues: number | null; points: { at: number; count: number; hours: number }[] };
};
