// TypeScript mirror of crates/koopa-api/src/types.rs, plus typed wrappers
// around the Tauri commands in src-tauri/src/main.rs.
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

export type ParseId = number;
export type SourceFormat = "fixed" | "free" | "variable" | "auto";

/** IBM Enterprise COBOL or Micro Focus. */
export type Dialect = "ibm" | "mf";

export interface CustomColumn {
  title: string;
  xpath: string;
}

export interface ParserSettings {
  format: SourceFormat;
  preprocessing: boolean;
  copybook_paths: string[];
  source_extensions: string[];
  copybook_extensions: string[];
  cobol_word_length: number;
  extended_word_chars_in_copybooks: boolean;
  extended_word_chars: string;
  line_endings: string;
  sticky_line_endings: boolean;
  tab_length: number;
  tab_stops: number[];
  custom_columns: CustomColumn[];
  /** Java (Jaxen) compatible XPath instead of standard XPath 1.0. */
  java_xpath: boolean;
  /** Folder of .kg grammar files overriding the built-in ones ("" = built-in). */
  grammar_dir: string;
  /** Whose storage rules the record layouts follow. */
  dialect: Dialect;
  /** Encoding of the sources, e.g. "GBK"; "" for UTF-8. */
  encoding: string;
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

export type Severity = "error" | "warning";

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

export interface ParseResult {
  parse_id: ParseId;
  file: string;
  name: string;
  text: string;
  valid_input: boolean;
  tokens: TokenInfo[];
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
  place: Place;
}

export interface NameUse {
  place: Place;
  /** Indices into `Semantics.definitions`. */
  definitions: number[];
}

export interface LayoutRow {
  depth: number;
  level: number;
  name: string;
  offset: number | null;
  size: number | null;
  occurs: number | null;
  moves: boolean;
  clauses: string;
  place: Place;
}

export interface Semantics {
  definitions: DefinitionInfo[];
  uses: NameUse[];
  layouts: { program: string; rows: LayoutRow[] }[];
  messages: Message[];
  elapsed_ms: number;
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

export interface BatchProgress {
  done: number;
  total: number;
  row: BatchRow;
}

export interface BatchSummary {
  total: number;
  ok: number;
  warnings: number;
  errors: number;
  cancelled: boolean;
  elapsed_ms: number;
}

export interface BackendInfo {
  name: string;
  version: string;
  mock: boolean;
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

export const api = {
  backendInfo: () => invoke<BackendInfo>("backend_info"),
  defaultSettings: () => invoke<ParserSettings>("default_settings"),
  parseFile: (path: string, settings: ParserSettings) => invoke<ParseResult>("parse_file", { path, settings }),
  queryXPath: (parseId: ParseId, xpath: string) => invoke<QueryResult>("query_xpath", { parseId, xpath }),
  semantics: (parseId: ParseId, dialect: Dialect) => invoke<Semantics>("semantics", { parseId, dialect }),
  isFolder: (path: string) => invoke<boolean>("is_folder", { path }),
  releaseParse: (parseId: ParseId) => invoke<void>("release_parse", { parseId }),
  batchParse: (path: string, settings: ParserSettings) => invoke<BatchSummary>("batch_parse", { path, settings }),
  cancelBatch: () => invoke<void>("cancel_batch"),
  grammar: (settings: ParserSettings) => invoke<GrammarText>("grammar", { settings }),
  writeTextFile: (path: string, contents: string) => invoke<void>("write_text_file", { path, contents }),
  onBatchProgress: (cb: (p: BatchProgress) => void): Promise<UnlistenFn> =>
    listen<BatchProgress>("batch-progress", (e) => cb(e.payload)),
};
