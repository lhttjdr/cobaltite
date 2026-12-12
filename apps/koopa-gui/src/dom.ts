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

/** A simple tab strip + stacked panes. */
export class TabbedPanes {
  readonly el: HTMLElement;
  private bar: HTMLElement;
  private body: HTMLElement;
  private panes = new Map<string, { button: HTMLElement; pane: HTMLElement; onShow?: () => void }>();
  current = "";

  constructor(cls = "") {
    this.bar = h("div", { class: "subtabs" });
    this.body = h("div", { class: "subtab-body" });
    this.el = h("div", { class: `tabbed ${cls}` }, this.bar, this.body);
  }

  /** `onShow` is called whenever the pane is switched to. */
  add(id: string, title: string, pane: HTMLElement, onShow?: () => void): HTMLElement {
    const button = h("button", { class: "subtab", onclick: () => this.show(id) }, title);
    pane.classList.add("subtab-pane");
    this.bar.append(button);
    this.body.append(pane);
    this.panes.set(id, { button, pane, onShow });
    if (!this.current) this.show(id);
    else pane.hidden = true;
    return button;
  }

  show(id: string): void {
    for (const [k, { button, pane }] of this.panes) {
      button.classList.toggle("active", k === id);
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

export function escapeXml(s: string): string {
  return s.replace(/[<>&"']/g, (c) => ({ "<": "&lt;", ">": "&gt;", "&": "&amp;", '"': "&quot;", "'": "&apos;" })[c]!);
}
