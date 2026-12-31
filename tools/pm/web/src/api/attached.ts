import { useQuery } from "@tanstack/react-query";
import { get } from "./client";

/** A file at an issue or a task (DESIGN.md, 4.9), as `GET /api/items/T1213/files` and `GET /api/issues/B308/reports` have it. */
export interface File {
  /** `D0412` */
  id: string;
  number: number;
  /** The issue or the task; null: a report of which nobody knows whose it is. */
  item: string | null;
  kind: "report" | "log" | "patch" | "picture";
  name: string;
  /** In bytes. */
  size: number;
  type: string;
  /** False: shown as Shift_JIS or saved, never as broken text. */
  utf8: boolean;
  user: string | null;
  run: string | null;
  /** When it came, and when it was written where it came from. UTC seconds. */
  at: number;
  made: number;
  commit: string | null;
  /** Places in which a key or a private word was taken out. */
  masked: number;
  withdrawn: number | null;
  /** The last one of this kind and name at its item. */
  newest: boolean;
  /** `T1213-3 round 2, …`: the hand-overs at which this log counted. */
  counted: string | null;
  /** Of a report: how it came, and from which agent. */
  by_hook: "handback" | "stop" | null;
  agent: string | null;
  agent_type: string | null;
}

const every = { refetchInterval: 5000 };

/** Of an issue with those of its tasks, or of one task. Reports, logs, patches and pictures, the oldest first. */
export const useFiles = (item: string) => {
  const path = `/api/items/${encodeURIComponent(item)}/files`;
  return useQuery({ ...every, queryKey: [path], queryFn: () => get<{ files: File[] }>(path) });
};

/** The newest report of each task of an issue; of a delivery also those of the issues which it carries. */
export const useReports = (issue: string) => {
  const path = `/api/issues/${encodeURIComponent(issue)}/reports`;
  return useQuery({ ...every, queryKey: [path], queryFn: () => get<{ files: File[] }>(path) });
};

/** Always to be saved, never a page: a click on it as a link downloads it. */
export const contentOf = (file: File, lines?: string) => `/api/files/${file.id}/content${lines ? `?lines=${lines}` : ""}`;

/** The text of a report, a log or a patch; `lines`: `1-200`, or `-200` for the last ones. A content never changes. */
export const useContent = (file: File, lines?: string) =>
  useQuery({
    queryKey: [file.id, lines ?? ""],
    staleTime: Infinity,
    enabled: file.kind !== "picture",
    queryFn: async () => {
      const answer = await fetch(contentOf(file, lines));
      if (!answer.ok) throw new Error((await answer.json().catch(() => null))?.message ?? `服务回答 ${answer.status}`);
      return new TextDecoder(file.utf8 ? "utf-8" : "shift_jis").decode(await answer.arrayBuffer());
    },
  });
