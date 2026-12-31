import { useNavigate, useSearch } from "@tanstack/react-router";
import { useState } from "react";
import { useCost } from "./api/client";
import type { Cost } from "./api/more";
import { Meter, OfWork, usd } from "./pool";
import { Loaded, when } from "./ui";

export const tokens = (n: number) => (n >= 1e5 ? `${(n / 1e6).toFixed(1)}M` : n >= 1000 ? `${Math.round(n / 1000)}k` : String(n));
/** What was not done by an agent. */
const SESSIONS: Record<string, string> = { pm: "项目经理", session: "其他会话" };
const dayName = (day: string) => day.slice(5);

/** One bar for each day; a day without a record has none. A click opens the day. */
function Days({ title, days, chosen, of, show, limit, open }: { title: string; days: Cost["days"]; chosen: string; of: (d: Cost["days"][number]) => number | null; show: (n: number) => string; limit?: number; open: (day: string) => void }) {
  const [over, setOver] = useState<string | null>(null);
  const top = Math.max(limit ?? 0, ...days.map((d) => of(d) ?? 0)) * 1.08 || 1;
  const told = days.find((d) => d.day === (over ?? chosen));
  const value = told ? of(told) : null;
  return (
    <section className="panel days" aria-label={title}>
      <h2>
        {title}
        <span className="muted">
          {told && `${dayName(told.day)}：${value == null ? "没有记录" : show(value)}`}
          {limit != null && `，上限 ${limit}`}
        </span>
      </h2>
      <div className="bars" onPointerLeave={() => setOver(null)}>
        {limit != null && <i className="limit" style={{ bottom: `${(limit / top) * 100}%` }} />}
        {days.map((d) => {
          const v = of(d);
          return (
            <button key={d.day} type="button" aria-label={`${dayName(d.day)} ${v == null ? "没有记录" : show(v)}`} aria-pressed={d.day === chosen} onPointerEnter={() => setOver(d.day)} onFocus={() => setOver(d.day)} onBlur={() => setOver(null)} onClick={() => open(d.day)}>
              {v != null && <b style={{ height: `${(v / top) * 100}%` }} />}
            </button>
          );
        })}
      </div>
      <div className="ends">
        <span>{dayName(days[0]!.day)}</span>
        <span>{dayName(days.at(-1)!.day)}</span>
      </div>
    </section>
  );
}

function Body({ c }: { c: Cost }) {
  const go = useNavigate();
  const [all, setAll] = useState(false);
  const open = (day: string) => go({ to: "/cost", search: { day }, replace: true });
  const day = c.today ? "今天" : dayName(c.day);
  const money = c.days.filter((d) => d.usd != null);
  const most = Math.max(...c.items.map((i) => i.usd ?? i.hours ?? 0), 0.001);
  const shown = all ? c.items : c.items.slice(0, 25);
  return (
    <main className="page">
      <div className="crumb">报表</div>
      <div className="title">
        <h1>成本</h1>
        <span className="muted">{c.today ? `今天，截至 ${when(c.head.read_at).slice(6)}` : dayName(c.day)}</span>
      </div>
      <p className="money">
        {day}测试机 <b>{c.usd == null ? "没有记录" : usd(c.usd)}</b>
        {c.usd != null && (
          <>
            {" "}
            / {c.limit} 美元
            <Meter value={c.usd} most={c.limit} label={`${day}的美元`} />
          </>
        )}
        <span className="muted">
          AI 输出 {tokens(c.output)}，{c.agents} 个成员{c.pm && "和项目经理"}
        </span>
      </p>
      <div className="pair">
        <Days title="测试机，美元" days={money.length ? c.days.filter((d) => d.day >= money[0]!.day) : c.days.slice(-1)} chosen={c.day} of={(d) => d.usd} show={(n) => usd(n)} limit={c.limit} open={open} />
        <Days title="AI 输出，token" days={c.days} chosen={c.day} of={(d) => d.output} show={tokens} open={open} />
      </div>
      <div className="two">
        <section className="panel list-panel" aria-label="按事项">
          <h2>
            按事项 <span className="muted">占用测试机和 AI 最多的在前</span>
          </h2>
          <table className="list">
            <thead>
              <tr>
                <th>事项</th>
                <th>测试机，美元</th>
                <th className="num">运行</th>
                <th className="num">AI 输出</th>
                <th className="num">缓存读</th>
                <th className="num">工具调用</th>
              </tr>
            </thead>
            <tbody>
              {shown.map((i) => (
                <tr key={i.id}>
                  <td>{SESSIONS[i.id] ?? (i.id ? <OfWork of={i} /> : <span className="muted">没有写事项的成员</span>)}</td>
                  <td className="nowrap">
                    {i.hours != null && (
                      <span className="share">
                        <i style={{ width: `${((i.usd ?? i.hours) / most) * 90}px` }} />
                        {i.usd == null ? "没有记录" : usd(i.usd)}
                      </span>
                    )}
                  </td>
                  <td className="num">{i.hours == null ? "" : `${i.hours.toFixed(1)}h`}</td>
                  <td className="num">{i.output == null ? "" : tokens(i.output)}</td>
                  <td className="num">{i.cache_read == null ? "" : tokens(i.cache_read)}</td>
                  <td className="num">{i.tool_uses ?? ""}</td>
                </tr>
              ))}
            </tbody>
          </table>
          {c.items.length > 25 && (
            <button type="button" className="more pad" onClick={() => setAll(!all)}>
              {all ? "收起" : `显示全部 ${c.items.length} 个`}
            </button>
          )}
        </section>
        <div>
          <section className="panel" aria-label="合计">
            <dl className="fields wide-names">
              {[
                ["测试机运行", c.hours == null ? "没有记录" : `${c.hours}h`],
                ["AI 输入", tokens(c.input)],
                ["AI 输出", tokens(c.output)],
                ["缓存读", tokens(c.cache_read)],
                ["缓存写", tokens(c.cache_write)],
                ["工具调用", String(c.tool_uses)],
              ].map(([k, v]) => (
                <div key={k}>
                  <dt>{k}</dt>
                  <dd>{v}</dd>
                </div>
              ))}
            </dl>
          </section>
          <section className="panel list-panel" aria-label="按角色">
            <h2>按角色</h2>
            <table className="list">
              <thead>
                <tr>
                  <th>角色</th>
                  <th className="num">成员</th>
                  <th className="num">AI 输出</th>
                </tr>
              </thead>
              <tbody>
                {c.roles.map((r) => (
                  <tr key={r.id}>
                    <td>{r.label ?? SESSIONS[r.id] ?? (r.id === "general-purpose" ? "没有指定角色" : r.id)}</td>
                    <td className="num">{r.agents}</td>
                    <td className="num">{tokens(r.output)}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </section>
          <div className="muted notes">
            <p>每个事项的美元按运行时间分摊，不是账单。</p>
            <p>AI 只有数量，没有单价，不换算成钱。一个成员做几个事项时，数量平均分。</p>
            {c.roles.some((r) => r.id === "session") && <p>「其他会话」没有标明是谁的，其中可能有项目经理的。</p>}
            {!c.pm && <p>不含项目经理自己的用量，那里没有记录。</p>}
            {money.length > 0 && <p>测试机的美元从 {dayName(money[0]!.day)} 开始有记录。</p>}
            {c.unknown > 0 && <p>有 {c.unknown} 个数量没有记录，合计里没有它们。</p>}
          </div>
        </div>
      </div>
    </main>
  );
}

export function CostPage() {
  const { day } = useSearch({ from: "/cost" });
  return <Loaded query={useCost(day)}>{(c) => <Body c={c} />}</Loaded>;
}
