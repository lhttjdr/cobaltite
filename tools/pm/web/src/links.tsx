import { Menu } from "@mantine/core";
import { Link } from "@tanstack/react-router";
import { createContext, Fragment, type ReactNode, useContext } from "react";
import type { Target, Where } from "./api/links";
import { useTargets } from "./api/resolve";
import { useLabels, when } from "./ui";
import { candidates } from "./names";
import { isCobol } from "./code/language";

/** The issue or task in whose text the words stand: its branch and its logs are looked at first. */
export const Of = createContext("");

/** Of an address of the server; a line is a number, or the address would have quotes. */
const searchOf = (query: string | undefined) => Object.fromEntries([...new URLSearchParams(query)].map(([k, v]) => [k, k === "line" && /^\d+$/.test(v) ? Number(v) : v]));

/** The address of a target for a link of the router. */
function linkTo(target: Target) {
  const [address = "", hash] = target.to.split("#");
  const [path, query] = address.split("?");
  const q = searchOf(query);
  if (target.kind === "file" && isCobol(target.path) && ["main", "disk", "branch", "worktree"].includes(target.where)) {
    const line = target.line == null ? undefined : target.last_line ? `${target.line}-${target.last_line}` : target.line;
    const search: Record<string, unknown> = { path: target.path, ...(line != null ? { line } : {}) };
    if (q.of != null) search.of = q.of;
    if (target.where === "branch") search.rev = target.rev ?? q.rev;
    else search.place = q.tree ?? "main";
    return { to: "/code" as "/", search: search as never, hash: undefined };
  }
  const lines = target.kind === "file" && target.last_line ? { line: `${target.line}-${target.last_line}` } : {};
  return { to: path as "/", search: { ...q, ...lines } as never, hash: hash && decodeURIComponent(hash) };
}

/** Of several files of one name the one of this issue is meant, such as its own log. */
export function meant(targets: Target[], of: string): Target[] {
  const issue = of.split("-")[0];
  const own = issue ? targets.filter((t) => t.kind === "file" && t.path.split(/[/.-]/).includes(issue)) : [];
  return own.length === 1 ? own : targets;
}

/** A word which names something leads there; several of one name are offered; one which names nothing stays as it is. */
const PLACE: Record<Where, string> = { main: "main", disk: "台账", working: "main 里的文件（磁盘上的内容）", branch: "事项的分支", worktree: "工作树，还没有提交", log: "日志", reference: "手册" };

export function Name({ word, children }: { word: string; children?: ReactNode }) {
  const of = useContext(Of);
  const targets = meant(useTargets(word, of), of);
  const { state } = useLabels();
  const shown = children ?? word;
  const [only, ...others] = targets;
  if (!only) return shown;
  if (!others.length) {
    const title = "title" in only ? `${only.title}（${state(only.state)}）` : only.kind === "commit" ? `${only.subject}，${when(only.at)}` : only.kind === "file" && only.rev ? `${only.label}（提交 ${only.rev}）` : only.label;
    return (
      <Link {...linkTo(only)} title={title} className="name-link">
        {shown}
      </Link>
    );
  }
  return (
    <Menu position="bottom-start" withinPortal>
      <Menu.Target>
        <button type="button" className="name-link several" title={`${targets.length} 处可能是它`}>
          {shown}
        </button>
      </Menu.Target>
      <Menu.Dropdown className="choice">
        <Menu.Label>{targets.length} 处可能是它</Menu.Label>
        {targets.map((t) => (
          <Menu.Item key={t.to} renderRoot={(props) => <Link {...props} {...linkTo(t)} />}>
            {t.label}
            {t.kind === "page" && <span className="muted path">{t.path}</span>}
            {t.kind === "file" && <span className="muted path">{PLACE[t.where]}{t.rev && `，提交 ${t.rev}`}</span>}
          </Menu.Item>
        ))}
      </Menu.Dropdown>
    </Menu>
  );
}

/** A plain text with its names as links. `show` draws what lies between and inside them, such as the words of a search. */
export function Names({ children: text, show = (t) => t }: { children: string; show?: (text: string) => ReactNode }) {
  const out: ReactNode[] = [];
  let from = 0;
  for (const { word, index } of candidates(text)) {
    out.push(<Fragment key={`${index} text`}>{show(text.slice(from, index))}</Fragment>, <Name key={index} word={word}>{show(word)}</Name>);
    from = index + word.length;
  }
  return [...out, <Fragment key="end">{show(text.slice(from))}</Fragment>];
}

type Tree = { type: string; tagName?: string; value?: string; properties?: Record<string, unknown>; children?: Tree[] };

/** A member or a role in a comment. */
const PERSON = /(?<![\w@.\/-])@[a-z][a-z0-9]*(?:-[a-z0-9]+)*(?![\w\/.-]*[\w\/])/g;

/** For Markdown: the words get a link `name:<word>`, also in inline code; a link and fenced code stay as they are. */
export function markNames() {
  const walk = (t: Tree) => {
    if (t.tagName === "a" || t.tagName === "pre") return;
    t.children = t.children?.flatMap((c) => {
      if (c.type !== "text") {
        walk(c);
        return [c];
      }
      const text = c.value ?? "";
      const out: Tree[] = [];
      let from = 0;
      const people = [...text.matchAll(PERSON)].map((m) => ({ word: m[0], index: m.index }));
      for (const { word, index } of [...candidates(text), ...people].sort((a, b) => a.index - b.index)) {
        if (index < from) continue;
        out.push({ type: "text", value: text.slice(from, index) }, { type: "element", tagName: "a", properties: { href: word.startsWith("@") ? `user:${word.slice(1)}` : `name:${word}` }, children: [{ type: "text", value: word }] });
        from = index + word.length;
      }
      return [...out, { type: "text", value: text.slice(from) }];
    });
  };
  return walk;
}
