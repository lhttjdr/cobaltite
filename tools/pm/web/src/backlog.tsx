import { Badge, Button, Group, Menu, Select, TextInput, Tooltip } from "@mantine/core";
import { getRouteApi } from "@tanstack/react-router";
import { type ReactNode, useState } from "react";
import { canWrite, versionOf } from "./api/change";
import { useBacklog } from "./api/client";
import type { Backlog, IssueRow, Sprint } from "./api/types";
import { Drag, Drop } from "./drag";
import { EndSprint, GoalButton, MoveIssue, type Place, StartSprint } from "./sprint";
import { Blocked, choices, Delivery, Epic, hours, IdLink, Loaded, Person, PRIORITIES, PRIORITY, READ_ONLY, ReadOnly, State, useLabels, when } from "./ui";

const route = getRouteApi("/backlog");
export type BacklogFilter = { q?: string; epic?: string; priority?: string; state?: string };
const PART = 50;

const fits = (i: IssueRow, f: BacklogFilter) =>
  (!f.q || `${i.id} ${i.title}`.toLowerCase().includes(f.q.toLowerCase())) && (!f.epic || i.epic?.id === f.epic) && (!f.priority || i.priority === f.priority) && (!f.state || i.state === f.state);

type Moves = { places: Place[]; here: string; write: boolean; move: (issue: string, to: string) => void };

function Row({ issue, places, here, write, move }: { issue: IssueRow } & Moves) {
  const [open, setOpen] = useState(false);
  // What is done is chosen for no sprint any more.
  const over = issue.category === "done";
  return (
    <>
      <Drag kind="issue" id={issue.id} on={write && !over} className="row" data-issue={issue.id}>
        <button type="button" className="fold" aria-expanded={open} aria-label={`${open ? "折叠" : "展开"} ${issue.id}`} onClick={() => setOpen(!open)} />
        <IdLink id={issue.id} />
        <span className="name" title={issue.title}>
          <IdLink id={issue.id}>{issue.title}</IdLink>
          {issue.flag && <Blocked flag={issue.flag} />}
        </span>
        <span>{issue.epic && <Epic epic={issue.epic} />}</span>
        <span>{issue.delivery && <Delivery id={issue.delivery} />}</span>
        <State id={issue.state} category={issue.category} notPushed={issue.not_pushed} />
        <span className="muted">{issue.priority && `优先级${PRIORITY[issue.priority] ?? issue.priority}`}</span>
        <span className="num">{hours(issue.estimate_h)}</span>
        <Menu position="bottom-end" disabled={over}>
          <Menu.Target>
            <Button style={over ? { visibility: "hidden" } : undefined} size="compact-xs" variant="subtle" color="gray" disabled={!write} title={write ? undefined : READ_ONLY} aria-label={`移动 ${issue.id}`}>
              移动
            </Button>
          </Menu.Target>
          <Menu.Dropdown>
            {places
              .filter((p) => p.id !== here)
              .map((p) => (
                <Menu.Item key={p.id} onClick={() => move(issue.id, p.id)}>
                  {p.label}
                </Menu.Item>
              ))}
          </Menu.Dropdown>
        </Menu>
      </Drag>
      {open &&
        issue.tasks.map((t) => (
          <div className="row sub" key={t.id}>
            <span />
            <IdLink id={t.id} />
            <span>{t.kind.label}</span>
            <State id={t.state} category={t.category} />
            <Person task={t} />
          </div>
        ))}
      {open && !issue.tasks.length && <p className="none">没有作业记录。</p>}
    </>
  );
}

function Block({ title, note, issues, action, empty, folded, ...at }: { title: string; note?: string; issues: IssueRow[]; action?: ReactNode; empty: string; folded?: boolean } & Moves) {
  const [open, setOpen] = useState(!folded);
  const [limit, setLimit] = useState(PART);
  const left = issues.length - limit;
  return (
    <Drop as="section" kind="issue" takes={() => at.write} drop={(id) => at.move(id, at.here)} className="block" aria-label={title}>
      <div className="head">
        {folded != null && <button type="button" className="fold" aria-expanded={open} aria-label={`${open ? "折叠" : "展开"} ${title}`} onClick={() => setOpen(!open)} />}
        <h2>{title}</h2>
        {note && <span className="muted">{note}</span>}
        <span className="muted">{issues.length} 个事项</span>
        <span className="end">
          <Tooltip label="估算合计">
            <Badge variant="light" color="gray" tt="none">{hours(issues.reduce((n, i) => n + (i.estimate_h ?? 0), 0))}</Badge>
          </Tooltip>
          {action}
        </span>
      </div>
      <div className="rows" hidden={!open}>
        {issues.slice(0, limit).map((i) => <Row key={i.id} issue={i} {...at} />)}
        {!issues.length && <p className="none">{empty}</p>}
      </div>
      {open && left > 0 && (
        <Button size="xs" variant="subtle" color="gray" mt={6} onClick={() => setLimit(limit + PART)}>
          再显示 {Math.min(PART, left)} 个，还有 {left} 个
        </Button>
      )}
    </Drop>
  );
}

function SprintButtons({ sprint, data, running }: { sprint: Sprint; data: Backlog; running: Sprint | undefined }) {
  if (sprint === running) return <EndSprint head={data.head} sprint={sprint.id} version={versionOf(sprint)} />;
  return (
    <>
      <GoalButton head={data.head} sprint={sprint} />
      <StartSprint head={data.head} sprint={sprint} running={running?.id ?? null} />
    </>
  );
}

const SPRINT: Record<string, string> = { running: "进行中", next: "下一个", planned: "计划中", closed: "已结束", cancelled: "已取消" };

export function BacklogView({ data, filter, set }: { data: Backlog; filter: BacklogFilter; set: (f: BacklogFilter) => void }) {
  const { state } = useLabels();
  const all = [...data.sprints.flatMap((s) => s.issues), ...data.backlog.issues, ...data.backlog.not_pushed];
  const [moving, setMoving] = useState<{ issue: string; version: number | undefined; from: Place; to: Place } | null>(null);
  const write = canWrite(data.head);
  const backlog: Place = { id: "", label: "待办", sprint: null };
  const places: Place[] = [...data.sprints.map((s) => ({ id: s.id, label: `Sprint ${s.id}`, sprint: s })), backlog];
  const move = (issue: string, to: string) => {
    const from = places.find((p) => p.sprint?.issues.some((i) => i.id === issue)) ?? backlog;
    const target = places.find((p) => p.id === to);
    if (target && from.id !== to) setMoving({ issue, version: versionOf(all.find((i) => i.id === issue)), from, to: target });
  };
  const at = { places, write, move };
  const running = data.sprints.find((s) => s.state === "running" && s.exists);
  const fit = (l: IssueRow[]) => l.filter((i) => fits(i, filter));
  return (
    <main className="page">
      <div className="title">
        <h1>待办清单</h1>
        <ReadOnly head={data.head} />
      </div>
      <Group gap="xs" mb="sm">
        <TextInput size="xs" w={240} aria-label="过滤" placeholder="编号或标题" value={filter.q ?? ""} onChange={(e) => set({ ...filter, q: e.currentTarget.value || undefined })} />
        <Select size="xs" aria-label="大目标" placeholder="所有大目标" clearable data={choices(all.map((i) => i.epic))} value={filter.epic ?? null} onChange={(v) => set({ ...filter, epic: v ?? undefined })} />
        <Select size="xs" aria-label="状态" placeholder="所有状态" clearable data={choices(all.map((i) => ({ id: i.state, label: state(i.state) })))} value={filter.state ?? null} onChange={(v) => set({ ...filter, state: v ?? undefined })} />
        <Select size="xs" aria-label="优先级" placeholder="所有优先级" clearable data={PRIORITIES} value={filter.priority ?? null} onChange={(v) => set({ ...filter, priority: v ?? undefined })} />
      </Group>
      {data.sprints.map((s) => (
        <Block
          key={s.id}
          title={`Sprint ${s.id}`}
          note={[SPRINT[s.state] ?? s.state, `${when(s.from)} 到 ${when(s.to)}`, s.goal && `目标：${s.goal}`].filter(Boolean).join("，")}
          issues={fit(s.issues)}
          empty={s.issues.length ? "没有符合条件的事项。" : write ? "还没有事项。把下面的拖上来。" : "还没有事项。切换后可以从下面拖进来。"}
          here={s.id}
          {...at}
          action={
            <SprintButtons sprint={s} data={data} running={running} />
          }
        />
      ))}
      <Block title="待办" issues={fit(data.backlog.issues)} empty="没有符合条件的事项。" here="" {...at} />
      <Block key={filter.state === "done" ? "open" : "folded"} title="完成，未推送" issues={fit(data.backlog.not_pushed)} empty="没有。" folded={filter.state !== "done"} here="" {...at} write={false} />
      {moving && <MoveIssue {...moving} close={() => setMoving(null)} />}
    </main>
  );
}

export function BacklogPage() {
  const filter = route.useSearch();
  const go = route.useNavigate();
  return <Loaded query={useBacklog()}>{(data) => <BacklogView data={data} filter={filter} set={(search) => go({ search, replace: true })} />}</Loaded>;
}
