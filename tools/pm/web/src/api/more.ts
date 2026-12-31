// Answers of dev/ledger_more.py. They become types of the service when it gives them.
import type { Head } from "./types";

/** To what work belongs: an issue or a delivery (`issue`), else a name of its own. */
export type Of = { id: string; issue: string | null; title: string | null };

export type Run = Of & { request: string; what: string; machine: string | null; asked: number; began: number | null; ended: number | null; exit_code: number | null; lost: boolean };

export type Machine = {
  id: string; cores: number; state: string; since: number; until: number; answers: boolean;
  /** In percent; null when it did not answer, as are the other measures. */
  processor: number | null; load: number | null; most: number; places: number | null; memory_free_gb: number | null; disk_percent: number | null;
  /** The delivery for which it is held; `drain`: it gets no more runs. */
  held: string | null; runs: Run[]; history: [number, number][];
};

export type Pool = {
  head: Head; reported: number | null; from: number; spent: number | null; limit: number; most: number; hours: number;
  machines: Machine[]; queue: Run[]; problems: { number: number; kind: string; of: string; since: number }[];
  /** The last ones of the `ended` runs of an hour. */
  recent: Run[]; ended: number; today: { machine: string; runs: number; hours: number }[];
};

/** Counts of tokens, never a price. The money is of the machines alone. */
export type Tokens = { output: number; cache_read: number; tool_uses: number };

export type Cost = Tokens & {
  head: Head; day: string; today: boolean; days: { day: string; usd: number | null; output: number | null }[]; limit: number;
  usd: number | null; hours: number | null; agents: number; input: number; cache_write: number;
  /** Counts which the transcripts do not show, and which are missing in the sums. */
  unknown: number;
  /** An empty id: agents whose order names no issue. */
  items: (Of & { hours: number | null; usd: number | null } & { [K in keyof Tokens]: number | null })[];
  roles: ({ id: string; label: string | null; agents: number } & Tokens)[];
};

/** `to` null: it goes on. */
export type Bar = { what: "work" | "review"; from: number; to: number | null };

/** What is recorded, of open issues which were begun. */
export type Past = {
  id: string; title: string; state: string; blocked: boolean; at_work: boolean; begin: number; last: number; over: boolean;
  tasks: { id: string; kind: string; state: string; bars: Bar[]; returns: number[]; passed: number | null }[];
};

/** Hours from `at` on, when nobody waits for machines or people. `slack` 0: on the critical path. */
export type Forecast = { at: number; items: { id: string; title: string; state: string; hours: number; begin: number; end: number; slack: number; waits: string[] }[] };

export type Times = { head: Head; issues: Past[]; forecast: Forecast | null };
