// The files of the project, by folder.
import type { ProjectFile } from "./api";
import { h } from "./dom";
import { t } from "./i18n";
import { basename, samePath } from "./paths";
import { problemsOf, type Project } from "./project";

interface Folder {
  name: string;
  path: string;
  folders: Map<string, Folder>;
  files: ProjectFile[];
}

const folder = (name: string, path: string): Folder => ({ name, path, folders: new Map(), files: [] });

/** With more files than this, only the folders at the top start out open. */
const MANY = 300;

export interface TreeHost {
  openFile(path: string): void;
  openSettings(): void;
  openOverview(): void;
}

export class FileTree {
  readonly el = h("nav", { class: "scroll tree file-tree", "aria-label": t.files });
  private root = folder("", "");
  private outside: ProjectFile[] = [];
  private files: ProjectFile[] | null = null;
  /** Opened or closed by the user. */
  private open = new Map<string, boolean>();
  active = "";

  constructor(private project: Project, private host: TreeHost) {}

  private build(): void {
    this.files = this.project.info.files;
    this.root = folder("", "");
    this.outside = [];
    for (const f of this.files) {
      if (f.relative === null) {
        this.outside.push(f);
        continue;
      }
      let at = this.root;
      for (const part of f.relative.split("/").slice(0, -1)) {
        if (!at.folders.has(part)) at.folders.set(part, folder(part, `${at.path}/${part}`));
        at = at.folders.get(part)!;
      }
      at.files.push(f);
    }
  }

  draw(): void {
    if (this.files !== this.project.info.files) this.build();
    const scroll = this.el.scrollTop;
    const rows: HTMLElement[] = [this.row(0, "", this.project.info.name, 0, "folder", this.active === "overview", () => this.host.openOverview())];
    const walk = (f: Folder, depth: number) => {
      for (const sub of [...f.folders.values()].sort((a, b) => a.name.localeCompare(b.name))) {
        const open = this.isOpen(sub, depth);
        rows.push(this.row(depth, open ? "▾" : "▸", sub.name, open ? 0 : this.count(sub), "folder", false, () => this.toggle(sub.path, !open)));
        if (open) walk(sub, depth + 1);
      }
      for (const file of [...f.files].sort((a, b) => basename(a.path).localeCompare(basename(b.path)))) rows.push(this.fileRow(file, depth));
    };
    walk(this.root, 1);
    if (this.project.info.config_text !== null) {
      rows.push(this.row(1, "", "cobaltite.toml", 0, "config", this.active === "settings", () => this.host.openSettings()));
    }
    if (this.outside.length) {
      const open = this.open.get("//outside") ?? this.outside.length < MANY;
      rows.push(this.row(0, open ? "▾" : "▸", t.outsideProject, 0, "folder", false, () => this.toggle("//outside", !open)));
      if (open) rows.push(...this.outside.map((f) => this.fileRow(f, 1)));
    }
    this.el.replaceChildren(...rows);
    this.el.scrollTop = scroll;
  }

  /** Opens the folders around a file, and shows its row. */
  reveal(path: string): void {
    this.active = path;
    const relative = this.project.fileAt(path)?.relative;
    let at = "";
    for (const part of relative?.split("/").slice(0, -1) ?? []) this.open.set((at += `/${part}`), true);
    this.draw();
    this.el.querySelector(".active")?.scrollIntoView({ block: "nearest" });
  }

  private isOpen(f: Folder, depth: number): boolean {
    return this.open.get(f.path) ?? ((this.files?.length ?? 0) < MANY || depth === 1);
  }

  private toggle(path: string, open: boolean): void {
    this.open.set(path, open);
    this.draw();
  }

  private problems(f: ProjectFile): number {
    const e = this.project.index.get(f.path);
    return e ? problemsOf(e).length : 0;
  }

  private count(f: Folder): number {
    let n = 0;
    for (const x of f.files) n += this.problems(x);
    for (const x of f.folders.values()) n += this.count(x);
    return n;
  }

  private fileRow(f: ProjectFile, depth: number): HTMLElement {
    const active = this.active !== "" && samePath(this.active, f.path);
    const row = this.row(depth, "", basename(f.path), this.problems(f), f.kind, active, () => this.host.openFile(f.path));
    row.title = f.path;
    return row;
  }

  private row(depth: number, mark: string, name: string, problems: number, cls: string, active: boolean, go: () => void): HTMLElement {
    const el = h("button", { class: `tree-row ${cls}${active ? " active" : ""}`, onclick: go, "aria-current": active ? "true" : null },
      h("span", { class: "toggle" }, mark),
      h("span", { class: "label" }, name),
      problems ? h("span", { class: "count bad", "aria-label": t.file.problems(problems) }, String(problems)) : null);
    el.style.paddingLeft = `${10 + depth * 14}px`;
    return el;
  }
}
