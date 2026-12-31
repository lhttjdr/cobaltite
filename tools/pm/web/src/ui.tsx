import { Badge, Loader, Tooltip } from "@mantine/core";
import type { UseQueryResult } from "@tanstack/react-query";
import { Link } from "@tanstack/react-router";
import type { ReactNode } from "react";
import { useWorkflow } from "./api/client";
import type { Category, Flag, Head, Named, TaskRow } from "./api/types";

export const PRIORITY: Record<string, string> = { high: "高", medium: "中", low: "低" };
export const PRIORITIES = Object.entries(PRIORITY).map(([value, label]) => ({ value, label }));
export const READ_ONLY = "切换之前只能看：现在以台账文件为准";
const COLOR: Record<Category, string> = { todo: "gray", doing: "blue", review: "violet", done: "green", out: "gray" };

const find = (list: Named[] | undefined, id: string) => list?.find((x) => x.id === id)?.label ?? id;

/** What the ids are called: from the workflow in force. */
export function useLabels() {
  const w = useWorkflow().data;
  return { state: (id: string) => find(w?.states, id), type: (id: string) => find(w?.types, id), role: (id: string) => find(w?.roles, id) };
}

/** The values of a filter, each once, in the order in which they come. */
export const choices = (list: (Named | null)[]) => [...new Map(list.filter((x) => x != null).map((x) => [x.id, x.label]))].map(([value, label]) => ({ value, label }));

export function State({ id, category, notPushed }: { id: string; category: Category; notPushed?: boolean }) {
  const { state } = useLabels();
  return (
    <span className="states">
      <Badge color={COLOR[category]} variant="light" radius="sm" className="state">
        {state(id)}
      </Badge>
      {notPushed && <span className="muted">未推送</span>}
    </span>
  );
}

const EPIC: Record<string, string> = { mf: "grape", pro: "orange", ai: "cyan", java: "teal", tool: "gray", other: "pink" };
export const Epic = ({ epic }: { epic: Named }) => (
  <Badge color={EPIC[epic.id] ?? "gray"} variant="light" radius="sm" size="sm" className="state">
    {epic.label}
  </Badge>
);

export const hours = (h: number | null) => (h == null ? "" : `${Number(h.toFixed(1))}h`);
export const worked = (h: number | null) => (h == null ? "" : h < 1 ? `${Math.round(h * 60)} 分钟` : hours(h));

export function when(at: number) {
  const d = new Date(at * 1000);
  const p = (n: number) => String(n).padStart(2, "0");
  return `${p(d.getMonth() + 1)}-${p(d.getDate())} ${p(d.getHours())}:${p(d.getMinutes())}`;
}

/** How long a state holds; in days once it is more than two of them. */
export function age(since: number, now: number) {
  const m = Math.max(0, Math.round((now - since) / 60));
  return m < 60 ? `${m} 分钟` : m < 2880 ? `${Math.floor(m / 60)} 小时` : `${Math.floor(m / 1440)} 天`;
}

/** Why something waits, and for what. Only what is recorded is said. */
export function why(flag: Flag) {
  const waits = flag.for.map((f) => f.item ?? f.words ?? f.user ?? (f.comment != null ? `评论 ${f.comment} 的回答` : null)).filter(Boolean);
  return [flag.reason, waits.length ? `等 ${waits.join("、")}` : null].filter(Boolean).join("，");
}

export const Blocked = ({ flag }: { flag: Flag }) => (
  <span className="blocked" title={why(flag)}>
    ⚑ 受阻{why(flag) && ` ${why(flag)}`}
  </span>
);

/** Who is at the task now, else who handed it over last. Nobody known: nothing. */
export const personOf = (t: Pick<TaskRow, "holder" | "handed_over_by">) => t.holder?.user ?? t.holder?.role_label ?? t.handed_over_by?.label ?? null;

export function Person({ task }: { task: Pick<TaskRow, "holder" | "handed_over_by"> }) {
  const name = personOf(task);
  if (!name) return null;
  if (!task.holder) return <span className="person">{name}</span>;
  return (
    <Tooltip label={`正在工作${task.holder.agent ? `：${task.holder.agent}` : ""}`}>
      <span className="person">
        <i className="live" />
        {name}
      </span>
    </Tooltip>
  );
}

export const issueOf = (task: string) => task.split("-")[0]!;

export function IdLink({ id, children }: { id: string; children?: ReactNode }) {
  return (
    <Link to={id.includes("-") ? "/task/$id" : "/issue/$id"} params={{ id }} className="id">
      {children ?? id}
    </Link>
  );
}

export const Delivery = ({ id }: { id: string }) => <IdLink id={id}>交付 {id.slice(1)}</IdLink>;

export const ReadOnly = ({ head }: { head: Head }) =>
  head.mode === "mirror" ? (
    <Tooltip label={READ_ONLY}>
      <span className="muted">只能看，{when(head.read_at)}</span>
    </Tooltip>
  ) : null;

/** A page with its data: on its way, not there, or the last data with a word that the service is away. */
export function Loaded<T extends { head: Head }>({ query, children }: { query: UseQueryResult<T>; children: (data: T) => ReactNode }) {
  if (!query.data) return <main className="page">{query.error ? <p role="alert">{query.error.message}</p> : <Loader size="sm" aria-label="正在读取" />}</main>;
  const { head } = query.data;
  return (
    <>
      {query.isError && (
        <p className="stale" role="alert">
          {query.error.message}。下面是 {when(head.read_at)} 的数据。
        </p>
      )}
      {head.workflow_fault && <p className="stale">workflow.toml 有错，上一版继续有效：{head.workflow_fault}</p>}
      {children(query.data)}
    </>
  );
}
