import { SegmentedControl } from "@mantine/core";
import { useState } from "react";
import type { Estimated, Estimates } from "./api/charts-new";
import { useEstimates } from "./api/client";
import { Rows } from "./chart";
import { hours, IdLink, Loaded, when } from "./ui";

const DAY = 86400;
const factor = (i: Estimated) => i.worked / i.estimate;
const percent = (n: number) => `${Math.round(n * 100)}%`;
/** With fewer the middle says nothing. */
const ENOUGH = 5;

export function median(of: number[]) {
  const s = [...of].sort((a, b) => a - b);
  const half = Math.floor(s.length / 2);
  return s.length % 2 ? s[half]! : (s[half - 1]! + s[half]!) / 2;
}

const BANDS = [
  { id: "a", name: "不到四分之一", to: 0.25 },
  { id: "b", name: "四分之一到一半", to: 0.5 },
  { id: "c", name: "一半到 80%", to: 0.8 },
  { id: "d", name: "80% 到 125%", to: 1.25 },
  { id: "e", name: "125% 到两倍", to: 2 },
  { id: "f", name: "两倍以上", to: Number.POSITIVE_INFINITY },
];
const SIZES = ["XS", "S", "M", "L", "XL"];

function groups(items: Estimated[], of: (i: Estimated) => string | null) {
  const by = new Map<string, number[]>();
  for (const i of items) {
    const key = of(i);
    if (key) by.set(key, [...(by.get(key) ?? []), factor(i)]);
  }
  return [...by].filter(([, v]) => v.length >= ENOUGH).map(([name, v]) => ({ id: name, name, value: median(v), note: `${v.length} 个` }));
}

function Body({ e }: { e: Estimates }) {
  const [range, setRange] = useState("7");
  const items = range === "all" ? e.items : e.items.filter((i) => i.over > e.head.read_at - Number(range) * DAY);
  const middle = items.length ? median(items.map(factor)) : null;
  const near = items.filter((i) => factor(i) >= 0.8 && factor(i) < 1.25).length;
  const roles = groups(items, (i) => i.role?.label ?? null).sort((a, b) => b.value - a.value);
  const sizes = groups(items, (i) => i.size).sort((a, b) => SIZES.indexOf(a.id) - SIZES.indexOf(b.id));
  const most = Math.max(1, ...roles.map((r) => r.value), ...sizes.map((r) => r.value));
  const far = [...items].sort((a, b) => b.worked - b.estimate - (a.worked - a.estimate)).filter((i) => i.worked > i.estimate).slice(0, 15);
  return (
    <main className="page">
      <div className="crumb">报表</div>
      <div className="title">
        <h1>估算准不准</h1>
        <span className="muted">截至 {when(e.head.read_at)}</span>
      </div>
      <p className="says">
        {middle == null
          ? "这段时间没有做完的事项。"
          : `${middle < 0.8 ? "估得偏多" : middle > 1.25 ? "估得偏少" : "估得差不多"}：实际用时一般是估算的 ${percent(middle)}。`}
      </p>
      {middle != null && (
        <p>
          {items.length} 个做完的事项里，{near} 个（{percent(near / items.length)}）和估算相差不到四分之一。一共估 {hours(Math.round(items.reduce((n, i) => n + i.estimate, 0)))}，实际 {hours(Math.round(items.reduce((n, i) => n + i.worked, 0)))}。
        </p>
      )}
      <div className="tools">
        <SegmentedControl size="xs" value={range} onChange={setRange} aria-label="时间" data={[{ value: "3", label: "3 天" }, { value: "7", label: "7 天" }, { value: "all", label: "全部" }]} />
      </div>
      {middle != null && (
        <>
          <div className="halves">
            <section className="panel padded" aria-label="按角色">
              <h2>按角色：实际是估算的多少</h2>
              {roles.length ? <Rows label="按角色的系数" rows={roles} show={percent} most={most} /> : <p className="none">每个角色都不到 {ENOUGH} 个，说明不了什么。</p>}
              <p className="muted">中位数。100% 就是正好；不到 {ENOUGH} 个事项的角色不列。</p>
            </section>
            <section className="panel padded" aria-label="按大小">
              <h2>按大小：实际是估算的多少</h2>
              <Rows label="按大小的系数" rows={sizes} show={percent} most={most} />
            </section>
          </div>
          <section className="panel padded" aria-label="分布">
            <h2>实际是估算的多少，各有几个事项</h2>
            <Rows label="分布" rows={BANDS.map((b, n) => ({ id: b.id, name: b.name, value: items.filter((i) => factor(i) < b.to && factor(i) >= (BANDS[n - 1]?.to ?? 0)).length }))} show={String} />
          </section>
          <section className="panel" aria-label="超出最多的">
            <h2>超出估算最多的</h2>
            {far.length ? (
              <table className="list">
                <thead>
                  <tr>
                    <th>事项</th>
                    <th>角色</th>
                    <th className="num">估算</th>
                    <th className="num">实际</th>
                    <th className="num">做完</th>
                  </tr>
                </thead>
                <tbody>
                  {far.map((i) => (
                    <tr key={i.id}>
                      <td>
                        {i.title ? <IdLink id={i.id} /> : i.id} {i.title}
                      </td>
                      <td className="nowrap">{i.role?.label}</td>
                      <td className="num">{hours(i.estimate)}</td>
                      <td className="num">{hours(i.worked)}</td>
                      <td className="num">{when(i.over).slice(0, 5)}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            ) : (
              <p className="none">没有超出的。</p>
            )}
          </section>
        </>
      )}
      <div className="muted notes">
        <p>
          做完的 {e.finished} 个事项里，{e.without_hours} 个没有写实际用时，{e.without_estimate} 个没有估算，都不在里面。
        </p>
        <p>
          实际用时是成员自己记的工作时间，有的把等测试机也算进去了。估算是最后一次写的数。做完的时间从 {when(e.begin).slice(0, 5)} 开始有记录，更早的算在那一天。
        </p>
      </div>
    </main>
  );
}

export const EstimatesPage = () => <Loaded query={useEstimates()}>{(e) => <Body e={e} />}</Loaded>;
