import { useEffect, useRef, useState } from "react";
import { useCodeDiff, useCodeFile, useCodeRefs, type DiffAnswer, type DiffFile, type Place } from "../api/code";
import type { FileText } from "../api/links";

type EditorModule = typeof import("./editor");

const CHANGE: Record<string, string> = { added: "新增", changed: "修改", deleted: "删除", renamed: "改名" };

export interface DiffProps {
  placeId: string;
  place: Place | undefined;
  places: Place[] | undefined;
  from?: string;
  to?: string;
  path?: string;
  dark: boolean;
  go: (patch: { place?: string; path?: string; line?: number | string; of?: string; rev?: string; view?: string; from?: string; to?: string }) => void;
}

function useEditorModule(active: boolean): EditorModule | null {
  const [mod, setMod] = useState<EditorModule | null>(null);
  useEffect(() => {
    if (!active || mod) return;
    let alive = true;
    import("./editor").then((loaded) => {
      if (alive) setMod(loaded);
    });
    return () => {
      alive = false;
    };
  }, [active, mod]);
  return mod;
}

function EditorHost({ mod, kind, original, modified, text, path, dark }: { mod: EditorModule; kind: "diff" | "plain"; original?: string; modified?: string; text?: string; path: string; dark: boolean }) {
  const container = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!container.current) return;
    const made =
      kind === "diff"
        ? mod.mountDiffEditor({ container: container.current, original: original ?? "", modified: modified ?? "", path, dark, ariaLabel: path })
        : mod.mountEditor({ container: container.current, path, text: text ?? "", language: "plaintext", dark, line: null, ariaLabel: path });
    return () => made.dispose();
  }, [mod, kind, original, modified, text, path, dark]);
  return <div ref={container} className={kind === "diff" ? "code-editor diff-editor" : "code-editor"} aria-label={path} />;
}

function SideNotice({ left, right }: { left?: FileText; right?: FileText }) {
  const binary = left?.binary || right?.binary;
  if (binary) return <p className="muted">不是文本文件。</p>;
  const cut = (side: FileText | undefined) => !!side && (side.more || (side.text == null && !side.binary));
  if (cut(left) || cut(right)) return null;
  if (left?.masked || right?.masked) return <p className="muted">含有不能显示的词，显示遮住后的内容。</p>;
  return null;
}

export function DiffView({ placeId, place, places, from, to, path, dark, go }: DiffProps) {
  const main = places?.find((p) => p.id === "main");
  const here = places?.find((p) => p.id === placeId) ?? main ?? place;
  const fromCommit = from ?? main?.commit;
  const toCommit = to ?? here?.commit;
  const refs = useCodeRefs();

  useEffect(() => {
    if (!main || !here) return;
    if (!from || !to) {
      go({ from: fromCommit, to: toCommit });
    }
  }, [main?.commit, here?.commit, from, to]);

  const same = !!fromCommit && !!toCommit && fromCommit === toCommit;
  const diff = useCodeDiff(fromCommit, toCommit, undefined, !same);
  const [inputFrom, setInputFrom] = useState(from ?? "");
  const [inputTo, setInputTo] = useState(to ?? "");
  useEffect(() => {
    setInputFrom(from ?? "");
  }, [from]);
  useEffect(() => {
    setInputTo(to ?? "");
  }, [to]);

  const data: DiffAnswer | undefined = same ? undefined : diff.data;
  const equal = same || (!!data && data.from.id === data.to.id);
  const entries = data?.files ?? [];
  const selected: DiffFile | undefined = path ? entries.find((f) => f.path === path || f.was === path) : undefined;
  const leftNeeded = !!selected && selected.change !== "added" && !equal;
  const rightNeeded = !!selected && selected.change !== "deleted" && !equal;
  const left = useCodeFile({ path: selected ? (selected.was ?? selected.path) : "", rev: fromCommit }, leftNeeded);
  const right = useCodeFile({ path: selected?.path ?? "", rev: toCommit }, rightNeeded);
  const loadingSides = (leftNeeded && left.isLoading) || (rightNeeded && right.isLoading);
  const sideError = (leftNeeded && left.error) || (rightNeeded && right.error);
  const binary = !!(left.data?.binary || right.data?.binary);
  const cutSide = (side: FileText | undefined) => !!side && (side.more || (side.text == null && !side.binary));
  const needsUnified = !!selected && !binary && (cutSide(left.data) || cutSide(right.data));
  const unified = useCodeDiff(fromCommit, toCommit, selected?.path, needsUnified);
  const readySides = !!selected && !loadingSides && !sideError && !binary && !needsUnified;
  const whole = readySides ? { original: left.data?.text ?? "", modified: right.data?.text ?? "" } : null;
  const editor = useEditorModule(!!needsUnified || !!whole);

  return (
    <div className="code-main">
      <p className="crumb">代码 / 查看差异</p>
      <div className="title">
        <h1>差异</h1>
      </div>
      <div className="diff-inputs">
        <label>
          从{" "}
          <input
            aria-label="从"
            list="code-refs"
            value={inputFrom}
            placeholder={main?.commit ?? ""}
            onChange={(event) => {
              setInputFrom(event.target.value);
              go({ from: event.target.value });
            }}
          />
        </label>
        <label>
          到{" "}
          <input
            aria-label="到"
            list="code-refs"
            value={inputTo}
            placeholder={here?.commit ?? ""}
            onChange={(event) => {
              setInputTo(event.target.value);
              go({ to: event.target.value });
            }}
          />
        </label>
        <datalist id="code-refs">
          {(refs.data?.refs ?? []).map((ref) => (
            <option key={ref.commit} value={ref.commit}>
              {ref.name} {ref.short} {ref.subject}
            </option>
          ))}
        </datalist>
      </div>
      {equal ? (
        <p className="muted">两个提交相同，没有差异。</p>
      ) : diff.error ? (
        <p role="alert">{diff.error.message}</p>
      ) : !data ? (
        <p className="muted">正在读取</p>
      ) : (
        <div className="diff-layout">
          <section className="diff-files" aria-label="改动的文件">
            <p className="muted">
              {data.files.length} 个文件 {data.more && "改动很多，只显示前 500 个文件。"}
            </p>
            <ul>
              {data.files.map((file) => (
                <li key={file.path}>
                  <button
                    type="button"
                    className={file.path === path ? "diff-file on" : "diff-file"}
                    aria-current={file.path === path ? "true" : undefined}
                    onClick={() => go({ path: file.path })}
                  >
                    <span className="name" title={file.path}>
                      {file.path}
                    </span>
                    {file.was && <span className="muted"> 原来是 {file.was}</span>}
                    <span className="muted">{CHANGE[file.change] ?? file.change}</span>
                    <span className="num plus">{file.added != null && `+${file.added}`}</span>
                    <span className="num minus">{file.deleted != null && `−${file.deleted}`}</span>
                  </button>
                </li>
              ))}
            </ul>
          </section>
          <div className="diff-body">
            {selected ? (
              <>
                <h2>{selected.path}</h2>
                {sideError ? (
                  <p role="alert">{sideError.message}</p>
                ) : loadingSides ? (
                  <p className="muted">正在读取</p>
                ) : binary ? (
                  <p className="muted">不是文本文件。</p>
                ) : needsUnified ? (
                  unified.error ? (
                    <p role="alert">{unified.error.message}</p>
                  ) : !unified.data ? (
                    <p className="muted">正在读取</p>
                  ) : unified.data.more ? (
                    <>
                      <p className="muted">差异太大，只显示前 512 KB。</p>
                      {unified.data.diff ? (
                        editor ? (
                          <EditorHost mod={editor} kind="plain" text={unified.data.diff} path={selected.path} dark={dark} />
                        ) : (
                          <p className="muted">正在读取</p>
                        )
                      ) : (
                        <p className="muted">没有差异。</p>
                      )}
                    </>
                  ) : !unified.data.diff ? (
                    <p className="muted">没有差异。</p>
                  ) : editor ? (
                    <EditorHost mod={editor} kind="plain" text={unified.data.diff} path={selected.path} dark={dark} />
                  ) : (
                    <p className="muted">正在读取</p>
                  )
                ) : (
                  <>
                    <SideNotice left={left.data} right={right.data} />
                    {editor ? (
                      <EditorHost mod={editor} kind="diff" original={whole?.original ?? ""} modified={whole?.modified ?? ""} path={selected.path} dark={dark} />
                    ) : (
                      <p className="muted">正在读取</p>
                    )}
                  </>
                )}
              </>
            ) : (
              <p className="muted">选一个文件看它的差异。</p>
            )}
          </div>
        </div>
      )}
    </div>
  );
}
