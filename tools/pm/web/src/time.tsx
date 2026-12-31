import { SegmentedControl } from "@mantine/core";
import { useNavigate, useSearch } from "@tanstack/react-router";
import { type ReactNode, useState } from "react";
import { useTimes } from "./api/client";
import type { Forecast, Past, Times } from "./api/more";
import { hours, IdLink, Loaded, when } from "./ui";

type Range = { from: number; to: number };
const at = (t: number, r: Range) => `${(Math.min(1, Math.max(0, (t - r.from) / (r.to - r.from))) * 100).toFixed(3)}%`;
const wide = (from: number, to: number, r: Range) => `${((Math.min(to, r.to) - Math.max(from, r.from)) / (r.to - r.from)) * 100}%`;

/** Midnights, or every sixth hour when no more than two days are shown. */
function ticks(r: Range) {
  const step = r.to - r.from <= 2 * 86400 ? 6 : 24;
  const d = new Date(r.from * 1000);
  d.setHours(0, 0, 0, 0);
  const all: number[] = [];
  for (; d.getTime() / 1000 < r.to; d.setHours(d.getHours() + step)) if (d.getTime() / 1000 >= r.from) all.push(d.getTime() / 1000);
  return all.map((t) => ({ t, label: when(t).endsWith("00:00") ? when(t).slice(0, 5) : when(t).slice(6) }));
}

function Lane({ r, now, children }: { r: Range; now: number; children?: ReactNode }) {
  return (
    <div className="track">
      {ticks(r).map(({ t }) => (
        <s key={t} style={{ left: at(t, r) }} />
      ))}
      {children}
      {now <= r.to && now >= r.from && <u style={{ left: at(now, r) }} />}
    </div>
  );
}

const Axis = ({ r, first }: { r: Range; first: string }) => (
  <div className="line axis">
    <div>{first}</div>
    <div className="track">
      {ticks(r).map(({ t, label }) => (
        <span key={t} style={{ left: at(t, r) }}>
          {label}
        </span>
      ))}
    </div>
  </div>
);

const WHAT = { work: "工作", review: "评审" };
const Key = ({ of, children }: { of: string; children: string }) => (
  <span className="key">
    <i className={`bar ${of}`} />
    {children}
  </span>
);

function Issue({ i, r, now, open, toggle }: { i: Past; r: Range; now: number; open: boolean; toggle: () => void }) {
  const end = i.at_work ? now : i.last;
  const state = i.over ? "done" : i.blocked ? "stuck" : i.at_work ? "work" : "waits";
  return (
    <section aria-label={i.id}>
      <div className="line">
        <div>
          <button type="button" className="fold" aria-expanded={open} aria-label={`展开 ${i.id}`} onClick={toggle} />
          <IdLink id={i.id} />
          <span className="name" title={i.title}>
            {i.title}
          </span>
        </div>
        <Lane r={r} now={now}>
          <i className={`bar ${state}`} title={`${when(i.begin)} 到 ${i.at_work ? "现在" : when(i.last)}`} style={{ left: at(i.begin, r), width: wide(i.begin, end, r) }} />
        </Lane>
      </div>
      {open &&
        i.tasks.map((t) => (
          <div key={t.id} className="line task">
            <div>
              <IdLink id={t.id} />
              <span>{t.kind}</span>
              {t.returns.length > 0 && <span className="muted">退回 {t.returns.length} 次</span>}
            </div>
            <Lane r={r} now={now}>
              {t.bars
                .filter((b) => (b.to ?? now) > r.from)
                .map((b) => (
                  <i key={`${b.what}${b.from}`} className={`bar ${b.what}`} title={`${WHAT[b.what]}：${when(b.from)} 到 ${b.to ? when(b.to) : "现在"}`} style={{ left: at(b.from, r), width: wide(b.from, b.to ?? now, r) }} />
                ))}
              {t.passed != null && t.passed >= r.from && (
                <em title={`完成：${when(t.passed)}`} style={{ left: at(t.passed, r) }}>
                  ✓
                </em>
              )}
            </Lane>
          </div>
        ))}
    </section>
  );
}

function Begun({ issues, now }: { issues: Past[]; now: number }) {
  const [days, setDays] = useState("3");
  const [open, setOpen] = useState<Record<string, boolean>>({});
  const r = { from: now - Number(days) * 86400, to: now + Number(days) * 1800 };
  const shown = issues.filter((i) => i.at_work || i.last > r.from);
  // The first one stands open, so that it is seen what is behind a bar.
  const isOpen = (id: string) => open[id] ?? id === shown[0]?.id;
  return (
    <>
      <div className="tools">
        <SegmentedControl size="xs" value={days} onChange={setDays} aria-label="范围" data={[{ value: "1", label: "1 天" }, { value: "3", label: "3 天" }, { value: "7", label: "7 天" }]} />
        <span className="keys">
          <Key of="work">在做</Key>
          <Key of="waits">等下一步</Key>
          <Key of="stuck">受阻</Key>
          <Key of="done">完成，未推送</Key>
          <span className="muted">展开后：</span>
          <Key of="work">工作</Key>
          <Key of="review">评审</Key>
          <span>✓ 完成</span>
        </span>
      </div>
      <div className="gantt">
        <Axis r={r} first={`事项 ${shown.length}`} />
        {shown.map((i) => (
          <Issue key={i.id} i={i} r={r} now={now} open={isOpen(i.id)} toggle={() => setOpen({ ...open, [i.id]: !isOpen(i.id) })} />
        ))}
      </div>
      <p className="muted">
        竖线是现在。横条从第一条记录画到最后一条；没有记录的工作时间，展开后是空的。
        {issues.length > shown.length && `另有 ${issues.length - shown.length} 个事项在这段时间里没有动。`}
      </p>
    </>
  );
}

function Coming({ f, now }: { f: Forecast; now: number }) {
  const items = f.items.filter((i) => i.hours > 0);
  const [all, setAll] = useState(false);
  const last = Math.max(...items.map((i) => i.end), 1);
  const r = { from: f.at, to: f.at + last * 3600 * 1.02 };
  const path = items.filter((i) => i.slack === 0);
  const rest = items.filter((i) => i.slack > 0);
  const lines = (list: typeof items) =>
    list.map((i) => {
      const [from, to] = [f.at + i.begin * 3600, f.at + i.end * 3600];
      return (
        <section key={i.id} className="line" aria-label={i.id}>
          <div>
            <IdLink id={i.id} />
            <span className="name" title={i.title}>
              {i.title}
            </span>
            <span className="muted hours">{hours(i.hours)}</span>
          </div>
          <Lane r={r} now={now}>
            <i className={`bar ${i.slack === 0 ? "critical" : "planned"}`} title={`${when(from)} 到 ${when(to)}${i.waits.length ? `，等 ${i.waits.join("、")}` : ""}`} style={{ left: at(from, r), width: wide(from, to, r) }} />
          </Lane>
        </section>
      );
    });
  if (!items.length) return <p>没有要预测的事项。</p>;
  return (
    <>
      <p>
        高优先级的事项还有 {items.length} 个，估计 {hours(items.reduce((n, i) => n + i.hours, 0))}。最快 <b>{when(f.at + last * 3600)}</b> 做完，由关键路径上的 {path.length} 个事项决定。
      </p>
      <p className="muted">这是最短时间：假定谁都不用等测试机和人手。用 {when(f.at)} 的估计算出。</p>
      <div className="tools">
        <span className="keys">
          <Key of="critical">关键路径：晚了，整体就晚</Key>
          <Key of="planned">其他</Key>
        </span>
      </div>
      <div className="gantt">
        <Axis r={r} first="关键路径" />
        {lines(path)}
        <div className="line axis">
          <div>其他 {rest.length}</div>
          <div />
        </div>
        {lines(all ? rest : rest.slice(0, 20))}
      </div>
      {rest.length > 20 && (
        <button type="button" className="more" onClick={() => setAll(!all)}>
          {all ? "收起" : `显示全部 ${rest.length} 个`}
        </button>
      )}
    </>
  );
}

function Body({ t }: { t: Times }) {
  const view = useSearch({ from: "/time" }).view === "next" ? "next" : "past";
  const go = useNavigate();
  return (
    <main className="page">
      <div className="title">
        <h1>时间线</h1>
        <SegmentedControl size="xs" value={view} onChange={(v) => go({ to: "/time", search: { view: v === "next" ? v : undefined }, replace: true })} aria-label="看什么" data={[{ value: "past", label: "已经开始的" }, { value: "next", label: "预测" }]} />
      </div>
      {view === "past" ? <Begun issues={t.issues} now={t.head.read_at} /> : t.forecast ? <Coming f={t.forecast} now={t.head.read_at} /> : <p>还没有预测。</p>}
    </main>
  );
}

export const TimePage = () => <Loaded query={useTimes()}>{(t) => <Body t={t} />}</Loaded>;
