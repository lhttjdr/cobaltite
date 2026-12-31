import { Kbd, Loader, TextInput } from "@mantine/core";
import { getRouteApi, Link, useLocation, useNavigate } from "@tanstack/react-router";
import { useEffect, useRef, useState } from "react";
import { type Behind, type Hit, type Kind, useFound } from "./api/find";
import { slug } from "./markdown";
import { Names, Of } from "./links";
import { State, when } from "./ui";

const route = getRouteApi("/search");
export type SearchFilter = { q?: string; kind?: Kind };
export const KINDS: Record<Kind, string> = { issue: "事项", task: "任务", page: "页面" };

/** In the frame. `/` leads into it from everywhere but another field; a number leads to its issue or task at once. */
export function SearchField() {
  const at = useLocation({ select: (l) => (l.pathname === "/search" ? String((l.search as SearchFilter).q ?? "") : "") });
  const [q, setQ] = useState(at);
  const field = useRef<HTMLInputElement>(null);
  const go = useNavigate();
  useEffect(() => setQ(at), [at]);
  useEffect(() => {
    const press = (e: KeyboardEvent) => {
      const on = e.target as HTMLElement;
      if (e.key !== "/" || e.ctrlKey || e.metaKey || e.altKey || on.isContentEditable || /^(INPUT|TEXTAREA|SELECT)$/.test(on.tagName)) return;
      e.preventDefault();
      field.current?.focus();
      field.current?.select();
    };
    document.addEventListener("keydown", press);
    return () => document.removeEventListener("keydown", press);
  }, []);
  const search = () => {
    const word = q.trim();
    const id = word.toUpperCase();
    if (!word) return;
    if (/^(T\d{4,}|B\d{3,})-\d+$/.test(id)) go({ to: "/task/$id", params: { id } });
    else if (/^(T\d{4,}|B\d{3,})$/.test(id)) go({ to: "/issue/$id", params: { id } });
    else go({ to: "/search", search: { q: word } });
    field.current?.blur();
  };
  return (
    <form
      role="search"
      onSubmit={(e) => {
        e.preventDefault();
        search();
      }}
    >
      <TextInput
        ref={field}
        size="xs"
        w={420}
        value={q}
        onChange={(e) => setQ(e.currentTarget.value)}
        onKeyDown={(e) => e.key === "Escape" && field.current?.blur()}
        placeholder="搜索事项、任务、页面"
        aria-label="搜索"
        rightSection={<Kbd size="xs">/</Kbd>}
      />
    </form>
  );
}

/** What the results may lack. */
export const Lacking = ({ of }: { of: { whole?: boolean; behind?: Behind | null } | undefined }) => (
  <>
    {of?.whole === false && <p className="stale">索引正在建立，现在还不全。</p>}
    {of?.behind && (
      <p className="stale" title={of.behind.why}>
        索引从 {when(of.behind.since)} 起没有更新，之后的改动找不到。
      </p>
    )}
  </>
);

/** The words of the question in a text. One in Latin letters begins a word, as in the search itself. */
export function Marked({ text, words }: { text: string; words: string[] }) {
  if (!words.length) return text;
  const one = (w: string) => (/^[a-z0-9]/i.test(w) ? "(?<![a-z0-9])" : "") + w.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  const parts = text.split(new RegExp(`(${[...words].sort((a, b) => b.length - a.length).map(one).join("|")})`, "gi"));
  return parts.map((p, n) => (n % 2 ? <mark key={n}>{p}</mark> : p));
}

function HitRow({ hit, kind, words }: { hit: Hit; kind: Kind; words: string[] }) {
  const title = <Marked text={kind === "page" ? hit.title : `${hit.id} ${hit.title}`} words={words} />;
  // A row of a table has its id as it is.
  const hash = hit.heading ? (hit.id.endsWith(".tsv") ? hit.heading : slug(hit.heading.replaceAll("`", ""), new Map())) : undefined;
  return (
    <li className="hit">
      <div>
        {kind === "page" ? (
          <Link to="/pages/$" params={{ _splat: hit.id }} hash={hash}>
            {title}
          </Link>
        ) : (
          <Link to={kind === "task" ? "/task/$id" : "/issue/$id"} params={{ id: hit.id }}>
            {title}
          </Link>
        )}
        {hit.state && hit.category && <State id={hit.state} category={hit.category} />}
        {kind === "page" && <span className="muted">{[...hit.place, hit.heading].filter(Boolean).join(" › ")}</span>}
      </div>
      {hit.text && (
        <p>
          <Of value={kind === "page" ? "" : hit.id}>
            <Names show={(t) => <Marked text={t} words={words} />}>{hit.text}</Names>
          </Of>
        </p>
      )}
    </li>
  );
}

export function SearchPage() {
  const { q = "", kind } = route.useSearch();
  const found = useFound(q, kind);
  const { data, error } = found;
  return (
    <main className="page search">
      <div className="title">
        <h1>{q ? `搜索：${q}` : "搜索"}</h1>
        {found.isFetching && <Loader size="xs" aria-label="正在搜索" />}
      </div>
      {!q && <p className="muted">在上面写编号、标题或正文里的词。几个词用空格分开，都要有才算找到。</p>}
      {error && <p role="alert">{error.message}</p>}
      {q && <Lacking of={data} />}
      {q && kind && (
        <p>
          <Link to="/search" search={{ q }}>
            回到全部结果
          </Link>
        </p>
      )}
      {q &&
        data?.groups.map((g) => (
          <section key={g.kind} aria-label={KINDS[g.kind]}>
            <h2>
              {KINDS[g.kind]} <span className="muted">{g.count}</span>
            </h2>
            {g.count === 0 && <p className="muted">没有。</p>}
            <ul className="hits">
              {g.hits.map((h) => (
                <HitRow key={h.id} hit={h} kind={g.kind} words={data.words} />
              ))}
            </ul>
            {g.count > g.hits.length &&
              (kind ? (
                <p className="muted">只显示前 {g.hits.length} 个，再加一个词可以缩小范围。</p>
              ) : (
                <Link to="/search" search={{ q, kind: g.kind }}>
                  全部 {g.count} 个{KINDS[g.kind]}
                </Link>
              ))}
          </section>
        ))}
    </main>
  );
}
