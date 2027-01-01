import { SegmentedControl } from "@mantine/core";
import { useNavigate, useSearch } from "@tanstack/react-router";
import { useWorkflow } from "./api/client";
import type { Need, TransitionRow, WorkflowAnswer, WorkflowRow } from "./api/types";
import { Loaded } from "./ui";

const NEED: Partial<Record<Need, string>> = {
  reason: "写原因",
  own: "任务是自己的",
  other_user: "不是做这件事的人",
  later: "手里有这个事项后面的任务",
  free: "没有受阻",
  before_done: "前面的任务都完成",
  parts_done: "拆出去的事项都完成",
  carried_done: "包含的事项都完成",
  checks: "检查没有问题",
  summary: "写做了什么",
};
const GROUP: Record<string, string> = { authors: "成员", reviewers: "评审人" };

/** The groups of the file: the answer has only their roles, and fifteen names say less than 成员. */
const groupsOf = (text: string) => [...(text.split(/^\[groups\]$/m)[1]?.split(/^\[/m)[0] ?? "").matchAll(/^(\w+) *= *\[([^\]]*)\]/gm)].map((m) => ({ label: GROUP[m[1]!], roles: [...m[2]!.matchAll(/"([^"]+)"/g)].map((r) => r[1]!) }));

function whoOf(t: TransitionRow, w: WorkflowAnswer) {
  const names: string[] = [];
  let left = t.roles;
  for (const g of groupsOf(w.text)) {
    if (!g.label || !g.roles.length || !g.roles.every((r) => t.roles.includes(r))) continue;
    names.push(g.label);
    left = left.filter((r) => !g.roles.includes(r));
  }
  return [...left.map((r) => w.roles.find((x) => x.id === r)?.label ?? r), ...names].join("、");
}

const W = 130;
const H = 46;
const STEP = 112;
const X = 290;
const OUT = 75;

/** States from top to bottom in the order of the file; on at the left of the line, back at the right, what is left out at the edge. */
function Picture({ flow, w }: { flow: WorkflowRow; w: WorkflowAnswer }) {
  const states = flow.states.map((id) => w.states.find((s) => s.id === id)!).filter(Boolean);
  const main = states.filter((s) => s.category !== "out");
  const out = states.find((s) => s.category === "out");
  const at = (id: string) => main.findIndex((s) => s.id === id);
  const y = (n: number) => 14 + n * STEP;
  const every = flow.transitions.flatMap((t) => t.from.map((from) => ({ t, from, a: at(from), b: at(t.to) })));
  const steps = every.filter((e) => e.a >= 0 && e.b === e.a + 1);
  const side = new Map<string, typeof every>();
  for (const e of every) if (e.a >= 0 && e.b >= 0 && e.b !== e.a + 1) side.set(`${e.a}>${e.b}`, [...(side.get(`${e.a}>${e.b}`) ?? []), e]);
  const left = every.filter((e) => e.a >= 0 && e.t.to === out?.id);
  const back = every.filter((e) => e.from === out?.id && e.b >= 0);
  const low = y(Math.max(0, ...left.map((e) => e.a)) + 1);
  const label = (x: number, mid: number, list: TransitionRow[], anchor: "start" | "end") =>
    list.map((t, n) => (
      <text key={t.id} x={x} y={mid + n * 40 - (list.length - 1) * 20 - 3} textAnchor={anchor}>
        <tspan className="strong">{t.label}</tspan>
        <tspan className="who" x={x} dy={17}>
          {whoOf(t, w)}
        </tspan>
      </text>
    ));
  const line = (key: string, d: string) => <path key={key} className="way" markerEnd="url(#tip)" d={d} />;
  return (
    <svg viewBox={`0 0 700 ${Math.max(y(main.length - 1), out ? low : 0) + H + 14}`} role="img" aria-label={`${flow.label}的状态图`} className="picture">
      <defs>
        <marker id="tip" viewBox="0 0 8 8" refX="7" refY="4" markerWidth="8" markerHeight="8" orient="auto">
          <path d="M0 0L8 4L0 8z" />
        </marker>
      </defs>
      {steps.map((e) => (
        <g key={e.t.id}>
          {line("way", `M${X} ${y(e.a) + H}V${y(e.b) - 2}`)}
          {label(X - 12, (y(e.a) + H + y(e.b)) / 2, [e.t], "end")}
        </g>
      ))}
      {[...side.values()].map((list) => {
        const { a, b } = list[0]!;
        const far = Math.abs(a - b) > 1;
        const right = X + W / 2;
        const x = right + (far ? 185 : 32);
        const [from, to] = far ? [y(a) + H / 2, y(b) + H / 2] : a > b ? [y(a) + 10, y(b) + H - 10] : [y(a) + H - 10, y(b) + 10];
        return (
          <g key={`${a}>${b}`}>
            {line("way", `M${right} ${from}H${x}V${to}H${right + 2}`)}
            {label(x + 10, (from + to) / 2 + (far ? 0 : 2), list.map((e) => e.t), "start")}
          </g>
        );
      })}
      {out && (
        <>
          {left.map((e, n) => (
            <g key={e.from}>
              {line("way", `M${X - W / 2} ${y(e.a) + 11}H${n ? OUT + 28 : OUT - 28}V${low - 2}`)}
              <text x={X - W / 2 - 8} y={y(e.a) + 6} textAnchor="end">
                {e.t.label}
              </text>
            </g>
          ))}
          {back.map((e) => (
            <g key={e.t.id}>
              {line("way", `M${OUT} ${low}V${y(e.b) + H - 12}H${X - W / 2 - 2}`)}
              <text x={X - W / 2 - 8} y={y(e.b) + H + 4} textAnchor="end">
                {e.t.label}
              </text>
            </g>
          ))}
        </>
      )}
      {states.map((s) => {
        const [x, top] = s.id === out?.id ? [OUT, low] : [X, y(at(s.id))];
        const column = w.columns.find((c) => c.column === s.column)?.label;
        return (
          <g key={s.id}>
            <rect className={`state-box ${s.category}`} x={x - W / 2} y={top} width={W} height={H} rx={5} />
            <text x={x} y={top + 20} textAnchor="middle" className="strong">
              {s.label}
            </text>
            <text x={x} y={top + 37} textAnchor="middle" className="who">
              {column ? `看板列：${column}` : "看板上没有"}
            </text>
          </g>
        );
      })}
    </svg>
  );
}

const Text = ({ children }: { children: string }) => (
  // biome-ignore lint/a11y/noNoninteractiveTabindex: it scrolls
  <pre tabIndex={0} aria-label="workflow.toml">
    {children.split("\n").map((l, n) => {
      const kind = l.startsWith("#") ? "remark" : /^\[/.test(l) ? "table" : null;
      return (
        <span key={n} className={kind ?? undefined}>
          {kind ? l : l.split(/("[^"]*")/).map((p, k) => (k % 2 ? <i key={k}>{p}</i> : p))}
          {"\n"}
        </span>
      );
    })}
  </pre>
);

function Flow({ w }: { w: WorkflowAnswer }) {
  const { name } = useSearch({ from: "/workflow" });
  const go = useNavigate();
  const flow = w.workflows.find((f) => f.name === name) ?? w.workflows[0];
  const state = (id: string) => w.states.find((s) => s.id === id)?.label ?? id;
  if (!flow) return <p>文件里没有工作流。</p>;
  // A kind which no template has yet has no word, and no task either.
  const kinds = flow.kinds.flatMap((k) => w.kinds.find((x) => x.id === k)?.label ?? []);
  return (
    <div className="flow">
      <section className="panel text">
        <h2>workflow.toml</h2>
        <Text>{w.text}</Text>
      </section>
      <section>
        <SegmentedControl size="xs" value={flow.name} onChange={(v) => go({ to: "/workflow", search: { name: v }, replace: true })} data={w.workflows.map((f) => ({ value: f.name, label: f.label }))} aria-label="工作流" />
        <p className="muted used">{flow.kinds.length ? `用于：${[...new Set(kinds)].join("、")}` : "用于没有另外指定的所有作业"}</p>
        <div className="panel">
          <Picture flow={flow} w={w} />
        </div>
        <div className="panel">
          <table className="list">
            <thead>
              <tr>
                <th>转换</th>
                <th>状态</th>
                <th>谁可以做</th>
                <th>条件</th>
              </tr>
            </thead>
            <tbody>
              {flow.transitions.map((t) => (
                <tr key={t.id}>
                  <td className="nowrap">{t.label}</td>
                  <td className="nowrap">
                    {t.from.map(state).join("、")} → {state(t.to)}
                  </td>
                  <td>{whoOf(t, w)}</td>
                  <td>{[...t.needs.map((n) => NEED[n]).filter(Boolean), t.counts ? "算一次退回" : null].filter(Boolean).join("，") || "没有"}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
        {w.flags.map((f) => (
          <p key={f.id} className="muted">
            「{f.label}」是标记，不是状态：任务留在原来的列里。
          </p>
        ))}
      </section>
    </div>
  );
}

export function WorkflowPage() {
  return (
    <Loaded query={useWorkflow()}>
      {(w) => (
        <main className="page">
          <div className="title">
            <h1>工作流</h1>
          </div>
          <p className="muted">
            状态、转换和看板的列都写在 <code>tools/pm/workflow.toml</code>。这里只能看，要改就改文件。
          </p>
          <Flow w={w} />
        </main>
      )}
    </Loaded>
  );
}
