import { h } from "./dom";

/** Two panes with a draggable divider. `fraction` is the size of `a`. */
export function split(dir: "h" | "v", a: HTMLElement, b: HTMLElement, fraction: number): HTMLElement {
  const first = h("div", { class: "split-pane" }, a);
  const second = h("div", { class: "split-pane" }, b);
  const divider = h("div", { class: `split-divider split-divider-${dir}` });
  const box = h("div", { class: `split split-${dir}` }, first, divider, second);
  const apply = (f: number) => {
    const pct = Math.max(5, Math.min(95, f * 100));
    first.style.flex = `0 0 ${pct}%`;
  };
  apply(fraction);
  divider.addEventListener("pointerdown", (e) => {
    e.preventDefault();
    divider.setPointerCapture(e.pointerId);
    const rect = box.getBoundingClientRect();
    const move = (ev: PointerEvent) => {
      apply(dir === "h" ? (ev.clientX - rect.left) / rect.width : (ev.clientY - rect.top) / rect.height);
    };
    const up = () => {
      divider.removeEventListener("pointermove", move);
      divider.removeEventListener("pointerup", up);
    };
    divider.addEventListener("pointermove", move);
    divider.addEventListener("pointerup", up);
  });
  return box;
}
