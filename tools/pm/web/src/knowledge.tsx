import { Badge, Button, Loader, Tooltip } from "@mantine/core";
import { Link, useLocation, useParams } from "@tanstack/react-router";
import { useCallback, useEffect, useRef, useState } from "react";
import { type Node, type Page, usePage, useSpaces } from "./api/knowledge";
import { type Heading, PageText } from "./markdown";
import { Names } from "./links";
import { Lacking } from "./search";
import { IdLink, State, when } from "./ui";

const WRITE = "切换之后才能在这里写：现在以 git 和台账里的文件为准";
const LANGUAGE: Record<string, string> = { zh: "中文", en: "English", ja: "日本語" };

const holds = (n: Node, path: string): boolean => n.path === path || !!n.children?.some((c) => holds(c, path));
const PageLink = ({ path, children }: { path: string; children: string }) => (
  <Link to="/pages/$" params={{ _splat: path }}>
    {children}
  </Link>
);

/** Open where the page is; what the user opens or closes stays so. `path`: that of the page in the language of the tree. */
function Branch({ node, path }: { node: Node; path: string }) {
  const inside = path ? holds(node, path) : "id" in node;
  const [open, setOpen] = useState(inside);
  const here = useRef<HTMLAnchorElement>(null);
  useEffect(() => {
    if (node.path === path) here.current?.scrollIntoView({ block: "nearest" });
  }, [node.path, path]);
  useEffect(() => {
    if (inside) setOpen(true);
  }, [inside, path]);
  if (node.path) {
    return (
      <Link ref={here} to="/pages/$" params={{ _splat: node.path }} className={node.path === path ? "on" : undefined} aria-current={node.path === path ? "page" : undefined} title={node.label}>
        {node.label}
      </Link>
    );
  }
  return (
    <details open={open} onToggle={(e) => setOpen(e.currentTarget.open)}>
      <summary>
        {node.label} <span className="muted">{node.children?.every((c) => c.path) ? node.children.length : ""}</span>
      </summary>
      {open && node.children?.map((c) => <Branch key={c.path ?? c.label} node={c} path={path} />)}
    </details>
  );
}

/** A table of cases: a row is found by its id. */
function Rows({ page }: { page: Page }) {
  const [head, ...rows] = page.text
    .split("\n")
    .filter((l) => l.trim() && !l.startsWith("#"))
    .map((l) => l.split("\t"));
  const wide = head?.map((_, n) => rows.some((r) => (r[n]?.length ?? 0) > 60)) ?? [];
  return (
    <div className="text article rows-of-page">
      <table>
        <thead>
          <tr>{head?.map((c, n) => <th key={n}>{c}</th>)}</tr>
        </thead>
        <tbody>
          {rows.map((r) => (
            <tr key={r[0]} id={r[0]}>
              {r.map((c, n) => (
                <td key={n} className={wide[n] ? "prose" : undefined}>
                  {n ? <Names>{c}</Names> : c}
                </td>
              ))}
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

function Origin({ page }: { page: Page }) {
  const { change } = page;
  return (
    <p className="muted">
      {change ? (
        <span title={change.subject}>
          最后提交 {when(change.at)} ·{" "}
          <Link to="/commit/$sha" params={{ sha: change.commit }}>
            <code>{change.commit}</code>
          </Link>{" "}
          · {change.subject}
        </span>
      ) : (
        "还没有提交到 git"
      )}
      {change && page.dirty && page.at != null && <span className="returned"> · 之后在 {when(page.at)} 改过，还没有提交</span>}
    </p>
  );
}

function Side({ page, headings }: { page: Page; headings: Heading[] }) {
  // The title stands above; of a long page only the headings of the highest levels.
  const below = headings.filter((h) => h.level > 1);
  const deepest = [6, 5, 4, 3, 2].find((l) => below.filter((h) => h.level <= l).length <= 60) ?? 2;
  const shown = below.filter((h) => h.level <= deepest);
  return (
    <aside className="beside">
      {shown.length > 1 && (
        <nav aria-label="目录">
          <h2>目录</h2>
          {shown.map((h) => (
            <a key={h.id} href={`#${encodeURIComponent(h.id)}`} style={{ paddingLeft: (h.level - 2) * 12 }}>
              {h.text}
            </a>
          ))}
        </nav>
      )}
      {page.issues.length > 0 && (
        <section>
          <h2>提到的事项</h2>
          <Few of={page.issues}>
            {(i) => (
              <li key={i.id}>
                <IdLink id={i.id} />
                <span className="name" title={i.title}>
                  {i.title}
                </span>
                <State id={i.state} category={i.category} />
              </li>
            )}
          </Few>
        </section>
      )}
      <section>
        <h2>被提到</h2>
        {page.named.length === 0 && <p className="muted">没有别的页面提到它。</p>}
        <Few of={page.named}>
          {(n) => (
            <li key={n.path}>
              <span className="name" title={n.label}>
                <PageLink path={n.path}>{n.label}</PageLink>
              </span>
            </li>
          )}
        </Few>
        {page.named_count > page.named.length && <p className="muted">最近的 {page.named.length} 页，共 {page.named_count} 页</p>}
      </section>
    </aside>
  );
}

function Few<T>({ of, children }: { of: T[]; children: (x: T) => React.ReactNode }) {
  const [all, setAll] = useState(false);
  return (
    <>
      <ul className="links">{(all ? of : of.slice(0, 8)).map(children)}</ul>
      {of.length > 8 && (
        <button type="button" className="more" aria-expanded={all} onClick={() => setAll(!all)}>
          {all ? "收起" : `全部 ${of.length}`}
        </button>
      )}
    </>
  );
}

function PageView({ page }: { page: Page }) {
  const [headings, setHeadings] = useState<Heading[]>([]);
  const { hash } = useLocation();
  const take = useCallback((h: Heading[]) => setHeadings((had) => (had.length === h.length && had.every((x, n) => x.id === h[n]!.id) ? had : [...h])), []);
  const table = page.id.endsWith(".tsv");
  useEffect(() => {
    if (table) setHeadings([]);
    // After the text is there: the browser looked for the place before.
    if (hash) document.getElementById(hash)?.scrollIntoView();
  }, [page.id, hash, table]);
  return (
    <>
      <div className="doc">
        <div className={table ? undefined : "narrow"}>
          <div className="crumb">{["知识", ...page.place].join(" › ")}</div>
          <div className="title">
            <h1>{page.title}</h1>
            {page.languages.map((l) => (
              <Link key={l.lang} to="/pages/$" params={{ _splat: l.path }} className="muted">
                {LANGUAGE[l.lang] ?? l.lang}
              </Link>
            ))}
            <Tooltip label={WRITE}>
              <Button size="xs" variant="default" aria-disabled data-disabled onClick={(e) => e.preventDefault()}>
                编辑
              </Button>
            </Tooltip>
          </div>
          <Origin page={page} />
          {page.about && <p>{page.about}</p>}
          {table ? <Rows page={page} /> : <PageText page={page} onHeadings={take} />}
          <p className="muted">
            <code>{page.id}</code>
          </p>
        </div>
      </div>
      <Side page={page} headings={table ? [] : headings} />
    </>
  );
}

/** Without a page: what was changed last. */
function Recent() {
  const spaces = useSpaces();
  const byDay = new Map<string, NonNullable<typeof spaces.data>["recent"]>();
  for (const r of spaces.data?.recent ?? []) byDay.set(when(r.at).slice(0, 5), [...(byDay.get(when(r.at).slice(0, 5)) ?? []), r]);
  return (
    <div className="doc">
      <div className="narrow">
        <div className="title">
          <h1>知识</h1>
        </div>
        <p className="muted">左边选一页。最近改动的页面：</p>
        {[...byDay].map(([day, list]) => (
          <section key={day}>
            <h2>{day}</h2>
            <ul className="links">
              {list.map((r) => (
                <li key={r.path}>
                  <time className="muted">{when(r.at).slice(6)}</time>
                  <span className="name">
                    <PageLink path={r.path}>{r.label}</PageLink>
                  </span>
                  <span className="muted">{r.place.join(" › ")}</span>
                </li>
              ))}
            </ul>
          </section>
        ))}
      </div>
    </div>
  );
}

export function KnowledgePage() {
  const path = (useParams({ strict: false }) as { _splat?: string })._splat ?? "";
  const spaces = useSpaces();
  const page = usePage(path);
  // The tree has each doc once, in Chinese where it is there.
  const inTree = [path, ...(page.data?.languages.map((l) => l.path) ?? [])].find((p) => spaces.data?.spaces.some((s) => holds(s, p))) ?? path;
  const failed = page.error ?? spaces.error;
  return (
    <main className="wiki">
      <nav className="tree" aria-label="页面">
        <Lacking of={spaces.data} />
        {spaces.data ? spaces.data.spaces.map((s) => <Branch key={s.id} node={s} path={inTree} />) : !spaces.error && <Loader size="sm" aria-label="正在读取" />}
      </nav>
      {failed && !(path ? page.data : spaces.data) ? (
        <div className="doc">
          <p role="alert">{failed.message}</p>
          <Badge variant="light" color="gray" radius="sm" className="state">
            {path}
          </Badge>
        </div>
      ) : !path ? (
        <Recent />
      ) : page.data ? (
        <PageView key={page.data.id} page={page.data} />
      ) : (
        <div className="doc">
          <Loader size="sm" aria-label="正在读取" />
        </div>
      )}
    </main>
  );
}
