// Tables and names shared by the views.
import type { Message } from "./api";
import { h } from "./dom";

export function basename(p: string): string {
  return p.split(/[\\/]/).pop() ?? p;
}

export function selectRow(tr: HTMLElement): void {
  tr.parentElement?.querySelectorAll("tr.selected").forEach((e) => e.classList.remove("selected"));
  tr.classList.add("selected");
}

/** Status/Line/Char/Token/Message/Resource table (Java `ParseDetails`). */
export function messagesTable(messages: Message[], onPick: (m: Message) => void): HTMLElement {
  if (!messages.length) return h("div", { class: "muted pad" }, "No errors or warnings.");
  return h("table", { class: "grid" },
    h("thead", {}, h("tr", {}, ["Status", "Line", "Char", "Token", "Message", "Resource"].map((c) => h("th", {}, c)))),
    h("tbody", {}, messages.map((m) => {
      const tr = h("tr", {},
        h("td", {}, h("span", { class: `badge ${m.severity}` }, m.severity)),
        h("td", { class: "num" }, m.line?.toString() ?? "-"),
        h("td", { class: "num" }, m.column?.toString() ?? "-"),
        h("td", { class: "mono" }, m.token_text ?? ""),
        h("td", {}, m.text),
        h("td", {}, basename(m.resource ?? "-")),
      );
      tr.addEventListener("click", () => { selectRow(tr); onPick(m); });
      return tr;
    })),
  );
}
