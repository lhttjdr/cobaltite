import { SegmentedControl } from "@mantine/core";
import { type ReactNode, useState } from "react";
import type { Burn, BurnPoint, Sums } from "./api/charts";
import { useBurn } from "./api/client";
import { GroupBars, type Guide, Legend, Numbers, TimeChart } from "./chart";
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
  if (left > 0 && net !== 0) {
    // With what comes and goes now: down to nothing, or up without an end.
    const to = net < 0 ? Math.min(last.at + (left / -net) * DAY, room) : room;
    guides.push({ name: "照现在的增减", from: [last.at, left], to: [to, left + (net * (to - last.at)) / DAY], fine: true });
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
        <Legend of={[{ name: "剩余", color: 1 }]} guides={guides} />
        <TimeChart
          label={`${what}还剩多少`}
          times={points.map((p) => p.at)}
          to={guides.length ? Math.max(...guides.map((g) => g.to[0])) : undefined}
          series={[{ name: "剩余", color: 1, values: points.map((p) => p[who][unit].left) }]}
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
  const show = amount(unit);
  const left = points.at(-1)?.[unit] ?? 0;
  const ideal = (start ?? 0) * Math.max(0, 1 - (now - s.begin) / (s.end - s.begin));
  const late = left - ideal;
  const even = Math.abs(late) < Math.max(0.5, (start ?? 0) / 50);
  return (
    <section className="panel padded" aria-label={name}>
      <h2>{name}</h2>
      {s.goal && <p>目标：{s.goal}</p>}
      {now < s.begin ? (
        <p className="none">{when(s.begin)} 开始，那时起才有数据。</p>
      ) : !points.length || !s.issues ? (
        <p className="none">还没有给这个 Sprint 选事项。</p>
      ) : (
        <>
          <p className="says">
            还剩 {show(left)}，按理想应该剩 {show(ideal)}：{even ? "正好" : late > 0 ? `慢了 ${show(late)}` : `快了 ${show(-late)}`}。
          </p>
          <div className="tools">
            <SegmentedControl size="xs" value={unit} onChange={(v) => setUnit(v as Unit)} aria-label="Sprint 的单位" data={[{ value: "hours", label: "工时" }, { value: "count", label: "事项" }]} />
            <Legend of={[{ name: "实际剩余", color: 1 }]} guides={[{ name: "理想" }]} />
          </div>
          <TimeChart label={`${name} 的燃尽图`} times={points.map((p) => p.at)} to={s.end} series={[{ name: "剩余", color: 1, values: points.map((p) => p[unit]) }]} guides={[{ name: "理想", from: [s.begin, start!], to: [s.end, 0] }]} show={show} height={260} />
          <Numbers heads={["时间", "剩余事项", "剩余工时"]} rows={[...points].reverse().map((p) => [when(p.at), p.count, amount("hours")(p.hours)])} />
          {s.without_estimate > 0 && <p className="muted">有 {s.without_estimate} 个事项没有估算，不在工时里。</p>}
        </>
      )}
    </section>
  );
}

const units = [{ value: "count", label: "事项" }, { value: "hours", label: "工时" }];
const whos = [{ value: "all", label: "全部" }, { value: "high", label: "高优先级" }];

/** How many new ones each finished one brings, in the last 24 hours. */
function ratio(points: BurnPoint[], who: Who, unit: Unit) {
  const { added, done } = change(points, 1, who, unit);
  const show = amount(unit);
  const one = unit === "count" ? "1 个" : "1h";
  return `完成 ${show(done)} : 新增 ${show(added)}${done > 0 ? `，每完成 ${one}新增 ${Number((added / done).toFixed(1))}${unit === "count" ? " 个" : "h"}` : ""}`;
}

/** 总量 and 完成 from the begin of the range; what lies between them is left. */
function BurnUp({ b }: { b: Burn }) {
  const [unit, setUnit] = useState<Unit>("count");
  const [who, setWho] = useState<Who>("all");
  const [range, setRange] = useState("7");
  const show = amount(unit);
  const first = range === "all" ? b.points[0]! : before(b.points, Number(range));
  const points = b.points.filter((p) => p.at >= first.at);
  const from = first[who][unit];
  const since = (p: BurnPoint, k: "added" | "done" | "dropped") => p[who][unit][k] - from[k];
  const total = (p: BurnPoint) => from.left + since(p, "added") - since(p, "dropped");
  const day = change(b.points, 1, who, unit).left;
  const left = b.points.at(-1)![who][unit].left;
  const without = b.without_estimate[who];
  return (
    <>
      <p className="says">
        {who === "high" ? "高优先级的剩余" : "剩余"}
        {Math.abs(day) < (unit === "count" ? 1 : 0.5) ? "没有变化" : day > 0 ? `在变多：最近 24 小时多了 ${show(day)}` : `在变少：最近 24 小时少了 ${show(-day)}`}，现在 {show(left)}。
      </p>
      <p>
        最近 24 小时，高优先级{ratio(b.points, "high", unit)}；全部{ratio(b.points, "all", unit)}。
      </p>
      <div className="tools">
        <SegmentedControl size="xs" value={range} onChange={setRange} aria-label="时间" data={[{ value: "3", label: "3 天" }, { value: "7", label: "7 天" }, { value: "all", label: "全部" }]} />
        <SegmentedControl size="xs" value={unit} onChange={(v) => setUnit(v as Unit)} aria-label="单位" data={units} />
        <SegmentedControl size="xs" value={who} onChange={(v) => setWho(v as Who)} aria-label="范围" data={whos} />
      </div>
      <section className="panel padded" aria-label="燃起">
        <Legend of={[{ name: "总量", color: 2 }, { name: "完成", color: 3 }]} />
        <TimeChart
          label="总量和完成"
          times={points.map((p) => p.at)}
          series={[
            { name: "总量", color: 2, values: points.map(total) },
            { name: "完成", color: 3, values: points.map((p) => since(p, "done")) },
          ]}
          gap="剩余"
          show={show}
          height={340}
        />
        <Numbers
          heads={["日期", "总量", "完成", "剩余"]}
          rows={[...new Map(points.map((p) => [dayOf(p.at), p]))].reverse().map(([d, p]) => [d, show(total(p)), show(since(p, "done")), show(p[who][unit].left)])}
        />
      </section>
      <div className="muted notes">
        <p>
          总量是 {when(first.at)} 时剩下的 {show(from.left)}，加上之后新增的，减去不做的。完成也从那时数起。两条线靠近，就是在收敛。
        </p>
        {unit === "hours" && without > 0 && <p>有 {without} 个事项没有估算，不在工时里。</p>}
      </div>
    </>
  );
}

/** What each day added and finished. */
function Daily({ b }: { b: Burn }) {
  const [unit, setUnit] = useState<Unit>("count");
  const [who, setWho] = useState<Who>("all");
  const show = amount(unit);
  const days = byDay(b.points, who, unit);
  const [today, yesterday] = [days.at(-1)!, days.at(-2)];
  const net = (d: (typeof days)[number]) => d.added - d.done - d.dropped;
  const more = (n: number) => (Math.abs(n) < 0.05 ? "没有变" : n > 0 ? `多了 ${show(n)}` : `少了 ${show(-n)}`);
  const week = days.slice(0, -1).slice(-7);
  const mean = (of: (d: (typeof days)[number]) => number) => week.reduce((n, d) => n + of(d), 0) / week.length;
  return (
    <>
      <p className="says">
        {yesterday
          ? `昨天新增 ${show(yesterday.added)}，完成 ${show(yesterday.done)}${yesterday.dropped > 0 ? `，不做 ${show(yesterday.dropped)}` : ""}：${who === "high" ? "高优先级的" : ""}待办${more(net(yesterday))}。`
          : "还没有满一天的数据。"}
      </p>
      <p>
        今天到 {when(today.at).slice(6)} 新增 {show(today.added)}，完成 {show(today.done)}。{week.length > 1 && `前 ${week.length} 天平均每天新增 ${show(mean((d) => d.added))}，完成 ${show(mean((d) => d.done))}。`}
      </p>
      <div className="tools">
        <SegmentedControl size="xs" value={unit} onChange={(v) => setUnit(v as Unit)} aria-label="单位" data={units} />
        <SegmentedControl size="xs" value={who} onChange={(v) => setWho(v as Who)} aria-label="范围" data={whos} />
      </div>
      <section className="panel padded" aria-label="每天">
        <Legend filled of={[{ name: "新增", color: 2 }, { name: "完成", color: 3 }]} />
        <GroupBars
          label="每天新增和完成"
          groups={days.map((d) => d.day)}
          series={[
            { name: "新增", color: 2, values: days.map((d) => d.added) },
            { name: "完成", color: 3, values: days.map((d) => d.done) },
          ]}
          notes={days.map((d) => `${d.dropped > 0 ? `不做 ${show(d.dropped)}，` : ""}待办${more(net(d))}`)}
          show={show}
        />
        <Numbers heads={["日期", "新增", "完成", "不做", "待办变化", "剩余"]} rows={[...days].reverse().map((d) => [d.day, show(d.added), show(d.done), show(d.dropped), `${net(d) > 0 ? "+" : ""}${show(net(d))}`, show(d.left)])} />
      </section>
      <div className="muted notes">
        <p>
          数据从 {when(b.points[0]!.at)} 开始，来自台账的提交历史。{days.length > 0 && `${days[0]!.day} 不满一天。`}
        </p>
        <p>重新打开的、改成高优先级的也算新增；改低或删掉的从新增里减去，所以可能小于 0，图上不画。{unit === "hours" && "改估算算新增，已经做的部分算完成。"}</p>
      </div>
    </>
  );
}

const STATES = [
  { id: "done", name: "完成", color: 3 },
  { id: "ready", name: "等推送", color: 4 },
  { id: "review", name: "评审中", color: 5 },
  { id: "doing", name: "进行中", color: 1 },
  { id: "todo", name: "待办", color: 2 },
] as const;

/** How many issues stood in each state: a band which grows wider is where the work piles up. */
function Flow({ b }: { b: Burn }) {
  const [who, setWho] = useState<Who>("all");
  const [range, setRange] = useState("7");
  const last = b.points.at(-1)!;
  const first = range === "all" ? b.points[0]! : before(b.points, Number(range));
  const points = b.points.filter((p) => p.at >= first.at);
  const of = (p: BurnPoint, id: (typeof STATES)[number]["id"]) => p[who].states[id] - (id === "done" ? first[who].states.done : 0);
  const open = STATES.filter((s) => s.id !== "done").map((s) => ({ ...s, now: last[who].states[s.id], grew: last[who].states[s.id] - first[who].states[s.id] }));
  const most = [...open].sort((x, y) => y.grew - x.grew)[0]!;
  const show = amount("count");
  return (
    <>
      <p className="says">
        {most.grew > 0 ? `「${most.name}」堆得最多：${dayOf(first.at)} 以来多了 ${most.grew} 个，现在 ${most.now} 个。` : `${dayOf(first.at)} 以来没有哪一段变多。`}
      </p>
      <p>现在{open.map((s) => `${s.name} ${s.now}`).reverse().join("，")}。</p>
      <div className="tools">
        <SegmentedControl size="xs" value={range} onChange={setRange} aria-label="时间" data={[{ value: "3", label: "3 天" }, { value: "7", label: "7 天" }, { value: "all", label: "全部" }]} />
        <SegmentedControl size="xs" value={who} onChange={(v) => setWho(v as Who)} aria-label="范围" data={whos} />
      </div>
      <section className="panel padded" aria-label="累积流量">
        <Legend filled of={[...STATES].reverse()} />
        <TimeChart label="各状态的事项数" stacked height={340} times={points.map((p) => p.at)} series={STATES.map((s) => ({ name: s.name, color: s.color, values: points.map((p) => of(p, s.id)) }))} show={show} />
        <Numbers heads={["日期", ...STATES.map((s) => s.name).reverse()]} rows={[...new Map(points.map((p) => [dayOf(p.at), p]))].reverse().map(([day, p]) => [day, ...STATES.map((s) => of(p, s.id)).reverse()])} />
      </section>
      <div className="muted notes">
        <p>一段变宽，就是那里在堆积。「完成」从 {dayOf(first.at)} 开始数。</p>
        <p>
          数据从 {when(b.points[0]!.at)} 开始。状态是事项的，不是任务的：台账里很少把事项写成「评审中」，任务在评审时事项多半写着「进行中」，刚开始的还写着「待办」。受阻的算在「待办」里。
        </p>
      </div>
    </>
  );
}

const Page = ({ title, children }: { title: string; children: (b: Burn) => ReactNode }) => (
  <Loaded query={useBurn()}>
    {(b) => (
      <main className="page">
        <div className="crumb">报表</div>
        <div className="title">
          <h1>{title}</h1>
          <span className="muted">截至 {when(b.head.read_at)}</span>
        </div>
        {children(b)}
      </main>
    )}
  </Loaded>
);

export const BurnPage = () => (
  <Page title="燃尽图">
    {(b) => (
      <>
        {b.points.length > 1 ? <Whole b={b} /> : <p>还没有数据。</p>}
        <OfSprint s={b.sprint} now={b.head.read_at} />
      </>
    )}
  </Page>
);
export const BurnUpPage = () => <Page title="燃起图">{(b) => (b.points.length > 1 ? <BurnUp b={b} /> : <p>还没有数据。</p>)}</Page>;
export const DailyPage = () => <Page title="新增与完成">{(b) => (b.points.length > 1 ? <Daily b={b} /> : <p>还没有数据。</p>)}</Page>;
export const FlowPage = () => <Page title="累积流量图">{(b) => (b.points.length > 1 ? <Flow b={b} /> : <p>还没有数据。</p>)}</Page>;
