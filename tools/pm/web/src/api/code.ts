import { keepPreviousData, useQuery } from "@tanstack/react-query";
import { get } from "./client";
import type { FileAt } from "./files";
import type { FileText } from "./links";

/** A place whose files the code screen may read: the main checkout or a worktree. */
export interface Place {
  id: string;
  kind: "main" | "worktree";
  label: string;
  root: string;
  branch: string | null;
  commit: string;
  issue: string | null;
}

export interface TreeEntry {
  name: string;
  path: string;
  kind: "dir" | "file";
}

export interface TreeAnswer {
  place: string;
  dir: string;
  entries: TreeEntry[];
}

export interface Ref {
  name: string;
  commit: string;
  short: string;
  at: number;
  subject: string;
}

export interface DiffSide {
  id: string;
  short: string;
  at: number;
  subject: string;
}

export interface DiffFile {
  path: string;
  was: string | null;
  change: "added" | "changed" | "deleted" | "renamed";
  added: number | null;
  deleted: number | null;
}

export interface DiffAnswer {
  from: DiffSide;
  to: DiffSide;
  files: DiffFile[];
  more: boolean;
  path?: string;
  diff?: string;
}

/** The nodes and edges of a `cobaltite analyze --program` graph, as format 30 writes them. */
export type GraphItem = { type?: string; id?: string; label?: string; labels?: string[]; properties?: Record<string, unknown>; start?: { id?: string }; end?: { id?: string } };

export interface GraphAnswer {
  path: string;
  place: string;
  program: string;
  project: string;
  nodes: GraphItem[];
  edges: GraphItem[];
  counts: { nodes: number; edges: number };
  more: boolean;
  notice: string | null;
}

export function useCodePlaces() {
  const address = "/api/code/places";
  return useQuery({ queryKey: [address], queryFn: () => get<{ places: Place[] }>(address), retry: false });
}

export function useCodeTree(place: string, dir: string, enabled = true) {
  const query = new URLSearchParams({ place });
  if (dir) query.set("dir", dir);
  const address = `/api/code/tree?${query}`;
  return useQuery({ queryKey: [address], queryFn: () => get<TreeAnswer>(address), retry: false, enabled: enabled && place !== "" });
}

export function useCodeRefs() {
  const address = "/api/code/refs";
  return useQuery({ queryKey: [address], queryFn: () => get<{ refs: Ref[] }>(address), staleTime: Infinity, retry: false });
}

export function useCodeDiff(from: string | undefined, to: string | undefined, path?: string, enabled = true) {
  const query = new URLSearchParams();
  if (from) query.set("from", from);
  if (to) query.set("to", to);
  if (path) query.set("path", path);
  const address = `/api/code/diff?${query}`;
  return useQuery({
    queryKey: [address],
    queryFn: () => get<DiffAnswer>(address),
    enabled: enabled && !!from && !!to,
    retry: false,
    placeholderData: keepPreviousData,
  });
}

export function useCodeGraph(path: string | undefined, tree: string | undefined, program: string | null) {
  const query = new URLSearchParams();
  if (path) query.set("path", path);
  if (tree) query.set("tree", tree);
  if (program) query.set("program", program);
  const address = `/api/code/graph?${query}`;
  return useQuery({
    queryKey: [address],
    queryFn: () => get<GraphAnswer>(address),
    enabled: !!path && !!tree && !!program,
    retry: false,
  });
}

/** The text of a file at a place or a commit, for the code screen. No `from`: the whole first part. */
export function useCodeFile(at: FileAt, enabled = true) {
  const query = new URLSearchParams();
  for (const [key, value] of Object.entries(at)) {
    if (value != null && value !== "") query.set(key, String(value));
  }
  const address = `/api/file?${query}`;
  return useQuery({ queryKey: [address], queryFn: () => get<FileText>(address), enabled, retry: false });
}
