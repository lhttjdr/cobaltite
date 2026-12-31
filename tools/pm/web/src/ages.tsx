import { SegmentedControl } from "@mantine/core";
import { useState } from "react";
import type { Ages, Waiting } from "./api/charts";
import { useAges } from "./api/client";
import { Rows } from "./chart";
import { age, IdLink, Loaded, when } from "./ui";

const DAY = 86400;
const GROUPS = [
  { id: "1", name: "不到 1 天", to: 1 },
  { id: "2", name: "1 到 2 天", to: 2 },
  { id: "3", name: "2 到 3 天", to: 3 },
  { id: "7", name: "3 到 7 天", to: 7 },
  { id: "8", name: "7 天以上", to: Number.POSITIVE_INFINITY },
];
const VIEWS = [
  { value: "work", label: "在做" },
  { value: "blocked", label: "受阻" },
  { value: "ready", label: "等推送" },
  { value: "todo", label: "待办" },
];
const isOf = (i: Waiting, view: string) => (view === "work" ? i.state === "doing" || i.state === "review" : i.state === view);
const SHOWN = 30;
const long = (hours: number) => (hours < 48 ? `${Math.round(hours)} 小时` : `${Number((hours / 24).toFixed(1))} 天`);

function Body({ a }: { a: Ages }) {
  const [view, setView] = useState("work");
  const [all, setAll] = useState(false);
  const now = a.head.read_at;
  const old = (i: Waiting) => a.took != null && now - i.since > a.took.most * 3600;
  const work = a.items.filter((i) => isOf(i, "work"));
  const late = work.filter(old);
  const blocked = a.items.filter((i) => i.state === "blocked");
  const oldest = blocked.length ? Math.min(...blocked.map((i) => i.since)) : null;
  const list = a.items.filter((i) => isOf(i, view)).sort((x, y) => x.since - y.since);
  const days = (i: Waiting) => (now - i.since) / DAY;
  return (
    <main className="page">
      <div className="crumb">报表</div>
      <div className="title">
        <h1>停留过久</h1>
        <span className="muted">截至 {when(now)}</span>
      </div>
      <p className="says">
        {a.took ? `在做的 ${work.length} 个事项里，${late.length ? `${late.length} 个做得太久` : "没有做得太久的"}` : `在做的事项有 ${work.length} 个`}；受阻 {blocked.length} 个
        {oldest != null && `，最久的 ${age(oldest, now)}${blocked.some((i) => i.at_least && i.since === oldest) ? "以上" : ""}`}。
      </p>
      {a.took && (
        <p>
          超过 {long(a.took.most)}算太久：最近 7 天做完的 {a.took.count} 个事项，85% 从开始到推送没有超过它，一半在 {long(a.took.median)}之内。
        </p>
      )}
      <div className="tools">
        <SegmentedControl
          size="xs"
          value={view}
          onChange={(v) => {
            setView(v);
            setAll(false);
          }}
          aria-label="看哪些"
          data={VIEWS.map((v) => ({ ...v, label: `${v.label} ${a.items.filter((i) => isOf(i, v.value)).length}` }))}
        />
      </div>
      <section className="panel padded" aria-label="停留多久">
        <h2>{view === "work" ? "开始以来多久" : "在这个状态多久"}</h2>
        <Rows label="停留的时间" show={String} rows={GROUPS.map((g, n) => ({ id: g.id, name: g.name, value: list.filter((i) => days(i) < g.to && days(i) >= (GROUPS[n - 1]?.to ?? 0)).length }))} />
      </section>
      <section className="panel" aria-label="事项">
        <h2>最久的在前</h2>
        {list.length ? (
          <table className="list">
            <thead>
              <tr>
                <th>停留</th>
                <th>事项</th>
                <th>{view === "blocked" ? "原因" : view === "work" ? "现在的任务" : "优先级"}</th>
              </tr>
            </thead>
            <tbody>
              {(all ? list : list.slice(0, SHOWN)).map((i) => (
                <tr key={i.id}>
                  <td className="nowrap" title={`${when(i.since)} 起`}>
                    {age(i.since, now)}
                    {i.at_least && "以上"}
                    {view === "work" && old(i) && <span className="returned"> 太久</span>}
                  </td>
                  <td>
                    <IdLink id={i.id} /> {i.title}
                  </td>
                  <td>
                    {view === "blocked" ? (
                      (i.reason ?? "没有写原因")
                    ) : view === "work" ? (
                      i.task ? (
                        <>
                          <IdLink id={i.task.id}>{i.task.kind}</IdLink> {i.task.state === "review" ? "评审中" : "进行中"}
                          {i.task.since != null && ` ${age(i.task.since, now)}`}
                          {i.task.state === "doing" && !i.task.held && <span className="muted">，现在没有成员在做</span>}
                        </>
                      ) : (
                        <span className="muted">等下一个任务开始</span>
                      )
                    ) : (
                      i.high && "高"
                    )}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        ) : (
          <p className="none">没有。</p>
        )}
        {list.length > SHOWN && (
          <button type="button" className="more pad" onClick={() => setAll(!all)}>
            {all ? "收起" : `显示全部 ${list.length} 个`}
          </button>
        )}
      </section>
      <div className="muted notes">
        <p>数据从 {when(a.begin)} 开始，更早就在的写「以上」。状态来自台账的提交历史，准到一小时左右。</p>
        <p>台账还没写成进行中、但任务已经有记录的，也算在做。</p>
      </div>
    </main>
  );
}

export const AgesPage = () => <Loaded query={useAges()}>{(a) => <Body a={a} />}</Loaded>;
