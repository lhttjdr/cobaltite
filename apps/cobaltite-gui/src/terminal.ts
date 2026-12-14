// The terminal at the bottom of the window, where programs run.
import "@xterm/xterm/css/xterm.css";
import { FitAddon } from "@xterm/addon-fit";
import { Terminal as XTerm, type IBufferRange, type ITheme } from "@xterm/xterm";
import { api, errorText, type Ended, type Screen, type Started } from "./api";
import { h, soon } from "./dom";
import { t } from "./i18n";

export interface TerminalHost {
  /** Goes to a place which a message names; `file` can be relative to `folder`. */
  open(folder: string, file: string, line: number): void;
  /** It runs or has ended, or is shown or hidden. */
  changed(): void;
}

/** What runs in it. */
export interface Task {
  /** Of the program. */
  name: string;
  /** What is shown meanwhile, and after it has come to its end. */
  running: string;
  ended(end: Ended & { code: number }): string;
  start(screen: Screen): Promise<Started>;
  /** Called when it has ended, however that was. */
  done?(end: Ended): void;
}

/** How messages of `cobaltite` start: with the file, line and column. */
const PLACE = /^(.+?):(\d+):(\d+)(?=:|$)/;

/** Windows has another key for the end of the input. */
const END_OF_INPUT = navigator.userAgent.includes("Windows") ? "Ctrl+Z, Enter" : "Ctrl+D";

/** The colours of the window; those for text have to be readable on `--side`. */
function theme(): ITheme {
  const style = getComputedStyle(document.documentElement);
  const c = (name: string) => style.getPropertyValue(`--${name}`).trim();
  return {
    background: c("side"), foreground: c("ink"), cursor: c("ink"), cursorAccent: c("side"), selectionBackground: c("water"),
    red: c("bad"), brightRed: c("bad"), yellow: c("warn"), brightYellow: c("warn"),
  };
}

export class Terminal {
  visible = false;
  running = false;

  private term: XTerm;
  private fit = new FitAddon();
  private screen = h("div", { class: "terminal-screen" });
  private status = h("strong", { role: "status" });
  private details = h("span", { class: "dim terminal-details" });
  readonly el = h("section", { class: "terminal", "aria-label": t.run.title },
    h("div", { class: "terminal-bar" }, this.status, this.details,
      h("button", { class: "plain", onclick: () => this.hide() }, t.close)),
    this.screen);
  private started: Started | null = null;
  /** Counts what was started, to drop what an older one still says. */
  private runs = 0;

  constructor(private host: TerminalHost) {
    const style = getComputedStyle(document.documentElement);
    this.term = new XTerm({
      fontFamily: style.getPropertyValue("--mono").trim(), fontSize: 13, theme: theme(), scrollback: 10000,
    });
    this.term.loadAddon(this.fit);
    this.term.onData((text) => {
      if (this.running && this.started) void api.terminalInput(this.started.id, text);
    });
    this.term.onResize(({ cols, rows }) => {
      if (this.running && this.started) void api.terminalResize(this.started.id, cols, rows);
    });
    // The browser copies and pastes.
    this.term.attachCustomKeyEventHandler((e) => {
      const mod = e.ctrlKey || e.metaKey;
      const k = e.key.toLowerCase();
      return !(k === "f9" || (mod && k === "v") || (mod && k === "c" && this.term.hasSelection()));
    });
    this.term.registerLinkProvider({
      provideLinks: (y, done) => done(this.linkAt(y)),
    });
    new ResizeObserver(soon(() => this.resize(), 50)).observe(this.screen);
    // As `applyTheme` says.
    new MutationObserver(() => { this.term.options.theme = theme(); })
      .observe(document.documentElement, { attributes: true, attributeFilter: ["data-theme"] });
  }

  async run(task: Task, indexing: boolean): Promise<void> {
    const run = ++this.runs;
    const { name } = task;
    this.show();
    this.resize();
    this.term.reset();
    this.started = null;
    this.setRunning(true);
    this.status.textContent = task.running;
    this.details.textContent = "";
    this.details.title = "";
    if (indexing) this.term.writeln(`\x1b[33m${t.run.indexing}\x1b[0m`);
    this.term.focus();
    // Output can come before the answer tells which one it is from.
    let seen = 0;
    const acknowledge = () => {
      if (this.runs !== run || !this.started || !seen) return;
      void api.terminalSeen(this.started.id, seen);
      seen = 0;
    };
    const { cols, rows } = this.term;
    try {
      const started = await task.start({
        columns: cols,
        rows,
        onOutput: (bytes) => {
          if (this.runs !== run) return;
          this.term.write(bytes, () => { seen += bytes.length; acknowledge(); });
        },
        onEnd: (end) => {
          if (this.runs === run) this.term.write("", () => { if (this.runs === run) this.ended(task, end); });
        },
      });
      if (this.runs !== run) return;
      this.started = started;
      acknowledge();
      // It may have changed in the meantime.
      if (this.term.cols !== cols || this.term.rows !== rows) void api.terminalResize(started.id, this.term.cols, this.term.rows);
      this.details.textContent = [
        t.run.folder(started.folder), started.called.length ? t.run.called(started.called.length) : "",
        started.unknown.length ? t.run.unknown(started.unknown.length) : "", t.run.endOfInput(END_OF_INPUT),
      ].filter(Boolean).join(" · ");
      this.details.title = [...started.called, ...started.unknown].join("\n");
    } catch (e) {
      if (this.runs !== run) return;
      this.setRunning(false);
      this.status.textContent = t.failed(name, errorText(e));
    }
  }

  stop(): void {
    void api.stopProgram();
  }

  /** For when the project is left. */
  close(): void {
    this.runs++;
    if (this.running) this.stop();
    this.started = null;
    this.setRunning(false);
    this.hide();
    this.term.reset();
    this.status.textContent = "";
    this.details.textContent = "";
  }

  show(): void {
    if (this.visible) return;
    this.visible = true;
    this.host.changed();
    // It measures its font, so it has to be in the page.
    if (!this.term.element) this.term.open(this.screen);
    this.resize();
  }

  /** What runs goes on. */
  hide(): void {
    if (!this.visible) return;
    this.visible = false;
    this.host.changed();
  }

  private ended(task: Task, end: Ended): void {
    const { code, reason } = end;
    this.setRunning(false);
    this.status.textContent = reason !== null ? t.run.broken(task.name, reason) : code !== null ? task.ended({ ...end, code }) : t.run.stopped(task.name);
    task.done?.(end);
  }

  private setRunning(running: boolean): void {
    this.running = running;
    this.term.options.disableStdin = !running;
    this.term.options.cursorBlink = running;
    this.host.changed();
  }

  private resize(): void {
    if (this.visible && this.term.element && this.screen.clientHeight > 0) this.fit.fit();
  }

  /** The place at the start of the message in a line, which can go on over several rows. */
  private linkAt(y: number) {
    const buffer = this.term.buffer.active;
    let first = y - 1;
    while (first > 0 && buffer.getLine(first)?.isWrapped) first--;
    let text = "";
    /** The cell of each character. */
    const cells: { x: number; y: number }[] = [];
    for (let row = first; row === first || buffer.getLine(row)?.isWrapped; row++) {
      const line = buffer.getLine(row);
      if (!line) break;
      for (let x = 0; x < line.length; x++) {
        const cell = line.getCell(x);
        // The second half of a wide character.
        if (!cell || cell.getWidth() === 0) continue;
        const chars = cell.getChars() || " ";
        for (let i = 0; i < chars.length; i++) cells.push({ x: x + 1, y: row + 1 });
        text += chars;
      }
    }
    const m = PLACE.exec(text);
    const folder = this.started?.folder;
    if (!m || folder === undefined) return undefined;
    const range: IBufferRange = { start: cells[0], end: cells[m[0].length - 1] };
    return [{ range, text: m[0], activate: () => this.host.open(folder, m[1], Number(m[2])) }];
  }
}
