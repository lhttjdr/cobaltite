// The box at the top: goes to files, programs, names and commands.
import { clear, h } from "./dom";
import { t } from "./i18n";

export interface Entry {
  text: string;
  /** Shown behind the text, and searched as well. */
  detail?: string;
  run: () => void;
}

export interface Group {
  title: string;
  entries: Entry[];
}

const PER_GROUP = 8;

/** How well an entry fits, lower is better; null if it does not. */
function rank(e: Entry, words: string[]): number | null {
  const text = e.text.toLowerCase();
  const all = `${text} ${e.detail?.toLowerCase() ?? ""}`;
  if (!words.every((w) => all.includes(w))) return null;
  const first = words[0] ?? "";
  return text === first ? 0 : text.startsWith(first) ? 1 : text.includes(first) ? 2 : 3;
}

export class Palette {
  private input = h("input", {
    type: "text", role: "combobox", "aria-expanded": "false", "aria-controls": "palette-list",
    "aria-label": t.searchPlaceholder, placeholder: t.searchPlaceholder, spellcheck: "false", autocomplete: "off",
  });
  private list = h("div", { class: "palette-list", id: "palette-list", role: "listbox" });
  readonly el = h("div", { class: "palette" }, this.input, h("kbd", {}, "Ctrl+P"), this.list);
  private rows: { el: HTMLElement; entry: Entry }[] = [];
  private current = 0;

  /** @param groups what can be gone to now. */
  constructor(private groups: () => Group[], private goToLine: (line: number) => void) {
    this.list.hidden = true;
    this.input.addEventListener("focus", () => this.draw());
    this.input.addEventListener("input", () => this.draw());
    this.input.addEventListener("blur", () => this.close());
    this.input.addEventListener("keydown", (e) => {
      if (e.key === "ArrowDown") this.move(1);
      else if (e.key === "ArrowUp") this.move(-1);
      else if (e.key === "Enter" && !e.isComposing) this.run(this.rows[this.current]?.entry);
      else if (e.key === "Escape") this.input.blur();
      else return;
      e.preventDefault();
    });
  }

  open(): void {
    this.input.focus();
    this.input.select();
  }

  private close(): void {
    this.list.hidden = true;
    this.input.value = "";
    this.input.setAttribute("aria-expanded", "false");
  }

  private run(entry: Entry | undefined): void {
    if (!entry) return;
    this.input.blur();
    entry.run();
  }

  private draw(): void {
    const query = this.input.value.trim().toLowerCase();
    clear(this.list);
    this.rows = [];
    const line = /^:?(\d+)$/.exec(query);
    if (line) this.add({ text: t.line(Number(line[1])), run: () => this.goToLine(Number(line[1])) });
    const words = query.split(/\s+/).filter(Boolean);
    for (const g of this.groups()) {
      const found = g.entries
        .map((entry, i) => ({ entry, i, r: rank(entry, words) }))
        .filter((x) => x.r !== null)
        .sort((a, b) => a.r! - b.r! || a.i - b.i)
        .slice(0, PER_GROUP);
      if (!found.length) continue;
      this.list.append(h("div", { class: "palette-group" }, g.title));
      found.forEach((x) => this.add(x.entry));
    }
    if (!this.rows.length) this.list.append(h("p", { class: "hint" }, t.search.none));
    this.list.hidden = false;
    this.input.setAttribute("aria-expanded", "true");
    this.current = 0;
    this.move(0);
  }

  private add(entry: Entry): void {
    const el = h("div", { class: "palette-row", role: "option", id: `palette-${this.rows.length}` },
      h("span", {}, entry.text), entry.detail ? h("span", { class: "dim" }, entry.detail) : null);
    // Not click: the box loses the focus before that, which closes the list.
    el.addEventListener("pointerdown", (e) => { e.preventDefault(); this.run(entry); });
    this.rows.push({ el, entry });
    this.list.append(el);
  }

  private move(by: number): void {
    if (!this.rows.length) return;
    this.rows[this.current]?.el.setAttribute("aria-selected", "false");
    this.current = (this.current + by + this.rows.length) % this.rows.length;
    const { el } = this.rows[this.current];
    el.setAttribute("aria-selected", "true");
    el.scrollIntoView({ block: "nearest" });
    this.input.setAttribute("aria-activedescendant", el.id);
  }
}
