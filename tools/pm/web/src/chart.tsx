import { type ReactNode, useLayoutEffect, useRef, useState } from "react";
import { when } from "./ui";

export type Series = { name: string; color: 1 | 2 | 3 | 4 | 5; values: (number | null)[] };
/** A line which is no data: a limit, an ideal, where the present speed leads. */
export type Guide = { name: string; from: [number, number]; to: [number, number] };

const LEFT = 48;
const RIGHT = 92;
const TOP = 12;
const BOTTOM = 24;

/** 0, 50, 100 …: at most six clean steps. */
export function ticksOf(top: number) {
  const raw = Math.max(top, 1) / 5;
  const ten = 10 ** Math.floor(Math.log10(raw));
  const step = Math.max(1, [1, 2, 5, 10].map((n) => n * ten).find((n) => n >= raw)!);
  return Array.from({ length: Math.ceil(Math.max(top, 1) / step) + 1 }, (_, n) => n * step);
}

/** Midnights, not more than eight; every sixth hour when it is no more than two days. */
export function daysOf(from: number, to: number) {
  const hours = to - from <= 2 * 86400 ? 6 : 24 * Math.ceil((to - from) / 86400 / 8);
  const d = new Date(from * 1000);
  d.setHours(0, 0, 0, 0);
  const all: { at: number; label: string }[] = [];
  for (; d.getTime() / 1000 <= to; d.setHours(d.getHours() + hours)) {
    const at = d.getTime() / 1000;
    if (at >= from) all.push({ at, label: when(at).endsWith("00:00") ? when(at).slice(0, 5) : when(at).slice(6) });
  }
  return all;
}

export function useWidth() {
  const box = useRef<HTMLDivElement>(null);
  const [width, setWidth] = useState(900);
  useLayoutEffect(() => {
    const at = box.current;
    if (!at) return;
    const look = () => at.clientWidth && setWidth(at.clientWidth);
    look();
    const watch = new ResizeObserver(look);
    watch.observe(at);
    return () => watch.disconnect();
  }, []);
  return { box, width };
}

export const Legend = ({ of, guides = [], filled }: { of: { name: string; color: number }[]; guides?: string[]; filled?: boolean }) => (
  <div className="legend">
    {of.map((s) => (
      <span key={s.name}>
        <i className={`${filled ? "area" : "stroke"} c${s.color}`} />
        {s.name}
      </span>
    ))}
    {guides.map((g) => (
      <span key={g}>
        <i className="guide" />
        {g}
      </span>
    ))}
  </div>
);

/** Lines, or with `stacked` areas one upon the other, over the time. The pointer or the arrow keys read all values of a moment. */
export function TimeChart({ label, times, series, guides = [], show, to, stacked, height = 300 }: { label: string; times: number[]; series: Series[]; guides?: Guide[]; show: (n: number) => string; to?: number; stacked?: boolean; height?: number }) {
  const { box, width } = useWidth();
  const [seen, setSeen] = useState<number | null>(null);
  const first = times[0] ?? 0;
  const last = Math.max(to ?? 0, times.at(-1) ?? 1, first + 1);
  const base = series.map((_, k) => times.map((_, n) => (stacked ? series.slice(0, k).reduce((sum, s) => sum + (s.values[n] ?? 0), 0) : 0)));
  const high = Math.max(...series.flatMap((s, k) => s.values.map((v, n) => (v ?? 0) + base[k]![n]!)), ...guides.flatMap((g) => [g.from[1], g.to[1]]), 1);
  const ticks = ticksOf(high);
  const x = (at: number) => LEFT + ((at - first) / (last - first)) * (width - LEFT - RIGHT);
  const y = (v: number) => height - BOTTOM - (v / ticks.at(-1)!) * (height - TOP - BOTTOM);
  const line = (k: number, floor = false) =>
    times
      .map((t, n) => [t, floor ? base[k]![n]! : series[k]!.values[n] == null ? null : series[k]!.values[n]! + base[k]![n]!] as const)
      .filter((p): p is readonly [number, number] => p[1] != null)
      .map(([t, v]) => `${x(t).toFixed(1)} ${y(v).toFixed(1)}`);
  const end = (k: number) => {
    const n = series[k]!.values.findLastIndex((v) => v != null);
    return n < 0 ? null : { at: times[n]!, value: series[k]!.values[n]!, top: series[k]!.values[n]! + base[k]![n]! };
  };
  // Names at the ends stand where they do not meet; the legend and the reading have all of them.
  const ends = series.flatMap((s, k) => (end(k) ? [{ s, ...end(k)!, mid: stacked ? y(end(k)!.top - end(k)!.value / 2) : y(end(k)!.top) }] : [])).sort((a, b) => a.mid - b.mid);
  const shown = ends.filter((e, n) => ends.slice(0, n).every((o) => Math.abs(o.mid - e.mid) >= 15) && (!stacked || e.value > 0));
  const move = (by: number) => setSeen((s) => Math.min(times.length - 1, Math.max(0, (s ?? (by > 0 ? -1 : times.length)) + by)));
  return (
    <div
      ref={box}
      className="chart"
      // biome-ignore lint/a11y/noNoninteractiveTabindex: the arrow keys read it
      tabIndex={0}
      onKeyDown={(e) => {
        if (e.key === "ArrowLeft") move(-1);
        else if (e.key === "ArrowRight") move(1);
        else if (e.key === "Escape") setSeen(null);
      }}
      onBlur={() => setSeen(null)}
      onPointerLeave={() => setSeen(null)}
      onPointerMove={(e) => {
        const at = first + ((e.clientX - e.currentTarget.getBoundingClientRect().left - LEFT) / (width - LEFT - RIGHT)) * (last - first);
        setSeen(times.reduce((best, t, n) => (Math.abs(t - at) < Math.abs(times[best]! - at) ? n : best), 0));
      }}
    >
      <svg width={width} height={height} role="img" aria-label={label}>
        {ticks.map((t) => (
          <g key={t}>
            <path className="grid" d={`M${LEFT} ${y(t)}H${width - RIGHT}`} />
            <text className="axis-text" x={LEFT - 8} y={y(t) + 4} textAnchor="end">
              {t.toLocaleString("en")}
            </text>
          </g>
        ))}
        {daysOf(first, last).map((d) => (
          <text key={d.at} className="axis-text" x={x(d.at)} y={height - 6} textAnchor="middle">
            {d.label}
          </text>
        ))}
        {stacked && series.map((s, k) => <path key={s.name} className={`area c${s.color}`} d={`M${line(k).join("L")}L${line(k, true).reverse().join("L")}Z`} />)}
        {guides.map((g) => (
          <path key={g.name} className="guide" d={`M${x(g.from[0])} ${y(g.from[1])}L${x(g.to[0])} ${y(g.to[1])}`} />
        ))}
        {!stacked && series.map((s, k) => (line(k).length ? <path key={s.name} className={`line-of c${s.color}`} d={`M${line(k).join("L")}`} /> : null))}
        {!stacked && ends.map((e) => <circle key={e.s.name} className={`dot c${e.s.color}`} cx={x(e.at)} cy={y(e.top)} r={4} />)}
        {shown.map((e) => (
          <text key={e.s.name} className="end-text" x={x(e.at) + 9} y={e.mid + (guides.length && !stacked ? -7 : 4)}>
            {e.s.name} {show(e.value)}
          </text>
        ))}
        {seen != null && <path className="cross" d={`M${x(times[seen]!)} ${TOP}V${height - BOTTOM}`} />}
      </svg>
      {seen != null && (
        <div className="reading" role="status" style={x(times[seen]!) > width / 2 ? { right: width - x(times[seen]!) + 10 } : { left: x(times[seen]!) + 10 }}>
          <span className="muted">{when(times[seen]!)}</span>
          {(stacked ? [...series].reverse() : series).map((s) => (
            <span key={s.name}>
              <i className={`stroke c${s.color}`} />
              <b>{s.values[seen] == null ? "没有记录" : show(s.values[seen]!)}</b> {s.name}
            </span>
          ))}
        </div>
      )}
    </div>
  );
}

/** The same numbers as a table. */
export const Numbers = ({ heads, rows }: { heads: string[]; rows: ReactNode[][] }) => (
  <details className="numbers">
    <summary>数据表</summary>
    <table className="list">
      <thead>
        <tr>
          {heads.map((h, n) => (
            <th key={h} className={n ? "num" : undefined}>
              {h}
            </th>
          ))}
        </tr>
      </thead>
      <tbody>
        {rows.map((r, n) => (
          <tr key={n}>
            {r.map((c, k) => (
              <td key={k} className={k ? "num" : "nowrap"}>
                {c}
              </td>
            ))}
          </tr>
        ))}
      </tbody>
    </table>
  </details>
);
