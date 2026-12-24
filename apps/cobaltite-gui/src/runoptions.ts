// What a program is run with: a description of its input or arguments, and
// further programs. Chosen in a dialog, and remembered for each file.
import { open } from "@tauri-apps/plugin-dialog";
import type { RunOptions } from "./api";
import { h } from "./dom";
import { t } from "./i18n";
import { samePath } from "./paths";
import { prefs, savePrefs } from "./prefs";
import type { Project } from "./project";

const NONE: RunOptions = { input: null, arguments: [], also: [], switches: "", mcs: null, debugging: false };

// Those saved before an option was there have it as it is without one.
export const runOptionsOf = (file: string): RunOptions => ({ ...NONE, ...prefs.runs[file] });

function remember(file: string, options: RunOptions): void {
  const chosen = options.input !== null || options.arguments.length || options.also.length || options.switches || options.mcs !== null || options.debugging;
  if (chosen) prefs.runs[file] = options;
  else delete prefs.runs[file];
  void savePrefs();
}

/** Descriptions of what a program gets, see docs/using/input/README.md. */
export async function pickDescriptions(root: string, multiple: boolean): Promise<string[]> {
  const picked = await open({ multiple, defaultPath: root, title: t.run.input, filters: [{ name: "TOML", extensions: ["toml"] }] });
  return picked === null ? [] : [picked].flat();
}

/** Resolves with whether the program is to be run now. */
export function chooseRunOptions(project: Project, file: string, name: string): Promise<boolean> {
  const r = t.run;
  const { input, arguments: given, also: chosen, switches: on, mcs: system, debugging: debugs } = runOptionsOf(file);
  const also = [...chosen];

  const description = h("input", { type: "text", class: "mono", value: input ?? "", spellcheck: "false" });
  const lines = h("textarea", { class: "mono", rows: 3, spellcheck: "false" });
  lines.value = given.join("\n");
  const argumentsHint = h("span", { class: "hint" });
  // As `cobaltite run`: a description has the switches and the one for debugging, and can have
  // the message control system, which then cannot be given here.
  const switches = h("input", { type: "text", class: "mono", value: on, spellcheck: "false", pattern: "[01]*" });
  const switchesHint = h("span", { class: "hint" });
  const mcs = h("input", { type: "text", class: "mono", value: system ?? "", spellcheck: "false" });
  const debugging = h("input", { type: "checkbox", checked: debugs });
  const debuggingHint = h("span", { class: "hint" });
  const update = () => {
    lines.disabled = description.value.trim() !== "";
    argumentsHint.textContent = lines.disabled ? r.argumentsInInput : r.argumentsHint;
    switches.disabled = debugging.disabled = lines.disabled;
    switchesHint.textContent = lines.disabled ? r.inInput : r.switchesHint;
    debuggingHint.textContent = lines.disabled ? r.inInput : r.debuggingHint;
  };
  description.addEventListener("input", update);
  const pick = async () => {
    const [one] = await pickDescriptions(project.info.root, false);
    if (one !== undefined) description.value = one;
    update();
  };

  const pickMcs = async () => {
    const picked = await open({ multiple: false, defaultPath: project.info.root, title: r.pickMcs, filters: [{ name: "TOML", extensions: ["toml"] }] });
    if (typeof picked === "string") mcs.value = picked;
  };

  const programs = h("div", { class: "folder-list" });
  const add = async () => {
    const picked = await open({ multiple: true, defaultPath: project.info.root, title: r.addProgram });
    for (const path of picked ?? []) {
      // As the index calls it, if it is in there.
      const known = project.fileAt(path)?.path ?? path;
      if (!samePath(known, file) && !also.some((f) => samePath(f, known))) also.push(known);
    }
    draw();
  };
  const draw = () => programs.replaceChildren(
    ...also.map((f, i) => h("div", {}, h("span", { class: "mono" }, project.display(f)),
      h("button", { class: "link dim", type: "button", onclick: () => { also.splice(i, 1); draw(); } }, t.project.remove))),
    h("button", { type: "button", onclick: () => void add() }, r.addProgram));
  draw();
  update();

  const heading = h("h2", {}, r.optionsOf(name));
  const dialog = h("dialog", { class: "dialog", "aria-label": r.optionsOf(name) },
    h("form", { method: "dialog", class: "settings-form" }, heading,
      h("label", {}, h("span", {}, r.input),
        h("span", { class: "with-button" }, description, h("button", { class: "plain", type: "button", "aria-label": r.pickInput, onclick: () => void pick() }, "…")),
        h("span", { class: "hint" }, r.inputHint)),
      h("label", {}, h("span", {}, r.arguments), lines, argumentsHint),
      h("label", {}, h("span", {}, r.switches), switches, switchesHint),
      h("label", {}, h("span", {}, r.mcs),
        h("span", { class: "with-button" }, mcs, h("button", { class: "plain", type: "button", "aria-label": r.pickMcs, onclick: () => void pickMcs() }, "…")),
        h("span", { class: "hint" }, r.mcsHint)),
      h("div", { class: "dialog-part" }, h("label", { class: "check" }, debugging, r.debugging), debuggingHint),
      h("div", { class: "dialog-part" }, h("span", {}, r.also), programs, h("span", { class: "hint" }, r.alsoHint)),
      h("div", { class: "buttons" },
        h("button", { class: "primary", value: "run" }, r.run),
        h("button", { class: "plain", value: "keep" }, r.keep),
        h("button", { class: "plain", value: "", formnovalidate: true }, r.cancel))));
  document.body.append(dialog);
  return new Promise((resolve) => {
    dialog.addEventListener("close", () => {
      dialog.remove();
      if (dialog.returnValue) {
        const path = description.value.trim();
        const system = mcs.value.trim();
        remember(file, {
          input: path || null, arguments: lines.value.split("\n").filter(Boolean), also,
          switches: switches.value.trim(), mcs: system || null, debugging: debugging.checked,
        });
      }
      resolve(dialog.returnValue === "run");
    });
    dialog.showModal();
  });
}
