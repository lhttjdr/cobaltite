import { Button, Tooltip } from "@mantine/core";
import { Link } from "@tanstack/react-router";
import { useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";
import { canWrite, newKey, useChange } from "../api/change";
import { useCodeFile, useCodeGraph, type GraphAnswer, type Place } from "../api/code";
import { useIssue } from "../api/client";
import { linesOf, WHERE } from "../file";
import { MentionArea, useChoices, workedAt, written } from "../mention";
import { issueOf, READ_ONLY } from "../ui";
import { groupControl, groupData, programsOf } from "./graph";
import { isCobol, languageOf } from "./language";
import type { EditorHandle, LspClient, LspDiagnostic, LspLocation, LspHover, LspPosition } from "./editor";
import type { LspSymbol } from "./lsp";

type EditorModule = typeof import("./editor");

export interface ReadProps {
  place: Place | undefined;
  placeId: string;
  path: string;
  line?: string | number;
  of?: string;
  rev?: string;
  dark: boolean;
  onNavigate: (patch: { place?: string; path?: string; line?: number | string; of?: string; rev?: string }) => void;
  onShowDiff: () => void;
}

const MASKED_NOTE = "文件里有不能显示的词（已遮住）；语言服务和诊断不显示。";
const SEVERITY: Record<number, string> = { 1: "错误", 2: "警告", 3: "信息", 4: "提示" };

export function ReadView({ place, placeId, path, line, of, rev, dark, onNavigate, onShowDiff }: ReadProps) {
  const at = rev ? { path, rev } : { path, tree: placeId };
  const query = useCodeFile(at, path !== "");
  const file = query.data;
  const [mod, setMod] = useState<EditorModule | null>(null);
  const container = useRef<HTMLDivElement>(null);
  const handleRef = useRef<EditorHandle | null>(null);
  const lspRef = useRef<LspClient | null>(null);
  const openUriRef = useRef<string | null>(null);
  const rootRef = useRef<string | null>(null);
  const pathRef = useRef<string>("");
  const [lspTick, setLspTick] = useState(0);
  const createdTick = useRef(-1);
  const [banner, setBanner] = useState<string | null>(null);
  const [lspLive, setLspLive] = useState(false);
  const [diagnostics, setDiagnostics] = useState<LspDiagnostic[]>([]);
  const [cursor, setCursor] = useState(1);
  const [panel, setPanel] = useState<"problems" | "graph" | null>(null);
  const [alert, setAlert] = useState<string | null>(null);
  const [defMenu, setDefMenu] = useState<{ entries: { location: LspLocation; label: string }[]; at?: { x: number; y: number } } | null>(null);
  const menuRef = useRef<HTMLDivElement>(null);
  const [menuBox, setMenuBox] = useState<{ w: number; h: number } | null>(null);
  const hasText = file?.text != null;
  const marked = linesOf(line);
  const lineKey = `${marked?.[0] ?? ""}-${marked?.[1] ?? ""}`;
  const commitView = !!rev;
  const item: string | undefined = commitView ? of : (of ?? place?.issue ?? undefined);
  const comment = useLineComment(item, file?.path);

  // The editor module (Monaco, the COBOL tokenizer and the LSP client) loads only when a file with text opens.
  useEffect(() => {
    if (!hasText || mod) return;
    let alive = true;
    import("./editor").then((loaded) => {
      if (alive) setMod(loaded);
    });
    return () => {
      alive = false;
    };
  }, [hasText, mod]);

  // A COBOL file of a place (not a commit view) may use the language service.
  const wanted = path !== "" && isCobol(path) && !rev;

  useEffect(() => {
    if (!mod) return;
    const stop = () => {
      if (lspRef.current) {
        const old = lspRef.current;
        lspRef.current = null;
        old.close();
      }
      openUriRef.current = null;
      setBanner(null);
      setDiagnostics([]);
      setLspLive(false);
    };
    const current = lspRef.current;
    // A session belongs to one place; another file of the same place switches its document instead.
    if (current && (current.place !== placeId || !wanted)) stop();
    if (!file) {
      // While the next file is read the session stays (DESIGN.md 9.14: didClose then didOpen on another file).
      if (wanted && query.isLoading) return;
      stop();
      return;
    }
    if (!wanted || file.text == null || file.masked || file.more || !place) {
      stop();
      return;
    }
    const root = place.root;
    const uri = mod.fileUri(root, file.path);
    const live = lspRef.current;
    if (live && live.place === placeId && live.isAlive && createdTick.current === lspTick) {
      openUriRef.current = uri;
      rootRef.current = root;
      pathRef.current = file.path;
      // The same file after a refresh may have another text: the client sends didClose then didOpen.
      live.openDocument(uri, file.text);
      return;
    }
    live?.close();
    setBanner(null);
    setDiagnostics([]);
    const client = new mod.LspClient({
      place: placeId,
      markers: mod.markers,
      onDiagnostics: (list) => setDiagnostics(list),
      onClose: (reason) => {
        setBanner(reason);
        setLspLive(false);
        setDiagnostics([]);
      },
      onReady: () => {
        setBanner(null);
        setLspLive(true);
      },
    });
    lspRef.current = client;
    createdTick.current = lspTick;
    openUriRef.current = uri;
    rootRef.current = root;
    pathRef.current = file.path;
    setLspLive(true);
    client.openDocument(uri, file.text);
  }, [mod, placeId, place?.root, path, wanted, file?.path, file?.text, file?.masked, file?.more, query.isLoading, rev, lspTick]);

  useEffect(
    () => () => {
      lspRef.current?.close();
      lspRef.current = null;
    },
    [],
  );

  useEffect(() => {
    setPanel(null);
    setAlert(null);
    setDefMenu(null);
  }, [path, placeId, rev]);

  function actOnLocation(location: LspLocation) {
    const lineNumber = location.range.start.line + 1;
    if (location.uri === openUriRef.current) {
      handleRef.current?.reveal(lineNumber, location.range.start.character + 1);
      return;
    }
    const decoded = mod?.pathOfUri(location.uri) ?? null;
    const root = rootRef.current;
    const base = root ? (root.endsWith("/") ? root : `${root}/`) : null;
    if (decoded && base && decoded.startsWith(base)) {
      onNavigate({ place: placeId, path: decoded.slice(base.length), line: lineNumber });
      return;
    }
    setAlert(`定义在 ${location.uri}:${lineNumber}。`);
  }

  function showDefinitions(locations: LspLocation[], at?: { x: number; y: number }) {
    if (!locations.length) return;
    if (locations.length === 1) {
      actOnLocation(locations[0]!);
      return;
    }
    const root = rootRef.current;
    const base = root ? (root.endsWith("/") ? root : `${root}/`) : null;
    setDefMenu({
      at,
      entries: locations.map((location) => {
        const lineNumber = location.range.start.line + 1;
        let label = `${location.uri}:${lineNumber}`;
        if (location.uri === openUriRef.current) label = `${pathRef.current}:${lineNumber}`;
        else {
          const decoded = mod?.pathOfUri(location.uri) ?? null;
          if (decoded && base && decoded.startsWith(base)) label = `${decoded.slice(base.length)}:${lineNumber}`;
        }
        return { location, label };
      }),
    });
  }

  const callbacks = useRef({
    onCursorLine: (value: number) => {
      setCursor(value);
    },
    onDefinitionRequest: (position: LspPosition): Promise<LspLocation[]> => {
      const client = lspRef.current;
      const uri = openUriRef.current;
      if (!client || !uri) return Promise.resolve([]);
      return client.definition(uri, position).catch(() => []);
    },
    onDefinitionResult: (locations: LspLocation[], at?: { x: number; y: number }) => showDefinitions(locations, at),
    onHoverRequest: (position: LspPosition): Promise<LspHover | null> => {
      const client = lspRef.current;
      const uri = openUriRef.current;
      if (!client || !uri) return Promise.resolve(null);
      return client.hover(uri, position).catch(() => null);
    },
  });
  callbacks.current.onDefinitionResult = showDefinitions;

  const textShown = file?.text ?? null;
  const pathShown = file?.path ?? "";
  useEffect(() => {
    if (!mod || textShown == null || !container.current) return;
    const made = mod.mountEditor({
      container: container.current,
      path: pathShown,
      text: textShown,
      language: languageOf(pathShown),
      dark,
      line: marked,
      ariaLabel: pathShown,
      onCursorLine: (value) => callbacks.current.onCursorLine(value),
      onDefinitionRequest: (position) => callbacks.current.onDefinitionRequest(position),
      onDefinitionResult: (locations, at) => callbacks.current.onDefinitionResult(locations, at),
      onHoverRequest: (position) => callbacks.current.onHoverRequest(position),
    });
    handleRef.current = made;
    return () => {
      if (handleRef.current === made) handleRef.current = null;
      made.dispose();
    };
  }, [mod, pathShown, textShown, placeId, rev, lineKey]);

  useEffect(() => {
    handleRef.current?.setTheme(dark);
  }, [dark]);

  useLayoutEffect(() => {
    if (!defMenu) {
      setMenuBox(null);
      return;
    }
    const el = menuRef.current;
    if (!el) return;
    const r = el.getBoundingClientRect();
    setMenuBox((old) => (old && old.w === r.width && old.h === r.height ? old : { w: r.width, h: r.height }));
  }, [defMenu]);

  if (!path) return <p className="muted">在左边选一个文件</p>;
  if (!file) {
    if (query.error) {
      return (
        <div className="code-main">
          <p role="alert">{query.error.message}</p>
        </div>
      );
    }
    return (
      <div className="code-main">
        <p className="muted">正在读取</p>
      </div>
    );
  }
  const parts = file.path.split("/");
  const name = parts.at(-1) ?? file.path;
  const folder = parts.slice(0, -1).join(" / ");
  const live = lspLive && lspRef.current != null && banner == null;
  const client = lspRef.current;
  const openUri = openUriRef.current;
  const cutNote = `文件太大，只显示前 2000 行（共 ${file.lines} 行）；语言服务没有连接。`;
  const where = commitView ? `提交 ${file.rev ?? rev} 里的内容（只读）` : file.where === "branch" ? `提交 ${file.rev} 里的内容` : WHERE[file.where] ?? file.where;

  return (
    <div className="code-main">
      <p className="crumb">{folder}</p>
      <div className="title">
        <h1>{name}</h1>
        <Link
          to="/file"
          search={commitView ? { path: file.path, line, of, rev: rev ?? file.rev } : { path: file.path, line, of, tree: placeId }}
        >
          在阅读器里打开
        </Link>
      </div>
      <p className="muted">{where}</p>
      <div className="code-bar">
        <Button size="xs" variant={panel === "problems" ? "filled" : "light"} aria-expanded={panel === "problems"} onClick={() => setPanel(panel === "problems" ? null : "problems")}>
          问题 {diagnostics.length}
        </Button>
        <Button size="xs" variant={panel === "graph" ? "filled" : "light"} aria-expanded={panel === "graph"} onClick={() => setPanel(panel === "graph" ? null : "graph")}>
          流程图和数据流
        </Button>
        <Button size="xs" variant="light" onClick={onShowDiff}>
          查看差异
        </Button>
        <span className="code-spacer" />
        <span className="muted">第 {cursor} 行</span>
        {item && file.text != null ? (
          <LineCommentButton comment={comment} item={item} line={cursor} />
        ) : (
          <Tooltip label="从事项或工作树的代码画面可以评论" disabled={false} withinPortal>
            <span className="comment-off" title="从事项或工作树的代码画面可以评论">
              <Button size="xs" variant="light" disabled>
                评论这一行
              </Button>
            </span>
          </Tooltip>
        )}
      </div>
      {banner && (
        <div className="stale" role="alert">
          语言服务没有连接：{banner}{" "}
          <Button size="compact-xs" variant="subtle" onClick={() => setLspTick((n) => n + 1)}>
            重试语言服务
          </Button>
        </div>
      )}
      {alert && (
        <p role="alert" className="stale">
          {alert}
        </p>
      )}
      {defMenu && (
        <div ref={menuRef} className="def-menu" role="menu" aria-label={`${defMenu.entries.length} 处定义`} style={defMenuStyle(defMenu.at, menuBox)}>
          <div className="def-title">{defMenu.entries.length} 处定义</div>
          {defMenu.entries.map((entry, index) => (
            <button
              key={`${entry.label}-${index}`}
              type="button"
              role="menuitem"
              className="def-item"
              onClick={() => {
                actOnLocation(entry.location);
                setDefMenu(null);
              }}
            >
              {entry.label}
            </button>
          ))}
        </div>
      )}
      {file.text == null ? (
        <>
          <p className="muted">{file.note ?? "这里不能显示这个文件。"}</p>
          {panel === "problems" && <Problems diagnostics={diagnostics} onReveal={(l, c) => handleRef.current?.reveal(l, c)} />}
          {panel === "graph" && (
            <GraphPanel path={file.path} placeId={placeId} rev={rev} live={live} client={client} uri={openUri} onReveal={(l) => handleRef.current?.reveal(l)} />
          )}
        </>
      ) : (
        <>
          {file.masked && <p className="muted">{MASKED_NOTE}</p>}
          {file.more && <p className="muted">{cutNote}</p>}
          {file.note && <p className="muted">{file.note}</p>}
          <div ref={container} className="code-editor" />
          {comment.open && item && <LineComposer comment={comment} item={item} path={file.path} />}
          {panel === "problems" && <Problems diagnostics={diagnostics} onReveal={(l, c) => handleRef.current?.reveal(l, c)} />}
          {panel === "graph" && (
            <GraphPanel path={file.path} placeId={placeId} rev={rev} live={live} client={client} uri={openUri} onReveal={(l) => handleRef.current?.reveal(l)} />
          )}
        </>
      )}
    </div>
  );
}

export function Problems({ diagnostics, onReveal }: { diagnostics: LspDiagnostic[]; onReveal: (line: number, column: number) => void }) {
  if (!diagnostics.length) return <section className="code-panel" aria-label="问题"><p className="muted">没有问题。</p></section>;
  return (
    <section className="code-panel" aria-label="问题">
      <ul className="problems">
        {diagnostics.map((d, n) => {
          const line = d.range.start.line + 1;
          const column = d.range.start.character + 1;
          const severity = SEVERITY[d.severity ?? 1] ?? "错误";
          return (
            <li key={n}>
              <button type="button" className="problem" onClick={() => onReveal(line, column)}>
                <span className={`sev sev-${d.severity ?? 1}`}>{severity}</span>{" "}
                <span className="pos">{line}:{column}</span>{" "}
                <span>{d.message}</span>
                {d.code != null && (
                  <>
                    {" "}
                    <span className="muted">{String(d.code)}</span>
                  </>
                )}
              </button>
            </li>
          );
        })}
      </ul>
    </section>
  );
}

function GraphPanel({
  path,
  placeId,
  rev,
  live,
  client,
  uri,
  onReveal,
}: {
  path: string;
  placeId: string;
  rev?: string;
  live: boolean;
  client: LspClient | null;
  uri: string | null;
  onReveal: (line: number) => void;
}) {
  const [programs, setPrograms] = useState<string[] | null>(null);
  const [loading, setLoading] = useState(false);
  const [symbolError, setSymbolError] = useState<string | null>(null);
  const [chosen, setChosen] = useState<string | null>(null);
  const [tab, setTab] = useState<"control" | "data" | "raw">("control");
  const cobol = isCobol(path) && !rev;
  const active = cobol && live && client != null && uri != null;
  const graph = useCodeGraph(chosen ? path : undefined, placeId, chosen);

  useEffect(() => {
    setPrograms(null);
    setChosen(null);
    setSymbolError(null);
    setLoading(false);
    setTab("control");
  }, [path, placeId, rev, client]);

  useEffect(() => {
    if (!active || !client || !uri || programs != null) return;
    let alive = true;
    setLoading(true);
    client
      .documentSymbol(uri)
      .then((symbols: LspSymbol[]) => {
        if (!alive) return;
        setPrograms(programsOf(symbols));
        setLoading(false);
      })
      .catch((error: Error) => {
        if (!alive) return;
        setSymbolError(error.message || "读不到程序");
        setPrograms([]);
        setLoading(false);
      });
    return () => {
      alive = false;
    };
  }, [active, client, uri, programs]);

  let body: React.ReactNode;
  if (!cobol) body = <p className="muted">只有 COBOL 程序有流程图。</p>;
  else if (!active) body = <p className="muted">流程图需要语言服务列出程序（cobaltite-lsp 没有连接）。</p>;
  else if (loading) body = <p className="muted">正在读取</p>;
  else if (symbolError) body = <p role="alert">{symbolError}</p>;
  else if (programs && programs.length === 0) body = <p className="muted">这个文件里没有 COBOL 程序。</p>;
  else if (!programs) body = <p className="muted">正在读取</p>;
  else
    body = (
      <>
        <div className="graph-programs" role="group" aria-label="程序">
          {programs.map((name) => (
            <Button key={name} size="xs" variant={chosen === name ? "filled" : "light"} onClick={() => setChosen(name)}>
              {name}
            </Button>
          ))}
        </div>
        {chosen && graph.isLoading && <p className="muted">正在分析</p>}
        {chosen && graph.error && <p role="alert">{graph.error.message}</p>}
        {chosen && graph.data && <GraphView data={graph.data} path={path} tab={tab} setTab={setTab} onReveal={onReveal} />}
      </>
    );
  return (
    <section className="code-panel graph-panel" aria-label="流程图和数据流">
      {body}
    </section>
  );
}

function GraphView({
  data,
  path,
  tab,
  setTab,
  onReveal,
}: {
  data: GraphAnswer;
  path: string;
  tab: "control" | "data" | "raw";
  setTab: (tab: "control" | "data" | "raw") => void;
  onReveal: (line: number) => void;
}) {
  const control = useMemo(() => groupControl(data.nodes, data.edges), [data]);
  const flow = useMemo(() => groupData(data.nodes, data.edges), [data]);
  const reveal = (line: number | null) => {
    if (line != null) onReveal(line);
  };
  return (
    <div className="graph-view" data-path={path}>
      {data.notice && <p className="stale">{data.notice}</p>}
      <div className="graph-tabs" role="tablist" aria-label="图">
        {(
          [
            ["control", "控制流"],
            ["data", "数据流"],
            ["raw", "原始 JSON"],
          ] as const
        ).map(([key, label]) => (
          <button key={key} type="button" role="tab" aria-selected={tab === key} className={tab === key ? "on" : undefined} onClick={() => setTab(key)}>
            {label}
          </button>
        ))}
      </div>
      {tab === "control" && (
        <div role="tabpanel" aria-label="控制流">
          {control.groups.map((group, gi) => (
            <section key={`${group.name}-${gi}`} className="graph-group">
              <h4>{group.name}</h4>
              {group.blocks.map((block) => (
                <div key={block.id} className="graph-block">
                  <div className="block-id muted">{block.id}</div>
                  {block.statements.map((statement) => (
                    <button key={statement.id} type="button" className="graph-statement" onClick={() => reveal(statement.line)}>
                      <span className="muted">{statement.line ?? ""}</span> <b>{statement.verb}</b> {statement.text}
                    </button>
                  ))}
                  {block.edges.map((edge, ei) => (
                    <div key={ei} className="graph-edge">
                      FLOWS_TO {edge.case} → {edge.targetLabel}
                    </div>
                  ))}
                </div>
              ))}
            </section>
          ))}
        </div>
      )}
      {tab === "data" && (
        <div role="tabpanel" aria-label="数据流">
          <h4>USES</h4>
          <ul className="graph-uses">
            {flow.uses.map((use, n) => (
              <li key={n}>
                <button type="button" className="graph-statement" onClick={() => reveal(use.statement.line)}>
                  <span className="muted">{use.statement.line ?? ""}</span> <b>{use.statement.verb}</b> {use.statement.text}
                </button>
                <span className="muted"> → </span>
                <span>{use.itemName}</span> <span className="muted">USES {use.access}</span>
              </li>
            ))}
          </ul>
          <h4>Definitions</h4>
          <div className="graph-definitions">
            {flow.definitions.map((definition) => (
              <div key={definition.id} className="graph-definition">
                <div className="def-item-name">{definition.itemName}</div>
                <div>
                  <span className="muted">DEFINES_INTO </span>
                  {definition.writes.map((write) => (
                    <button key={write.id} type="button" className="graph-statement" onClick={() => reveal(write.line)}>
                      <span className="muted">{write.line ?? ""}</span> <b>{write.verb}</b> {write.text}
                    </button>
                  ))}
                </div>
                <div>
                  <span className="muted">REACHES </span>
                  {definition.reads.map((read) => (
                    <button key={read.id} type="button" className="graph-statement" onClick={() => reveal(read.line)}>
                      <span className="muted">{read.line ?? ""}</span> <b>{read.verb}</b> {read.text}
                    </button>
                  ))}
                </div>
              </div>
            ))}
          </div>
        </div>
      )}
      {tab === "raw" && (
        <pre className="graph-raw" role="tabpanel" aria-label="原始 JSON">
          {JSON.stringify({ nodes: data.nodes, edges: data.edges }, null, 2)}
        </pre>
      )}
    </div>
  );
}

/** One line comment of the item: the chooser of members, the permission and the mutation (DESIGN.md 9.14). */
function useLineComment(item: string | undefined, path: string | undefined) {
  const issue = useIssue(item ? issueOf(item) : "", !!item).data;
  const worked = useMemo(() => (issue ? workedAt(issue) : { users: new Set<string>(), roles: new Map() }), [issue]);
  const { all, empty } = useChoices(worked);
  const write = !!issue && canWrite(issue.head);
  const reason = write ? null : READ_ONLY;
  const [open, setOpen] = useState(false);
  const [openLine, setOpenLine] = useState(1);
  const [words, setWords] = useState("");
  const [key, setKey] = useState(newKey);
  const [commented, setCommented] = useState(false);
  const send = useChange(() => {
    setOpen(false);
    setCommented(true);
    setWords("");
    setKey(newKey());
  });
  useEffect(() => {
    setCommented(false);
    setOpen(false);
    setWords("");
  }, [item, path]);
  return { all, empty, write, reason, open, setOpen, openLine, setOpenLine, words, setWords, key, setKey, commented, send };
}

type CommentState = ReturnType<typeof useLineComment>;

function LineCommentButton({ comment, item, line }: { comment: CommentState; item: string; line: number }) {
  return (
    <>
      <Tooltip label={comment.reason ?? ""} disabled={!comment.reason} withinPortal>
        <span className="comment-off" title={comment.reason ?? undefined}>
          <Button
            size="xs"
            variant="light"
            disabled={!comment.write}
            onClick={() => {
              comment.setOpenLine(line);
              comment.setOpen(true);
            }}
          >
            评论这一行
          </Button>
        </span>
      </Tooltip>
      {comment.commented && (
        <Link to={item.includes("-") ? "/task/$id" : "/issue/$id"} params={{ id: item }}>
          在 {item} 的评论里
        </Link>
      )}
    </>
  );
}

function LineComposer({ comment, item, path }: { comment: CommentState; item: string; path: string }) {
  const { openLine, words, key, send } = comment;
  return (
    <form
      className="composer"
      onSubmit={(event) => {
        event.preventDefault();
        if (!comment.write || !words.trim()) return;
        send.mutate({ change: { what: "comment", item, text: `${path}:${openLine} ${written(words.trim(), comment.all)}` }, key });
      }}
    >
      <p>评论 {path}:{openLine}</p>
      <MentionArea
        all={comment.all}
        empty={comment.empty}
        aria-label={`评论 ${path}:${openLine}`}
        value={words}
        disabled={!comment.write}
        autosize
        minRows={2}
        onText={(value) => {
          comment.setWords(value);
          comment.setKey(newKey());
        }}
      />
      {send.error && (
        <p className="refused" role="alert">
          {send.error.message}
        </p>
      )}
      <Button type="submit" size="xs" disabled={!comment.write || !words.trim()} loading={send.isPending}>
        发送
      </Button>
      <Button type="button" size="xs" variant="subtle" onClick={() => comment.setOpen(false)}>
        取消
      </Button>
    </form>
  );
}

/** The definitions menu opens at the cursor's pixel point (fixed), kept inside the window by its measured size. */
function defMenuStyle(at?: { x: number; y: number }, box?: { w: number; h: number } | null): React.CSSProperties | undefined {
  if (!at) return undefined;
  const width = typeof window === "undefined" ? 1024 : window.innerWidth;
  const height = typeof window === "undefined" ? 768 : window.innerHeight;
  const w = box?.w || 240;
  const h = box?.h || 0;
  const left = Math.max(4, Math.min(at.x, width - 4 - w));
  let top = Math.max(4, at.y);
  if (top + h > height - 4) {
    const above = at.y - h;
    top = above >= 4 ? above : Math.max(4, height - 4 - h);
  }
  return { left, top };
}
