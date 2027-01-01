import { expect, test } from "vitest";
import { fileUri, INITIALIZE_PARAMS, LspClient, MARKER_OWNER, normalizeHover, normalizeLocations, pathOfUri, type Marker, type MarkerAdapter, type SocketLike } from "../code/lsp";

class FakeSocket implements SocketLike {
  sent: Record<string, unknown>[] = [];
  closed = false;
  onopen: ((event?: unknown) => void) | null = null;
  onmessage: ((event: { data: string }) => void) | null = null;
  onclose: ((event: { code?: number; reason?: string }) => void) | null = null;
  onerror: ((event?: unknown) => void) | null = null;
  send(data: string) {
    this.sent.push(JSON.parse(data));
  }
  close() {
    this.closed = true;
    this.onclose?.({ code: 1000, reason: "" });
  }
  open() {
    this.onopen?.();
  }
  receive(message: unknown) {
    this.onmessage?.({ data: JSON.stringify(message) });
  }
  last(method?: string) {
    const list = method ? this.sent.filter((m) => m.method === method) : this.sent;
    return list.at(-1);
  }
}

function makeClient(place = "main") {
  let socket: FakeSocket | null = null;
  const sets: { owner: string; uri: string; markers: Marker[] }[] = [];
  const clears: { owner: string; uri?: string }[] = [];
  const markers: MarkerAdapter = {
    set: (owner, uri, list) => void sets.push({ owner, uri, markers: list }),
    clear: (owner, uri) => void clears.push({ owner, uri }),
  };
  const closed: string[] = [];
  const diagnostics: unknown[] = [];
  let ready = 0;
  const client = new LspClient({
    place,
    createSocket: (url) => {
      expect(url).toContain(`/api/lsp?place=${place}`);
      socket = new FakeSocket();
      return socket;
    },
    markers,
    onDiagnostics: (list) => void diagnostics.push(list),
    onClose: (reason) => void closed.push(reason),
    onReady: () => void ready++,
  });
  return { client, socket: socket! as FakeSocket, sets, clears, closed, diagnostics, isReady: () => ready };
}

const URI = "file:///repo/src/payroll.cbl";
const OTHER = "file:///repo/src/other.cbl";

function handshake(harness: ReturnType<typeof makeClient>) {
  harness.socket.open();
  const init = harness.socket.last("initialize")!;
  expect(init).toBeTruthy();
  harness.socket.receive({ jsonrpc: "2.0", id: init.id, result: { capabilities: {} } });
}

test("initialize, initialized and didOpen/didClose on switch", () => {
  const harness = makeClient("main");
  harness.client.openDocument(URI, "       DISPLAY 1");
  harness.socket.open();
  const init = harness.socket.last("initialize")!;
  const params = init.params as { rootUri: unknown; workspaceFolders: unknown; capabilities: { workspace?: { didChangeWatchedFiles?: unknown } } };
  expect(params.rootUri).toBeNull();
  expect(params.workspaceFolders).toBeNull();
  expect(params.capabilities.workspace?.didChangeWatchedFiles).toBeUndefined();
  expect(INITIALIZE_PARAMS.capabilities.workspace).toEqual({ configuration: false, workspaceFolders: false });
  harness.socket.receive({ jsonrpc: "2.0", id: init.id, result: { capabilities: {} } });
  expect(harness.socket.last("initialized")).toBeTruthy();
  const opened = harness.socket.last("textDocument/didOpen")!;
  expect(opened.params).toEqual({ textDocument: { uri: URI, languageId: "cobol", version: 1, text: "       DISPLAY 1" } });
  expect(harness.isReady()).toBe(1);

  harness.client.openDocument(OTHER, "       DISPLAY 2");
  expect(harness.socket.last("textDocument/didClose")!.params).toEqual({ textDocument: { uri: URI } });
  expect(harness.socket.last("textDocument/didOpen")!.params).toEqual({ textDocument: { uri: OTHER, languageId: "cobol", version: 1, text: "       DISPLAY 2" } });
  expect(harness.clears.some((c) => c.owner === MARKER_OWNER && c.uri === URI)).toBe(true);
});

test("the same file with another text after a refresh sends didClose then didOpen; the same text sends nothing", () => {
  const harness = makeClient();
  handshake(harness);
  harness.client.openDocument(URI, "       DISPLAY 1");
  const sent = harness.socket.sent.length;
  harness.client.openDocument(URI, "       DISPLAY 1");
  expect(harness.socket.sent).toHaveLength(sent);
  harness.client.openDocument(URI, "       DISPLAY 2");
  const added = harness.socket.sent.slice(sent);
  expect(added.map((m) => m.method)).toEqual(["textDocument/didClose", "textDocument/didOpen"]);
  expect(added[0]!.params).toEqual({ textDocument: { uri: URI } });
  expect(added[1]!.params).toEqual({ textDocument: { uri: URI, languageId: "cobol", version: 1, text: "       DISPLAY 2" } });
  expect(harness.clears.some((c) => c.owner === MARKER_OWNER && c.uri === URI)).toBe(true);
});

test("publishDiagnostics becomes cobaltite markers; other URIs are ignored", () => {
  const harness = makeClient();
  handshake(harness);
  harness.client.openDocument(URI, "text");
  const at = (line: number, character: number) => ({ line, character });
  harness.socket.receive({
    jsonrpc: "2.0",
    method: "textDocument/publishDiagnostics",
    params: {
      uri: URI,
      diagnostics: [
        { range: { start: at(0, 0), end: at(0, 3) }, severity: 1, code: "175", source: "cobaltite", message: "bad" },
        { range: { start: at(1, 2), end: at(1, 4) }, severity: 2, message: "warn" },
        { range: { start: at(2, 0), end: at(2, 1) }, severity: 3, message: "info" },
        { range: { start: at(3, 0), end: at(3, 1) }, severity: 4, message: "hint" },
      ],
    },
  });
  expect(harness.sets).toHaveLength(1);
  const set = harness.sets[0]!;
  expect(set.owner).toBe("cobaltite");
  expect(set.uri).toBe(URI);
  expect(set.markers.map((m) => [m.severity, m.source, m.startLineNumber, m.startColumn, m.message, m.code])).toEqual([
    [8, "cobaltite", 1, 1, "bad", "175"],
    [4, "cobaltite", 2, 3, "warn", undefined],
    [2, "cobaltite", 3, 1, "info", undefined],
    [1, "cobaltite", 4, 1, "hint", undefined],
  ]);
  harness.socket.receive({
    jsonrpc: "2.0",
    method: "textDocument/publishDiagnostics",
    params: { uri: OTHER, diagnostics: [{ range: { start: at(0, 0), end: at(0, 1) }, severity: 1, message: "other" }] },
  });
  expect(harness.sets).toHaveLength(1);
});

test("definition, hover and documentSymbol requests", async () => {
  const harness = makeClient();
  handshake(harness);
  harness.client.openDocument(URI, "text");
  const location = { uri: URI, range: { start: { line: 4, character: 3 }, end: { line: 4, character: 8 } } };
  const another = { uri: OTHER, range: { start: { line: 9, character: 0 }, end: { line: 9, character: 2 } } };
  const asked = harness.client.definition(URI, { line: 4, character: 3 });
  const request = harness.socket.last("textDocument/definition")!;
  expect(request.params).toEqual({ textDocument: { uri: URI }, position: { line: 4, character: 3 } });
  harness.socket.receive({ jsonrpc: "2.0", id: request.id, result: [location, another] });
  expect(await asked).toEqual([location, another]);
  expect(normalizeLocations(location)).toEqual([location]);
  expect(normalizeLocations(null)).toEqual([]);

  const hovered = harness.client.hover(URI, { line: 1, character: 2 });
  const hover = harness.socket.last("textDocument/hover")!;
  harness.socket.receive({ jsonrpc: "2.0", id: hover.id, result: { contents: { kind: "markdown", value: "**DISPLAY**" }, range: location.range } });
  expect(await hovered).toEqual({ contents: "**DISPLAY**", range: location.range });
  expect(normalizeHover(null)).toBeNull();
  expect(normalizeHover({ contents: ["a", { language: "cobol", value: "DISPLAY" }] })?.contents).toBe("a\n\n```cobol\nDISPLAY\n```");

  const symbols = harness.client.documentSymbol(URI);
  const symbolRequest = harness.socket.last("textDocument/documentSymbol")!;
  expect(symbolRequest.params).toEqual({ textDocument: { uri: URI } });
  harness.socket.receive({ jsonrpc: "2.0", id: symbolRequest.id, result: [{ name: "PAYROLL", kind: 2, children: [{ name: "INNER", kind: 2 }] }] });
  expect(await symbols).toEqual([{ name: "PAYROLL", kind: 2, children: [{ name: "INNER", kind: 2 }] }]);
});

test("server requests are answered null, configuration as []", () => {
  const harness = makeClient();
  handshake(harness);
  harness.socket.receive({ jsonrpc: "2.0", id: "a", method: "workspace/configuration", params: { items: [{}] } });
  harness.socket.receive({ jsonrpc: "2.0", id: "b", method: "client/registerCapability", params: {} });
  harness.socket.receive({ jsonrpc: "2.0", id: "c", method: "window/workDoneProgress/create", params: {} });
  const answer = (id: string) => harness.socket.sent.find((m) => m.id === id);
  expect(answer("a")).toEqual({ jsonrpc: "2.0", id: "a", result: [] });
  expect(answer("b")).toEqual({ jsonrpc: "2.0", id: "b", result: null });
  expect(answer("c")).toEqual({ jsonrpc: "2.0", id: "c", result: null });
});

test("a close or error clears markers and gives the reason; manual close gives no banner", () => {
  const first = makeClient();
  handshake(first);
  first.client.openDocument(URI, "text");
  first.socket.onclose?.({ code: 1011, reason: "语言服务退出了。" });
  expect(first.closed).toEqual(["语言服务退出了。"]);
  expect(first.clears.at(-1)?.owner).toBe("cobaltite");
  expect(first.diagnostics.at(-1)).toEqual([]);

  const second = makeClient();
  second.socket.onerror?.();
  expect(second.closed).toEqual(["连接失败"]);

  const third = makeClient();
  handshake(third);
  third.client.openDocument(URI, "text");
  third.client.close();
  expect(third.socket.closed).toBe(true);
  expect(third.closed).toEqual([]);
  expect(third.clears.at(-1)?.owner).toBe("cobaltite");
  expect(third.client.isAlive).toBe(false);
});

test("file URIs", () => {
  expect(fileUri("/repo", "src/a b.cbl")).toBe("file:///repo/src/a%20b.cbl");
  expect(pathOfUri("file:///repo/src/a%20b.cbl")).toBe("/repo/src/a b.cbl");
  expect(pathOfUri("https://x/y")).toBeNull();
});
