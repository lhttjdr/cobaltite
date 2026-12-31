// Answers of dev/ledger_charts.py which the service does not have yet.
import type { Head, Named } from "./types";

export type Estimated = { id: string; title: string | null; role: Named | null; size: string | null; estimate: number; worked: number; over: number };
export type Estimates = { head: Head; items: Estimated[]; finished: number; without_estimate: number; without_hours: number; begin: number };

export type TaskRef = { id: string; title: string; kind: string; since: number | null };
export type RoleLoad = {
  id: string; label: string; at_work: TaskRef[];
  /** Tasks whose turn it is and which nobody has begun, or has left. */
  write: number; write_high: number;
  /** Handed over, and no reviewer is at it. */
  review: TaskRef[];
};
/** Where issues wait: hours of all of them together since `since`, and how many are there now. */
export type Station = { id: string; label: string; hours: number; now: number };
export type Load = { head: Head; since: number; roles: RoleLoad[]; stations: Station[] };
