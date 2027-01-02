/** The board's own LSP client: JSON-RPC 2.0 over the `/api/lsp` WebSocket (DESIGN.md 9.14, 10.1). */

export const MARKER_OWNER = "cobaltite";

export interface LspPosition {
  line: number;
  character: number;
}

export interface LspRange {
  start: LspPosition;
  end: LspPosition;
}

export interface LspLocation {
  uri: string;
  range: LspRange;
}

export interface LspDiagnostic {
  range: LspRange;
  severity?: number;
  code?: string | number;
  source?: string;
  message: string;
}

export interface LspSymbol {
  name: string;
  kind: number;
  children?: LspSymbol[];
  [key: string]: unknown;
}

export interface LspHover {
  contents: string;
  range?: LspRange;
}

/** A Monaco marker: owner `cobaltite` and source `cobaltite`. Severity is Monaco's (error 8, warning 4, info 2, hint 1). */
export interface Marker {
  severity: number;
  startLineNumber: number;
  startColumn: number;
  endLineNumber: number;
  endColumn: number;
  message: string;
  source: string;
  code?: string;
}

export interface MarkerAdapter {
  set(owner: string, uri: string, markers: Marker[]): void;
  clear(owner: string, uri?: string): void;
}

export interface SocketLike {
  send(data: string): void;
  close(): void;
  onopen: ((event?: unknown) => void) | null;
  onmessage: ((event: { data: string }) => void) | null;
  onclose: ((event: { code?: number; reason?: string }) => void) | null;
  onerror: ((event?: unknown) => void) | null;
}

export interface LspOptions {
  place: string;
  createSocket?: (url: string) => SocketLike;
  markers?: MarkerAdapter;
  onDiagnostics?: (diagnostics: LspDiagnostic[]) => void;
  onClose?: (reason: string) => void;
  onReady?: () => void;
}

export const INITIALIZE_PARAMS = {
  processId: null,
  rootUri: null,
  workspaceFolders: null,
  capabilities: {
    textDocument: {
      synchronization: {},
      publishDiagnostics: {},
      definition: {},
      hover: { contentFormat: ["markdown", "plaintext"] },
      documentSymbol: { hierarchicalDocumentSymbolSupport: true },
    },
    workspace: { configuration: false, workspaceFolders: false },
  },
};

export function lspUrl(place: string): string {
  const secure = typeof location !== "undefined" && location.protocol === "https:";
  const host = typeof location !== "undefined" ? location.host : "127.0.0.1:8766";
  return `${secure ? "wss" : "ws"}://${host}/api/lsp?place=${encodeURIComponent(place)}`;
}

export function fileUri(root: string, path: string): string {
  const full = `${root.replace(/\/+$/, "")}/${path}`;
  return `file://${full.split("/").map(encodeURIComponent).join("/")}`;
}

export function pathOfUri(uri: string): string | null {
  if (!uri.startsWith("file://")) return null;
  const raw = uri.slice("file://".length);
  try {
    return decodeURIComponent(raw);
  } catch {
    return raw;
  }
}

function defaultSocket(url: string): SocketLike {
  const ws = new WebSocket(url);
  const adapter: SocketLike = {
    send: (data) => ws.send(data),
    close: () => ws.close(),
    onopen: null,
    onmessage: null,
    onclose: null,
    onerror: null,
  };
  ws.onopen = () => adapter.onopen?.();
  ws.onmessage = (event) => adapter.onmessage?.({ data: typeof event.data === "string" ? event.data : "" });
  ws.onclose = (event) => adapter.onclose?.({ code: event.code, reason: event.reason });
  ws.onerror = () => adapter.onerror?.();
  return adapter;
}

export function toMarker(diagnostic: LspDiagnostic): Marker {
  const range = diagnostic.range;
  const severity =
    diagnostic.severity === 1 ? 8 : diagnostic.severity === 2 ? 4 : diagnostic.severity === 3 ? 2 : diagnostic.severity === 4 ? 1 : 8;
  const marker: Marker = {
    severity,
    startLineNumber: range.start.line + 1,
    startColumn: range.start.character + 1,
    endLineNumber: range.end.line + 1,
    endColumn: range.end.character + 1,
    message: diagnostic.message,
    source: MARKER_OWNER,
  };
  if (diagnostic.code != null) marker.code = String(diagnostic.code);
  return marker;
}

function contentsText(contents: unknown): string {
  if (typeof contents === "string") return contents;
  if (Array.isArray(contents)) return contents.map(contentsText).filter(Boolean).join("\n\n");
  if (contents && typeof contents === "object") {
    const mark = contents as { language?: string; value?: string };
    const value = typeof mark.value === "string" ? mark.value : "";
    return mark.language ? `\`\`\`${mark.language}\n${value}\n\`\`\`` : value;
  }
  return "";
}

export function normalizeHover(result: unknown): LspHover | null {
  if (!result || typeof result !== "object") return null;
  const hover = result as { contents?: unknown; range?: LspRange };
  const contents = contentsText(hover.contents);
  if (!contents) return null;
  return { contents, range: hover.range };
}

export function normalizeLocations(result: unknown): LspLocation[] {
  if (!result) return [];
  const list = Array.isArray(result) ? result : [result];
  return list.filter((item): item is LspLocation => !!item && typeof item === "object" && typeof (item as LspLocation).uri === "string");
}

function symbolOf(raw: unknown): LspSymbol {
  const data = (raw ?? {}) as Record<string, unknown>;
  const symbol: LspSymbol = { ...data, name: String(data.name ?? ""), kind: Number(data.kind ?? 0) };
  if (Array.isArray(data.children)) symbol.children = data.children.map(symbolOf);
  else delete symbol.children;
  return symbol;
}

/** One language session on `/api/lsp`: initialize, didOpen/didClose, three requests, diagnostics and server requests. */
export class LspClient {
  readonly place: string;
  private readonly socket: SocketLike;
  private readonly markers?: MarkerAdapter;
  private readonly onDiagnostics?: (diagnostics: LspDiagnostic[]) => void;
  private readonly onClose?: (reason: string) => void;
  private readonly onReady?: () => void;
  private readonly pending = new Map<number, { resolve: (value: unknown) => void; reject: (error: Error) => void }>();
  private readonly queued: (() => void)[] = [];
  private nextId = 1;
  private ready = false;
  private closed = false;
  private failed = false;
  private opened: string | null = null;
  private openedText: string | null = null;
  private wanted: { uri: string; text: string } | null = null;

  constructor(options: LspOptions) {
    this.place = options.place;
    this.markers = options.markers;
    this.onDiagnostics = options.onDiagnostics;
    this.onClose = options.onClose;
    this.onReady = options.onReady;
    this.socket = (options.createSocket ?? defaultSocket)(lspUrl(options.place));
    this.socket.onopen = () => this.initialize();
    this.socket.onmessage = (event) => this.receive(event.data);
    this.socket.onclose = (event) => this.fail(event.reason?.trim() || "连接失败");
    this.socket.onerror = () => this.fail("连接失败");
  }

  get isReady(): boolean {
    return this.ready && !this.closed && !this.failed;
  }

  get isOpen(): boolean {
    return this.opened != null && !this.closed && !this.failed;
  }

  /** The socket is still there (not closed by the page and not failed). */
  get isAlive(): boolean {
    return !this.closed && !this.failed;
  }

  get openUri(): string | null {
    return this.opened;
  }

  get url(): string {
    return lspUrl(this.place);
  }

  private send(message: unknown): void {
    if (this.closed || this.failed) return;
    try {
      this.socket.send(JSON.stringify(message));
    } catch {
      this.fail("连接失败");
    }
  }

  private note(method: string, params: unknown): void {
    this.send({ jsonrpc: "2.0", method, params });
  }

  private initialize(): void {
    if (this.closed || this.failed) return;
    const id = this.nextId++;
    this.pending.set(id, {
      resolve: () => {
        this.ready = true;
        this.note("initialized", {});
        this.onReady?.();
        this.flush();
      },
      reject: (error) => this.fail(error.message || "连接失败"),
    });
    this.send({ jsonrpc: "2.0", id, method: "initialize", params: INITIALIZE_PARAMS });
  }

  private flush(): void {
    if (this.wanted) {
      const target = this.wanted;
      this.wanted = null;
      this.sendOpen(target.uri, target.text);
    }
    while (this.queued.length) this.queued.shift()?.();
  }

  /** Another file, or the same file with another text after a refresh: didClose then didOpen. No didChange (read-only). */
  private sendOpen(uri: string, text: string): void {
    if (this.opened === uri && this.openedText === text) return;
    if (this.opened) {
      this.note("textDocument/didClose", { textDocument: { uri: this.opened } });
      this.markers?.clear(MARKER_OWNER, this.opened);
      this.onDiagnostics?.([]);
    }
    this.opened = uri;
    this.openedText = text;
    this.note("textDocument/didOpen", {
      textDocument: { uri, languageId: "cobol", version: 1, text },
    });
  }

  openDocument(uri: string, text: string): void {
    if (this.closed || this.failed) return;
    if (!this.ready) {
      this.wanted = { uri, text };
      return;
    }
    this.sendOpen(uri, text);
  }

  closeDocument(): void {
    if (this.opened) {
      this.note("textDocument/didClose", { textDocument: { uri: this.opened } });
      this.markers?.clear(MARKER_OWNER, this.opened);
      this.onDiagnostics?.([]);
    }
    this.opened = null;
    this.openedText = null;
    this.wanted = null;
  }

  request(method: string, params: unknown): Promise<unknown> {
    if (this.closed || this.failed) return Promise.reject(new Error("连接失败"));
    return new Promise((resolve, reject) => {
      const send = () => {
        if (this.closed || this.failed) {
          reject(new Error("连接失败"));
          return;
        }
        const id = this.nextId++;
        this.pending.set(id, { resolve, reject });
        this.send({ jsonrpc: "2.0", id, method, params });
      };
      if (this.ready) send();
      else this.queued.push(send);
    });
  }

  private receive(raw: string): void {
    let message: { id?: number | string; method?: string; params?: unknown; result?: unknown; error?: { message?: string } };
    try {
      message = JSON.parse(raw);
    } catch {
      return;
    }
    if (message.id != null && message.method) {
      const result = message.method === "workspace/configuration" ? [] : null;
      this.send({ jsonrpc: "2.0", id: message.id, result });
      return;
    }
    if (message.id != null) {
      const waiting = this.pending.get(Number(message.id));
      if (!waiting) return;
      this.pending.delete(Number(message.id));
      if (message.error) waiting.reject(new Error(message.error.message ?? "LSP error"));
      else waiting.resolve(message.result);
      return;
    }
    if (message.method === "textDocument/publishDiagnostics") {
      const params = (message.params ?? {}) as { uri?: string; diagnostics?: LspDiagnostic[] };
      if (!params.uri || params.uri !== this.opened) return;
      const list = Array.isArray(params.diagnostics) ? params.diagnostics : [];
      this.markers?.set(MARKER_OWNER, params.uri, list.map(toMarker));
      this.onDiagnostics?.(list);
    }
  }

  private fail(reason: string): void {
    if (this.closed || this.failed) return;
    this.failed = true;
    this.markers?.clear(MARKER_OWNER);
    this.onDiagnostics?.([]);
    for (const waiting of this.pending.values()) waiting.reject(new Error(reason));
    this.pending.clear();
    this.onClose?.(reason);
  }

  definition(uri: string, position: LspPosition): Promise<LspLocation[]> {
    return this.request("textDocument/definition", { textDocument: { uri }, position }).then(normalizeLocations);
  }

  hover(uri: string, position: LspPosition): Promise<LspHover | null> {
    return this.request("textDocument/hover", { textDocument: { uri }, position }).then(normalizeHover);
  }

  documentSymbol(uri: string): Promise<LspSymbol[]> {
    return this.request("textDocument/documentSymbol", { textDocument: { uri } }).then((result) =>
      Array.isArray(result) ? result.map(symbolOf) : [],
    );
  }

  /** The page leaves the file or changes the place: no banner, markers cleared. */
  close(): void {
    if (this.closed) return;
    this.closed = true;
    try {
      this.socket.close();
    } catch {
      // already closed
    }
    this.markers?.clear(MARKER_OWNER);
    this.onDiagnostics?.([]);
    this.opened = null;
    this.openedText = null;
    this.wanted = null;
    for (const waiting of this.pending.values()) waiting.reject(new Error("closed"));
    this.pending.clear();
  }
}
