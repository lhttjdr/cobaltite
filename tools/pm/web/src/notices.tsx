import type { SurfaceNotice, SurfaceNoticeState } from "./api/types";
import { when } from "./ui";

const STATE: Record<SurfaceNoticeState, string> = { pending: "待评审", accepted: "已公告", superseded: "已取代" };
const FRONT: Record<string, string> = {
  run: "运行",
  compiled: "编译",
  java: "Java",
  check: "检查",
  lint: "静态检查",
  graph: "图分析",
  format: "格式化",
};

const join = (list: string[]) => (list.length ? list.join("、") : "无");
const label = (n: SurfaceNotice) => n.surface || n.files[0] || n.codes[0] || n.task;
const commit = (n: SurfaceNotice) => (n.commits[0] ? n.commits[0].slice(0, 10) : "无提交");

/** The line of one notice, as DESIGN.md 9.3 has it; `withTask` on the 相关公告 lists. */
export function noticeLine(n: SurfaceNotice, withTask = false) {
  const fronts = join(n.fronts.map((f) => FRONT[f] ?? f));
  const dialects = join(n.dialects.map((d) => (d === "all" ? "全部" : d)));
  const at = n.accepted ?? n.submitted;
  const task = withTask ? ` ${n.task}` : "";
  return `#${n.number}${task} ${STATE[n.state]} · ${label(n)} · ${fronts} · ${dialects} · ${commit(n)} · ${n.user.name} · ${when(at)}`;
}

/** 公共面公告 or 相关公告: one opened line each; a second line with files, codes, consumers and the block as written. */
export function Notices({ heading, notices, withTask = false }: { heading: string; notices: SurfaceNotice[]; withTask?: boolean }) {
  if (!notices.length) return null;
  return (
    <section className="notices-block">
      <h2>{heading}</h2>
      <ul className="notices">
        {notices.map((n) => (
          <li key={n.number} className={`notice ${n.state}`}>
            <details>
              <summary>{noticeLine(n, withTask)}</summary>
              <p className="muted">
                文件 {join(n.files)} · 代码 {join(n.codes)} · 消费者 {join(n.consumers)}
              </p>
              <p>
                <code>{n.text}</code>
              </p>
            </details>
          </li>
        ))}
      </ul>
    </section>
  );
}

/** On a task page: the accepted notices of the other tasks of its issue and of other issues matching its claims, newest by number, at most 20. */
export function relevantForTask(surface: SurfaceNotice[], relevant: SurfaceNotice[], taskId: string) {
  const seen = new Set<number>();
  const all: SurfaceNotice[] = [];
  for (const n of [...surface.filter((x) => x.task !== taskId), ...relevant]) {
    if (n.state !== "accepted" || seen.has(n.number)) continue;
    seen.add(n.number);
    all.push(n);
  }
  return all.sort((a, b) => b.number - a.number).slice(0, 20);
}
