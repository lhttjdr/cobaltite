import { useQuery } from "@tanstack/react-query";
import { ApiError, get } from "./client";
import type { Behind } from "./find";
import type { Category } from "./types";

/** A page has a path; what has none holds others. */
export interface Node {
  label: string;
  path?: string;
  children?: Node[];
}
export interface Spaces {
  spaces: (Node & { id: string; children: Node[] })[];
  recent: { path: string; label: string; at: number; place: string[] }[];
  main: string;
  whole?: boolean;
  behind?: Behind | null;
}

export interface Page {
  id: string;
  title: string;
  /** The first heading of the text. */
  headline: string;
  lang: string | null;
  source: "git" | "disk";
  at: number | null;
  /** The commit of main which was read. */
  main: string;
  change: { commit: string; at: number; subject: string } | null;
  /** The file on the disk is not what main has. */
  dirty: boolean;
  place: string[];
  about: string | null;
  text: string;
  languages: { lang: string; path: string }[];
  issues: { id: string; title: string; state: string; category: Category }[];
  /** What the text names and what is there: pages, and rows of tables with their table. */
  pages: string[];
  rows: Record<string, string>;
  named: { path: string; label: string; line: number; at: number | null }[];
  named_count: number;
}

const slow = <T,>(path: string) => ({
  queryKey: [path],
  queryFn: () => get<T>(path),
  refetchInterval: 15000,
  retry: (n: number, e: Error) => n < 2 && !(e instanceof ApiError && e.status === 404),
});

export const useSpaces = () => useQuery(slow<Spaces>("/api/spaces"));
export const usePage = (path: string) => useQuery({ ...slow<Page>(`/api/docs/${path.split("/").map(encodeURIComponent).join("/")}`), enabled: path !== "" });
