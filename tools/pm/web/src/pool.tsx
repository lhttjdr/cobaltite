import { useState } from "react";
import { usePool } from "./api/client";
import type { Machine, Of, Pool, Run } from "./api/more";
import { age, IdLink, Loaded } from "./ui";

const clock = (at: number) => new Date(at * 1000).toTimeString().slice(0, 5);
const short = (id: string) => id.slice(0, 10);
const minutes = (from: number, to: number) => (to - from < 60 ? `${Math.max(0, to - from)} 秒` : age(from, to));
export const usd = (n: number) => n.toFixed(2);

const PROBLEM: Record<string, string> = {
  delivery: "要跑测试，但没有专用的机器",
  near_end: "快到期了，还有工作要用它",
  disk: "磁盘快满了，清理后还是不够",
  memory: "内存快用完了",
  idle: "空闲，也没有工作在排队",
  held_idle: "保留着，但没有在用",
  silent: "没有回应",
  stuck: "有程序一直忙，可能是死循环",
  long_wait: "有工作排队太久",
  money: "今天的钱快到上限",
  network: "所有机器都没有回应",
  reporter: "负载没有上报",
};

export function OfWork({ of }: { of: Of }) {
  const name = /^B\d+$/.test(of.id) ? `交付 ${of.id.slice(1)}` : of.id;
  return (
    <>
      {of.issue ? <IdLink id={of.issue}>{name}</IdLink> : name}
      {of.title && ` ${of.title}`}
    </>
  );
}

/** How much of a limit is used. */
export const Meter = ({ value, most, label }: { value: number; most: number; label: string }) => (
  <span className="meter" role="meter" aria-label={label} aria-valuenow={value} aria-valuemin={0} aria-valuemax={most}>
    <i className={value >= most * 0.9 ? "high" : undefined} style={{ width: `${Math.min(100, (value / most) * 100)}%` }} />
  </span>
);

/** The load of two hours; the line above is what fills the machine. */
function Load({ machine: m, from, to }: { machine: Machine; from: number; to: number }) {
  const [at, setAt] = useState<number | null>(null);
  const top = Math.max(m.most * 1.15, ...m.history.map((h) => h[1]));
  const x = (t: number) => ((t - from) / (to - from)) * 300;
  const y = (v: number) => 44 - (v / top) * 42;
  if (!m.history.length) return <span className="muted">还没有数据</span>;
  const line = m.history.map(([t, v], n) => `${n ? "L" : "M"}${x(t).toFixed(1)} ${y(v).toFixed(1)}`).join("");
  const seen = at == null ? null : m.history.reduce((a, b) => (Math.abs(b[0] - at) < Math.abs(a[0] - at) ? b : a));
  return (
    <div
      className="load"
      onPointerMove={(e) => {
        const box = e.currentTarget.getBoundingClientRect();
        setAt(from + ((e.clientX - box.left) / box.width) * (to - from));
      }}
      onPointerLeave={() => setAt(null)}
    >
      <svg viewBox="0 0 300 45" preserveAspectRatio="none" role="img" aria-label={`${short(m.id)} 最近 2 小时的负载，现在 ${m.load ?? "不知道"}`}>
        <path className="fill" d={`${line}L${x(m.history.at(-1)![0])} 44L${x(m.history[0]![0])} 44Z`} />
        <path className="limit" d={`M0 ${y(m.most)}H300`} />
        <path className="line" d={line} />
        {seen && <path className="cross" d={`M${x(seen[0])} 0V44`} />}
      </svg>
      {seen && (
        <span className="tip" style={{ left: `${Math.min(75, (x(seen[0]) / 300) * 100)}%` }}>
          {clock(seen[0])} 负载 {seen[1].toFixed(0)}
        </span>
      )}
    </div>
  );
}

const Runs = ({ runs, now }: { runs: Run[]; now: number }) =>
  runs.length ? (
    <ul className="plain">
      {runs.map((r) => (
        <li key={r.request} title={r.title ?? undefined}>
          <OfWork of={{ ...r, title: null }} /> {r.what} <span className="muted">{minutes(r.began ?? r.asked, now)}</span>
        </li>
      ))}
    </ul>
  ) : (
    <span className="muted">没有</span>
  );

function result(r: Run) {
  if (r.exit_code === 0) return "成功";
  return r.exit_code == null ? "没有记录" : `没有成功（${r.exit_code}）`;
}

function Machines({ p }: { p: Pool }) {
  const now = p.head.read_at;
  if (!p.machines.length) return <p className="none">现在没有机器在运行。</p>;
  return (
    <table className="list">
      <thead>
        <tr>
          <th>机器</th>
          <th className="wide">最近 2 小时的负载</th>
          <th className="num">处理器</th>
          <th className="num">空闲内存</th>
          <th className="num">磁盘</th>
          <th className="num">到期</th>
          <th>正在运行</th>
        </tr>
      </thead>
      <tbody>
        {p.machines.map((m) => (
          <tr key={m.id}>
            <td className="nowrap">
              <code title={m.id}>{short(m.id)}</code>
              <span className="needs">
                {m.cores} 核{m.held === "drain" ? "，不再分配" : m.held ? `，给交付 ${m.held.replace(/^b/, "")} 保留` : ""}
              </span>
              {!m.answers && <span className="returned">{m.state === "running" ? "没有回应" : "正在启动"}</span>}
            </td>
            <td>
              <Load machine={m} from={p.from} to={p.head.read_at} />
            </td>
            <td className="num">{m.processor == null ? "" : `${m.processor.toFixed(0)}%`}</td>
            <td className="num">{m.memory_free_gb == null ? "" : `${m.memory_free_gb.toFixed(0)} GB`}</td>
            <td className="num">{m.disk_percent == null ? "" : `${m.disk_percent.toFixed(0)}%`}</td>
            <td className="num">
              {clock(m.until)}
              <span className="needs">{m.until > now ? `还有 ${Math.ceil((m.until - now) / 60)} 分钟` : "已到"}</span>
            </td>
            <td>
              <Runs runs={m.runs} now={now} />
            </td>
          </tr>
        ))}
      </tbody>
    </table>
  );
}

function Body({ p }: { p: Pool }) {
  const now = p.head.read_at;
  const old = p.reported == null || now - p.reported > 180;
  return (
    <main className="page">
      <div className="crumb">报表</div>
      <div className="title">
        <h1>测试机</h1>
        <span className="muted">{p.reported == null ? "没有上报" : `${clock(p.reported)} 上报`}</span>
      </div>
      {old && <p className="stale">负载超过 3 分钟没有上报，下面不是现在的情况。</p>}
      <p className="money">
        今天 <b>{p.spent == null ? "没有记录" : usd(p.spent)}</b> / {p.limit} 美元
        {p.spent != null && <Meter value={p.spent} most={p.limit} label="今天的美元" />}
        <span className="muted">
          {p.machines.length} 台在运行，最多 {p.most} 台，每台最长 {p.hours} 小时
        </span>
      </p>
      {p.problems.length > 0 && (
        <section className="panel" aria-label="要处理的问题">
          <h2>要处理的问题</h2>
          <ul className="plain pad">
            {p.problems.map((x) => (
              <li key={x.number}>
                {/^b\d+$/.test(x.of) ? <IdLink id={x.of.toUpperCase()}>交付 {x.of.slice(1)}</IdLink> : x.of && <code>{short(x.of)}</code>} {PROBLEM[x.kind] ?? x.kind}
                <span className="muted">，{age(x.since, now)}</span>
              </li>
            ))}
          </ul>
        </section>
      )}
      <section className="panel" aria-label="机器">
        <Machines p={p} />
      </section>
      <p className="muted">虚线是满负载：核数的 3 倍。</p>
      <div className="two">
        <section className="panel list-panel">
          <h2>
            最近一小时结束的运行 <span className="muted">{p.ended > p.recent.length ? `${p.ended} 次，显示最近 ${p.recent.length} 次` : p.ended}</span>
          </h2>
          <table className="list">
            <thead>
              <tr>
                <th>结束</th>
                <th>事项</th>
                <th>做什么</th>
                <th className="num">用时</th>
                <th>结果</th>
              </tr>
            </thead>
            <tbody>
              {p.recent.map((r) => (
                <tr key={r.request}>
                  <td className="nowrap">{clock(r.ended!)}</td>
                  <td>
                    <OfWork of={r} />
                  </td>
                  <td>{r.what}</td>
                  <td className="num">{minutes(r.began!, r.ended!)}</td>
                  <td className={r.exit_code ? "nowrap returned" : "nowrap"}>{result(r)}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </section>
        <div>
          <section className="panel list-panel" aria-label="排队">
            <h2>
              排队 <span className="muted">{p.queue.length}</span>
            </h2>
            {p.queue.length ? (
              <ul className="plain pad">
                {p.queue.map((r) => (
                  <li key={r.request}>
                    <OfWork of={{ ...r, title: null }} /> {r.what} <span className="muted">等了 {minutes(r.asked, now)}</span>
                  </li>
                ))}
              </ul>
            ) : (
              <p className="none">没有工作在等机器。</p>
            )}
          </section>
          <section className="panel list-panel">
            <h2>今天用过的机器</h2>
            <table className="list">
              <thead>
                <tr>
                  <th>机器</th>
                  <th className="num">运行次数</th>
                  <th className="num">运行时间合计</th>
                </tr>
              </thead>
              <tbody>
                {p.today.map((t) => (
                  <tr key={t.machine}>
                    <td>
                      <code title={t.machine}>{short(t.machine)}</code>
                    </td>
                    <td className="num">{t.runs}</td>
                    <td className="num">{t.hours.toFixed(1)}h</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </section>
        </div>
      </div>
    </main>
  );
}

export const PoolPage = () => <Loaded query={usePool()}>{(p) => <Body p={p} />}</Loaded>;
