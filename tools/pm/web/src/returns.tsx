import { useState } from "react";
import type { KindVerdicts, Returns } from "./api/charts";
import { useReturns } from "./api/client";
import { GroupBars, Numbers, Rows } from "./chart";
import { IdLink, Loaded, when } from "./ui";

type Verdicts = Pick<KindVerdicts, "reviewed" | "first" | "returned">;
const share = (v: Verdicts) => (v.reviewed ? (v.first / v.reviewed) * 100 : 0);
const percent = (n: number) => `${Math.round(n)}%`;
const SHOWN = 15;

function Body({ r }: { r: Returns }) {
  const [kind, setKind] = useState<string | null>(null);
  const [cause, setCause] = useState<string | null>(null);
  const [all, setAll] = useState(false);
  const whole = r.kinds.reduce((a, k) => ({ reviewed: a.reviewed + k.reviewed, first: a.first + k.first, returned: a.returned + k.returned }), { reviewed: 0, first: 0, returned: 0 });
  const known = r.kinds.filter((k) => k.reviewed >= 5);
  const worst = [...known].sort((a, b) => share(a) - share(b))[0];
  const most = [...r.kinds].sort((a, b) => b.returned - a.returned)[0];
  const of = r.items.filter((i) => !kind || i.kind === kind);
  const causes = r.causes.map((c) => ({ ...c, count: of.filter((i) => i.causes.includes(c.id)).length })).sort((a, b) => b.count - a.count);
  const unnamed = of.filter((i) => !i.causes.length).length;
  const list = of.filter((i) => !cause || i.causes.includes(cause));
  const label = (id: string) => r.kinds.find((k) => k.id === id)?.label ?? id;
  const toggle = (now: string | null, set: (v: string | null) => void) => (id: string) => {
    set(now === id ? null : id);
    setAll(false);
  };
  return (
    <main className="page">
      <div className="crumb">报表</div>
      <div className="title">
        <h1>退回分析</h1>
        <span className="muted">截至 {when(r.head.read_at)}</span>
      </div>
      {!whole.reviewed || !r.begin ? (
        <p>还没有评审记录。</p>
      ) : (
        <>
          <p className="says">
            第一次评审就通过的占 {percent(share(whole))}
            {worst && `，${worst.label}最低，是 ${percent(share(worst))}`}。
          </p>
          <p>
            {when(r.begin).slice(0, 5)} 以来退回 {whole.returned} 次{most && most.returned > 0 && `，其中${most.label} ${most.returned} 次`}。
          </p>
          <div className="halves">
            <section className="panel padded" aria-label="按作业">
              <h2>第一次就通过，按作业</h2>
              <Rows label="第一次就通过的比例" most={100} show={percent} rows={r.kinds.map((k) => ({ id: k.id, name: k.label, value: share(k), note: `${k.first} / ${k.reviewed}，退回 ${k.returned} 次` }))} pick={toggle(kind, setKind)} chosen={kind} />
              <p className="muted">点一行，右边和下面只看它。</p>
            </section>
            <section className="panel padded" aria-label="按原因">
              <h2>退回意见提到什么{kind && `：${label(kind)}`}</h2>
              <Rows label="退回意见提到的问题" color={2} show={String} rows={causes.map((c) => ({ id: c.id, name: c.label, value: c.count }))} pick={toggle(cause, setCause)} chosen={cause} />
              <p className="muted">
                按意见里的词归类，不是评审人填的原因。一次退回可以提到几个；{unnamed} 次归不进去。
              </p>
            </section>
          </div>
          <section className="panel padded" aria-label="每天">
            <h2>每天第一次就通过的比例</h2>
            <GroupBars label="每天第一次就通过的比例" height={200} groups={r.days.map((d) => d.day.slice(5))} series={[{ name: "第一次就通过", color: 1, values: r.days.map(share) }]} notes={r.days.map((d) => `${d.first} / ${d.reviewed}，退回 ${d.returned} 次`)} show={percent} />
            <Numbers heads={["日期", "第一次评审", "通过", "比例", "退回次数"]} rows={[...r.days].reverse().map((d) => [d.day.slice(5), d.reviewed, d.first, percent(share(d)), d.returned])} />
          </section>
          <section className="panel" aria-label="退回的意见">
            <h2>
              退回的意见 <span className="muted">{[kind && label(kind), cause && r.causes.find((c) => c.id === cause)?.label, `${list.length} 次`].filter(Boolean).join("，")}</span>
            </h2>
            <table className="list">
              <tbody>
                {(all ? list : list.slice(0, SHOWN)).map((i) => (
                  <tr key={`${i.issue}${i.kind}${i.at}`}>
                    <td className="nowrap muted">{when(i.at)}</td>
                    <td className="nowrap">
                      {i.title ? <IdLink id={i.task ?? i.issue} /> : i.issue} {label(i.kind)}
                    </td>
                    <td className="opinion">
                      {i.title && <b>{i.title}</b>}
                      <span lang="en">{i.text}</span>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
            {list.length > SHOWN && (
              <button type="button" className="more pad" onClick={() => setAll(!all)}>
                {all ? "收起" : `显示全部 ${list.length} 次`}
              </button>
            )}
          </section>
          <p className="muted">评审记录从 {when(r.begin)} 开始。意见是评审人的原文，太长的截短了。</p>
        </>
      )}
    </main>
  );
}

export const ReturnsPage = () => <Loaded query={useReturns()}>{(r) => <Body r={r} />}</Loaded>;
