import type * as Monaco from "monaco-editor/editor/editor.api";
import { COBOL_CONFIG, COBOL_EXTENSIONS } from "./language";

/** A curated list of common reserved words; not the whole table of the compiler. */
const KEYWORDS = [
  "ACCEPT", "ADD", "ALL", "AND", "CALL", "CLOSE", "COMP", "COMP-3", "COMP-5", "COMPUTE", "COPY", "DATA",
  "DISPLAY", "DIVIDE", "DIVISION", "ELSE", "END-EVALUATE", "END-IF", "END-PERFORM", "END-READ", "END-STRING",
  "END-SEARCH", "END-UNSTRING", "END-WRITE", "ENTRY", "EVALUATE", "EXIT", "FD", "FILE", "FILE-CONTROL",
  "FILLER", "FROM", "GOBACK", "IDENTIFICATION", "IF", "INITIALIZE", "INPUT", "INPUT-OUTPUT", "INSPECT",
  "INTO", "IS", "LINKAGE", "LOCAL-STORAGE", "MERGE", "MOVE", "MULTIPLY", "NOT", "OCCURS", "OF", "OPEN",
  "OR", "OTHER", "OUTPUT", "PIC", "PICTURE", "PERFORM", "PROCEDURE", "PROGRAM-ID", "READ", "REDEFINES",
  "RETURN", "REWRITE", "RUN", "SEARCH", "SECTION", "SELECT", "SET", "SORT", "STOP", "STRING", "SUBTRACT",
  "THRU", "THROUGH", "TIMES", "TO", "UNSTRING", "UNTIL", "USAGE", "USING", "VALUE", "VALUES", "VARYING",
  "WHEN", "WORKING-STORAGE", "WRITE",
];

/** A comment from `*>` anywhere; fixed-format comment at column 7; strings, numbers, names, words and punctuation. */
export const COBOL_MONARCH: Monaco.languages.IMonarchLanguage = {
  ignoreCase: true,
  unicode: true,
  defaultToken: "",
  keywords: KEYWORDS,
  tokenizer: {
    root: [
      [/^[ 0-9]{6}[*/].*$/, "comment"],
      [/\*>.*$/, "comment"],
      [/"(?:[^"]|"")*"/, "string"],
      [/'(?:[^']|'')*'/, "string"],
      [/\d+(?:\.\d+)?(?:[eE][+-]?\d+)?/, "number"],
      [/[\p{L}_][\p{L}\p{N}_-]*/u, { cases: { "@keywords": "keyword", "@default": "identifier" } }],
      [/[+\-*/=<>()[\]{},.;:@#$%&|^~]/, "operator"],
      [/\s+/, "white"],
    ],
  },
};

let registered = false;

/** Registers the language `cobol`, its six extensions, the configuration and the Monarch tokenizer, once. */
export function registerCobol(monaco: typeof Monaco): void {
  if (registered) return;
  registered = true;
  monaco.languages.register({
    id: "cobol",
    extensions: COBOL_EXTENSIONS.map((e) => `.${e}`),
  });
  monaco.languages.setLanguageConfiguration("cobol", COBOL_CONFIG);
  monaco.languages.setMonarchTokensProvider("cobol", COBOL_MONARCH);
}
