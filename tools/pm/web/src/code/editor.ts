/** Monaco, the COBOL tokenizer and the Monaco side of the LSP (DESIGN.md 9.14). Loaded only when a file with text opens. */

import * as monaco from "monaco-editor/editor/editor.api";
import "monaco-editor/editor/contrib/clipboard/browser/clipboard.js";
import "monaco-editor/editor/contrib/contextmenu/browser/contextmenu.js";
import "monaco-editor/editor/browser/widget/diffEditor/diffEditor.contribution";
import "monaco-editor/editor/contrib/folding/browser/folding.js";
import "monaco-editor/editor/contrib/hover/browser/hoverContribution.js";
import "monaco-editor/editor/contrib/find/browser/findController.js";
import "monaco-editor/editor/contrib/gotoSymbol/browser/goToCommands.js";
import "monaco-editor/editor/contrib/gotoSymbol/browser/link/goToDefinitionAtPosition.js";
import EditorWorker from "monaco-editor/editor/editor.worker?worker";
import { registerCobol } from "./cobol-rules";
import { isCobol, languageOf } from "./language";
import { MARKER_OWNER, LspClient, type LspDiagnostic, type LspHover, type LspLocation, type LspPosition, type Marker, type MarkerAdapter, fileUri, pathOfUri } from "./lsp";

registerCobol(monaco);

const environment = globalThis as unknown as { MonacoEnvironment?: unknown };
environment.MonacoEnvironment = { getWorker: () => new EditorWorker() };

export { LspClient, MARKER_OWNER, fileUri, isCobol, languageOf, pathOfUri };
export type { LspDiagnostic, LspHover, LspLocation, LspPosition, Marker, MarkerAdapter };

export interface EditorOptions {
  container: HTMLElement;
  path: string;
  text: string;
  /** `cobol` or `plaintext`; by the path when absent. */
  language?: string;
  dark: boolean;
  /** 1-based lines to highlight and scroll to. */
  line?: [number, number] | null;
  ariaLabel?: string;
  onCursorLine?: (line: number) => void;
  onDefinitionRequest?: (position: LspPosition) => Promise<LspLocation[]>;
  /** Locations and the cursor's pixel point, where the menu of several definitions opens. */
  onDefinitionResult?: (locations: LspLocation[], at?: { x: number; y: number }) => void;
  onHoverRequest?: (position: LspPosition) => Promise<LspHover | null>;
}

export interface DiffEditorOptions {
  container: HTMLElement;
  original: string;
  modified: string;
  path: string;
  dark: boolean;
  ariaLabel?: string;
}

export interface EditorHandle {
  dispose(): void;
  setTheme(dark: boolean): void;
  reveal(line: number, column?: number): void;
}

let current: { options: EditorOptions; editor: monaco.editor.IStandaloneCodeEditor } | null = null;
let currentModel: monaco.editor.ITextModel | null = null;

/** The Monaco markers of the model shown now. */
export const markers: MarkerAdapter = {
  set(owner, _uri, list) {
    if (currentModel) monaco.editor.setModelMarkers(currentModel, owner, list as unknown as monaco.editor.IMarkerData[]);
  },
  clear(owner) {
    if (currentModel) monaco.editor.setModelMarkers(currentModel, owner, []);
  },
};

monaco.languages.registerDefinitionProvider("cobol", {
  provideDefinition(_model, position) {
    const bridge = current;
    const ask = bridge?.options.onDefinitionRequest;
    if (!bridge || !ask) return Promise.resolve(null);
    const dom = bridge.editor.getDomNode();
    const spot = bridge.editor.getScrolledVisiblePosition(position);
    const at = dom && spot ? { x: dom.getBoundingClientRect().left + spot.left, y: dom.getBoundingClientRect().top + spot.top + spot.height } : undefined;
    return ask({ line: position.lineNumber - 1, character: position.column - 1 })
      .then((locations) => {
        bridge.options.onDefinitionResult?.(locations, at);
        return null;
      })
      .catch(() => null);
  },
});

monaco.languages.registerHoverProvider("cobol", {
  provideHover(_model, position) {
    const bridge = current;
    const ask = bridge?.options.onHoverRequest;
    if (!bridge || !ask) return Promise.resolve(null);
    return ask({ line: position.lineNumber - 1, character: position.column - 1 })
      .then((hover) => {
        if (!hover) return null;
        return {
          contents: [{ value: hover.contents }],
          range: hover.range
            ? new monaco.Range(hover.range.start.line + 1, hover.range.start.character + 1, hover.range.end.line + 1, hover.range.end.character + 1)
            : undefined,
        };
      })
      .catch(() => null);
  },
});

const themeOf = (dark: boolean) => (dark ? "vs-dark" : "vs");

export function mountEditor(options: EditorOptions): EditorHandle {
  monaco.editor.setTheme(themeOf(options.dark));
  const language = options.language ?? languageOf(options.path);
  const model = monaco.editor.createModel(options.text, language);
  currentModel = model;
  const editor = monaco.editor.create(options.container, {
    model,
    readOnly: true,
    lineNumbers: "on",
    folding: true,
    minimap: { enabled: false },
    wordWrap: "off",
    automaticLayout: true,
    ariaLabel: options.ariaLabel ?? options.path,
    scrollBeyondLastLine: false,
  });
  current = { options, editor };
  const highlights = editor.createDecorationsCollection([]);
  const mark = (line: [number, number] | null | undefined) => {
    if (!line || line[0] < 1 || line[0] > model.getLineCount()) {
      highlights.set([]);
      return;
    }
    const end = Math.min(Math.max(line[1], line[0]), model.getLineCount());
    highlights.set([
      {
        range: new monaco.Range(line[0], 1, end, model.getLineMaxColumn(end)),
        options: { isWholeLine: true, className: "code-line-on" },
      },
    ]);
    editor.revealLineInCenter(line[0]);
  };
  mark(options.line);
  const first = options.line?.[0] ?? 1;
  if (first <= model.getLineCount()) editor.setPosition({ lineNumber: first, column: 1 });
  options.onCursorLine?.(first);
  const cursor = editor.onDidChangeCursorPosition((event) => options.onCursorLine?.(event.position.lineNumber));

  return {
    dispose() {
      cursor.dispose();
      editor.dispose();
      model.dispose();
      if (current?.options === options) current = null;
      if (currentModel === model) currentModel = null;
    },
    setTheme(dark) {
      monaco.editor.setTheme(themeOf(dark));
    },
    reveal(line, column = 1) {
      const at = Math.min(Math.max(1, line), model.getLineCount());
      editor.setPosition({ lineNumber: at, column });
      editor.revealLineInCenter(at);
      editor.focus();
    },
  };
}

export function mountDiffEditor(options: DiffEditorOptions): EditorHandle {
  monaco.editor.setTheme(themeOf(options.dark));
  const language = languageOf(options.path);
  const original = monaco.editor.createModel(options.original, language);
  const modified = monaco.editor.createModel(options.modified, language);
  const editor = monaco.editor.createDiffEditor(options.container, {
    readOnly: true,
    originalEditable: false,
    minimap: { enabled: false },
    wordWrap: "off",
    automaticLayout: true,
    ariaLabel: options.ariaLabel ?? options.path,
  });
  editor.setModel({ original, modified });
  return {
    dispose() {
      editor.dispose();
      original.dispose();
      modified.dispose();
    },
    setTheme(dark) {
      monaco.editor.setTheme(themeOf(dark));
    },
    reveal() {},
  };
}
