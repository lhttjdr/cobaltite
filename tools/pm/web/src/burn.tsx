import { SegmentedControl } from "@mantine/core";
import { useState } from "react";
import type { Burn, BurnPoint, Sums } from "./api/charts";
import { useBurn } from "./api/client";
import { type Guide, Legend, Numbers, TimeChart } from "./chart";
import { Loaded, when } from "./ui";

export type Unit = "count" | "hours";
export type Who = "all" | "high";
const DAY = 86400;

export const amount = (unit: Unit) => (n: number) => (unit === "count" ? Math.round(n).toLocaleString("en") : `${n < 100 ? Number(n.toFixed(1)) : Math.round(n)}h`);
export const dayOf = (at: number) => when(at).slice(0, 5);

/** The newest point which is not younger than so many days; the first one when the data begins later. */
export const before = (points: BurnPoint[], days: number) => points.findLast((p) => p.at <= points.at(-1)!.at - days * DAY) ?? points[0]!;

export function change(points: BurnPoint[], days: number, who: Who, unit: Unit) {
  const [a, b] = [before(points, days), points.at(-1)!];
  const of = (k: keyof Sums) => b[who][unit][k] - a[who][unit][k];
  return { added: of("added"), done: of("done"), dropped: of("dropped"), left: of("left"), days: (b.at - a.at) / DAY || 1 };
}

/** The last point of each day, with what happened on it. */
export function byDay(points: BurnPoint[], who: Who, unit: Unit) {
  const last = new Map<string, BurnPoint>();
  for (const p of points) last.set(dayOf(p.at), p);
  let from = points[0]!;
  return [...last].map(([day, p]) => {
    const d = (k: keyof Sums) => p[who][unit][k] - from[who][unit][k];
    const row = { day, at: p.at, added: d("added"), done: d("done"), dropped: d("dropped"), left: p[who][unit].left };
    from = p;
    return row;
  });
}

function Whole({ b }: { b: Burn }) {
  const [unit, setUnit] = useState<Unit>("count");
  const [who, setWho] = useState<Who>("all");
  const [range, setRange] = useState("7");
  const show = amount(unit);
  const last = b.points.at(-1)!;
  const left = last[who][unit].left;
  const first = range === "all" ? b.points[0]! : before(b.points, Number(range));
  const points = b.points.filter((p) => p.at >= first.at);
  const day = change(b.points, 1, who, unit);
  const speed = change(b.points, 3, who, unit);
  const [done, net] = [speed.done / speed.days, speed.left / speed.days];
  const what = who === "high" ? "高优先级的待办" : "待办";
  const trend = Math.abs(day.left) < (unit === "count" ? 1 : 0.5) ? "没有变化" : day.left > 0 ? "在增加" : "在减少";
  const ends = done > 0 ? last.at + (left / done) * DAY : null;
  // Not more than half as much of the future as of the past; the date stands in the words.
  const room = last.at + Math.max(DAY, (last.at - first.at) / 2);
  const guides: Guide[] = [];
  if (ends && left > 0) {
    const to = Math.min(ends, room);
    guides.push({ name: "按现在的完成速度，不再新增", from: [last.at, left], to: [to, left - (done * (to - last.at)) / DAY] });
  }
  const without = b.without_estimate[who];
  return (
    <>
      <p className="says">
        {what}
        {trend}：最近 24 小时新增 {show(day.added)}，完成 {show(day.done)}
        {day.dropped > 0 && `，不做 ${show(day.dropped)}`}，还剩 {show(left)}。
      </p>
      <p>
        最近 3 天每天完成 {show(done)}。
        {ends ? (
          <>
            不再新增的话，<b>{dayOf(ends)}</b> 做完；
          </>
        ) : (
          "照这样做不完；"
        )}
        {net < 0 ? `照现在的增减，${dayOf(last.at + (left / -net) * DAY)} 做完。` : `但每天也在新增 ${show(speed.added / speed.days)}，照现在的增减做不完。`}
      </p>
      <div className="tools">
        <SegmentedControl size="xs" value={range} onChange={setRange} aria-label="时间" data={[{ value: "3", label: "3 天" }, { value: "7", label: "7 天" }, { value: "all", label: "全部" }]} />
        <SegmentedControl size="xs" value={unit} onChange={(v) => setUnit(v as Unit)} aria-label="单位" data={[{ value: "count", label: "事项" }, { value: "hours", label: "工时" }]} />
        <SegmentedControl size="xs" value={who} onChange={(v) => setWho(v as Who)} aria-label="范围" data={[{ value: "all", label: "全部" }, { value: "high", label: "高优先级" }]} />
      </div>
      <section className="panel padded" aria-label="整体">
        <Legend of={[{ name: "剩余", color: 1 }, { name: `${dayOf(first.at)} 起新增`, color: 2 }]} guides={guides.map((g) => g.name)} />
        <TimeChart
          label={`${what}剩余和新增`}
          times={points.map((p) => p.at)}
          to={guides[0]?.to[0]}
          series={[
            { name: "剩余", color: 1, values: points.map((p) => p[who][unit].left) },
            { name: "新增", color: 2, values: points.map((p) => p[who][unit].added - first[who][unit].added) },
          ]}
          guides={guides}
          show={show}
        />
        <Numbers
          heads={["日期", "剩余", "新增", "完成", "不做"]}
          rows={byDay(b.points, who, unit)
            .reverse()
            .map((d) => [d.day, show(d.left), show(d.added), show(d.done), show(d.dropped)])}
        />
      </section>
      <div className="muted notes">
        <p>
          数据从 {when(b.points[0]!.at)} 开始，来自台账的提交历史，每小时一个点。等推送的也算剩余。
        </p>
        {unit === "hours" && <p>工时是估算减去已做的部分；改估算算新增。{without > 0 && `有 ${without} 个事项没有估算，不在里面。`}</p>}
      </div>
    </>
  );
}

function OfSprint({ s, now }: { s: Burn["sprint"]; now: number }) {
  const [unit, setUnit] = useState<Unit>("hours");
  const name = `Sprint ${s.id.slice(5)}`;
  const points = s.points;
  const start = points[0]?.[unit];
  return (
    <section className="panel padded" aria-label={name}>
      <h2>{name}</h2>
      {now < s.begin ? (
        <p className="none">{when(s.begin)} 开始，那时起才有数据。</p>
      ) : s.issues == null ? (
        <p className="none">台账没有写这个 Sprint 有哪些事项，画不出来。切换到新系统后才有。</p>
      ) : !points.length || !s.issues ? (
        <p className="none">这个 Sprint 还没有事项。</p>
      ) : (
        <>
          <div className="tools">
            <SegmentedControl size="xs" value={unit} onChange={(v) => setUnit(v as Unit)} aria-label="Sprint 的单位" data={[{ value: "hours", label: "工时" }, { value: "count", label: "事项" }]} />
            <Legend of={[{ name: "实际剩余", color: 1 }]} guides={["理想"]} />
          </div>
          <TimeChart label={`${name} 的燃尽图`} times={points.map((p) => p.at)} to={s.end} series={[{ name: "剩余", color: 1, values: points.map((p) => p[unit]) }]} guides={[{ name: "理想", from: [s.begin, start!], to: [s.end, 0] }]} show={amount(unit)} height={260} />
          <Numbers heads={["时间", "剩余事项", "剩余工时"]} rows={[...points].reverse().map((p) => [when(p.at), p.count, amount("hours")(p.hours)])} />
        </>
      )}
    </section>
  );
}

export const BurnPage = () => (
  <Loaded query={useBurn()}>
    {(b) => (
      <main className="page">
        <div className="crumb">报表</div>
        <div className="title">
          <h1>燃尽图</h1>
          <span className="muted">截至 {when(b.head.read_at)}</span>
        </div>
        {b.points.length > 1 ? <Whole b={b} /> : <p>还没有数据。</p>}
        <OfSprint s={b.sprint} now={b.head.read_at} />
      </main>
    )}
  </Loaded>
);
