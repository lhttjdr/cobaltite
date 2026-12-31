// The open project: its files and index, kept up to date as files change.
import { api, errorText, type CallEntry, type ConfigProblem, type FileIndex, type Message, type Place, type ProgramEntry, type ProjectFile, type ProjectInfo, type SkippedEntry } from "./api";
import { t } from "./i18n";
import { basename, isBuiltIn, pathKey } from "./paths";

export interface At {
  file: string;
  place: Place;
}

/**
 * Where to go for a place found in the results for `file`. What comes from a
 * copybook has its lines in there, but its offsets in `file`.
 */
export function target(file: string, place: Place): At {
  const to = place.resource ?? file;
  return { file: to, place: pathKey(to) === pathKey(file) ? place : { ...place, start: null, end: null } };
}

/** All that is told of a file, for its details. */
export const messagesOf = (e: FileIndex): Message[] => [...e.row.messages, ...e.names, ...e.between];

/** Whether it counts as a problem: an information, as of a copybook which cannot be read alone, does not. */
export const isProblem = (m: Message): boolean => m.severity !== "info";

/** A program with those around it, OUTER/INNER, as `find` takes it. */
export const programLabel = (p: ProgramEntry): string => [...p.around, p.name].join("/");

/** The programs around the one which a name of a call goes to, or null if that is no contained program. */
function aroundOf(call: CallEntry, name: string): string | null {
  return call.contained.find((c) => c.name === name)?.around.join("/") ?? null;
}

export const problemsOf = (e: FileIndex): Message[] => messagesOf(e).filter(isProblem);

export class Project {
  readonly index = new Map<string, FileIndex>();
  /** Called when anything here changed. */
  onChange: () => void = () => {};
  /** Files whose parse may be outdated; null for all. */
  onStale: (files: string[] | null) => void = () => {};
  log: (text: string) => void = () => {};

  /** Whether the index is wanted: not before the user accepted the settings. */
  private started = false;
  private pending = new Set<string>();
  private total = 0;
  /** Counts restarts: what an older run still says is of no interest. */
  private run = 0;
  private refreshing: Promise<void> = Promise.resolve();

  constructor(public info: ProjectInfo, public error: ConfigProblem | null) {}

  get undecided(): boolean {
    return !this.started && this.info.config_text === null && this.info.proposal !== null;
  }

  get progress(): { done: number; total: number } | null {
    return this.pending.size ? { done: this.total - this.pending.size, total: this.total } : null;
  }

  get programs(): ProjectFile[] {
    return this.info.files.filter((f) => f.kind === "program");
  }

  fileAt(path: string): ProjectFile | undefined {
    const key = pathKey(path);
    return this.info.files.find((f) => pathKey(f.path) === key);
  }

  /** How to show a file: relative to the project if it is in there. */
  display(path: string): string {
    return isBuiltIn(path) ? `${basename(path)} (${t.file.builtIn})` : this.fileAt(path)?.relative ?? path;
  }

  /** How often the calls between programs were checked. */
  checks = 0;

  // --- indexing ---------------------------------------------------------------

  start(): void {
    this.started = true;
    this.indexFiles(this.programs.map((f) => f.path), true);
  }

  indexed(entry: FileIndex): void {
    this.index.set(entry.row.file, entry);
    this.pending.delete(entry.row.file);
    this.onChange();
  }

  /** Takes in what there is to report about calls between programs. */
  callsChecked(found: [string, Message[]][]): void {
    this.checks++;
    const of = new Map(found);
    for (const [file, e] of this.index) {
      const between = of.get(file) ?? [];
      // A new entry, as views compare them to see whether there is news.
      if (between.length || e.between.length) this.index.set(file, { ...e, between });
    }
    this.onChange();
  }

  again(): void {
    this.indexFiles(this.programs.map((f) => f.path), false);
  }

  private indexFiles(files: string[], fresh: boolean): void {
    if (fresh) {
      this.run++;
      this.index.clear();
      this.pending.clear();
    }
    if (!this.pending.size) this.total = 0;
    const added = files.filter((f) => !this.pending.has(f));
    added.forEach((f) => this.pending.add(f));
    this.total += added.length;
    this.onChange();
    if (!files.length) return;
    const run = this.run;
    const started = performance.now();
    api.indexProject(files)
      .then((complete) => {
        if (complete) this.log(`Indexed ${files.length} files in ${Math.round(performance.now() - started)} ms`);
      })
      .catch((e) => this.log(`Indexing failed: ${errorText(e)}`))
      .finally(() => {
        if (run !== this.run) return;
        files.forEach((f) => this.pending.delete(f));
        this.onChange();
      });
  }

  /** Takes in changes to files. One at a time: each builds on the one before. */
  refresh(changed: string[]): Promise<void> {
    this.refreshing = this.refreshing.then(async () => {
      try {
        const r = await api.refreshProject(changed);
        this.info = r.info;
        this.error = r.error;
        const present = new Set(r.info.files.map((f) => f.path));
        for (const f of this.index.keys()) if (!present.has(f)) this.index.delete(f);
        if (r.error) return;
        if (r.restart) {
          this.onStale(null);
          if (this.started) this.indexFiles(r.stale, true);
          return;
        }
        this.onStale([...r.stale.filter((f) => this.index.has(f)), ...changed]);
        // Those still in the queue have their turn anyway, but may be in the
        // middle of it if they were changed.
        const now = new Set(changed.map(pathKey));
        const files = r.stale.filter((f) => !this.pending.has(f) || now.has(pathKey(f)));
        if (this.started && files.length) this.indexFiles(files, false);
      } catch (e) {
        this.log(`Could not take in changes: ${errorText(e)}`);
      } finally {
        this.onChange();
      }
    });
    return this.refreshing;
  }

  // --- what the index tells ---------------------------------------------------

  entry(path: string): FileIndex | undefined {
    return this.index.get(path) ?? this.index.get(this.fileAt(path)?.path ?? "");
  }

  /** The programs and entry points which a call in a file goes to: a contained one of that file, or the separate ones of the name. */
  definers(file: string, call: CallEntry): (At & { program: ProgramEntry })[] {
    const own = this.entry(file);
    return call.programs.flatMap((name) => {
      const around = aroundOf(call, name);
      return this.collect((e) => e.programs.filter((p) => p.name === name
        && (around === null ? !p.is_nested : e === own && p.is_nested && p.around.join("/") === around)), (program) => ({ program }));
    });
  }

  /** The calls which go to a program of a file: only those of the file itself reach a contained one. */
  callers(file: string, program: ProgramEntry): (At & { text: string })[] {
    const own = this.entry(file);
    const around = program.is_nested ? program.around.join("/") : null;
    return this.collect((e) => e.calls.filter((c) => c.programs.includes(program.name)
      && aroundOf(c, program.name) === around && (around === null || e === own)), (c) => ({ text: c.text }));
  }

  usersOf(copybook: string): At[] {
    const key = pathKey(copybook);
    return this.collect((e) => e.copies.filter((c) => c.path !== null && pathKey(c.path) === key).slice(0, 1));
  }

  missingCopybooks(): { name: string; at: At[] }[] {
    const found = new Map<string, At[]>();
    for (const e of this.index.values()) {
      for (const c of e.copies) {
        if (c.path !== null) continue;
        const name = c.name.toUpperCase();
        if (!found.has(name)) found.set(name, []);
        found.get(name)!.push({ file: e.row.file, place: c.place });
      }
    }
    return [...found].map(([name, at]) => ({ name, at })).sort((a, b) => b.at.length - a.at.length || a.name.localeCompare(b.name));
  }

  skippedTally(): { within: string; words: number; files: number; example: At }[] {
    const found = new Map<string, { words: number; files: Set<string>; example: At }>();
    for (const e of this.index.values()) {
      for (const s of e.skipped) {
        const t = found.get(s.within) ?? { words: 0, files: new Set<string>(), example: { file: e.row.file, place: s.place } };
        t.words += s.words;
        t.files.add(e.row.file);
        found.set(s.within, t);
      }
    }
    return [...found].map(([within, t]) => ({ within, words: t.words, files: t.files.size, example: t.example }))
      .sort((a, b) => b.words - a.words);
  }

  private collect<T extends { place: Place }, X = object>(pick: (e: FileIndex) => T[], extra?: (t: T) => X): (At & X)[] {
    const out: (At & X)[] = [];
    for (const e of this.index.values()) {
      for (const t of pick(e)) out.push({ file: e.row.file, place: t.place, ...(extra?.(t) as X) });
    }
    return out.sort((a, b) => basename(a.file).localeCompare(basename(b.file)));
  }
}

/** Where skipped code and problems are, as fractions of the lines of a file. */
export interface Mark {
  kind: "skipped" | "problem" | "warning" | "use";
  from: number;
  to: number;
  line: number;
}

/** Marks for a map of a file, few enough to draw: one per kind and spot. */
export function marks(
  lines: number,
  file: string,
  skipped: SkippedEntry[],
  problems: Message[],
  uses: Place[] = [],
): Mark[] {
  const SPOTS = 240;
  const total = Math.max(lines, 1);
  const seen = new Set<string>();
  const out: Mark[] = [];
  const add = (kind: Mark["kind"], line: number | null, resource: string | null, count = 1) => {
    if (line === null || (resource !== null && pathKey(resource) !== pathKey(file))) return;
    const from = (line - 1) / total;
    const key = `${kind}${Math.floor(from * SPOTS)}`;
    if (count === 1 && seen.has(key)) return;
    seen.add(key);
    out.push({ kind, from: Math.min(from, 1), to: Math.min((line - 1 + count) / total, 1), line });
  };
  for (const s of skipped) add("skipped", s.place.line, s.place.resource, s.lines);
  for (const u of uses) add("use", u.line, u.resource);
  for (const m of problems) if (m.severity === "warning") add("warning", m.line, m.resource);
  for (const m of problems) if (m.severity === "error") add("problem", m.line, m.resource);
  return out;
}
