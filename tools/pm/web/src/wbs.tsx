import { TextInput } from "@mantine/core";
import { useState } from "react";
import type { Wbs, WbsGroup, WbsItem } from "./api/charts-new";
import { useWbs } from "./api/client";
import { hours, IdLink, Loaded, State, when } from "./ui";
import { CHINESE } from "./wbs-names";

const nameOf = (g: WbsGroup) => CHINESE[g.title] ?? g.title;
const NONE: WbsGroup = { id: "", title: "还没有归类", parent: null, listed: 0, finished: 0 };
const category = (s: string) => (s === "review" ? "review" : s === "doing" ? "doing" : s === "done" || s === "ready" ? "done" : "todo") as "todo";

/** What an issue has below it: its tasks, and the issues cut from it. */
function Item({ i, all, open, toggle, depth }: { i: WbsItem; all: WbsItem[]; open: (id: string) => boolean; toggle: (id: string) => void; depth: number }) {
  const cut = all.filter((c) => c.parent === i.id);
  const shown = open(i.id);
  return (
    <li>
      <div className="wbs-line" style={{ paddingLeft: depth * 22 + 12 }}>
        <button type="button" className="fold" aria-expanded={shown} aria-label={`展开 ${i.id}`} onClick={() => toggle(i.id)} />
        <IdLink id={i.id} />
        <span className="name" title={i.title}>
          {i.title}
          {cut.length > 0 && <span className="muted">，拆出 {cut.length} 个</span>}
        </span>
        <span className="wbs-end">
          {i.high && <span className="muted">高</span>}
          {i.blocked && <span className="returned">受阻</span>}
          <State id={i.state === "ready" ? "done" : i.state} category={category(i.state)} notPushed={i.state === "ready"} />
          <span className="num">{i.left == null ? <span className="muted">没有估算</span> : hours(i.left)}</span>
        </span>
      </div>
      {shown && (
        <ul>
          {i.tasks.map((t) => (
            <li key={t.id}>
              <div className="wbs-line" style={{ paddingLeft: depth * 22 + 52 }}>
                <IdLink id={t.id} />
                <span className="name">{t.kind}</span>
                <span className="wbs-end">
                  <State id={t.state} category={category(t.state)} />
                  <span className="num" />
                </span>
              </div>
            </li>
          ))}
          {cut.map((c) => (
            <Item key={c.id} i={c} all={all} open={open} toggle={toggle} depth={depth + 1} />
          ))}
        </ul>
      )}
    </li>
  );
}

function Body({ w }: { w: Wbs }) {
  const [opened, setOpened] = useState<Record<string, boolean>>({});
  const [q, setQ] = useState("");
  const word = q.trim().toLowerCase();
  const found = w.items.filter((i) => !word || `${i.id} ${i.title}`.toLowerCase().includes(word));
  // One that was cut from another stands below it, wherever the tree has it.
  const ids = new Set(found.map((i) => i.id));
  const tops = found.filter((i) => !i.parent || !ids.has(i.parent));
  const isOpen = (id: string) => opened[id] ?? word !== "";
  const toggle = (id: string) => setOpened({ ...opened, [id]: !isOpen(id) });
  const below = (g: WbsGroup): WbsGroup[] => w.groups.filter((c) => c.parent === g.id);
  const of = (g: WbsGroup): WbsItem[] => [...tops.filter((i) => (i.group ?? "") === g.id), ...below(g).flatMap(of)];
  const roots = [...w.groups.filter((g) => !g.parent), ...(tops.some((i) => !i.group) ? [NONE] : [])];
  const left = (l: WbsItem[]) => l.reduce((n, i) => n + (i.left ?? 0), 0);
  const largest = [...w.groups.filter((g) => !g.parent)].sort((a, b) => left(of(b)) - left(of(a)))[0];
  const without = w.items.filter((i) => i.left == null).length;
  const group = (g: WbsGroup, depth: number) => {
    const own = of(g);
    if (!own.length && word) return null;
    const shown = isOpen(g.id || "none");
    return (
      <li key={g.id || "none"}>
        <div className={depth ? "wbs-line area" : "wbs-line system"} style={{ paddingLeft: depth * 22 + 12 }}>
          <button type="button" className="fold" aria-expanded={shown} aria-label={`展开 ${nameOf(g)}`} onClick={() => toggle(g.id || "none")} />
          <span className="name">
            {g.id && <span className="muted">{g.id} </span>}
            {nameOf(g)}
          </span>
          <span className="wbs-end">
            <span className="muted">{own.length} 个事项</span>
            <span className="num">{hours(Math.round(left(own) * 10) / 10)}</span>
          </span>
        </div>
        {shown && (
          <ul>
            {below(g).map((c) => group(c, depth + 1))}
            {tops
              .filter((i) => (i.group ?? "") === g.id)
              .map((i) => (
                <Item key={i.id} i={i} all={found} open={isOpen} toggle={toggle} depth={depth + 1} />
              ))}
          </ul>
        )}
      </li>
    );
  };
  return (
    <main className="page">
      <div className="crumb">报表</div>
      <div className="title">
        <h1>工作分解（WBS）</h1>
        <span className="muted">截至 {when(w.head.read_at)}</span>
      </div>
      <p className="says">
        还有 {w.items.length} 个事项，剩 {hours(Math.round(left(w.items)))}
        {largest && `；最大的一块是「${nameOf(largest)}」，剩 ${hours(Math.round(left(of(largest))))}`}。
      </p>
      <div className="tools">
        <TextInput size="xs" w={260} value={q} onChange={(e) => setQ(e.currentTarget.value)} placeholder="编号，或标题里的词" aria-label="在树里找" />
        {word && <span className="muted">找到 {found.length} 个</span>}
      </div>
      <section className="panel" aria-label="分解树">
        <ul className="wbs">{roots.map((g) => group(g, 0))}</ul>
      </section>
      <div className="muted notes">
        <p>只有没做完的事项。工时是估算减去已做的部分。{without > 0 && `有 ${without} 个没有估算，不在合计里。`}</p>
        {w.made != null ? <p>归类来自 wbs.md（{when(w.made)}）；没有列在那里的事项在「{NONE.title}」里。状态和工时是现在的。</p> : <p>没有 wbs.md，所以都没有归类。</p>}
      </div>
    </main>
  );
}

export const WbsPage = () => <Loaded query={useWbs()}>{(w) => <Body w={w} />}</Loaded>;
