import { Badge, Button, Group, Menu, Select, Tooltip } from "@mantine/core";
import { getRouteApi, Link } from "@tanstack/react-router";
import { type CSSProperties, type ReactNode, useState } from "react";
import { canWrite, versionOf } from "./api/change";
import { type User, useBoard } from "./api/client";
import { useTeam } from "./api/people";
import type { Board, Column, Card as Lane, TaskRow } from "./api/types";
import { DropDialog, FlagDialog } from "./change";
import { Drag, Drop } from "./drag";
import { RoleBadge, nameAndRole } from "./role-badge";
import { EndSprint } from "./sprint";
import { age, Blocked, choices, Delivery, Epic, hours, IdLink, Loaded, Person, personOf, PRIORITIES, READ_ONLY, ReadOnly, when } from "./ui";

const route = getRouteApi("/board");
export type BoardFilter = { person?: string; epic?: string; kind?: string; priority?: string };

const over = (t: TaskRow) => t.category === "done" || t.category === "out";
/** A filter value as the list of members names it: a member by id or name gives his name, else the word as it is. */
export function nameOfPerson(p: string, team: User[] | undefined) {
  const u = team?.find((x) => x.kind === "agent" && (x.id === p || x.name === p));
  return u ? u.name : p;
}
const memberOf = (p: string, team: User[] | undefined) => team?.find((x) => x.kind === "agent" && (x.id === p || x.name === p));
const fits = (t: TaskRow, i: Lane, f: BoardFilter, team: User[] | undefined) =>
  (!f.person || (personOf(t) != null && nameOfPerson(personOf(t)!, team) === nameOfPerson(f.person, team))) && (!f.epic || i.epic?.id === f.epic) && (!f.kind || t.kind.id === f.kind) && (!f.priority || i.priority === f.priority);

type Dropped = { task: string; column: Column };

function TaskCard({ task, issue, now, drag }: { task: TaskRow; issue: Lane; now: number; drag: boolean }) {
  const flag = over(task) ? null : task.flag;
  const working = task.category === "doing" || task.category === "review";
  const [flagging, setFlagging] = useState(false);
  return (
    <Drag kind="task" id={task.id} on={drag} className={flag ? "card flagged" : "card"}>
      <Link to="/task/$id" params={{ id: task.id }} className="what" draggable={false}>
        <b>{task.kind.label}</b>
        {issue.title}
      </Link>
      {!over(task) && (
        <Menu position="bottom-end">
          <Menu.Target>
            <button type="button" className="dots" aria-label={`${task.id} 的菜单`}>
              ⋯
            </button>
          </Menu.Target>
          <Menu.Dropdown>
            <Menu.Item disabled={!drag} onClick={() => setFlagging(true)}>
              {flag ? "解除受阻" : "标记受阻"}
            </Menu.Item>
            {!drag && <Menu.Label>{READ_ONLY}</Menu.Label>}
          </Menu.Dropdown>
        </Menu>
      )}
      {flagging && <FlagDialog item={task.id} flag={flag} close={() => setFlagging(false)} />}
      {flag && <Blocked flag={flag} short={flag.of_issue} />}
      <span className="foot">
        <span>{task.id}</span>
        {task.estimate_h != null && <span>{hours(task.estimate_h)}</span>}
        {task.returned > 0 && !over(task) && <span className="returned">退回 {task.returned} 次</span>}
        {working && task.since != null && (
          <Tooltip label={`从 ${when(task.since)} 起`}>
            <span>{age(task.since, now)}</span>
          </Tooltip>
        )}
        <Person task={task} />
      </span>
    </Drag>
  );
}

function LaneRow({ issue, tasks, columns, open, toggle, now, drop }: { issue: Lane; tasks: TaskRow[]; columns: Column[]; open: boolean; toggle: () => void; now: number; drop: ((d: Dropped) => void) | null }) {
  return (
    <section className="lane" aria-label={issue.issue}>
      <div className="head">
        <button type="button" className="fold" aria-expanded={open} aria-label={`${open ? "折叠" : "展开"} ${issue.issue}`} onClick={toggle} />
        <IdLink id={issue.issue} />
        <span className="name" title={issue.title}>{issue.title}</span>
        {issue.epic && <Epic epic={issue.epic} />}
        <span className="count">
          {issue.delivery && <Delivery id={issue.delivery} />}
          {issue.not_pushed && "未推送"}
          {issue.estimate_h != null && (
            <Tooltip label="整个事项的估算">
              <Badge variant="light" color="gray" tt="none">{hours(issue.estimate_h)}</Badge>
            </Tooltip>
          )}
          完成 {issue.tasks.filter(over).length} / {issue.tasks.length}
        </span>
      </div>
      {issue.flag && !issue.tasks.every(over) && (
        <p className="reason">
          <Blocked flag={issue.flag} />
        </p>
      )}
      {open && (
        <div className="cells">
          {columns.map((c) => (
            <Drop
              key={c.column}
              kind="task"
              takes={(id) => tasks.some((t) => t.id === id && !c.states.includes(t.state))}
              drop={(id) => drop?.({ task: id, column: c })}
              className="cell"
              role="group"
              aria-label={c.label}
            >
              {tasks.filter((t) => c.states.includes(t.state)).map((t) => <TaskCard key={t.id} task={t} issue={issue} now={now} drag={drop != null} />)}
            </Drop>
          ))}
        </div>
      )}
    </section>
  );
}

type Shown = { issue: Lane; tasks: TaskRow[] };

/** Issues which are done, all in one line until it is opened. */
function Finished({ title, lanes, show }: { title: string; lanes: Shown[]; show: (l: Shown) => ReactNode }) {
  const [open, setOpen] = useState(false);
  if (!lanes.length) return null;
  return (
    <section className="finished">
      <div className="head">
        <button type="button" className="fold" aria-expanded={open} aria-label={`${open ? "折叠" : "展开"} ${title}`} onClick={() => setOpen(!open)} />
        <h2>{title}</h2>
        <span className="muted">{lanes.length} 个事项</span>
      </div>
      {open && lanes.map(show)}
    </section>
  );
}

/** At work or in review first, then what could go on, then what is blocked, and what is finished last. */
export function rank(i: Lane) {
  if (i.tasks.every(over)) return 3;
  if (i.tasks.some((t) => t.holder?.alive)) return 0;
  if (i.flag || i.tasks.some((t) => t.flag)) return 2;
  return i.tasks.some((t) => t.category === "review") ? 0 : 1;
}

export function BoardView({ data, filter, set }: { data: Board; filter: BoardFilter; set: (f: BoardFilter) => void }) {
  // What the user folded or opened himself; else a lane is open while something of it is left to do.
  const [open, setOpen] = useState<Record<string, boolean>>({});
  const isOpen = (i: Lane) => open[i.issue] ?? !i.tasks.every(over);
  const [dropped, setDropped] = useState<Dropped | null>(null);
  const { data: team } = useTeam();
  const all = data.cards.flatMap((i) => i.tasks);
  const lanes = data.cards.map((issue) => ({ issue, tasks: issue.tasks.filter((t) => fits(t, issue, filter, team)) })).filter((l) => l.tasks.length).sort((a, b) => rank(a.issue) - rank(b.issue));
  const visible = lanes.flatMap((l) => l.tasks);
  const anyOpen = lanes.some((l) => isOpen(l.issue));
  const person = filter.person != null ? nameOfPerson(filter.person, team) : null;
  const people = [...new Set([...all.map(personOf), filter.person].filter((p): p is string => p != null).map((p) => nameOfPerson(p, team)))]
    .map((p) => {
      const u = memberOf(p, team);
      return { value: p, label: u ? nameAndRole(u.name, u.roleLabel, u.role) : p };
    })
    .sort((a, b) => a.label.localeCompare(b.label, "zh"));
  const { scope } = data;
  const lane = ({ issue, tasks }: Shown) => (
    <LaneRow
      key={issue.issue}
      issue={issue}
      tasks={tasks}
      columns={data.columns}
      now={data.head.read_at}
      drop={canWrite(data.head) ? setDropped : null}
      open={isOpen(issue)}
      toggle={() => setOpen({ ...open, [issue.issue]: !isOpen(issue) })}
    />
  );
  return (
    <main className="page" style={{ "--n": data.columns.length } as CSSProperties}>
      <div className="title">
        <h1>{scope.sprint ? `Sprint ${scope.sprint}` : "Sprint 看板"}</h1>
        {scope.from != null && scope.to != null && (
          <span className="muted">
            {when(scope.from)} 到 {when(scope.to)}
          </span>
        )}
        <ReadOnly head={data.head} />
        {scope.sprint && <EndSprint head={data.head} sprint={scope.sprint} version={versionOf(scope)} />}
      </div>
      {scope.goal && <p>目标：{scope.goal}</p>}
      {!scope.sprint && (
        <p className="muted">
          没有进行中的 Sprint。这里是在做的 {data.cards.filter((i) => i.category !== "done").length} 个事项和最近完成的 {data.cards.filter((i) => i.category === "done").length} 个，还没开始的 {scope.waiting} 个在<Link to="/backlog">待办清单</Link>。
        </p>
      )}
      <Group gap="xs" mb="sm">
        <Select
          size="xs"
          aria-label="成员"
          placeholder="所有成员"
          clearable
          searchable
          data={people}
          value={person}
          onChange={(v) => set({ ...filter, person: v ?? undefined })}
          renderOption={({ option }) => {
            const u = memberOf(option.value, team);
            return u ? (
              <>
                {u.name} <span className="muted">·</span> <RoleBadge id={u.role!} label={u.roleLabel ?? undefined} />
              </>
            ) : (
              option.label
            );
          }}
        />
        <Select size="xs" aria-label="大目标" placeholder="所有大目标" clearable data={choices(data.cards.map((i) => i.epic))} value={filter.epic ?? null} onChange={(v) => set({ ...filter, epic: v ?? undefined })} />
        <Select size="xs" aria-label="作业" placeholder="所有作业" clearable data={choices(all.map((t) => t.kind))} value={filter.kind ?? null} onChange={(v) => set({ ...filter, kind: v ?? undefined })} />
        <Select size="xs" aria-label="优先级" placeholder="所有优先级" clearable data={PRIORITIES} value={filter.priority ?? null} onChange={(v) => set({ ...filter, priority: v ?? undefined })} />
        <Button size="xs" variant="subtle" color="gray" ml="auto" onClick={() => setOpen(Object.fromEntries(data.cards.map((i) => [i.issue, !anyOpen])))}>
          {anyOpen ? "全部折叠" : "全部展开"}
        </Button>
      </Group>
      <div className="cells columns">
        {data.columns.map((c) => (
          <h2 key={c.column}>
            {c.label} <span>{visible.filter((t) => c.states.includes(t.state)).length}</span>
          </h2>
        ))}
      </div>
      {lanes.filter((l) => l.issue.category !== "done").map(lane)}
      <Finished title="完成，未推送" lanes={lanes.filter((l) => l.issue.category === "done" && l.issue.not_pushed)} show={lane} />
      <Finished title="最近推送的" lanes={lanes.filter((l) => l.issue.category === "done" && !l.issue.not_pushed)} show={lane} />
      {!lanes.length && <p className="muted">没有符合条件的任务。</p>}
      {dropped && <DropDialog task={dropped.task} to={dropped.column.states} column={dropped.column.label} close={() => setDropped(null)} />}
    </main>
  );
}

export function BoardPage() {
  const filter = route.useSearch();
  const go = route.useNavigate();
  return <Loaded query={useBoard()}>{(data) => <BoardView data={data} filter={filter} set={(search) => go({ search, replace: true })} />}</Loaded>;
}
