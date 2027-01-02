import { MantineProvider } from "@mantine/core";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { createMemoryHistory, createRouter, RouterProvider } from "@tanstack/react-router";
import { act, cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, expect, test, vi } from "vitest";
import { linesOf } from "../file";
import { routeTree } from "../routes";
import { delivery, head as fixtureHead, workflow } from "./fixture";

const mock = vi.hoisted(() => {
  type Any = any;
  const state: Any = { editors: [], diffs: [], clients: [], markers: [] };
  class FakeLspClient {
    place: string;
    isAlive = true;
    openUri: string | null = null;
    opts: Any;
    symbols: Any[] = [];
    definitionResult: Any[] = [];
    hoverResult: Any = null;
    symbolsCalls = 0;
    opens: { uri: string; text: string }[] = [];
    closedCalls = 0;
    constructor(opts: Any) {
      this.opts = opts;
      this.place = opts.place;
      state.clients.push(this);
    }
    openDocument(uri: string, text: string) {
      if (this.openUri === uri && this.text === text) return;
      if (this.openUri) {
        this.opts.markers?.clear("cobaltite", this.openUri);
        this.opts.onDiagnostics?.([]);
      }
      this.opens.push({ uri, text });
      this.openUri = uri;
      this.text = text;
    }
    close() {
      this.closedCalls += 1;
      this.isAlive = false;
      this.openUri = null;
      this.opts.markers?.clear("cobaltite");
      this.opts.onDiagnostics?.([]);
    }
    definition(uri: string, position: Any) {
      this.definitionCalls = [...(this.definitionCalls ?? []), { uri, position }];
      return Promise.resolve(this.definitionResult);
    }
    hover() {
      return Promise.resolve(this.hoverResult);
    }
    documentSymbol() {
      this.symbolsCalls += 1;
      return Promise.resolve(this.symbols);
    }
    emitDiagnostics(list: Any[]) {
      this.opts.onDiagnostics?.(list);
    }
    ready() {
      this.opts.onReady?.();
    }
    fail(reason: string) {
      this.isAlive = false;
      this.opts.onClose?.(reason);
    }
    text?: string;
    definitionCalls?: Any[];
  }
  const markers = {
    set: (owner: string, uri: string, list: Any[]) => state.markers.push({ set: true, owner, uri, list }),
    clear: (owner: string, uri?: string) => state.markers.push({ clear: true, owner, uri }),
  };
  const fileUri = (root: string, path: string) => `file://${`${root.replace(/\/+$/, "")}/${path}`.split("/").map(encodeURIComponent).join("/")}`;
  const pathOfUri = (uri: string) => (uri.startsWith("file://") ? decodeURIComponent(uri.slice(7)) : null);
  const mountEditor = (options: Any) => {
    const host = document.createElement("div");
    host.className = "fake-editor";
    host.textContent = options.text;
    host.dataset.path = options.path;
    host.dataset.language = options.language ?? "";
    host.dataset.readonly = "true";
    host.setAttribute("aria-label", options.ariaLabel ?? options.path);
    options.container.appendChild(host);
    const record: Any = { options, host, disposed: false, reveals: [], themes: [] };
    const handle = {
      dispose() {
        record.disposed = true;
        host.remove();
      },
      setTheme(dark: boolean) {
        record.themes.push(dark);
      },
      reveal(line: number, column = 1) {
        record.reveals.push([line, column]);
      },
    };
    state.editors.push(record);
    return handle;
  };
  const mountDiffEditor = (options: Any) => {
    const host = document.createElement("div");
    host.className = "fake-diff-editor";
    host.dataset.path = options.path;
    host.dataset.original = options.original;
    host.dataset.modified = options.modified;
    options.container.appendChild(host);
    const record: Any = { options, host, disposed: false };
    const handle = {
      dispose() {
        record.disposed = true;
        host.remove();
      },
      setTheme() {},
      reveal() {},
    };
    state.diffs.push(record);
    return handle;
  };
  return { state, FakeLspClient, module: { LspClient: FakeLspClient, markers, fileUri, pathOfUri, mountEditor, mountDiffEditor } };
});

vi.mock("../code/editor", () => mock.module);

const COMMIT_A = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const COMMIT_B = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const COMMIT_C = "cccccccccccccccccccccccccccccccccccccccc";

type FileAnswer = Record<string, unknown>;
type World = {
  places: Record<string, unknown>[];
  placesError: string | null;
  treeError: Record<string, string>;
  refs: Record<string, unknown>[];
  diffFiles: Record<string, unknown>[];
  diffMore: boolean;
  diffError: { status: number; message: string } | null;
  graphError: { status: number; message: string } | null;
  graph: Record<string, unknown>;
  files: Record<string, FileAnswer>;
  revFiles: Record<string, FileAnswer>;
  fileError: string | null;
  issueHead: { mode: string; read_at: number };
  commentError: string | null;
  commentRequests: { url: string; headers: Record<string, string>; body: Record<string, unknown> }[];
  requests: { url: string; method: string }[];
  symbols: unknown[];
  unified: Record<string, { diff: string; more: boolean }>;
};


function fileAnswer(path: string, more: Partial<FileAnswer> = {}): FileAnswer {
  const text = typeof more.text === "string" ? more.text : `       DISPLAY "HI"\n`;
  const lineCount = text === "" ? 0 : text.split("\n").length;
  return {
    path,
    where: "working",
    rev: null,
    commit: null,
    size: text.length,
    lines: lineCount,
    from: 1,
    to: lineCount,
    text,
    more: false,
    binary: false,
    masked: false,
    page: null,
    change: null,
    note: null,
    ...more,
  };
}

let world: World;

function freshWorld(): World {
  return {
    places: [
      { id: "main", kind: "main", label: "main", root: "/repo", branch: "main", commit: COMMIT_A, issue: null },
      { id: "koopa-rs-t0001", kind: "worktree", label: "koopa-rs-t0001", root: "/repo-wt", branch: "t0001", commit: COMMIT_B, issue: "T0001" },
    ],
    placesError: null,
    treeError: {},
    refs: [
      { name: "t0001", commit: COMMIT_B, short: COMMIT_B.slice(0, 10), at: 200, subject: "branch work" },
      { name: "main", commit: COMMIT_A, short: COMMIT_A.slice(0, 10), at: 100, subject: "main work" },
    ],
    diffFiles: [
      { path: "src/payroll.cbl", was: null, change: "changed", added: 2, deleted: 1 },
      { path: "src/new.cbl", was: null, change: "added", added: 3, deleted: null },
      { path: "src/gone.cbl", was: null, change: "deleted", added: null, deleted: 3 },
      { path: "src/renamed.cbl", was: "src/old.cbl", change: "renamed", added: 1, deleted: 1 },
    ],
    diffMore: false,
    diffError: null,
    graphError: null,
    graph: {
      path: "src/payroll.cbl",
      place: "main",
      program: "PAYROLL",
      project: "/repo",
      nodes: [
        { type: "node", id: "program:PAYROLL", labels: ["Program"], properties: { name: "PAYROLL" } },
        { type: "node", id: "paragraph:PAYROLL/MAIN", labels: ["Paragraph"], properties: { name: "MAIN" } },
        { type: "node", id: "block:1", labels: ["BasicBlock"], properties: { statements: ["statement:1", "statement:2"] } },
        { type: "node", id: "block:2", labels: ["BasicBlock"], properties: { statements: ["statement:3"] } },
        { type: "node", id: "statement:1", labels: ["Statement"], properties: { verb: "MOVE", text: "MOVE 1 TO A", line: 1 } },
        { type: "node", id: "statement:2", labels: ["Statement"], properties: { verb: "DISPLAY", text: "DISPLAY A", line: 2 } },
        { type: "node", id: "statement:3", labels: ["Statement"], properties: { verb: "GOBACK", text: "GOBACK", line: 3 } },
        { type: "node", id: "item:A", labels: ["DataItem"], properties: { name: "A", line: 1 } },
        { type: "node", id: "definitions:1", labels: ["Definitions"], properties: { item: "item:A" } },
      ],
      edges: [
        { type: "relationship", label: "HAS_BLOCK", start: { id: "paragraph:PAYROLL/MAIN" }, end: { id: "block:1" } },
        { type: "relationship", label: "HAS_BLOCK", start: { id: "paragraph:PAYROLL/MAIN" }, end: { id: "block:2" } },
        { type: "relationship", label: "FLOWS_TO", start: { id: "block:1" }, end: { id: "block:2" }, properties: { case: "next" } },
        { type: "relationship", label: "USES", start: { id: "statement:1" }, end: { id: "item:A" }, properties: { access: "write" } },
        { type: "relationship", label: "DEFINES_INTO", start: { id: "statement:1" }, end: { id: "definitions:1" } },
        { type: "relationship", label: "REACHES", start: { id: "definitions:1" }, end: { id: "statement:2" } },
      ],
      counts: { nodes: 9, edges: 6 },
      more: false,
      notice: null,
    },
    files: {
      "src/payroll.cbl": fileAnswer("src/payroll.cbl", { text: "       DISPLAY \"HI\"\n       MOVE 1 TO A\n" }),
      "src/plain.rs": fileAnswer("src/plain.rs", { text: "fn main() {}\n" }),
      "src/other.cbl": fileAnswer("src/other.cbl", { text: "       DISPLAY \"OTHER\"\n" }),
      "src/masked.cbl": fileAnswer("src/masked.cbl", { masked: true, text: "       DISPLAY \"▇▇▇\"\n" }),
      "src/big.cbl": fileAnswer("src/big.cbl", { more: true, lines: 2500, to: 2000, text: "       DISPLAY 1\n" }),
      "src/bin.cbl": { ...fileAnswer("src/bin.cbl"), text: null, binary: true, note: "不是文本文件。", lines: null, from: null, to: null },
      "src/manual.cbl": { ...fileAnswer("src/manual.cbl"), text: null, binary: false, note: "厂商手册不在公开仓库里，这里只写名字，不显示内容。", lines: null, from: null, to: null },
    },
    revFiles: {},
    fileError: null,
    issueHead: { mode: "service", read_at: 1 },
    commentError: null,
    commentRequests: [],
    requests: [],
    symbols: [{ name: "PAYROLL", kind: 2, children: [] }],
    unified: {},
    ...{},
  };
}

function treeEntries(dir: string): unknown[] {
  if (dir === "") {
    return [
      { name: "bad", path: "bad", kind: "dir" },
      { name: "src", path: "src", kind: "dir" },
      { name: "README.md", path: "README.md", kind: "file" },
    ];
  }
  if (dir === "src") {
    return [
      { name: "big.cbl", path: "src/big.cbl", kind: "file" },
      { name: "bin.cbl", path: "src/bin.cbl", kind: "file" },
      { name: "manual.cbl", path: "src/manual.cbl", kind: "file" },
      { name: "masked.cbl", path: "src/masked.cbl", kind: "file" },
      { name: "other.cbl", path: "src/other.cbl", kind: "file" },
      { name: "payroll.cbl", path: "src/payroll.cbl", kind: "file" },
      { name: "plain.rs", path: "src/plain.rs", kind: "file" },
    ];
  }
  if (dir === "bad") return [];
  return [];
}

function reply(status: number, body: unknown) {
  return {
    ok: status >= 200 && status < 300,
    status,
    json: async () => body,
  } as Response;
}

function installFetch() {
  globalThis.fetch = (async (input: string, init?: RequestInit) => {
    const url = new URL(input, "http://127.0.0.1:8766");
    const method = init?.method ?? "GET";
    world.requests.push({ url: url.pathname + url.search, method });
    if (url.pathname === "/api/code/places") {
      if (world.placesError) return reply(500, { error: "internal", message: world.placesError });
      return reply(200, { places: world.places });
    }
    if (url.pathname === "/api/code/tree") {
      const place = url.searchParams.get("place") ?? "";
      const dir = url.searchParams.get("dir") ?? "";
      if (!world.places.some((p) => p.id === place)) return reply(404, { error: "not_found", message: `没有这个位置：${place}。` });
      if (world.treeError[dir]) return reply(500, { error: "internal", message: world.treeError[dir] });
      return reply(200, { place, dir, entries: treeEntries(dir) });
    }
    if (url.pathname === "/api/code/refs") return reply(200, { refs: world.refs });
    if (url.pathname === "/api/code/diff") {
      if (world.diffError) return reply(world.diffError.status, { error: "not_found", message: world.diffError.message });
      const from = url.searchParams.get("from") ?? "";
      const to = url.searchParams.get("to") ?? "";
      const path = url.searchParams.get("path");
      if (!/^[0-9a-f]{4,40}$/.test(from)) return reply(400, { error: "bad_request", message: "from is the number of a commit." });
      if (!/^[0-9a-f]{4,40}$/.test(to)) return reply(400, { error: "bad_request", message: "to is the number of a commit." });
      const side = (id: string) => ({ id, short: id.slice(0, 10), at: 1, subject: `subject ${id.slice(0, 4)}` });
      const base = { from: side(from), to: side(to), files: from === to ? [] : world.diffFiles, more: from === to ? false : world.diffMore };
      if (path) {
        const special = world.unified[path];
        return reply(200, {
          ...base,
          path,
          diff: special ? special.diff : "@@ -1 +1 @@\n-old\n+new",
          more: (special?.more ?? false) || base.more,
        });
      }
      return reply(200, base);
    }
    if (url.pathname === "/api/code/graph") {
      if (world.graphError) return reply(world.graphError.status, { error: "bad_request", message: world.graphError.message });
      const path = url.searchParams.get("path") ?? "";
      const place = url.searchParams.get("tree") ?? "";
      const program = url.searchParams.get("program") ?? "";
      return reply(200, { ...world.graph, path, place, program });
    }
    if (url.pathname === "/api/file") {
      const path = url.searchParams.get("path") ?? "";
      const rev = url.searchParams.get("rev");
      const tree = url.searchParams.get("tree");
      if (world.fileError) return reply(404, { error: "not_found", message: world.fileError });
      if (rev) {
        const found = world.revFiles[`${rev}:${path}`] ?? world.revFiles[path];
        if (found) return reply(200, found);
        const text = `at ${rev.slice(0, 4)} ${path}\n`;
        return reply(200, fileAnswer(path, { where: "branch", rev: rev.slice(0, 10), commit: rev, text, lines: 1, to: 1 }));
      }
      const found = world.files[path];
      if (!found) return reply(404, { error: "not_found", message: "没有这个文件。" });
      const where = tree === "koopa-rs-t0001" ? "worktree" : "working";
      return reply(200, { ...found, where: found.where === "branch" ? "branch" : where });
    }
    if (url.pathname === "/api/issues/T0001" || url.pathname === "/api/issues/T0002") {
      const id = url.pathname.split("/").at(-1)!;
      return reply(200, { ...delivery, id, head: { ...fixtureHead, ...world.issueHead }, comments: [], sections: [] });
    }
    if (url.pathname === "/api/people") {
      return reply(200, {
        head: { ...fixtureHead, ...world.issueHead },
        people: [{ id: "lin-zhou", name: "林舟", role: { id: "pm", label: "项目经理" }, good_at: [], active: true, version: 1, state: "free", task: null, kind: null, since: null, sign: null, in_file: true }],
        roles: [],
        epics: [],
      });
    }
    if (url.pathname === "/api/workflow") return reply(200, workflow);
    if (url.pathname.startsWith("/api/items/") && url.pathname.endsWith("/comments") && method === "POST") {
      const id = url.pathname.split("/")[3]!;
      const headers: Record<string, string> = {};
      new Headers(init?.headers as HeadersInit).forEach((value, key) => (headers[key.toLowerCase()] = value));
      const body = JSON.parse(String(init?.body ?? "{}"));
      world.commentRequests.push({ url: id, headers, body });
      if (world.commentError) return reply(422, { error: "private_text", message: world.commentError });
      return reply(200, { id, number: 1, change: 1 });
    }
    if (url.pathname === "/api/resolve") return reply(200, { words: {} });
    return reply(404, { error: "not_found", message: `没有 ${url.pathname}。` });
  }) as typeof fetch;
}

beforeEach(() => {
  world = freshWorld();
  mock.state.editors.length = 0;
  mock.state.diffs.length = 0;
  mock.state.clients.length = 0;
  mock.state.markers.length = 0;
  installFetch();
  Element.prototype.scrollIntoView = () => {};
});

function open(path: string) {
  const router = createRouter({ routeTree, history: createMemoryHistory({ initialEntries: [path] }) });
  render(
    <MantineProvider env="test">
      <QueryClientProvider client={new QueryClient({ defaultOptions: { queries: { retry: false } } })}>
        <RouterProvider router={router as never} />
      </QueryClientProvider>
    </MantineProvider>,
  );
  return router;
}

const lastEditor = () => mock.state.editors.at(-1);
const lastClient = () => mock.state.clients.at(-1);
const askedUrls = (pathname: string) => world.requests.filter((r) => r.url.startsWith(pathname)).map((r) => new URL(r.url, "http://x"));
const search = (router: ReturnType<typeof open>) => router.state.location.search as Record<string, unknown>;

async function openFile(path: string) {
  const name = path.split("/").at(-1)!;
  fireEvent.click(await screen.findByRole("button", { name: "展开 src" }));
  fireEvent.click(await screen.findByRole("button", { name }));
  await screen.findByText(name, { selector: "h1" });
}

test("linesOf and menu and route", async () => {
  expect([linesOf("42"), linesOf("120-130"), linesOf(-1), linesOf("x")]).toEqual([[42, 42], [120, 130], null, null]);
  const router = open("/code");
  const menu = await screen.findByRole("link", { name: "代码" });
  expect(menu.getAttribute("href")).toBe("/code");
  expect(await screen.findByLabelText("位置")).toBeTruthy();
  expect((screen.getByLabelText("位置") as HTMLSelectElement).value).toBe("main");
  expect(await screen.findByRole("button", { name: "src" })).toBeTruthy();
  expect(await screen.findByText("在左边选一个文件")).toBeTruthy();
  await waitFor(() => expect(askedUrls("/api/code/tree").some((u) => u.searchParams.get("place") === "main")).toBe(true));
  expect(mock.state.editors).toHaveLength(0);
  expect(search(router).place).toBe("main");
});

test("open a COBOL file from the tree: where label, read-only editor, path in the address", async () => {
  const router = open("/code");
  await openFile("src/payroll.cbl");
  await waitFor(() => expect(lastEditor()).toBeTruthy());
  expect(search(router).path).toBe("src/payroll.cbl");
  expect(askedUrls("/api/file").some((u) => u.searchParams.get("path") === "src/payroll.cbl" && u.searchParams.get("tree") === "main")).toBe(true);
  expect(screen.getByText("main 里的文件（磁盘上的内容）")).toBeTruthy();
  const editor = lastEditor()!;
  expect([editor.host.dataset.readonly, editor.host.getAttribute("aria-label"), editor.host.dataset.language]).toEqual(["true", "src/payroll.cbl", "cobol"]);
  expect(editor.host.textContent).toContain("DISPLAY");
  expect(lastClient().openUri).toBe("file:///repo/src/payroll.cbl");
});

test("a line in the address highlights and reveals it", async () => {
  open("/code?path=src%2Fpayroll.cbl&line=2");
  await waitFor(() => expect(lastEditor()).toBeTruthy());
  expect(lastEditor()!.options.line).toEqual([2, 2]);
});

test("file refusal shows an alert with no editor and no socket", async () => {
  world.fileError = "没有这个文件。";
  open("/code?path=src%2Fpayroll.cbl");
  expect((await screen.findByRole("alert")).textContent).toBe("没有这个文件。");
  expect(mock.state.editors).toHaveLength(0);
  expect(mock.state.clients).toHaveLength(0);
});

test("masked, big, binary and manual files open no socket", async () => {
  for (const [path, note] of [
    ["src/masked.cbl", "文件里有不能显示的词（已遮住）；语言服务和诊断不显示。"],
    ["src/big.cbl", "文件太大，只显示前 2000 行（共 2500 行）；语言服务没有连接。"],
  ] as const) {
    mock.state.editors.length = 0;
    mock.state.clients.length = 0;
    const { unmount } = render(
      <MantineProvider env="test">
        <QueryClientProvider client={new QueryClient({ defaultOptions: { queries: { retry: false } } })}>
          <RouterProvider router={createRouter({ routeTree, history: createMemoryHistory({ initialEntries: [`/code?path=${encodeURIComponent(path)}`] }) }) as never} />
        </QueryClientProvider>
      </MantineProvider>,
    );
    expect(await screen.findByText(note)).toBeTruthy();
    expect(mock.state.editors.length).toBe(1);
    expect(mock.state.clients).toHaveLength(0);
    unmount();
  }
  for (const [path, note] of [
    ["src/bin.cbl", "不是文本文件。"],
    ["src/manual.cbl", "厂商手册不在公开仓库里，这里只写名字，不显示内容。"],
  ] as const) {
    mock.state.editors.length = 0;
    const { unmount } = render(
      <MantineProvider env="test">
        <QueryClientProvider client={new QueryClient({ defaultOptions: { queries: { retry: false } } })}>
          <RouterProvider router={createRouter({ routeTree, history: createMemoryHistory({ initialEntries: [`/code?path=${encodeURIComponent(path)}`] }) }) as never} />
        </QueryClientProvider>
      </MantineProvider>,
    );
    expect(await screen.findByText(note)).toBeTruthy();
    expect(mock.state.editors).toHaveLength(0);
    expect(mock.state.clients).toHaveLength(0);
    unmount();
  }
});

test("place select switches to a worktree and shows its issue", async () => {
  const router = open("/code");
  await screen.findByLabelText("位置");
  await screen.findByRole("option", { name: "koopa-rs-t0001（T0001）" });
  fireEvent.change(screen.getByLabelText("位置"), { target: { value: "koopa-rs-t0001" } });
  await waitFor(() => expect(search(router).place).toBe("koopa-rs-t0001"));
  expect(search(router).path).toBeUndefined();
  await waitFor(() => expect(askedUrls("/api/code/tree").some((u) => u.searchParams.get("place") === "koopa-rs-t0001")).toBe(true));
  expect(await screen.findByRole("link", { name: "T0001" })).toBeTruthy();
  await openFile("src/payroll.cbl");
  await waitFor(() => expect(lastEditor()).toBeTruthy());
  expect(askedUrls("/api/file").some((u) => u.searchParams.get("tree") === "koopa-rs-t0001")).toBe(true);
  expect(screen.getByText("工作树里的文件（磁盘上的内容）")).toBeTruthy();
});

test("of chooses the worktree of its issue when no place is in the address", async () => {
  const router = open("/code?of=T0001-2");
  await waitFor(() => expect(search(router).place).toBe("koopa-rs-t0001"));
  await waitFor(() => expect(askedUrls("/api/code/tree").some((u) => u.searchParams.get("place") === "koopa-rs-t0001")).toBe(true));
});

test("places refusal keeps main and its tree working", async () => {
  world.placesError = "places 坏了";
  open("/code");
  expect((await screen.findByRole("alert")).textContent).toBe("places 坏了");
  expect((screen.getByLabelText("位置") as HTMLSelectElement).value).toBe("main");
  expect((screen.getByLabelText("位置") as HTMLSelectElement).options.length).toBe(1);
  await waitFor(() => expect(askedUrls("/api/code/tree").some((u) => u.searchParams.get("place") === "main")).toBe(true));
  expect(await screen.findByRole("button", { name: "src" })).toBeTruthy();
});

test("tree refusal shows an alert in the tree and the tree stays usable", async () => {
  world.treeError["bad"] = "读不了这个文件夹";
  open("/code");
  fireEvent.click(await screen.findByRole("button", { name: "展开 bad" }));
  expect(await screen.findByRole("alert")).toBeTruthy();
  expect(screen.getByRole("alert").textContent).toBe("读不了这个文件夹");
  await openFile("src/payroll.cbl");
  await waitFor(() => expect(lastEditor()).toBeTruthy());
});

test("commit view: rev in the address, crumb, no socket, no graph, /file link, tree keeps rev", async () => {
  const router = open(`/code?path=src%2Fpayroll.cbl&rev=${COMMIT_C}`);
  await waitFor(() => expect(mock.state.editors.length).toBe(1));
  const file = askedUrls("/api/file")[0]!;
  expect([file.searchParams.get("path"), file.searchParams.get("rev"), file.searchParams.get("tree")]).toEqual(["src/payroll.cbl", COMMIT_C, null]);
  expect(screen.getByText("提交 cccccccccc 里的内容（只读）")).toBeTruthy();
  expect(mock.state.clients).toHaveLength(0);
  fireEvent.click(screen.getByRole("button", { name: "流程图和数据流" }));
  expect(await screen.findByText("只有 COBOL 程序有流程图。")).toBeTruthy();
  const openLink = screen.getByRole("link", { name: "在阅读器里打开" });
  const href = new URL(openLink.getAttribute("href") ?? "", "http://x");
  expect([href.pathname, href.searchParams.get("rev"), href.searchParams.get("tree")]).toEqual(["/file", COMMIT_C, null]);
  expect((screen.getByRole("button", { name: "评论这一行" }) as HTMLButtonElement).disabled).toBe(true);
  const before = askedUrls("/api/file").length;
  fireEvent.click(await screen.findByRole("button", { name: "plain.rs" }));
  await waitFor(() => expect(askedUrls("/api/file").length).toBeGreaterThan(before));
  expect(search(router).rev).toBe(COMMIT_C);
  expect(search(router).path).toBe("src/plain.rs");
});

test("a non-COBOL file opens as plaintext with no socket, closing a COBOL session", async () => {
  open("/code?path=src%2Fpayroll.cbl");
  await waitFor(() => expect(lastClient()).toBeTruthy());
  const client = lastClient();
  expect(lastEditor()!.host.dataset.language).toBe("cobol");
  fireEvent.click(await screen.findByRole("button", { name: "plain.rs" }));
  await waitFor(() => expect(lastEditor()!.host.dataset.path).toBe("src/plain.rs"));
  expect(lastEditor()!.host.dataset.language).toBe("plaintext");
  expect(client.isAlive).toBe(false);
  expect(mock.state.clients).toHaveLength(1);
  fireEvent.click(screen.getByRole("button", { name: "流程图和数据流" }));
  expect(await screen.findByText("只有 COBOL 程序有流程图。")).toBeTruthy();
});

test("LSP banner, retry, diagnostics panel and definition navigation", async () => {
  world.files["src/other.cbl"] = fileAnswer("src/other.cbl", { text: "       DISPLAY \"OTHER\"\n" });
  const router = open("/code?path=src%2Fpayroll.cbl");
  await waitFor(() => expect(lastClient()).toBeTruthy());
  const client = lastClient();
  expect(client.place).toBe("main");
  const editor = lastEditor()!;
  expect(editor.options.ariaLabel).toBe("src/payroll.cbl");
  expect(client.openUri).toBe("file:///repo/src/payroll.cbl");

  act(() =>
    client.emitDiagnostics([
      { range: { start: { line: 1, character: 2 }, end: { line: 1, character: 5 } }, severity: 1, code: "175", message: "bad move" },
      { range: { start: { line: 0, character: 0 }, end: { line: 0, character: 1 } }, severity: 2, message: "warn" },
      { range: { start: { line: 0, character: 1 }, end: { line: 0, character: 2 } }, severity: 3, message: "info" },
      { range: { start: { line: 0, character: 2 }, end: { line: 0, character: 3 } }, severity: 4, message: "hint" },
    ]),
  );
  const problemsButton = screen.getByRole("button", { name: "问题 4" });
  fireEvent.click(problemsButton);
  expect(screen.getByText("错误")).toBeTruthy();
  expect(screen.getByText("警告")).toBeTruthy();
  expect(screen.getByText("信息")).toBeTruthy();
  expect(screen.getByText("提示")).toBeTruthy();
  expect(screen.getByText("2:3")).toBeTruthy();
  fireEvent.click(screen.getByRole("button", { name: /错误 2:3 bad move/ }));
  expect(editor.reveals.at(-1)).toEqual([2, 3]);

  act(() => client.fail("语言服务退出了。"));
  expect(await screen.findByText("语言服务没有连接：语言服务退出了。")).toBeTruthy();
  expect(lastEditor()!.host.isConnected).toBe(true);
  fireEvent.click(screen.getByRole("button", { name: "重试语言服务" }));
  await waitFor(() => expect(mock.state.clients.length).toBe(2));
  expect(lastClient().openUri).toBe("file:///repo/src/payroll.cbl");
  act(() => lastClient().fail("连接失败"));
  expect(await screen.findByText("语言服务没有连接：连接失败")).toBeTruthy();
  fireEvent.click(screen.getByRole("button", { name: "重试语言服务" }));
  await waitFor(() => expect(mock.state.clients.length).toBe(3));
  act(() => lastClient().ready());
  await waitFor(() => expect(screen.queryByText(/语言服务没有连接/)).toBeNull());
  act(() => lastClient().emitDiagnostics([{ range: { start: { line: 0, character: 0 }, end: { line: 0, character: 1 } }, severity: 1, message: "fresh" }]));
  expect(await screen.findByRole("button", { name: "问题 1" })).toBeTruthy();

  const definitionRequest = lastEditor()!.options.onDefinitionRequest({ line: 0, character: 0 });
  expect(lastClient().definitionCalls?.at(-1)).toEqual({ uri: "file:///repo/src/payroll.cbl", position: { line: 0, character: 0 } });
  await definitionRequest;
  lastEditor()!.options.onDefinitionResult([]);
  expect(screen.queryByRole("menu")).toBeNull();

  act(() =>
    lastEditor()!.options.onDefinitionResult([
      { uri: "file:///repo/src/payroll.cbl", range: { start: { line: 1, character: 0 }, end: { line: 1, character: 3 } } },
    ]),
  );
  expect(lastEditor()!.reveals.at(-1)).toEqual([2, 1]);

  act(() =>
    lastEditor()!.options.onDefinitionResult([
      { uri: "file:///repo/src/other.cbl", range: { start: { line: 1, character: 0 }, end: { line: 1, character: 1 } } },
    ]),
  );
  await waitFor(() => expect(search(router).path).toBe("src/other.cbl"));
  expect(search(router).line).toBe(2);
  expect(search(router).place).toBe("main");
  await waitFor(() => expect(askedUrls("/api/file").some((u) => u.searchParams.get("path") === "src/other.cbl" && u.searchParams.get("tree") === "main")).toBe(true));
});

test("several definitions offer a menu; a location outside the place root is told and not opened", async () => {
  world.files["src/other.cbl"] = fileAnswer("src/other.cbl", { text: "       DISPLAY \"OTHER\"\n" });
  const router = open("/code?path=src%2Fpayroll.cbl");
  await waitFor(() => expect(lastEditor()).toBeTruthy());
  act(() =>
    lastEditor()!.options.onDefinitionResult(
      [
        { uri: "file:///repo/src/payroll.cbl", range: { start: { line: 0, character: 0 }, end: { line: 0, character: 1 } } },
        { uri: "file:///repo/src/other.cbl", range: { start: { line: 2, character: 0 }, end: { line: 2, character: 1 } } },
        { uri: "file:///elsewhere/x.cbl", range: { start: { line: 3, character: 0 }, end: { line: 3, character: 1 } } },
      ],
      { x: 120, y: 80 },
    ),
  );
  const menu = await screen.findByRole("menu", { name: "3 处定义" });
  expect(menu.textContent).toContain("3 处定义");
  expect([menu.style.left, menu.style.top]).toEqual(["120px", "80px"]);
  expect(screen.getByRole("menuitem", { name: "file:///elsewhere/x.cbl:4" })).toBeTruthy();
  fireEvent.click(screen.getByRole("menuitem", { name: "src/other.cbl:3" }));
  await waitFor(() => expect(search(router).path).toBe("src/other.cbl"));
  expect(search(router).line).toBe(3);
});

test("several definitions menu stays inside the window by its measured size", async () => {
  const width = window.innerWidth, height = window.innerHeight;
  const rect = { x: 0, y: 0, left: 0, top: 0, right: 220, bottom: 180, width: 220, height: 180, toJSON: () => ({}) } as DOMRect;
  const spy = vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockImplementation(function (this: HTMLElement) {
    if (this.classList.contains("def-menu")) return rect;
    return { x: 0, y: 0, left: 0, top: 0, right: 0, bottom: 0, width: 0, height: 0, toJSON: () => ({}) } as DOMRect;
  });
  const tall = vi.spyOn(window, "innerHeight", "get").mockReturnValue(height);
  try {
    open("/code?path=src%2Fpayroll.cbl");
    await waitFor(() => expect(lastEditor()).toBeTruthy());
    const show = (at: { x: number; y: number }) =>
      act(() =>
        lastEditor()!.options.onDefinitionResult(
          [
            { uri: "file:///repo/src/payroll.cbl", range: { start: { line: 0, character: 0 }, end: { line: 0, character: 1 } } },
            { uri: "file:///repo/src/other.cbl", range: { start: { line: 1, character: 0 }, end: { line: 1, character: 1 } } },
          ],
          at,
        ),
      );
    // Near the bottom edge the menu flips above the cursor line and keeps its full height inside the window.
    show({ x: width - 5, y: height - 10 });
    let menu = await screen.findByRole("menu", { name: "2 处定义" });
    expect([menu.style.left, menu.style.top]).toEqual([`${width - 4 - 220}px`, `${height - 10 - 180}px`]);
    fireEvent.click(screen.getByRole("menuitem", { name: "src/payroll.cbl:1" }));
    // No room above either (a short window): the top clamps so the bottom stays inside.
    tall.mockReturnValue(300);
    show({ x: 10, y: 150 });
    menu = await screen.findByRole("menu", { name: "2 处定义" });
    expect([menu.style.left, menu.style.top]).toEqual(["10px", "116px"]);
    fireEvent.click(screen.getByRole("menuitem", { name: "src/payroll.cbl:1" }));
    // A menu which fits below the cursor point stays there.
    show({ x: 120, y: 80 });
    menu = await screen.findByRole("menu", { name: "2 处定义" });
    expect([menu.style.left, menu.style.top]).toEqual(["120px", "80px"]);
  } finally {
    spy.mockRestore();
    tall.mockRestore();
  }
});

test("one definition outside the root shows an alert", async () => {
  open("/code?path=src%2Fpayroll.cbl");
  await waitFor(() => expect(lastEditor()).toBeTruthy());
  act(() =>
    lastEditor()!.options.onDefinitionResult([
      { uri: "file:///elsewhere/x.cbl", range: { start: { line: 3, character: 0 }, end: { line: 3, character: 1 } } },
    ]),
  );
  expect((await screen.findByRole("alert")).textContent).toBe("定义在 file:///elsewhere/x.cbl:4。");
});

async function openGraph() {
  const before = mock.state.clients.length;
  open("/code?path=src%2Fpayroll.cbl");
  await waitFor(() => expect(mock.state.clients.length).toBe(before + 1));
  const client = lastClient();
  client.symbols = [{ name: "OUTER", kind: 2, children: [{ name: "INNER", kind: 2 }] }, { name: "PAYROLL", kind: 2 }];
  fireEvent.click(await screen.findByRole("button", { name: "流程图和数据流" }));
  return client;
}

test("graph panel: programs from documentSymbol, control flow, data flow, raw JSON, line click and notice", async () => {
  const client = await openGraph();
  await waitFor(() => expect(client.symbolsCalls).toBe(1));
  expect(await screen.findByRole("button", { name: "OUTER/INNER" })).toBeTruthy();
  expect(screen.getByRole("button", { name: "PAYROLL" })).toBeTruthy();
  expect(askedUrls("/api/code/graph")).toHaveLength(0);
  world.graph.notice = "图太大，只显示前 5000 个顶点和 20000 个边。";
  world.graph.more = true;
  fireEvent.click(screen.getByRole("button", { name: "PAYROLL" }));
  await waitFor(() => expect(askedUrls("/api/code/graph").length).toBe(1));
  const asked = askedUrls("/api/code/graph")[0]!;
  expect([asked.searchParams.get("path"), asked.searchParams.get("tree"), asked.searchParams.get("program")]).toEqual(["src/payroll.cbl", "main", "PAYROLL"]);
  expect(await screen.findByText("图太大，只显示前 5000 个顶点和 20000 个边。")).toBeTruthy();
  expect(await screen.findByText("MOVE 1 TO A")).toBeTruthy();
  expect(screen.getByText("FLOWS_TO next → GOBACK")).toBeTruthy();
  fireEvent.click(screen.getByText("MOVE 1 TO A").closest("button")!);
  expect(lastEditor()!.reveals.at(-1)![0]).toBe(1);
  fireEvent.click(screen.getByRole("tab", { name: "数据流" }));
  expect(screen.getByText("USES")).toBeTruthy();
  expect(screen.getByText("Definitions")).toBeTruthy();
  expect(screen.getByText("DEFINES_INTO")).toBeTruthy();
  expect(screen.getByText("REACHES")).toBeTruthy();
  expect(screen.getAllByText("A").length).toBeGreaterThan(0);
  fireEvent.click(screen.getByRole("tab", { name: "原始 JSON" }));
  expect(screen.getByRole("tabpanel", { name: "原始 JSON" }).textContent).toContain('"block:1"');
});

test("graph panel: no live LSP, live LSP without a program, and a refusal", async () => {
  const first = render(
    <MantineProvider env="test">
      <QueryClientProvider client={new QueryClient({ defaultOptions: { queries: { retry: false } } })}>
        <RouterProvider router={createRouter({ routeTree, history: createMemoryHistory({ initialEntries: ["/code?path=src%2Fmasked.cbl"] }) }) as never} />
      </QueryClientProvider>
    </MantineProvider>,
  );
  fireEvent.click(await screen.findByRole("button", { name: "流程图和数据流" }));
  expect(await screen.findByText("流程图需要语言服务列出程序（cobaltite-lsp 没有连接）。")).toBeTruthy();
  first.unmount();
  cleanup();

  const before = mock.state.clients.length;
  open("/code?path=src%2Fpayroll.cbl");
  await waitFor(() => expect(mock.state.clients.length).toBe(before + 1));
  lastClient().symbols = [{ name: "COPYBOOK", kind: 13 }];
  fireEvent.click(await screen.findByRole("button", { name: "流程图和数据流" }));
  expect(await screen.findByText("这个文件里没有 COBOL 程序。")).toBeTruthy();
  expect(askedUrls("/api/code/graph")).toHaveLength(0);
  cleanup();

  world.graphError = { status: 400, message: "cobaltite analyze 失败：a unit has PROGRAM-ID X in two files" };
  await openGraph();
  fireEvent.click(await screen.findByRole("button", { name: "PAYROLL" }));
  expect((await screen.findByRole("alert")).textContent).toBe("cobaltite analyze 失败：a unit has PROGRAM-ID X in two files");
});

function lastEditorDiff() {
  return mock.state.diffs.at(-1)!.host as HTMLElement;
}

test("diff view: defaults, equal, list, whole diff, masked, binary, cut, empty, invalid", async () => {
  const router = open("/code?view=diff");
  await waitFor(() => expect(search(router).from).toBe(COMMIT_A));
  await waitFor(() => expect(search(router).to).toBe(COMMIT_A));
  expect(await screen.findByText("两个提交相同，没有差异。")).toBeTruthy();
  expect(askedUrls("/api/code/diff")).toHaveLength(0);
  expect(mock.state.clients).toHaveLength(0);
  expect(screen.queryByRole("button", { name: "评论这一行" })).toBeNull();
  cleanup();

  world.diffMore = true;
  world.revFiles[`${COMMIT_A}:src/payroll.cbl`] = fileAnswer("src/payroll.cbl", { where: "branch", rev: COMMIT_A.slice(0, 10), commit: COMMIT_A, text: "old line\n", lines: 1, to: 1 });
  world.revFiles[`${COMMIT_B}:src/payroll.cbl`] = fileAnswer("src/payroll.cbl", { where: "branch", rev: COMMIT_B.slice(0, 10), commit: COMMIT_B, text: "new line\n", lines: 1, to: 1 });
  world.revFiles[`${COMMIT_B}:src/new.cbl`] = fileAnswer("src/new.cbl", { where: "branch", rev: COMMIT_B.slice(0, 10), commit: COMMIT_B, text: "brand new\n", lines: 1, to: 1 });
  world.revFiles[`${COMMIT_A}:src/gone.cbl`] = fileAnswer("src/gone.cbl", { where: "branch", rev: COMMIT_A.slice(0, 10), commit: COMMIT_A, text: "gone\n", lines: 1, to: 1 });
  world.revFiles[`${COMMIT_A}:src/old.cbl`] = fileAnswer("src/old.cbl", { where: "branch", rev: COMMIT_A.slice(0, 10), commit: COMMIT_A, text: "renamed old\n", lines: 1, to: 1 });
  world.revFiles[`${COMMIT_B}:src/renamed.cbl`] = fileAnswer("src/renamed.cbl", { where: "branch", rev: COMMIT_B.slice(0, 10), commit: COMMIT_B, text: "renamed new\n", lines: 1, to: 1 });
  const second = open(`/code?view=diff&from=${COMMIT_A}&to=${COMMIT_B}`);
  expect(await screen.findByText(/改动很多，只显示前 500 个文件。/)).toBeTruthy();
  await waitFor(() => expect(document.querySelectorAll("#code-refs option").length).toBe(2));
  expect(screen.getByRole("button", { name: /src\/payroll\.cbl.*修改.*\+2.*−1/ })).toBeTruthy();
  expect(screen.getByRole("button", { name: /src\/new\.cbl.*新增.*\+3/ })).toBeTruthy();
  expect(screen.getByRole("button", { name: /src\/gone\.cbl.*删除.*−3/ })).toBeTruthy();
  expect(screen.getByRole("button", { name: /src\/renamed\.cbl.*原来是 src\/old\.cbl.*改名.*\+1.*−1/ })).toBeTruthy();

  fireEvent.click(screen.getByRole("button", { name: /src\/payroll\.cbl/ }));
  await waitFor(() => expect(mock.state.diffs.length).toBe(1));
  expect([lastEditorDiff().dataset.original, lastEditorDiff().dataset.modified]).toEqual(["old line\n", "new line\n"]);
  const leftAsk = askedUrls("/api/file").filter((u) => u.searchParams.get("rev") === COMMIT_A && u.searchParams.get("path") === "src/payroll.cbl");
  const rightAsk = askedUrls("/api/file").filter((u) => u.searchParams.get("rev") === COMMIT_B && u.searchParams.get("path") === "src/payroll.cbl");
  expect([leftAsk.length, rightAsk.length]).toEqual([1, 1]);
  expect(askedUrls("/api/code/diff").some((u) => u.searchParams.get("path"))).toBe(false);

  fireEvent.click(screen.getByRole("button", { name: /src\/new\.cbl/ }));
  await waitFor(() => expect(lastEditorDiff().dataset.modified).toBe("brand new\n"));
  expect(lastEditorDiff().dataset.original).toBe("");
  expect(askedUrls("/api/file").some((u) => u.searchParams.get("rev") === COMMIT_A && u.searchParams.get("path") === "src/new.cbl")).toBe(false);

  world.revFiles[`${COMMIT_B}:src/payroll.cbl`] = { ...world.revFiles[`${COMMIT_B}:src/payroll.cbl`], masked: true };
  fireEvent.click(screen.getByRole("button", { name: /src\/payroll\.cbl/ }));
  expect(await screen.findByText("含有不能显示的词，显示遮住后的内容。")).toBeTruthy();
  expect(mock.state.diffs.at(-1)!.disposed).toBe(false);

  fireEvent.click(screen.getByRole("button", { name: /src\/gone\.cbl/ }));
  await waitFor(() => expect(lastEditorDiff().dataset.original).toBe("gone\n"));
  expect(lastEditorDiff().dataset.modified).toBe("");
  expect(askedUrls("/api/file").some((u) => u.searchParams.get("rev") === COMMIT_B && u.searchParams.get("path") === "src/gone.cbl")).toBe(false);

  fireEvent.click(screen.getByRole("button", { name: /src\/renamed\.cbl/ }));
  await waitFor(() => expect(askedUrls("/api/file").some((u) => u.searchParams.get("rev") === COMMIT_A && u.searchParams.get("path") === "src/old.cbl")).toBe(true));
  await waitFor(() => expect(lastEditorDiff().dataset.modified).toBe("renamed new\n"));
  expect(lastEditorDiff().dataset.original).toBe("renamed old\n");
  expect(search(second).path).toBe("src/renamed.cbl");

  fireEvent.click(screen.getByRole("button", { name: /src\/gone\.cbl/ }));
  await waitFor(() => expect(lastEditorDiff().dataset.original).toBe("gone\n"));
  world.revFiles[`${COMMIT_B}:src/renamed.cbl`] = { ...fileAnswer("src/renamed.cbl"), text: null, binary: true, note: "不是文本文件。", lines: null, from: null, to: null };
  fireEvent.click(screen.getByRole("button", { name: /src\/renamed\.cbl/ }));
  expect(await screen.findByText("不是文本文件。")).toBeTruthy();
  await waitFor(() => expect(document.querySelector(".fake-diff-editor")).toBeNull());
  expect(askedUrls("/api/code/diff").some((u) => u.searchParams.get("path") === "src/renamed.cbl")).toBe(false);
  cleanup();

  world.revFiles[`${COMMIT_A}:src/payroll.cbl`] = { ...fileAnswer("src/payroll.cbl"), more: true, lines: 2500, to: 2000, text: "first\n" };
  world.revFiles[`${COMMIT_B}:src/payroll.cbl`] = fileAnswer("src/payroll.cbl", { where: "branch", rev: COMMIT_B.slice(0, 10), commit: COMMIT_B, text: "new line\n", lines: 1, to: 1 });
  world.unified["src/payroll.cbl"] = { diff: "@@ -1 +1 @@\n-first\n+new", more: true };
  open(`/code?view=diff&from=${COMMIT_A}&to=${COMMIT_B}&path=src%2Fpayroll.cbl`);
  expect(await screen.findByText("差异太大，只显示前 512 KB。")).toBeTruthy();
  await waitFor(() => expect(mock.state.editors.length).toBe(1));
  expect(lastEditor()!.options.text).toBe("@@ -1 +1 @@\n-first\n+new");
  expect(lastEditor()!.options.language).toBe("plaintext");
  expect(askedUrls("/api/code/diff").some((u) => u.searchParams.get("path") === "src/payroll.cbl")).toBe(true);
  cleanup();

  world.unified["src/payroll.cbl"] = { diff: "", more: false };
  open(`/code?view=diff&from=${COMMIT_A}&to=${COMMIT_B}&path=src%2Fpayroll.cbl`);
  expect(await screen.findByText("没有差异。")).toBeTruthy();
  cleanup();

  open(`/code?view=diff&from=nothex&to=${COMMIT_B}`);
  expect((await screen.findByRole("alert")).textContent).toBe("from is the number of a commit.");
  cleanup();

  open(`/code?view=diff&from=${COMMIT_B}&to=${COMMIT_B}`);
  expect(await screen.findByText("两个提交相同，没有差异。")).toBeTruthy();
});

test("diff view on a worktree defaults to the main commit and the place commit", async () => {
  const router = open("/code?view=diff&place=koopa-rs-t0001");
  await waitFor(() => expect(search(router).from).toBe(COMMIT_A));
  await waitFor(() => expect(search(router).to).toBe(COMMIT_B));
  await waitFor(() => expect(askedUrls("/api/code/diff").some((u) => u.searchParams.get("from") === COMMIT_A && u.searchParams.get("to") === COMMIT_B)).toBe(true));
});

test("comment on a line: no item, worktree issue, send, success link, retry same key, mirror mode", async () => {
  open("/code?path=src%2Fpayroll.cbl");
  await waitFor(() => expect(lastEditor()).toBeTruthy());
  const disabled = screen.getByRole("button", { name: "评论这一行" }) as HTMLButtonElement;
  expect(disabled.disabled).toBe(true);
  expect(disabled.closest("span")?.getAttribute("title")).toBe("从事项或工作树的代码画面可以评论");
  cleanup();

  mock.state.editors.length = 0;
  mock.state.clients.length = 0;
  const router = open("/code?path=src%2Fpayroll.cbl&place=koopa-rs-t0001");
  await waitFor(() => expect(lastEditor()).toBeTruthy());
  const button = screen.getByRole("button", { name: "评论这一行" }) as HTMLButtonElement;
  await waitFor(() => expect(button.disabled).toBe(false));
  act(() => lastEditor()!.options.onCursorLine(2));
  expect(await screen.findByText("第 2 行")).toBeTruthy();
  fireEvent.click(button);
  expect(await screen.findByText("评论 src/payroll.cbl:2")).toBeTruthy();
  const editorBox = document.querySelector(".code-editor")!;
  const composerBox = document.querySelector(".composer")!;
  expect(editorBox.compareDocumentPosition(composerBox) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
  fireEvent.change(screen.getByLabelText("评论 src/payroll.cbl:2"), { target: { value: "hello @林舟" } });
  fireEvent.click(screen.getByRole("button", { name: "发送" }));
  await waitFor(() => expect(world.commentRequests).toHaveLength(1));
  const sent = world.commentRequests[0]!;
  expect(sent.url).toBe("T0001");
  expect(sent.headers["x-pm-request"]).toBe("1");
  expect(sent.headers["idempotency-key"]).toBeTruthy();
  expect(sent.body).toEqual({ text: "src/payroll.cbl:2 hello @lin-zhou" });
  const link = await screen.findByRole("link", { name: "在 T0001 的评论里" });
  expect(link.getAttribute("href")).toBe("/issue/T0001");
  expect(screen.queryByLabelText("评论 src/payroll.cbl:2")).toBeNull();
  expect(search(router).path).toBe("src/payroll.cbl");
  cleanup();

  world.commentError = "含有不能写的词。";
  mock.state.editors.length = 0;
  world.commentRequests.length = 0;
  open("/code?path=src%2Fpayroll.cbl&of=T0001-2");
  await waitFor(() => expect(lastEditor()).toBeTruthy());
  const commentButton = screen.getByRole("button", { name: "评论这一行" }) as HTMLButtonElement;
  await waitFor(() => expect(commentButton.disabled).toBe(false));
  fireEvent.click(commentButton);
  fireEvent.change(await screen.findByLabelText("评论 src/payroll.cbl:1"), { target: { value: "again" } });
  fireEvent.click(screen.getByRole("button", { name: "发送" }));
  expect((await screen.findByRole("alert")).textContent).toBe("含有不能写的词。");
  const key = world.commentRequests[0]!.headers["idempotency-key"];
  expect(world.commentRequests[0]!.url).toBe("T0001-2");
  world.commentError = null;
  fireEvent.click(screen.getByRole("button", { name: "发送" }));
  await waitFor(() => expect(world.commentRequests).toHaveLength(2));
  expect(world.commentRequests[1]!.headers["idempotency-key"]).toBe(key);
  expect(world.commentRequests[1]!.url).toBe("T0001-2");
  const taskLink = await screen.findByRole("link", { name: "在 T0001-2 的评论里" });
  expect(taskLink.getAttribute("href")).toBe("/task/T0001-2");
  cleanup();

  world.issueHead.mode = "mirror";
  mock.state.editors.length = 0;
  open("/code?path=src%2Fpayroll.cbl&place=koopa-rs-t0001");
  await waitFor(() => expect(lastEditor()).toBeTruthy());
  await waitFor(() => expect((screen.getByRole("button", { name: "评论这一行" }) as HTMLButtonElement).disabled).toBe(true));
  expect(screen.getByRole("button", { name: "评论这一行" }).closest("span")?.getAttribute("title")).toBe("现在以台账文件为准，切换后可用");
});

test("one definition in another file keeps the address of the new file only", async () => {
  world.files["src/other.cbl"] = fileAnswer("src/other.cbl", { text: "       DISPLAY \"OTHER\"\n" });
  const router = open("/code?path=src%2Fpayroll.cbl&of=T0001&place=main");
  await waitFor(() => expect(lastEditor()).toBeTruthy());
  act(() =>
    lastEditor()!.options.onDefinitionResult([
      { uri: "file:///repo/src/other.cbl", range: { start: { line: 0, character: 0 }, end: { line: 0, character: 1 } } },
    ]),
  );
  await waitFor(() => expect(search(router).path).toBe("src/other.cbl"));
  expect([search(router).place, search(router).line, search(router).of]).toEqual(["main", 1, undefined]);
});

test("the diff button opens the diff view from the main commit to the place commit", async () => {
  const router = open("/code?path=src%2Fpayroll.cbl");
  await waitFor(() => expect(lastEditor()).toBeTruthy());
  fireEvent.click(screen.getByRole("button", { name: "查看差异" }));
  await waitFor(() => expect(search(router).view).toBe("diff"));
  expect([search(router).from, search(router).to, search(router).path]).toEqual([COMMIT_A, COMMIT_A, undefined]);
  expect(await screen.findByText("两个提交相同，没有差异。")).toBeTruthy();
});

test("commit view allows a line comment only when the item is given with of", async () => {
  mock.state.editors.length = 0;
  mock.state.clients.length = 0;
  open(`/code?path=src%2Fpayroll.cbl&rev=${COMMIT_C}&of=T0001`);
  await waitFor(() => expect(lastEditor()).toBeTruthy());
  const button = screen.getByRole("button", { name: "评论这一行" }) as HTMLButtonElement;
  await waitFor(() => expect(button.disabled).toBe(false));
  expect(mock.state.clients).toHaveLength(0);
});

test("diagnostics are cleared when another file opens", async () => {
  const before = mock.state.clients.length;
  open("/code?path=src%2Fpayroll.cbl");
  await waitFor(() => expect(mock.state.clients.length).toBe(before + 1));
  const client = lastClient();
  act(() =>
    client.emitDiagnostics([
      { range: { start: { line: 0, character: 0 }, end: { line: 0, character: 1 } }, severity: 1, message: "old error" },
    ]),
  );
  expect(await screen.findByRole("button", { name: "问题 1" })).toBeTruthy();
  fireEvent.click(screen.getByRole("button", { name: "plain.rs" }));
  await waitFor(() => expect(lastEditor()!.host.dataset.path).toBe("src/plain.rs"));
  expect(await screen.findByRole("button", { name: "问题 0" })).toBeTruthy();
});

test("opening another COBOL file keeps one LSP session and switches the document (didClose then didOpen)", async () => {
  open("/code?path=src%2Fpayroll.cbl");
  await waitFor(() => expect(mock.state.clients.length).toBe(1));
  const client = lastClient();
  expect(client.openUri).toBe("file:///repo/src/payroll.cbl");
  act(() =>
    client.emitDiagnostics([
      { range: { start: { line: 0, character: 0 }, end: { line: 0, character: 1 } }, severity: 1, message: "old error" },
    ]),
  );
  expect(await screen.findByRole("button", { name: "问题 1" })).toBeTruthy();
  fireEvent.click(await screen.findByRole("button", { name: "other.cbl" }));
  await waitFor(() => expect(lastEditor()!.host.dataset.path).toBe("src/other.cbl"));
  await waitFor(() => expect(client.openUri).toBe("file:///repo/src/other.cbl"));
  expect(mock.state.clients).toHaveLength(1);
  expect(client.isAlive).toBe(true);
  expect(client.closedCalls).toBe(0);
  expect(client.opens.map((o: { uri: string }) => o.uri)).toEqual(["file:///repo/src/payroll.cbl", "file:///repo/src/other.cbl"]);
  expect(screen.getByRole("button", { name: "问题 0" })).toBeTruthy();
});

test("refresh of an open file with changed text reopens the document in the same LSP session", async () => {
  open("/code?path=src%2Fpayroll.cbl");
  await waitFor(() => expect(mock.state.clients.length).toBe(1));
  const client = lastClient();
  act(() =>
    client.emitDiagnostics([
      { range: { start: { line: 0, character: 0 }, end: { line: 0, character: 1 } }, severity: 1, message: "old error" },
    ]),
  );
  expect(await screen.findByRole("button", { name: "问题 1" })).toBeTruthy();
  world.files["src/payroll.cbl"] = fileAnswer("src/payroll.cbl", { text: '       DISPLAY "NEW"\n' });
  fireEvent.click(screen.getByRole("button", { name: "刷新" }));
  await waitFor(() => expect(lastEditor()!.host.textContent).toContain("NEW"));
  await waitFor(() => expect(client.text).toBe('       DISPLAY "NEW"\n'));
  expect(mock.state.clients).toHaveLength(1);
  expect(client.closedCalls).toBe(0);
  expect(client.opens.map((o: { uri: string }) => o.uri)).toEqual(["file:///repo/src/payroll.cbl", "file:///repo/src/payroll.cbl"]);
  expect(await screen.findByRole("button", { name: "问题 0" })).toBeTruthy();
});

test("problems: empty text 没有问题。, severity labels, click reveals, cleared on COBOL file switch (C68)", async () => {
  open("/code?path=src%2Fpayroll.cbl");
  await waitFor(() => expect(mock.state.clients.length).toBe(1));
  const client = lastClient();
  fireEvent.click(screen.getByRole("button", { name: "问题 0" }));
  expect(await screen.findByText("没有问题。")).toBeTruthy();
  act(() =>
    client.emitDiagnostics([
      { range: { start: { line: 1, character: 2 }, end: { line: 1, character: 5 } }, severity: 1, code: "175", message: "bad move" },
      { range: { start: { line: 0, character: 0 }, end: { line: 0, character: 1 } }, severity: 2, message: "warn" },
      { range: { start: { line: 0, character: 1 }, end: { line: 0, character: 2 } }, severity: 3, message: "info" },
      { range: { start: { line: 0, character: 2 }, end: { line: 0, character: 3 } }, severity: 4, message: "hint" },
    ]),
  );
  expect(screen.getByRole("button", { name: "问题 4" })).toBeTruthy();
  for (const label of ["错误", "警告", "信息", "提示"]) expect(screen.getByText(label)).toBeTruthy();
  expect(screen.getByText("2:3")).toBeTruthy();
  fireEvent.click(screen.getByRole("button", { name: /错误 2:3 bad move/ }));
  expect(lastEditor()!.reveals.at(-1)).toEqual([2, 3]);
  fireEvent.click(await screen.findByRole("button", { name: "other.cbl" }));
  await waitFor(() => expect(lastEditor()!.host.dataset.path).toBe("src/other.cbl"));
  expect(await screen.findByRole("button", { name: "问题 0" })).toBeTruthy();
  fireEvent.click(screen.getByRole("button", { name: "问题 0" }));
  expect(await screen.findByText("没有问题。")).toBeTruthy();
  expect(mock.state.clients).toHaveLength(1);
});
