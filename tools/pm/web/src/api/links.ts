import type { Category } from "./types";

/** What a word of a text leads to: `GET /api/resolve?of=T1310&w=…`, at most 200 words at once (studies/T1297-file-links.md). `to` is the address here. */
export type Target = { to: string; label: string } & (
  | { kind: "issue" | "task"; id: string; title: string; state: string; category: Category }
  | { kind: "page"; path: string; heading: string | null; line: number | null }
  | { kind: "row"; id: string; path: string }
  | { kind: "commit"; id: string; subject: string; at: number }
  | { kind: "file"; path: string; line: number | null; last_line: number | null; rev: string | null; where: Where }
);
/** `main`, the ledger on the disk, the branch or the worktree of an issue, a log of the pool, a manual of a vendor. */
export type Where = "main" | "disk" | "working" | "branch" | "worktree" | "log" | "reference";

/** Word -> where it leads; none: plain text, several: the user chooses. */
export interface Resolved {
  words: Record<string, Target[]>;
}

/** `GET /api/file` with the parameters of `to`; `from`: the line to begin with. */
export interface FileText {
  path: string;
  where: Where;
  rev: string | null;
  commit: string | null;
  size: number;
  lines: number | null;
  from: number | null;
  to: number | null;
  /** Null: not shown, and `note` says why. */
  text: string | null;
  /** There are lines after `to`: ask again with from = to + 1. */
  more: boolean;
  binary: boolean;
  /** Its address in 知识. */
  page: string | null;
  /** Private words or keys were covered by ▇▇▇. */
  masked: boolean;
  change: { commit: string; at: number; subject: string } | null;
  note: string | null;
}

/** `GET /api/commit/<sha>`, with `path` only the diff of this file. */
export interface Commit {
  id: string;
  short: string;
  at: number;
  subject: string;
  message: string;
  on_main: boolean;
  parents: string[];
  files: { path: string; was: string | null; change: "added" | "changed" | "deleted" | "renamed"; added: number | null; deleted: number | null }[];
  diff: string;
  /** The diff is cut. */
  more: boolean;
}
