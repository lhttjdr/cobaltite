// TypeScript mirror of crates/cobaltite-api/src/types.rs, plus typed wrappers
// around the Tauri commands in src-tauri/src/main.rs.
import { Channel, invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

export type ParseId = number;
export type SourceFormat = "fixed" | "free" | "variable" | "tandem" | "auto";

/** The compiler whose storage rules apply. */
export type Dialect = "ibm" | "mf" | "fujitsu" | "fujitsu64" | "hitachi" | "hitachi64" | "gc" | "iso:1985" | "rm";

/** Their names, which are the same in all languages. */
export const DIALECTS: [Dialect, string][] = [
  ["ibm", "IBM Enterprise COBOL"],
  ["mf", "Micro Focus"],
  ["fujitsu", "Fujitsu NetCOBOL (32-bit)"],
  ["fujitsu64", "Fujitsu NetCOBOL (64-bit)"],
  ["hitachi", "Hitachi COBOL2002 (32-bit)"],
  ["hitachi64", "Hitachi COBOL2002 (64-bit)"],
  ["gc", "GnuCOBOL (64-bit)"],
  ["iso:1985", "ISO COBOL 1985"],
  ["rm", "RM/COBOL"],
];
/** Whose syntax to check, if not that of the compiler. The names are those in
 * crates/cobaltite-grammars/src/dialects.rs. */
export const SYNTAXES: [string, string][] = [
  ["IBM", "IBM Enterprise COBOL"],
  ["IBM:4.2", "IBM Enterprise COBOL 4.2"],
  ["IBM:5.1", "IBM Enterprise COBOL 5.1"],
  ["IBM:5.2", "IBM Enterprise COBOL 5.2"],
  ["IBM:6.1", "IBM Enterprise COBOL 6.1"],
  ["IBM:6.2", "IBM Enterprise COBOL 6.2"],
  ["IBM:6.3", "IBM Enterprise COBOL 6.3"],
  ["IBM:6.4", "IBM Enterprise COBOL 6.4"],
  ["ILE", "IBM ILE COBOL"],
  ["MF", "Micro Focus"],
  ["MF:LEVEL-10", "Micro Focus COBOL 3.2 (MFLEVEL 10)"],
  ["MF:LEVEL-11", "Micro Focus Net Express 3.0 (MFLEVEL 11)"],
  ["MF:LEVEL-12", "Micro Focus Net Express 4.0–5.1 (MFLEVEL 12)"],
  ["MF:LEVEL-13", "Micro Focus Net Express 5.1 WrapPack 2 (MFLEVEL 13)"],
  ["MF:LEVEL-14", "Micro Focus Net Express 6.0 (MFLEVEL 14)"],
  ["MF:LEVEL-15", "Micro Focus Net Express 5.1 WrapPack 5 (MFLEVEL 15)"],
  ["MF:LEVEL-16", "Micro Focus Visual COBOL R3–2.2 (MFLEVEL 16)"],
  ["MF:LEVEL-17", "Micro Focus Visual COBOL 2.2 Update 1 (MFLEVEL 17)"],
  ["MF:LEVEL-18", "Micro Focus Visual COBOL 2.2 Update 2 (MFLEVEL 18)"],
  ["MF:LEVEL-19", "Micro Focus Visual COBOL 3.0–4.0 (MFLEVEL 19)"],
  ["MF:LEVEL-20", "Micro Focus Visual COBOL 5.0 (MFLEVEL 20)"],
  ["MF:LEVEL-21", "Micro Focus Visual COBOL 6.0–7.0 (MFLEVEL 21)"],
  ["MF:LEVEL-22", "Micro Focus Visual COBOL 8.0–9.0 (MFLEVEL 22)"],
  ["MF:LEVEL-23", "Micro Focus Visual COBOL 10.0 (MFLEVEL 23)"],
  ["MF:LEVEL-24", "Micro Focus Visual COBOL 11.0–12.0 (MFLEVEL 24)"],
  ["GC", "GnuCOBOL"],
  ["ACU", "ACUCOBOL-GT"],
  ["RM", "RM/COBOL"],
  ["FUJITSU", "Fujitsu NetCOBOL"],
  ["FUJITSU:10.2", "Fujitsu NetCOBOL V10.2"],
  ["FUJITSU:10.4", "Fujitsu NetCOBOL V10.4"],
  ["FUJITSU:11", "Fujitsu NetCOBOL V11.0"],
  ["FUJITSU:11.1", "Fujitsu NetCOBOL V11.1"],
  ["FUJITSU:12", "Fujitsu NetCOBOL V12"],
  ["FUJITSU:13", "Fujitsu NetCOBOL V13"],
  ["HITACHI", "Hitachi COBOL2002"],
  ["TANDEM", "HP NonStop COBOL"],
  ["ISO:1985", "ISO COBOL 1985"],
  ["ISO:2002", "ISO COBOL 2002"],
  ["ISO:2014", "ISO COBOL 2014"],
  ["ISO:2023", "ISO COBOL 2023"],
];
export type DialogSystem = "by-names" | "graphical" | "character";
export type SqlPrecompiler = "none" | "oracle" | "db2" | "hirdb" | "openesql";

export interface CustomColumn {
  title: string;
  xpath: string;
}

export interface Position {
  line: number;
  column: number;
}

export interface Location {
  resource: string;
  start: Position;
  end: Position;
}

export interface TokenInfo {
  start: number;
  end: number;
  line: number;
  column: number;
  categories: string[];
  tags: string[];
  source: Location | null;
  replacing: Location[];
}

export interface TreeNode {
  id: number;
  name: string;
  token: number | null;
  first_token: number | null;
  last_token: number | null;
  start: number | null;
  end: number | null;
  start_pos: Position | null;
  end_pos: Position | null;
  children: TreeNode[];
}

export type OutlineKind = "program" | "division" | "declaratives" | "section" | "paragraph" | "file" | "data";

export interface OutlineItem {
  kind: OutlineKind;
  name: string;
  start: number;
  end: number;
  line: number;
  node_id: number | null;
  children: OutlineItem[];
}

export type Severity = "error" | "warning" | "info";

export interface Message {
  severity: Severity;
  text: string;
  line: number | null;
  column: number | null;
  start: number | null;
  end: number | null;
  token_text: string | null;
  resource: string | null;
}

export interface Metrics {
  tokens: number;
  coverage: number;
  loc: number;
  sloc: number;
  cloc: number;
}

/** The text of a copybook as it was inserted into a file. */
export interface Expansion {
  /** Char offset in the file of what follows the inserted text. */
  at: number;
  resource: string;
  lines: ExpandedLine[];
}

export interface ExpandedLine {
  /** The copybook it is from, which can be a nested one. */
  resource: string;
  line: number;
  tokens: { token: number; text: string; replaced: boolean }[];
}

export interface ParseResult {
  parse_id: ParseId;
  file: string;
  name: string;
  text: string;
  /** The format it was read in, never "auto". */
  format: SourceFormat;
  tab_length: number;
  /** Ascending: the number of columns before each stop. */
  tab_stops: number[];
  valid_input: boolean;
  /** Not valid, but a copybook which cannot be read alone: no fault. */
  is_only_part: boolean;
  tokens: TokenInfo[];
  expansions: Expansion[];
  tree: TreeNode | null;
  outline: OutlineItem[];
  messages: Message[];
  metrics: Metrics;
  elapsed_ms: number;
}

export type HitKind = "node" | "token" | "text" | "value";

export interface QueryHit {
  kind: HitKind;
  label: string;
  text: string;
  node_id: number | null;
  start: number | null;
  end: number | null;
  line: number | null;
  column: number | null;
  resource: string | null;
}

export interface QueryResult {
  hits: QueryHit[];
  elapsed_ms: number;
}

/** start..end is empty for text from elsewhere: line and column are then in `resource`. */
export interface Place {
  start: number | null;
  end: number | null;
  line: number | null;
  column: number | null;
  resource: string | null;
}

export interface DefinitionInfo {
  kind: string;
  name: string;
  detail: string;
  layout: string | null;
  /** What this is a copy of by TYPE, USAGE or SAME AS: an index into `Semantics.definitions`. */
  copy_of: number | null;
  place: Place;
}

export interface NameUse {
  place: Place;
  /** Indices into `Semantics.definitions`. */
  definitions: number[];
  /** Not null for names which come with the compiler or CICS: what is known about them. */
  built_in: string | null;
}

export interface LayoutRow {
  depth: number;
  level: number;
  name: string;
  offset: number | null;
  size: number | null;
  occurs: number | null;
  moves: boolean;
  assumed: boolean;
  clauses: string;
  /** Index into `Semantics.definitions`, if it has a name. */
  definition: number | null;
  place: Place;
}

/** A section or paragraph. */
export interface FlowNode {
  /** Null for the statements before any section or paragraph. */
  name: string | null;
  is_section: boolean;
  place: Place;
  extent: Place;
  reached: boolean;
  entry: boolean;
  /** The run-time system performs it. */
  declarative: boolean;
  ends: boolean;
}

export interface FlowLink {
  /** Indices into `ProgramFlow.nodes`. */
  from: number;
  to: number;
  /** "next" is without a statement: what comes next in the source. */
  kind: "perform" | "goto" | "next";
  through: number | null;
  places: Place[];
  reached: boolean;
}

export type StoreKind = "file" | "sortfile" | "cicsfile" | "table" | "cursor" | "dynamicsql" | "queue" | "container"
  | "segment" | "map" | "terminal" | "program" | "sqlprocedure" | "transaction";

/** Something outside of a program which holds or takes data. */
export interface DataStore {
  kind: StoreKind;
  /** May be empty. */
  name: string;
  /** What a file is assigned to, or the channel of a container. */
  detail: string;
  /** The database of Pro*COBOL at which a table or a procedure is used, as AT names it; may be empty. */
  database: string;
  place: Place | null;
}

/** Between a section or paragraph and a store. Neither way if only control goes there. */
export interface DataTransfer {
  /** In `ProgramFlow.nodes` and `stores`. */
  node: number;
  store: number;
  reads: boolean;
  writes: boolean;
  /** It is not known what the program which is called does: it may be less. */
  unsure: boolean;
  places: Place[];
  reached: boolean;
  /** Only seen when the program was executed with these. Empty if its text tells it. */
  inputs: string[];
  /** Only found from the part of the text of dynamic SQL which is known. */
  partial: boolean;
  /** The texts of dynamic SQL it was found from, with U+FFFC for a part which is not known. */
  texts: string[];
}

export interface ProgramFlow {
  program: string;
  nodes: FlowNode[];
  links: FlowLink[];
  stores: DataStore[];
  transfers: DataTransfer[];
  /** If not, there may be more links. */
  complete: boolean;
}

export interface Semantics {
  definitions: DefinitionInfo[];
  uses: NameUse[];
  layouts: { program: string; rows: LayoutRow[] }[];
  flows: ProgramFlow[];
  messages: Message[];
  elapsed_ms: number;
  /** Why the storage rules are not known at the version of the dialect (T0415): the layouts then have no offsets or lengths. */
  storage_unknown?: string | null;
}

export type FileStatus = "ok" | "warning" | "error";

export interface BatchRow {
  file: string;
  name: string;
  dir: string;
  status: FileStatus;
  errors: number;
  warnings: number;
  metrics: Metrics;
  elapsed_ms: number;
  custom: (string | null)[];
  messages: Message[];
}

export interface BackendInfo {
  name: string;
  version: string;
  mock: boolean;
}

/** For which compiler a file was written, by what is in it. */
export interface DetectedDialect {
  /** The dialect the project has for the file, with the overrides. */
  configured: Dialect;
  verdict: "certain" | "probable" | "open" | "common" | "unknown";
  /** The name of the syntax, such as MF, for "certain" and "probable". */
  syntax: string | null;
  title: string | null;
  /** Those left, for "open". */
  candidates: string[];
  /** The dialects of the settings which fit; empty when nothing tells. */
  fits: Dialect[];
  why: string | null;
  line: number | null;
}

export interface GrammarText {
  name: string;
  text: string;
  rules: [string, number][];
}

export interface ApiError {
  message: string;
}

export function errorText(e: unknown): string {
  if (e && typeof e === "object" && "message" in e) return String((e as ApiError).message);
  return String(e);
}

// --- projects ----------------------------------------------------------------

export interface ProjectFile {
  path: string;
  /** Null for a copybook outside of the project folder. */
  relative: string | null;
  kind: "program" | "copybook";
}

export interface ProgramEntry {
  name: string;
  /** It is contained in another program, so other files cannot call it. */
  is_nested: boolean;
  /** The programs around it, the outermost first. */
  around: string[];
  place: Place;
}

export interface CallEntry {
  /** Several if it depends on what was moved to an item. None if only known at run time. */
  programs: string[];
  text: string;
  place: Place;
  /** Those of `programs` which go to a contained program, in the file of the call, with the programs around it. */
  contained: { name: string; around: string[] }[];
}

export interface CopyEntry {
  name: string;
  library: string | null;
  /** Null if it was not found. */
  path: string | null;
  place: Place;
}

export interface SkippedEntry {
  within: string;
  text: string;
  words: number;
  lines: number;
  place: Place;
}

export interface FileIndex {
  row: BatchRow;
  /** Of the file itself: the metrics count those of copybooks too. */
  lines: number;
  programs: ProgramEntry[];
  calls: CallEntry[];
  copies: CopyEntry[];
  skipped: SkippedEntry[];
  names: Message[];
  /** About its calls to other programs; only known when all are indexed. */
  between: Message[];
}

export interface IndexProgress {
  done: number;
  total: number;
  entry: FileIndex;
}

/** The contents of a cobaltite.toml, defaults filled in. */
export interface Config {
  project: { name: string; sources: string[]; exclude: string[] };
  source: {
    format: SourceFormat;
    dialect: Dialect;
    rules: string[];
    strict: boolean;
    syntax: string;
    sql: SqlPrecompiler;
    "dialog-system": DialogSystem;
    encoding: string;
    extensions: string[];
    /** Not set: 8, or with the dialect mf that of SOURCETABSTOP (HRCDRHCDIRCE). */
    "tab-length"?: number;
    "tab-stops": number[];
  };
  copybooks: { expand: boolean; paths: string[]; extensions: string[]; "extra-word-characters": string };
  parser: {
    grammars: string;
    "word-length": number;
    "line-endings": string;
    "sticky-line-endings": boolean;
    "java-xpath": boolean;
  };
  /** The program which each transaction starts. */
  cics: { transactions: Record<string, string> };
  override: Override[];
  column: CustomColumn[];
}

export interface Override {
  files: string[];
  format?: SourceFormat;
  dialect?: Dialect;
  rules?: string[];
  strict?: boolean;
  syntax?: string;
  sql?: SqlPrecompiler;
  "dialog-system"?: DialogSystem;
  encoding?: string;
  "tab-length"?: number;
  "tab-stops"?: number[];
  expand?: boolean;
}

export interface ConfigProblem {
  message: string;
  line: number | null;
}

export interface ProjectInfo {
  root: string;
  name: string;
  /** Null if there is no cobaltite.toml; `proposal` is then one which fits. */
  config_text: string | null;
  config: Config;
  missing_folders: string[];
  files: ProjectFile[];
  proposal: string | null;
}

export interface Refreshed {
  info: ProjectInfo;
  stale: string[];
  restart: boolean;
  error: ConfigProblem | null;
}

/** A program which runs in the terminal. */
export interface Started {
  id: number;
  folder: string;
  /** The files of the programs it calls. */
  called: string[];
  /** Where it calls programs of which only the run tells the name. */
  unknown: string[];
}

export interface RunOptions {
  /** The file which describes what the program gets. */
  input: string | null;
  /** Not used with `input`, which has them. */
  arguments: string[];
  /** Files with programs it calls, for what the index does not know. */
  also: string[];
  /** What UPSI-0 and those after it are at first, as 0s and 1s; empty for all off. Not used with `input`. */
  switches: string;
  /** The message control system: an address or a .toml file. */
  mcs: string | null;
  /** The switch for USE FOR DEBUGGING. Not used with `input`. */
  debugging: boolean;
}

/** The size of the terminal, and who gets what comes from the tool. */
export interface Screen {
  columns: number;
  rows: number;
  /** Gets bytes, which have to be acknowledged with `terminalSeen`. */
  onOutput(bytes: Uint8Array): void;
  onEnd(e: Ended): void;
}

/** How it ended: `code` is null if it was stopped, or broke for `reason`. `found` counts the SQL of `findSql`. */
export interface Ended {
  code: number | null;
  reason: string | null;
  found: number | null;
}

/** Starts the tool in the terminal. */
function start(command: string, args: Record<string, unknown>, { columns, rows, onOutput, onEnd }: Screen): Promise<Started> {
  const events = new Channel<ArrayBuffer | Ended>();
  events.onmessage = (e) => (e instanceof ArrayBuffer ? onOutput(new Uint8Array(e)) : onEnd(e));
  return invoke<Started>(command, { ...args, size: [columns, rows], events });
}

export const api = {
  runProgram: (path: string, options: RunOptions, screen: Screen) =>
    start("run_program", { path, options: options.input === null ? options : { ...options, arguments: [], switches: "", debugging: false } }, screen),
  /** To Java, into a folder. */
  translateProgram: (path: string, also: string[], folder: string, screen: Screen) => start("translate_program", { path, also, folder }, screen),
  /** Executes it with each description. `semantics` then has what was found. */
  findSql: (path: string, also: string[], inputs: string[], screen: Screen) => start("find_sql", { path, also, inputs }, screen),
  hasJava: (folder: string) => invoke<boolean>("has_java", { folder }),
  terminalInput: (id: number, text: string) => invoke<void>("terminal_input", { id, text }),
  terminalResize: (id: number, columns: number, rows: number) => invoke<void>("terminal_resize", { id, columns, rows }),
  terminalSeen: (id: number, bytes: number) => invoke<void>("terminal_seen", { id, bytes }),
  /** Whatever runs. */
  stopProgram: () => invoke<void>("stop_program"),
  backendInfo: () => invoke<BackendInfo>("backend_info"),
  openProject: (root: string) => invoke<{ info: ProjectInfo; error: ConfigProblem | null }>("open_project", { root }),
  closeProject: () => invoke<void>("close_project"),
  /** Resolves with false if it was stopped. */
  indexProject: (files: string[] | null) => invoke<boolean>("index_project", { files }),
  refreshProject: (changed: string[]) => invoke<Refreshed>("refresh_project", { changed }),
  checkConfig: (text: string) => invoke<{ config: Config | null; error: ConfigProblem | null }>("check_config", { text }),
  updateConfig: (text: string, config: Config) => invoke<string>("update_config", { text, config }),
  saveConfig: (text: string) => invoke<void>("save_config", { text }),
  parseFile: (path: string) => invoke<ParseResult>("parse_file", { path }),
  detectDialect: (path: string) => invoke<DetectedDialect>("detect_dialect", { path }),
  queryXPath: (parseId: ParseId, xpath: string) => invoke<QueryResult>("query_xpath", { parseId, xpath }),
  semantics: (parseId: ParseId, path: string) => invoke<Semantics>("semantics", { parseId, path }),
  releaseParse: (parseId: ParseId) => invoke<void>("release_parse", { parseId }),
  startedWith: () => invoke<string | null>("started_with"),
  folderOf: (path: string) => invoke<string>("folder_of", { path }),
  isFolder: (path: string) => invoke<boolean>("is_folder", { path }),
  grammar: () => invoke<GrammarText>("grammar"),
  writeTextFile: (path: string, contents: string) => invoke<void>("write_text_file", { path, contents }),
  /** Now there is something in `startedWith` again. */
  onStartedAgain: (cb: () => void): Promise<UnlistenFn> => listen("started-again", () => cb()),
  onIndexProgress: (cb: (p: IndexProgress) => void): Promise<UnlistenFn> =>
    listen<IndexProgress>("index-progress", (e) => cb(e.payload)),
  onCallsChecked: (cb: (found: [string, Message[]][]) => void): Promise<UnlistenFn> =>
    listen<[string, Message[]][]>("calls-checked", (e) => cb(e.payload)),
  onFilesChanged: (cb: (paths: string[]) => void): Promise<UnlistenFn> =>
    listen<string[]>("files-changed", (e) => cb(e.payload)),
};
