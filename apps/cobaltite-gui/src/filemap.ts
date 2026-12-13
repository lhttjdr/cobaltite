// A map of a whole file: where skipped code, problems and uses are.
import { h } from "./dom";
import { t } from "./i18n";
import type { Mark } from "./project";

/** @param vertical beside the source; otherwise a strip in a table. */
export function fileMap(marks: Mark[], vertical: boolean, onPick?: (line: number) => void): HTMLElement {
  const el = h("div", { class: vertical ? "file-map vertical" : "file-map", "aria-hidden": "true" });
  for (const m of marks) {
    const mark = h("span", { class: `mark ${m.kind}`, title: t.line(m.line) });
    mark.style.setProperty("--from", `${m.from * 100}%`);
    mark.style.setProperty("--size", `${(m.to - m.from) * 100}%`);
    if (onPick) mark.addEventListener("click", (e) => { e.stopPropagation(); onPick(m.line); });
    el.append(mark);
  }
  return el;
}
