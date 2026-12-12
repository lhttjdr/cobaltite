// Minimal DOM helpers (the UI is vanilla TypeScript).

type Attrs = Record<string, string | number | boolean | EventListener | undefined | null>;
type Child = Node | string | null | undefined | false;

export function h<K extends keyof HTMLElementTagNameMap>(
  tag: K,
  attrs: Attrs = {},
  ...children: (Child | Child[])[]
): HTMLElementTagNameMap[K] {
  const el = document.createElement(tag);
  for (const [k, v] of Object.entries(attrs)) {
    if (v === undefined || v === null || v === false) continue;
    if (k.startsWith("on") && typeof v === "function") {
      el.addEventListener(k.slice(2).toLowerCase(), v as EventListener);
    } else if (k === "value") {
      (el as HTMLInputElement).value = String(v);
    } else if (k === "class") {
      el.className = String(v);
    } else if (v === true) {
      el.setAttribute(k, "");
    } else {
      el.setAttribute(k, String(v));
    }
  }
  for (const c of children.flat()) {
    if (c === null || c === undefined || c === false) continue;
    el.append(typeof c === "string" ? document.createTextNode(c) : c);
  }
  return el;
}

export function clear(el: Element): void {
  while (el.firstChild) el.removeChild(el.firstChild);
}

/** A tab strip and its panes, one of which is visible. */
export class Tabs {
  readonly el: HTMLElement;
  private bar = h("div", { class: "tabs", role: "tablist" });
  private body = h("div", { class: "tab-panes" });
  private panes = new Map<string, { button: HTMLElement; pane: HTMLElement; onShow?: () => void }>();
  current = "";

  constructor(cls = "") {
    this.el = h("div", { class: `tabbed ${cls}` }, this.bar, this.body);
  }

  /** `onShow` is called whenever the pane is switched to. */
  add(id: string, title: string, pane: HTMLElement, onShow?: () => void): void {
    const button = h("button", { class: "tab", role: "tab", onclick: () => this.show(id) }, title);
    pane.classList.add("tab-pane");
    pane.setAttribute("role", "tabpanel");
    this.bar.append(button);
    this.body.append(pane);
    this.panes.set(id, { button, pane, onShow });
    if (!this.current) this.show(id);
    else pane.hidden = true;
  }

  /** At the end of the strip. */
  addButton(button: HTMLElement): void {
    this.bar.append(button);
  }

  show(id: string): void {
    for (const [k, { button, pane }] of this.panes) {
      button.setAttribute("aria-selected", String(k === id));
      pane.hidden = k !== id;
    }
    this.current = id;
    this.panes.get(id)?.onShow?.();
  }

  setTitle(id: string, title: string): void {
    const p = this.panes.get(id);
    if (p) p.button.textContent = title;
  }
}

/** Runs `f` soon, once for any number of calls in between. */
export function soon(f: () => void, delay: number): () => void {
  let timer = 0;
  return () => {
    if (timer) return;
    timer = window.setTimeout(() => {
      timer = 0;
      f();
    }, delay);
  };
}

export function escapeXml(s: string): string {
  return s.replace(/[<>&"']/g, (c) => ({ "<": "&lt;", ">": "&gt;", "&": "&amp;", '"': "&quot;", "'": "&apos;" })[c]!);
}
