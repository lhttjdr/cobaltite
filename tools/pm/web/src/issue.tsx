import { Anchor, Button, Menu, Table, Tabs } from "@mantine/core";
import { getRouteApi } from "@tanstack/react-router";
import type { ReactNode } from "react";
import Markdown from "react-markdown";
import remarkGfm from "remark-gfm";
import { useIssue } from "./api/client";
import type { Entry, Event, Issue, IssueLink, Named, Need, Task } from "./api/types";
import { Blocked, Epic, hours, IdLink, issueOf, Loaded, Long, Person, PRIORITY, READ_ONLY, ReadOnly, State, useLabels, when, worked } from "./ui";

const VERB: Record<string, string> = { submit: "提交评审", pass: "通过", return: "退回" };
const NAMES: Record<string, string> = { Brief: "说明", Result: "结果", Log: "日志", Time: "工时记录", "Notes for others": "给别人的话", Study: "调查" };
const NEED: Record<Need, string> = {
  reason: "要写原因",
  own: "自己的任务",
  other_user: "不是自己做的",
  later: "后面任务的审查员也可以",
  free: "没有受阻",
  before_done: "前面的任务已完成",
  parts_done: "下级事项已完成",
  carried_done: "包含的事项已完成",
  checks: "检查要通过",
  summary: "要有报告",
  for: "要写等什么",
  mirror: READ_ONLY,
};
const over = (t: Task) => t.category === "done" || t.category === "out";

/** Texts of the ledger: Markdown without raw HTML. A link opens only on the web; a picture is not fetched. */
const Text = ({ children }: { children: string }) => (
  <div className="text">
    <Markdown
      remarkPlugins={[remarkGfm]}
      components={{
        a: ({ href, children }) =>
          /^https?:/.test(href ?? "") ? (
            <Anchor href={href} target="_blank" rel="noreferrer">
              {children}
            </Anchor>
          ) : (
            <code>{children}</code>
          ),
        img: ({ alt }) => <span>{alt}</span>,
      }}
    >
      {children}
    </Markdown>
  </div>
);

function History({ events }: { events: (Event & { kind?: Named })[] }) {
  if (!events.length) return <p className="muted">还没有提交或评审。</p>;
  return (
    <ol className="history">
      {[...events]
        .sort((a, b) => (b.at ?? 0) - (a.at ?? 0))
        .map((e, n) => (
          <li key={n}>
            <time>{e.at != null && when(e.at)}</time>
            <div>
              {e.kind && <b>{e.kind.label} </b>}
              {VERB[e.verb] ?? e.verb}，{e.role?.label ?? e.by}
              <Long>{e.text}</Long>
              {e.cause && <p>原因：{e.cause}</p>}
            </div>
          </li>
        ))}
    </ol>
  );
}

const Entries = ({ list }: { list: Entry[] }) => (
  <ol className="history">
    {[...list].reverse().map((e) => (
      <li key={e.number}>
        <time>{e.at != null && when(e.at)}</time>
        <div>
          {(e.of_user || e.by) && <b>{e.of_user ? "您" : e.by}</b>}
          <Text>{e.text}</Text>
        </div>
      </li>
    ))}
  </ol>
);

const Fields = ({ rows }: { rows: [string, ReactNode][] }) => (
  <dl className="fields">
    {rows
      .filter(([, v]) => v)
      .map(([k, v]) => (
        <div key={k}>
          <dt>{k}</dt>
          <dd>{v}</dd>
        </div>
      ))}
  </dl>
);

const Links = ({ list }: { list: IssueLink[] }) => (
  <ul className="links">
    {list.map((l) => (
      <li key={l.issue}>
        <IdLink id={l.issue} />
        <span className="name" title={l.title}>{l.title}</span>
        {l.planned && <span className="muted">计划</span>}
        <State id={l.state} category={l.category} />
      </li>
    ))}
  </ul>
);

export function IssueView({ data }: { data: Issue }) {
  const { type } = useLabels();
  const brief = data.sections.find((s) => s.name === "Brief");
  const rest = data.sections.filter((s) => s !== brief && s.text.trim());
  const groups = [...new Set(data.links.map((l) => l.label))].map((label) => ({ label, list: data.links.filter((l) => l.label === label) }));
  const carries = (g: { list: IssueLink[] }) => g.list[0]!.kind === "contains" && g.list[0]!.direction === "out";
  return (
    <main className="page">
      <p className="crumb">
        {type(data.type)} › {data.id}
      </p>
      <div className="title">
        <h1>{data.title}</h1>
        <ReadOnly head={data.head} />
      </div>
      {data.long_title && <p className="muted">{data.long_title}</p>}
      {data.notices.map((n) => <p key={n.code + n.text} className="stale">{n.text}</p>)}
      <div className="two">
        <div>
          {brief && (
            <section>
              <h2>说明</h2>
              <Text>{brief.text}</Text>
            </section>
          )}
          <section>
            <h2>
              任务{" "}
              {data.tasks.length > 0 && (
                <span className="muted">
                  完成 {data.tasks.filter(over).length} / {data.tasks.length}
                </span>
              )}
            </h2>
            {data.tasks.length ? (
              <Table>
                <Table.Thead>
                  <Table.Tr>
                    <Table.Th>编号</Table.Th>
                    <Table.Th>作业</Table.Th>
                    <Table.Th>状态</Table.Th>
                    <Table.Th>成员</Table.Th>
                    <Table.Th>退回</Table.Th>
                    <Table.Th className="num">实际工时</Table.Th>
                  </Table.Tr>
                </Table.Thead>
                <Table.Tbody>
                  {data.tasks.map((t) => (
                    <Table.Tr key={t.id}>
                      <Table.Td><IdLink id={t.id} /></Table.Td>
                      <Table.Td>{t.kind.label}</Table.Td>
                      <Table.Td><State id={t.state} category={t.category} /></Table.Td>
                      <Table.Td><Person task={t} /></Table.Td>
                      <Table.Td>{t.returned > 0 && `${t.returned} 次`}</Table.Td>
                      <Table.Td className="num">{worked(t.worked_h)}</Table.Td>
                    </Table.Tr>
                  ))}
                </Table.Tbody>
              </Table>
            ) : (
              <p className="muted">没有作业记录。</p>
            )}
          </section>
          {groups.filter(carries).map((g) => (
            <section key={g.label}>
              <h2>
                {g.label} <span className="muted">{g.list.length} 个事项</span>
              </h2>
              <Links list={g.list} />
            </section>
          ))}
          <section>
            <Tabs defaultValue="history" keepMounted={false}>
              <Tabs.List>
                <Tabs.Tab value="history">历史</Tabs.Tab>
                {data.comments.length > 0 && <Tabs.Tab value="comments">评论 {data.comments.length}</Tabs.Tab>}
                {data.log.length > 0 && <Tabs.Tab value="log">日志 {data.log.length}</Tabs.Tab>}
                {rest.map((s) => <Tabs.Tab key={s.name} value={`text ${s.name}`}>{NAMES[s.name] ?? s.name}</Tabs.Tab>)}
              </Tabs.List>
              <Tabs.Panel value="history" pt="sm">
                <History events={data.tasks.flatMap((t) => t.events.map((e) => ({ ...e, kind: t.kind })))} />
              </Tabs.Panel>
              <Tabs.Panel value="comments" pt="sm"><Entries list={data.comments} /></Tabs.Panel>
              <Tabs.Panel value="log" pt="sm"><Entries list={data.log} /></Tabs.Panel>
              {rest.map((s) => <Tabs.Panel key={s.name} value={`text ${s.name}`} pt="sm"><Text>{s.text}</Text></Tabs.Panel>)}
            </Tabs>
          </section>
        </div>
        <aside>
          <section className="panel">
            <h2>详情</h2>
            <Fields
              rows={[
                ["状态", <><State id={data.state} category={data.category} notPushed={data.not_pushed} />{data.flag && <Blocked flag={data.flag} />}</>],
                ["优先级", data.priority && `${PRIORITY[data.priority] ?? data.priority}${data.points != null ? `，${data.points} 分` : ""}`],
                ["大目标", data.epic && <Epic epic={data.epic} />],
                ["Sprint", data.sprint],
                ["估算", hours(data.estimate_h)],
                ["实际", worked(data.worked_h)],
                ["推送", data.pushed != null && when(data.pushed)],
                ["分支", data.branch && <code>{data.branch}</code>],
              ]}
            />
          </section>
          {groups.filter((g) => !carries(g)).map((g) => (
            <section className="panel" key={g.label}>
              <h2>{g.label}</h2>
              <Links list={g.list} />
            </section>
          ))}
        </aside>
      </div>
    </main>
  );
}

export function TaskView({ data, task }: { data: Issue; task: Task }) {
  const { state, role } = useLabels();
  const comments = data.comments.filter((c) => c.item === task.id);
  return (
    <main className="page">
      <p className="crumb">
        <IdLink id={data.id}>
          {data.id} {data.title}
        </IdLink>{" "}
        › {task.id}
      </p>
      <div className="title">
        <h1>
          {task.kind.label}：{data.title}
        </h1>
        <Menu position="bottom-end" width={300}>
          <Menu.Target>
            <Button size="xs" variant="default" aria-label={`状态：${state(task.state)}`}>
              {state(task.state)} ▾
            </Button>
          </Menu.Target>
          <Menu.Dropdown>
            {task.transitions.some((t) => t.refused === "mirror") && <Menu.Label>{READ_ONLY}</Menu.Label>}
            {task.transitions.map((t) => (
              <Menu.Item key={t.id} disabled>
                {t.label} → {state(t.to)}
                <span className="needs">
                  {t.roles.slice(0, 3).map(role).join("、")}
                  {t.roles.length > 3 && ` 等 ${t.roles.length} 种角色`}
                  {t.needs.length > 0 && `。${t.needs.map((n) => NEED[n]).join("，")}`}
                </span>
              </Menu.Item>
            ))}
            {!task.transitions.length && <Menu.Label>这个状态没有转换</Menu.Label>}
          </Menu.Dropdown>
        </Menu>
      </div>
      <div className="two">
        <div>
          {task.left_out && <p>不做：{task.left_out}</p>}
          <section>
            <h2>提交和评审</h2>
            <History events={task.events} />
          </section>
          {comments.length > 0 && (
            <section>
              <h2>评论</h2>
              <Entries list={comments} />
            </section>
          )}
        </div>
        <aside>
          <section className="panel">
            <h2>详情</h2>
            <Fields
              rows={[
                ["状态", <><State id={task.state} category={task.category} />{task.flag && !over(task) && <Blocked flag={task.flag} />}</>],
                ["从", task.since != null && task.category !== "todo" && when(task.since)],
                ["成员", (task.holder || task.handed_over_by) && <Person task={task} />],
                ["退回", task.returned > 0 && `${task.returned} 次`],
                ["估算", task.estimate_h != null ? hours(task.estimate_h) : data.estimate_h != null && `整个事项 ${hours(data.estimate_h)}`],
                ["实际", worked(task.worked_h)],
              ]}
            />
          </section>
          <section className="panel">
            <h2>同一事项</h2>
            <ul className="links">
              {data.tasks.map((t) => (
                <li key={t.id}>
                  <IdLink id={t.id} />
                  <span className="name">{t.kind.label}</span>
                  <State id={t.state} category={t.category} />
                </li>
              ))}
            </ul>
          </section>
        </aside>
      </div>
    </main>
  );
}

const issueRoute = getRouteApi("/issue/$id");
const taskRoute = getRouteApi("/task/$id");

export function IssuePage() {
  const { id } = issueRoute.useParams();
  return <Loaded query={useIssue(id)}>{(data) => <IssueView key={id} data={data} />}</Loaded>;
}

export function TaskPage() {
  const { id } = taskRoute.useParams();
  return (
    <Loaded query={useIssue(issueOf(id))}>
      {(data) => {
        const task = data.tasks.find((t) => t.id === id);
        return task ? (
          <TaskView data={data} task={task} />
        ) : (
          <main className="page">
            <p role="alert">没有任务 {id}。</p>
          </main>
        );
      }}
    </Loaded>
  );
}
