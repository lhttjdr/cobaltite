import { Link } from "@tanstack/react-router";
import type { ReactNode } from "react";
import { useBacklog, useCost, usePool, useWholeBoard } from "./api/client";
import type { Backlog, Card, IssueRow, TaskRow } from "./api/types";
import { tokens } from "./cost";
import { Names } from "./links";
import { Meter, usd } from "./pool";
import { age, IdLink, Loaded, Person, State, when } from "./ui";

const Box = ({ title, count, more, children }: { title: string; count?: number; more?: ReactNode; children: ReactNode }) => (
  <section className="panel list-panel" aria-label={title}>
    <h2 className="split">
      <span>
        {title} {count != null && <span className="muted">{count}</span>}
      </span>
      {more}
    </h2>
    {children}
  </section>
);

const Tasks = ({ list, now, none }: { list: { t: TaskRow; i: Card }[]; now: number; none: string }) =>
  list.length ? (
    <ul className="tasks">
      {list.map(({ t, i }) => (
        <li key={t.id}>
          <IdLink id={t.id} />
          <span className="name" title={i.title}>
            <b>{t.kind.label}</b> {i.title}
          </span>
          <Person task={t} />
          <span className="muted">{t.since != null && age(t.since, now)}</span>
        </li>
      ))}
    </ul>
  ) : (
    <p className="none">{none}</p>
  );

/** What waits for the user: the flag of the issue or of one of its tasks says so, or the reason of the PM begins with it. */
export const flagForUser = (i: IssueRow) =>
  [i.flag, ...i.tasks.map((t) => t.flag)].find((f) => f && (f.for.some((w) => w.user === "human") || f.reason?.startsWith("等您")));
/** Of all open issues: those of a Sprint are not in the list below it. */
export const waitsForUser = (b: Backlog) => [...b.sprints.flatMap((s) => s.issues), ...b.backlog.issues].flatMap((i) => {
  const flag = i.category === "done" || i.category === "out" ? undefined : flagForUser(i);
  return flag ? [{ i, flag }] : [];
});

function Waiting() {
  const { data, error } = useBacklog();
  const list = data ? waitsForUser(data) : [];
  return (
    <Box title="等您处理" count={data && list.length}>
      {!data ? (
        <p className="none">{error ? error.message : "正在读取"}</p>
      ) : list.length ? (
        <ul className="tasks asks">
          {list.map(({ i, flag }) => (
            <li key={i.id}>
              <IdLink id={i.id} />
              <span>
                <b><Names>{flag.reason ?? "没有写原因"}</Names></b>
                <span className="needs">{i.title}</span>
              </span>
              <span className="muted">{flag.since != null && age(flag.since, data.head.read_at)}</span>
            </li>
          ))}
        </ul>
      ) : (
        <p className="none">现在没有事情等您。</p>
      )}
    </Box>
  );
}

function Today() {
  const pool = usePool().data;
  const cost = useCost().data;
  return (
    <Box title="今天的成本" more={<Link to="/cost">明细</Link>}>
      <div className="inside">
        <p className="money">
          测试机 <b>{!pool ? "…" : pool.spent == null ? "没有记录" : usd(pool.spent)}</b>
          {pool && ` / ${pool.limit} 美元`}
          {pool?.spent != null && <Meter value={pool.spent} most={pool.limit} label="今天的美元" />}
        </p>
        <p className="muted">{cost ? `AI 输出 ${tokens(cost.output)}，${cost.agents} 个成员` : "正在计算 AI 用量"}</p>
        {pool && (
          <p className="muted">
            <Link to="/pool">测试机</Link>：{pool.machines.length} 台在运行，{pool.machines.reduce((n, m) => n + m.runs.length, 0)} 个运行，排队 {pool.queue.length}
          </p>
        )}
      </div>
    </Box>
  );
}

/** Those under way, and of the pushed ones the last. */
export function deliveriesOf(cards: Card[]) {
  const all = cards.filter((c) => c.type === "delivery");
  const pushed = all.filter((c) => c.category === "done" && !c.not_pushed).map((card) => ({ card, at: Math.max(0, ...card.tasks.map((t) => t.since ?? 0)) }));
  return { open: all.filter((c) => c.category !== "out" && (c.category !== "done" || c.not_pushed)), last: pushed.sort((a, b) => b.at - a.at)[0] };
}

function Delivery({ card }: { card: Card }) {
  const now = card.tasks.find((t) => t.category !== "done" && t.category !== "out");
  const done = card.tasks.filter((t) => t.category === "done").length;
  return (
    <li>
      <IdLink id={card.issue}>{card.title}</IdLink>
      <span>
        {now ? now.kind.label : "都完成了"}
        <span className="needs">
          完成 {done} / {card.tasks.length}
        </span>
      </span>
      {now && <State id={now.state} category={now.category} />}
    </li>
  );
}

export function HomePage() {
  return (
    <Loaded query={useWholeBoard()}>
      {(b) => {
        const all = b.cards.flatMap((i) => i.tasks.map((t) => ({ t, i })));
        const newest = (l: typeof all) => l.sort((x, y) => (y.t.since ?? 0) - (x.t.since ?? 0));
        const work = newest(all.filter(({ t }) => t.category === "doing" && t.holder));
        const idle = all.filter(({ t, i }) => i.type !== "delivery" && t.category === "doing" && !t.holder).length;
        const review = newest(all.filter(({ t }) => t.category === "review"));
        const { open: deliveries, last } = deliveriesOf(b.cards);
        const board = <Link to="/board">打开看板</Link>;
        return (
          <main className="page">
            <div className="title">
              <h1>首页</h1>
            </div>
            <div className="two home">
              <div>
                <Waiting />
                <Box title="正在做" count={work.length} more={board}>
                  <Tasks list={work} now={b.head.read_at} none="现在没有成员在工作。" />
                  {idle > 0 && <p className="muted inside">另有 {idle} 个任务在「进行中」，但现在没有成员在做。</p>}
                </Box>
                <Box title="正在评审" count={review.length} more={board}>
                  <Tasks list={review} now={b.head.read_at} none="没有。" />
                </Box>
              </div>
              <div>
                <Box title="交付" count={deliveries.length}>
                  {deliveries.length ? (
                    <ul className="tasks asks">
                      {deliveries.map((d) => (
                        <Delivery key={d.id} card={d} />
                      ))}
                    </ul>
                  ) : (
                    <p className="none">没有正在准备的交付。</p>
                  )}
                  {last && (
                    <p className="muted inside">
                      最近推送的：<IdLink id={last.card.issue}>{last.card.title}</IdLink>
                      {last.at > 0 && `，${when(last.at)}`}
                    </p>
                  )}
                </Box>
                <Today />
                <Box title="任务" more={<Link to="/backlog">待办清单</Link>}>
                  <div className="inside counts">
                    {b.columns.map((c) => (
                      <span key={c.column}>
                        <b>{all.filter(({ t }) => c.states.includes(t.state)).length}</b>
                        {c.label}
                      </span>
                    ))}
                  </div>
                  <p className="muted inside">
                    已经开始的 {b.cards.length} 个事项里的任务，还有 {b.scope.waiting} 个事项没有开始。
                  </p>
                </Box>
              </div>
            </div>
          </main>
        );
      }}
    </Loaded>
  );
}
