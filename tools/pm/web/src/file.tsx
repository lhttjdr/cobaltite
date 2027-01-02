import { Button } from "@mantine/core";
import { getRouteApi, Link } from "@tanstack/react-router";
import { useEffect, useMemo, useState } from "react";
import { type FileAt, useCommit, useFile } from "./api/files";
import type { Commit, FileText } from "./api/links";
import { Names, Of } from "./links";
import { when } from "./ui";

const fileRoute = getRouteApi("/file");
const commitRoute = getRouteApi("/commit/$sha");
/** `line`: 120 or "120-130". */
export type FileSearch = FileAt & { line?: string | number };

export const WHERE: Record<string, string> = { main: "main", disk: "台账里现在的内容", working: "main 里的文件（磁盘上的内容）", worktree: "工作树里的文件（磁盘上的内容）", log: "日志", reference: "手册" };

/** `120`, `120-130` */
export function linesOf(line: string | number | undefined): [number, number] | null {
  const m = /^(\d+)(?:-(\d+))?$/.exec(String(line ?? ""));
  return m ? [Number(m[1]), Math.max(Number(m[1]), Number(m[2] ?? m[1]))] : null;
}

const Head = ({ path, children }: { path: string; children?: React.ReactNode }) => (
  <>
    <p className="crumb">{path.split("/").slice(0, -1).join(" / ")}</p>
    <div className="title">
      <h1>{path.split("/").at(-1)}</h1>
      {children}
    </div>
  </>
);

function Lines({ file, marked, search }: { file: FileText; marked: [number, number] | null; search: FileSearch }) {
  const lines = useMemo(() => (file.text ?? "").split("\n"), [file.text]);
  const first = marked?.[0];
  useEffect(() => {
    if (first != null) document.getElementById(`L${first}`)?.scrollIntoView({ block: "center" });
  }, [first, file.path, file.rev, file.from]);
  return (
    <div className="source" role="table" aria-label={file.path}>
      {lines.map((l, n) => {
        const number = (file.from ?? 1) + n;
        const on = marked != null && number >= marked[0] && number <= marked[1];
        return (
          <div key={number} id={`L${number}`} role="row" className={on ? "on" : undefined} aria-current={on || undefined}>
            <Link to="/file" search={{ ...search, line: number }} replace resetScroll={false} role="rowheader">
              {number}
            </Link>
            <code role="cell">{l || " "}</code>
          </div>
        );
      })}
    </div>
  );
}

export function FilePage() {
  const search = fileRoute.useSearch();
  const { path = "", rev, tree, line, of } = search;
  const marked = linesOf(line);
  // The part in which the line is; `from` once the user went on.
  const [part, setPart] = useState<{ of: string; from: number } | null>(null);
  const at = `${path} ${rev ?? ""} ${tree ?? ""} ${line ?? ""}`;
  const from = part?.of === at ? part.from : Math.max(1, (marked?.[0] ?? 1) - 1000);
  const { data: file, error } = useFile(search, from);
  if (!file) return <main className="page">{error ? <><Head path={path} /><p role="alert">{error.message}</p></> : <p className="muted">正在读取</p>}</main>;
  const first = file.from ?? 1;
  const other = (n: number) => () => setPart({ of: at, from: Math.max(1, n) });
  return (
    <main className="page">
      <Head path={file.path}>
        {file.page && <Link to="/pages/$" params={{ _splat: file.path }}>在知识里打开</Link>}
        {["main", "disk", "working", "branch", "worktree"].includes(file.where) && (
          <Link
            to="/code"
            search={{
              path: file.path,
              line,
              of,
              ...(file.where === "branch"
                ? { rev: file.rev ?? undefined }
                : { place: tree ?? (file.where === "worktree" ? undefined : "main") }),
            }}
          >
            在代码画面打开
          </Link>
        )}
      </Head>
      <p className="muted">
        {file.where === "branch" ? `提交 ${file.rev} 里的内容` : WHERE[file.where]}
        {file.lines != null && ` · ${file.lines} 行`}
        {file.change && (
          <>
            {" · 最后提交 "}
            {when(file.change.at)} · <Link to="/commit/$sha" params={{ sha: file.change.commit }}><code>{file.change.commit.slice(0, 10)}</code></Link> · {file.change.subject}
          </>
        )}
      </p>
      {file.text == null ? (
        <p role="alert">{file.note ?? "这里不能显示这个文件。"}</p>
      ) : (
        <>
          {first > 1 && (
            <Button size="xs" variant="subtle" color="gray" onClick={other(first - 2000)}>
              前面的 {first - 1} 行
            </Button>
          )}
          <Lines file={file} marked={marked} search={search} />
          {file.note && <p className="muted">{file.note}</p>}
          {file.more && file.to != null && file.lines != null && (
            <Button size="xs" variant="subtle" color="gray" onClick={other((file.to ?? 0) + 1)}>
              后面的 {file.lines - file.to} 行
            </Button>
          )}
        </>
      )}
    </main>
  );
}

const CHANGE: Record<string, string> = { added: "新增", changed: "修改", deleted: "删除", renamed: "改名" };

/** The parts of a diff by file: path -> its lines from the first `@@` on. */
export function partsOf(diff: string) {
  const parts = new Map<string, string>();
  for (const p of diff.split(/^(?=diff --git )/m)) {
    const names = [...p.matchAll(/^(?:\+\+\+ b\/|--- a\/)(.*?)\t?$/gm)].map((m) => m[1]!);
    const at = p.search(/^@@ /m);
    if (names.length && at >= 0) parts.set(names.at(-1)!, p.slice(at).replace(/\n$/, ""));
  }
  return parts;
}

function Change({ file, rev, diff, open: first }: { rev: string; file: Commit["files"][number]; diff: string | undefined; open: boolean }) {
  const [open, setOpen] = useState(first);
  return (
    <section className="change" aria-label={file.path}>
      <div className="head">
        <button type="button" className="fold" aria-expanded={open} aria-label={`${open ? "折叠" : "展开"} ${file.path}`} onClick={() => setOpen(!open)} />
        <span className="name" title={file.path}>
          {file.change === "deleted" ? file.path : <Link to="/file" search={{ path: file.path, rev }}>{file.path}</Link>}
          {file.was && <span className="muted"> 原来是 {file.was}</span>}
        </span>
        <span className="muted">{CHANGE[file.change] ?? file.change}</span>
        <span className="num plus">{file.added != null && `+${file.added}`}</span>
        <span className="num minus">{file.deleted != null && `−${file.deleted}`}</span>
      </div>
      {open &&
        (diff == null ? (
          <p className="muted inside">{file.added == null ? "不是文本文件。" : "改动太大，这里没有显示。"}</p>
        ) : (
          <pre className="diff">
            {diff.split("\n").map((l, n) => (
              <span key={n} className={l.startsWith("@@") ? "at" : l.startsWith("+") ? "plus" : l.startsWith("-") ? "minus" : undefined}>
                {l || " "}
                {"\n"}
              </span>
            ))}
          </pre>
        ))}
    </section>
  );
}

export function CommitPage() {
  const { sha } = commitRoute.useParams();
  const { data: c, error } = useCommit(sha);
  const parts = useMemo(() => partsOf(c?.diff ?? ""), [c?.diff]);
  if (!c) return <main className="page">{error ? <p role="alert">{error.message}</p> : <p className="muted">正在读取</p>}</main>;
  // The attribution is no matter of the change.
  const message = c.message.replace(/^Co-Authored-By:.*$/gim, "").trim();
  return (
    <main className="page">
      <p className="crumb">提交 {c.short}</p>
      <div className="title">
        <h1>{c.subject}</h1>
        <span className="muted">{c.on_main ? "已在 main" : "还不在 main"}</span>
      </div>
      <p className="muted">
        {when(c.at)}
        {c.parents.map((p) => (
          <span key={p}>
            {" · 上一个 "}
            <Link to="/commit/$sha" params={{ sha: p }}>
              <code>{p.slice(0, 10)}</code>
            </Link>
          </span>
        ))}
      </p>
      <Of value="">{message && <p className="message"><Names>{message}</Names></p>}</Of>
      <h2>
        {c.files.length} 个文件 <span className="muted">{c.more && "改动很多，后面的没有显示"}</span>
      </h2>
      {c.files.map((f) => (
        <Change key={f.path} rev={c.short} file={f} diff={parts.get(f.path)} open={c.files.length <= 12} />
      ))}
    </main>
  );
}
