import { SegmentedControl } from "@mantine/core";
import { Link } from "@tanstack/react-router";
import { useState } from "react";
import type { Path, Step } from "./api/charts-new";
import { usePath } from "./api/client";
import { hours, IdLink, Loaded, when } from "./ui";

const WIDE = 196;
const HIGH = 46;
const DX = 236;
const DY = 58;
const EDGE = 12;

/** A row for each way through the issues, the longest one first, so that a chain stands in one line. */
export function rowsOf(items: Step[]) {
  const by = new Map(items.map((i) => [i.id, i]));
  const next = new Map<string, Step[]>();
  for (const i of items) for (const d of [...i.waits, ...i.after]) if (by.has(d)) next.set(d, [...(next.get(d) ?? []), i]);
  const tails = new Map<string, number>();
  const tail = (i: Step): number => {
    const known = tails.get(i.id);
    if (known != null) return known;
    const own = i.left + Math.max(0, ...(next.get(i.id) ?? []).map(tail));
    tails.set(i.id, own);
    return own;
  };
  const longest = (a: Step, b: Step) => tail(b) - tail(a) || a.id.localeCompare(b.id);
  const row = new Map<string, number>();
  let used = 0;
  const go = (i: Step, at: number) => {
    row.set(i.id, at);
    let first = true;
    for (const k of [...(next.get(i.id) ?? [])].sort(longest)) {
      if (row.has(k.id)) continue;
      if (!first) used += 1;
      go(k, first ? at : used);
      first = false;
    }
  };
  for (const i of items.filter((i) => ![...i.waits, ...i.after].some((d) => by.has(d))).sort(longest)) {
    go(i, used);
    used += 1;
  }
  return { row, rows: used };
}

function Net({ items }: { items: Step[] }) {
  const { row, rows } = rowsOf(items);
  const by = new Map(items.map((i) => [i.id, i]));
  const x = (i: Step) => EDGE + i.level * DX;
  const y = (i: Step) => EDGE + (row.get(i.id) ?? 0) * DY;
  const [wide, high] = [EDGE * 2 + Math.max(0, ...items.map((i) => i.level)) * DX + WIDE, EDGE * 2 + rows * DY];
  const ways = items.flatMap((i) => [...i.waits.map((d) => ({ d, soft: false })), ...i.after.map((d) => ({ d, soft: true }))].flatMap(({ d, soft }) => (by.has(d) ? [{ from: by.get(d)!, to: i, soft }] : [])));
  return (
    // biome-ignore lint/a11y/noNoninteractiveTabindex: it scrolls
    <div className="net" role="group" aria-label="先后关系图" tabIndex={0}>
      <div style={{ width: wide, height: high }}>
        <svg width={wide} height={high} aria-hidden="true">
          <defs>
            {["way", "hot"].map((c) => (
              <marker key={c} id={`net-${c}`} viewBox="0 0 8 8" refX="7" refY="4" markerUnits="userSpaceOnUse" markerWidth="9" markerHeight="9" orient="auto">
                <path className={c} d="M0 0L8 4L0 8z" />
              </marker>
            ))}
          </defs>
          {[...ways].sort((a, b) => Number(a.to.critical) - Number(b.to.critical)).map((w) => {
            const hot = w.from.critical && w.to.critical && Math.abs(w.from.end - w.to.begin) < 0.005;
            const [x1, y1, x2, y2] = [x(w.from) + WIDE, y(w.from) + HIGH / 2, x(w.to) - 2, y(w.to) + HIGH / 2];
            return <path key={`${w.from.id}${w.to.id}`} className={`arrow ${hot ? "hot" : ""} ${w.soft ? "soft" : ""}`} markerEnd={`url(#net-${hot ? "hot" : "way"})`} d={`M${x1} ${y1}C${x1 + 30} ${y1} ${x2 - 30} ${y2} ${x2} ${y2}`} />;
          })}
        </svg>
        {items.map((i) => (
          <Link key={i.id} to="/issue/$id" params={{ id: i.id }} className={`node ${i.critical ? "hot" : ""} ${i.blocked ? "stuck" : i.state}`} style={{ left: x(i), top: y(i), width: WIDE, height: HIGH }} title={`${i.id} ${i.title}，剩 ${hours(i.left)}，余量 ${hours(i.slack)}`}>
            <span>
              <b>{i.id}</b> {i.left > 0 ? hours(i.left) : ""}
            </span>
            <span className="name">{i.title}</span>
          </Link>
        ))}
      </div>
    </div>
  );
}

function List({ items }: { items: Step[] }) {
  return (
    <table className="list">
      <thead>
        <tr>
          <th>事项</th>
          <th className="num">剩余</th>
          <th className="num">最早开始</th>
          <th className="num">最早完成</th>
          <th className="num">余量</th>
          <th>等待</th>
        </tr>
      </thead>
      <tbody>
        {items.map((i) => (
          <tr key={i.id}>
            <td>
              <IdLink id={i.id} /> {i.title}
              {i.blocked && <span className="returned"> 受阻</span>}
            </td>
            <td className="num">{i.without_estimate ? "没有估算" : hours(i.left)}</td>
            <td className="num">{hours(i.begin)}</td>
            <td className="num">{hours(i.end)}</td>
            <td className="num">{i.critical ? <b>0h</b> : hours(i.slack)}</td>
            <td>
              {i.waits.map((d) => (
                <span key={d} className="task-ref">
                  <IdLink id={d} />
                </span>
              ))}
              {i.after.map((d) => (
                <span key={d} className="task-ref">
                  <IdLink id={d} />
                  <span className="muted">（排队）</span>
                </span>
              ))}
            </td>
          </tr>
        ))}
      </tbody>
    </table>
  );
}

function Body({ p }: { p: Path }) {
  const [view, setView] = useState("net");
  const now = p.head.read_at;
  const critical = p.items.filter((i) => i.critical && i.left > 0).sort((a, b) => a.begin - b.begin);
  const inNet = new Set(p.items.flatMap((i) => (i.waits.length || i.after.length ? [i.id, ...i.waits, ...i.after] : [])));
  const linked = p.items.filter((i) => inNet.has(i.id));
  const alone = p.items.filter((i) => !inNet.has(i.id));
  // One of which nothing is left still holds up the others until its review has passed.
  const first = p.items.filter((i) => i.critical).sort((a, b) => a.begin - b.begin || a.level - b.level)[0];
  const unknown = p.items.filter((i) => i.without_estimate).length;
  return (
    <main className="page">
      <div className="crumb">报表</div>
      <div className="title">
        <h1>关键路径</h1>
        <span className="muted">截至 {when(now)}</span>
      </div>
      {p.circle.length > 0 ? (
        <p className="says">这几个事项互相等待，算不出先后：{p.circle.join(" → ")}。先去掉其中一个等待。</p>
      ) : !first || p.hours == null ? (
        <p>没有未完成的高优先级事项。</p>
      ) : (
        <>
          <p className="says">
            高优先级的事项最快还要 {hours(p.hours)}，由 {critical.length} 个事项决定；现在该盯着 {first.id}：{first.title}{first.state === "ready" ? "（等推送）" : first.left === 0 && !first.without_estimate && "（活已干完，还没有通过）"}。
          </p>
          <p>
            一共 {p.items.length} 个，剩 {hours(p.left)}；{linked.length} 个有先后，{alone.length} 个互不相干。这是最短时间：假定谁都不用等测试机和人手。
          </p>
          <div className="tools">
            <SegmentedControl size="xs" value={view} onChange={setView} aria-label="看什么" data={[{ value: "net", label: "图" }, { value: "list", label: "表" }]} />
            {view === "net" && (
              <span className="keys">
                <span className="key">
                  <i className="hot-key" />
                  关键路径：晚了，整体就晚
                </span>
                <span>实线：要先做完</span>
                <span>虚线：改同样的文件，排队</span>
              </span>
            )}
          </div>
          {view === "net" ? (
            <section className="panel" aria-label="先后关系">
              {linked.length ? <Net items={linked} /> : <p className="none">没有互相等待的事项。</p>}
            </section>
          ) : (
            <section className="panel" aria-label="先后关系">
              <h2>有先后的</h2>
              <List items={linked} />
            </section>
          )}
          <section className="panel" aria-label="互不相干的">
            <h2>
              互不相干的 <span className="muted">{alone.length}，随时可以做</span>
            </h2>
            <List items={alone} />
          </section>
          <div className="muted notes">
            <p>包括高优先级的事项，和它们等待的事项。工时是估算减去已做的部分；做完等评审的算 0。</p>
            {unknown > 0 && <p>有 {unknown} 个没有估算，按 0 算，所以实际更久。</p>}
          </div>
        </>
      )}
    </main>
  );
}

export const PathPage = () => <Loaded query={usePath()}>{(p) => <Body p={p} />}</Loaded>;
