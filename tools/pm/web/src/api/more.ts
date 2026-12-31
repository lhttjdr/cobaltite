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
