import type { Load, Station } from "./api/charts-new";
import { useLoad } from "./api/client";
import { Rows } from "./chart";
import { age, IdLink, Loaded, when } from "./ui";

/** What the place of waiting is called in a sentence. */
const place = (s: Station) => (s.id.startsWith("review:") ? `${s.label}的评审` : s.label);
/** A review which nobody began for so long is told (DESIGN.md, 6.2). */
const HOUR = 3600;

function Body({ l }: { l: Load }) {
  const now = l.head.read_at;
  const worst = l.stations[0];
  const work = l.roles.reduce((n, r) => n + r.at_work.length, 0);
  const queue = l.roles.flatMap((r) => r.review.map((t) => ({ ...t, role: r.label }))).sort((a, b) => (a.since ?? now) - (b.since ?? now));
  const late = queue.filter((t) => t.since != null && now - t.since > HOUR).length;
  return (
    <main className="page">
      <div className="crumb">报表</div>
      <div className="title">
        <h1>负荷与瓶颈</h1>
        <span className="muted">截至 {when(now)}</span>
      </div>
      <p className="says">
        {worst && worst.hours > 0 ? `瓶颈是${place(worst)}：最近 24 小时里，事项在那里一共等了 ${Math.round(worst.hours)} 小时，现在还有 ${worst.now} 个在等。` : "最近 24 小时没有事项在等。"}
      </p>
      <p>
        现在 {work} 个任务有成员在做；{queue.length} 个等评审人，其中 {late} 个等了 1 小时以上。
      </p>
      <section className="panel padded" aria-label="在哪里等">
        <h2>最近 24 小时在哪里等，合计小时</h2>
        <Rows label="等待的小时" rows={l.stations.map((s) => ({ id: s.id, name: place(s), value: s.hours, note: `现在 ${s.now} 个` }))} show={(n) => `${Math.round(n)}h`} />
        <p className="muted">几个事项同时等，各算各的。评审从交出算到有结论，包括评审人在看的时间。等派工没有记录，不在里面。</p>
      </section>
      <section className="panel" aria-label="按角色">
        <h2>按角色</h2>
        <table className="list">
          <thead>
            <tr>
              <th>角色</th>
              <th>正在做</th>
              <th className="num">等人做</th>
              <th className="num">其中高优先级</th>
              <th className="num">等评审</th>
              <th className="num">最久等了</th>
            </tr>
          </thead>
          <tbody>
            {l.roles.map((r) => (
              <tr key={r.id}>
                <td className="nowrap">{r.label}</td>
                <td>
                  {r.at_work.map((t) => (
                    <span key={t.id} className="task-ref" title={t.title}>
                      <IdLink id={t.id} /> {t.kind}
                    </span>
                  ))}
                </td>
                <td className="num">{r.write || ""}</td>
                <td className="num">{r.write_high || ""}</td>
                <td className="num">{r.review.length || ""}</td>
                <td className="num">{r.review[0]?.since != null && age(r.review[0].since, now)}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </section>
      <section className="panel" aria-label="等评审人">
        <h2>
          等评审人 <span className="muted">{queue.length}</span>
        </h2>
        {queue.length ? (
          <table className="list">
            <tbody>
              {queue.map((t) => (
                <tr key={t.id}>
                  <td className={t.since != null && now - t.since > HOUR ? "nowrap returned" : "nowrap"}>{t.since != null ? age(t.since, now) : "不知道多久"}</td>
                  <td>
                    <IdLink id={t.id} /> {t.kind} {t.title}
                  </td>
                  <td className="nowrap">{t.role}</td>
                </tr>
              ))}
            </tbody>
          </table>
        ) : (
          <p className="none">没有任务在等评审人。</p>
        )}
      </section>
      <div className="muted notes">
        <p>「等人做」是轮到了、没有受阻、现在也没有成员在做的任务，没开始的事项也算。</p>
        <p>谁在做，看成员最近半小时有没有动静。</p>
      </div>
    </main>
  );
}

export const LoadPage = () => <Loaded query={useLoad()}>{(l) => <Body l={l} />}</Loaded>;
