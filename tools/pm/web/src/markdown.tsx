import { Link } from "@tanstack/react-router";
import { memo, useMemo } from "react";
import Markdown from "react-markdown";
import remarkGfm from "remark-gfm";
import type { Page } from "./api/knowledge";
import { Name } from "./links";
import { candidates } from "./names";

type Tree = { type: string; tagName?: string; value?: string; properties?: Record<string, unknown>; children?: Tree[] };
export interface Heading {
  id: string;
  level: number;
  text: string;
}

const words = (t: Tree): string => t.value ?? (t.children ?? []).map(words).join("");

/** As GitHub names a heading; the links between the docs are written for it. */
export function slug(text: string, seen: Map<string, number>) {
  const s = text
    .trim()
    .toLowerCase()
    .replace(/[^\p{L}\p{M}\p{N}\p{Pc}\- ]/gu, "")
    .replace(/ /g, "-");
  const n = seen.get(s) ?? 0;
  seen.set(s, n + 1);
  return n ? `${s}-${n}` : s;
}

/** `../files.md` in a text at `docs/zh/using/a.md`. Null: it leads out of the repository. */
export function resolve(at: string, target: string) {
  const path = at.split("/").slice(0, -1);
  for (const step of target.split("/")) {
    if (step === "..") {
      if (path.pop() === undefined) return null;
    } else if (step && step !== ".") path.push(step);
  }
  return path.join("/");
}

/** Where a name in a text leads, if it is there. */
export function where(name: string, page: Pick<Page, "issues" | "pages" | "rows">): { to: string; hash?: string } | null {
  const issue = name.split("-")[0]!;
  if (/^[TB]\d/.test(name)) return page.issues.some((i) => i.id === issue) ? { to: name === issue ? `/issue/${name}` : `/task/${name}` } : null;
  if (page.rows[name]) return { to: `/pages/${page.rows[name]}`, hash: name };
  const path = name.replace(/^(\.\.\/)+/, "").replace(/^(studies|it)\//, ".claude/ledger/$&");
  return page.pages.includes(path) ? { to: `/pages/${path}` } : null;
}

/** Headings get their ids, and names of issues, rows and pages become links. Raw HTML stays out, but a line break. */
function enrich(page: Page, headings: Heading[]) {
  const link = (to: { to: string; hash?: string }, children: Tree[]): Tree => ({ type: "element", tagName: "a", properties: { href: `app:${to.to}${to.hash ? `#${to.hash}` : ""}` }, children });
  const split = (text: string): Tree[] => {
    const out: Tree[] = [];
    let from = 0;
    for (const { word, index } of candidates(text)) {
      const to = where(word, page);
      const name = [{ type: "text", value: word }];
      out.push({ type: "text", value: text.slice(from, index) }, to ? link(to, name) : { type: "element", tagName: "a", properties: { href: `name:${word}` }, children: name });
      from = index + word.length;
    }
    return [...out, { type: "text", value: text.slice(from) }];
  };
  return () => (tree: Tree) => {
    const seen = new Map<string, number>();
    headings.length = 0;
    // The title stands above the text already.
    const first = page.headline === page.title ? tree.children?.findIndex((c) => c.tagName === "h1") : undefined;
    if (first != null && first >= 0) tree.children!.splice(first, 1);
    const walk = (t: Tree) => {
      const level = /^h([1-6])$/.exec(t.tagName ?? "")?.[1];
      if (level) {
        const text = words(t);
        const id = slug(text, seen);
        t.properties = { ...t.properties, id };
        headings.push({ id, level: Number(level), text });
      }
      if (t.tagName === "a" || t.tagName === "pre") return;
      t.children = t.children?.flatMap((c) => {
        if (c.type === "raw") return /^<br\s*\/?>$/i.test(c.value ?? "") ? [{ type: "element", tagName: "br", properties: {}, children: [] }] : [];
        if (c.type === "text") return split(c.value ?? "");
        const to = c.tagName === "code" ? where(words(c), page) : null;
        if (to) return [link(to, [c])];
        walk(c);
        return [c];
      });
    };
    walk(tree);
  };
}

/** A text of the repository. A link leads to a page which is shown here, or to the web; a picture is not fetched. */
export const PageText = memo(function PageText({ page, onHeadings }: { page: Page; onHeadings: (h: Heading[]) => void }) {
  const headings = useMemo<Heading[]>(() => [], [page]);
  const plugin = useMemo(() => enrich(page, headings), [page, headings]);
  return (
    <div className="text article" ref={(e) => void (e && onHeadings(headings))}>
      <Markdown
        remarkPlugins={[remarkGfm]}
        rehypePlugins={[plugin as never]}
        urlTransform={(url) => url}
        components={{
          a: ({ href = "", children }) => {
            if (/^https?:\/\//.test(href)) {
              return (
                <a href={href} target="_blank" rel="noreferrer">
                  {children}
                </a>
              );
            }
            if (href.startsWith("name:")) return <Name word={href.slice(5)}>{children}</Name>;
            const [path = "", hash] = href.replace(/^app:/, "").split("#");
            const known = decode(hash);
            if (href.startsWith("app:")) {
              return (
                <Link to={path as "/"} hash={known}>
                  {children}
                </Link>
              );
            }
            const target = path ? resolve(page.id, decode(path) ?? path) : page.id;
            if (/^[a-z][a-z0-9+.-]*:|^\//i.test(href) || !target) return <span title={href && `这里不显示：${href}`}>{children}</span>;
            if (path && !page.pages.includes(target)) return <Name word={target + (known ? `#${known}` : "")}>{children}</Name>;
            return (
              <Link to="/pages/$" params={{ _splat: target }} hash={known}>
                {children}
              </Link>
            );
          },
          img: ({ alt }) => <span className="muted">[图：{alt}]</span>,
        }}
      >
        {page.text}
      </Markdown>
    </div>
  );
});

function decode(s: string | undefined) {
  try {
    return s && decodeURIComponent(s);
  } catch {
    return s;
  }
}
