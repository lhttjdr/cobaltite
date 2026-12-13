import { h } from "./dom";

/** Where dividers were dragged to, by name. */
const sizes = new Map<string, number>();

/**
 * Two panes with a divider which can be dragged. `fraction` is the size of
 * `a` at first; the size it is given is kept for later splits of that name.
 */
export function split(dir: "h" | "v", a: HTMLElement, b: HTMLElement, fraction: number, name: string): HTMLElement {
  const first = h("div", { class: "split-pane" }, a);
  const second = h("div", { class: "split-pane rest" }, b);
  const divider = h("div", {
    class: "split-divider", role: "separator", tabindex: 0,
    "aria-orientation": dir === "h" ? "vertical" : "horizontal",
  });
  const box = h("div", { class: `split split-${dir}` }, first, divider, second);
  let size = 0;
  const apply = (f: number) => {
    size = Math.max(0.08, Math.min(0.92, f));
    first.style.flexBasis = `${size * 100}%`;
  };
  const change = (f: number) => {
    apply(f);
    sizes.set(name, size);
  };
  apply(sizes.get(name) ?? fraction);
  divider.addEventListener("keydown", (e) => {
    const step = { ArrowLeft: -0.02, ArrowUp: -0.02, ArrowRight: 0.02, ArrowDown: 0.02 }[e.key];
    if (!step) return;
    e.preventDefault();
    change(size + step);
  });
  divider.addEventListener("pointerdown", (e) => {
    e.preventDefault();
    divider.setPointerCapture(e.pointerId);
    const rect = box.getBoundingClientRect();
    const move = (ev: PointerEvent) =>
      change(dir === "h" ? (ev.clientX - rect.left) / rect.width : (ev.clientY - rect.top) / rect.height);
    const up = () => {
      divider.removeEventListener("pointermove", move);
      divider.removeEventListener("pointerup", up);
    };
    divider.addEventListener("pointermove", move);
    divider.addEventListener("pointerup", up);
  });
  return box;
}
