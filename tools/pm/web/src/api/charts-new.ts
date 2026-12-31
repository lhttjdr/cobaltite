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

export type Step = {
  id: string; title: string; high: boolean; state: string; blocked: boolean;
  /** Hours; `slack`: so much later it can end, and the whole ends at the same time. */
  left: number; begin: number; end: number; slack: number; critical: boolean; level: number;
  without_estimate: boolean;
  /** Issues which have to be done before, and those which change the same files. */
  waits: string[]; after: string[];
};
/** `circle`: issues which wait for one another; then there is no path. */
export type Path = { head: Head; items: Step[]; hours: number | null; left: number; circle: string[] };

export type WbsGroup = { id: string; title: string; parent: string | null; listed: number; finished: number };
export type WbsItem = {
  id: string; title: string; group: string | null; parent: string | null; state: string; blocked: boolean; high: boolean; estimate: number | null; left: number | null;
  tasks: { id: string; kind: string; state: string }[];
};
export type Wbs = { head: Head; made: number | null; groups: WbsGroup[]; items: WbsItem[] };
