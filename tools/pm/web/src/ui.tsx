import { Badge, Loader, Tooltip } from "@mantine/core";
import type { UseQueryResult } from "@tanstack/react-query";
import { Link } from "@tanstack/react-router";
import { Fragment, type ReactNode, useLayoutEffect, useRef, useState } from "react";
import { type User, useWorkflow } from "./api/client";
import { useTeam } from "./api/people";
import { Names } from "./links";
import { MemberName, RoleName } from "./member";
import type { Category, Flag, Head, Named, TaskRow } from "./api/types";

export const PRIORITY: Record<string, string> = { high: "高", medium: "中", low: "低" };
export const PRIORITIES = Object.entries(PRIORITY).map(([value, label]) => ({ value, label }));
export const READ_ONLY = "现在以台账文件为准，切换后可用";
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

/** What one flag waits for: a user wait (drawn by MemberName) or a text (item, words, a comment, kept as a link through Names). */
export type Wait = { kind: "user"; id: string } | { kind: "text"; text: string };

/** For what something waits, and why: the entries of a flag that its reason does not already carry. */
export function waitsOf(flag: Flag): Wait[] {
  const out: Wait[] = [];
  for (const f of flag.for) {
    const raw = f.item ?? f.words ?? f.user ?? (f.comment != null ? `评论 ${f.comment} 的回答` : null);
    if (raw == null || flag.reason?.includes(raw)) continue;
    out.push(f.user != null && f.item == null && f.words == null ? { kind: "user", id: f.user } : { kind: "text", text: raw });
  }
  return out;
}

/** For what something waits, and why. Only what is recorded is said. `nameOf` names a user wait; without it the id stands. */
export function why(flag: Flag, nameOf: (id: string) => string = (id) => id) {
  const waits = waitsOf(flag).map((e) => (e.kind === "user" ? nameOf(e.id) : e.text));
  return [waits.length ? `等 ${waits.join("、")}` : null, flag.reason].filter(Boolean).join("，") || "未写原因";
}

/** The same entries as markup: a user wait is a member name with his badge, a text keeps its links. */
export function Waits({ flag }: { flag: Flag }) {
  const waits = waitsOf(flag);
  return (
    <>
      {waits.length > 0 && (
        <>
          等{" "}
          {waits.map((e, n) => (
            <Fragment key={n}>
              {n > 0 && "、"}
              {e.kind === "user" ? <MemberName id={e.id} /> : <Names>{e.text}</Names>}
            </Fragment>
          ))}
        </>
      )}
      {waits.length > 0 && flag.reason ? "，" : null}
      {flag.reason ? <Names>{flag.reason}</Names> : waits.length === 0 ? "未写原因" : null}
    </>
  );
}

const nameOfUser = (team: User[] | undefined, id: string) => {
  const u = team?.find((x) => x.id === id) ?? team?.find((x) => x.name === id);
  return !u ? id : u.kind === "human" ? "您" : u.name;
};

/** A flag which waits for a user: only here is the team read, for the name in the title. */
function BlockedWait({ flag, short }: { flag: Flag; short?: boolean }) {
  const { data: team } = useTeam();
  return (
    <span className="blocked" title={why(flag, (id) => nameOfUser(team, id))}>
      <b>⚑ 受阻</b>
      {!short && <> <Waits flag={flag} /></>}
    </span>
  );
}

/** `short`: the reason stands elsewhere on the screen, or in the title. */
export const Blocked = ({ flag, short }: { flag: Flag; short?: boolean }) => {
  if (waitsOf(flag).some((e) => e.kind === "user")) return <BlockedWait flag={flag} short={short} />;
  return (
    <span className="blocked" title={why(flag)}>
      <b>⚑ 受阻</b>
      {!short && <> <Names>{why(flag)}</Names></>}
    </span>
  );
};

/** Two lines of a long text, the rest on demand. */
export function Long({ children }: { children: ReactNode }) {
  const box = useRef<HTMLParagraphElement>(null);
  const [open, setOpen] = useState(false);
  const [cut, setCut] = useState(false);
  useLayoutEffect(() => {
    const p = box.current;
    if (!p || open) return;
    const look = () => setCut(p.scrollHeight > p.clientHeight + 1);
    look();
    const watch = new ResizeObserver(look);
    watch.observe(p);
    return () => watch.disconnect();
  }, [children, open]);
  return (
    <>
      <p ref={box} className={open ? undefined : "two-lines"}>
        {children}
      </p>
      {(cut || open) && (
        <button type="button" className="more" aria-expanded={open} onClick={() => setOpen(!open)}>
          {open ? "收起" : "展开"}
        </button>
      )}
    </>
  );
}

/** Who is at the task now, else who handed it over last. Nobody known: nothing. */
export const personOf = (t: Pick<TaskRow, "holder" | "handed_over_by">) => t.holder?.user ?? t.holder?.role_label ?? t.handed_over_by?.label ?? null;

/** By name, to the page of the member; by role where nobody is named. */
const Who = ({ task: { holder, handed_over_by: by } }: { task: Pick<TaskRow, "holder" | "handed_over_by"> }) =>
  holder?.user ? <MemberName id={holder.user} /> : holder ? <RoleName id={holder.role}>{holder.role_label}</RoleName> : by && <RoleName id={by.id}>{by.label}</RoleName>;

export function Person({ task }: { task: Pick<TaskRow, "holder" | "handed_over_by"> }) {
  if (!personOf(task)) return null;
  if (!task.holder) return <span className="person"><Who task={task} /></span>;
  return (
    <Tooltip label={`正在工作${task.holder.agent ? `：${task.holder.agent}` : ""}`}>
      <span className="person">
        <i className="live" />
        <Who task={task} />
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
      {head.roles_fault && <p className="stale">roles.toml 或 .claude/agents 有错，上一版继续有效：{head.roles_fault}</p>}
      {children(query.data)}
    </>
  );
}
