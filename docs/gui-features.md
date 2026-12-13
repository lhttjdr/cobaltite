# Desktop application: compared with the Java version

This file compares the Swing GUI of Koopa (`koopa/src/apps/koopa/app`) with the Tauri 2
port in `apps/cobaltite-gui`. The port talks to a parsing backend through the
`cobaltite_api::Backend` trait (`crates/cobaltite-api`). The backend is
`CobaltiteBackend` (`crates/cobaltite-backend`): the real grammars, without
preprocessing for now. Set `COBALTITE_MOCK=1` to use `MockBackend`, a heuristic
tokenizer, instead.

## Running

```sh
cd apps/cobaltite-gui
npm install
npm run tauri dev                          # dev window with hot reload (Vite on :1420)
npm run build                              # frontend only (tsc + vite -> dist/)
npx tauri build --debug --no-bundle        # standalone debug exe, no installer
cargo build -p cobaltite-gui                   # from the workspace root; dist/ must exist first
```

A plain `cargo build` of the debug binary loads the UI from `devUrl`, so start
`npm run dev` alongside it, or use `npm run tauri dev`. The workspace uses
`resolver = "3"` with `rust-version = "1.91"`, so Cargo picks Tauri crate
versions that work with Rust 1.91. The backend is chosen in `main` of
`apps/cobaltite-gui/src-tauri/src/main.rs`.

Legend: **Done** = implemented in the port. **Partial** = implemented with
limitations. **TODO** = not implemented yet.

## Main window (`Koopa.java`)

| Swing feature | Status | Notes |
| --- | --- | --- |
| Tabbed main window: fixed "Overview" tab plus one tab per opened file | Done | Tabs can be closed with the × button, Ctrl+W or a middle click. |
| Tab title shows coverage when below 100% (`name (97.3%)`) | Done | |
| Opening a folder starts a batch parse in the Overview | Done | Separate "Parse folder…" action. |
| Re-opening an already open file | Done | Switches to the existing tab. The Swing app had this as a TODO. |
| Progress dialog while parsing | Partial | A busy cursor plus a status-bar message, not a modal dialog. |
| Command-line options (format, preprocess, copybook paths, tabs, file to open) | TODO | Needs a CLI-args plugin or `std::env::args` passed to the frontend. |
| Drag and drop of files | Done | Folders are batch-parsed. It was commented out in Swing (SourceForge issue 6). |

## File menu / actions

| Swing feature | Status | Notes |
| --- | --- | --- |
| Parse… (open file dialog, filtered by COBOL extensions) | Done | Tauri dialog plugin. Several files can be selected at once. |
| Reload (Ctrl+R) | Done | |
| Close (Ctrl+W / Esc) | Done | Only Ctrl+W. Esc is left to CodeMirror's search panel. |
| Quit parsing (Ctrl+B) | Done | `cancel_batch` command and a `CancelFlag` in the backend. |
| Clear results | Done | |
| Export batch results to CSV (Ctrl+E) | Done | Save dialog plus the `write_text_file` command. |
| Debug (Ctrl+D): record a parse log with a grammar trace, stack table and code view (`debug/*`) | TODO | Needs a backend tracing API, for example `Backend::trace_parse` returning events. |

## Parser settings menu and dialogs

All of these are in one modal **Settings** dialog. Settings are saved with
`tauri-plugin-store` (`settings.json` in the app data dir). Defaults come
from `ParserSettings::default()` through the `default_settings` command.

| Swing feature | Status | Notes |
| --- | --- | --- |
| Source format: Fixed / Free / Variable | Done | Also **Auto**, an extension (the mock guesses the format). |
| Preprocessing enabled/disabled | Yes | With preprocessing on, `CobaltiteBackend` parses with `cobaltite_parser::CobolParser` (copybook paths from the settings); the line ending settings only apply with it off. The mock only marks COPY statements as directives. |
| Copybook paths selector | Done | Add a folder with the dialog plugin; remove from a list. |
| Encoding of the sources | Done | UTF-8, GBK, Big5, Shift_JIS and others. Java only had the `koopa.encoding` system property. |
| File extensions (sources / copybooks) | Done | Used by `list_sources` and by the open-file filter. |
| Line endings (`13-10,13,10`) and sticky line endings | Done | Validated with the Java regex. The mock ignores them. |
| Tab length / tab stops | Done | The mock ignores them. |
| COBOL words: max length, extra characters allowed in copybooks | Done | The mock warns on overlong words. The extra characters are ignored. |
| Custom overview columns (`koopa.properties`: `koopa.customColumn.<key>.title/xpath`) | Done | Edited in the Settings dialog instead of a properties file. |
| Grammar folder (extension) | Done | `.kg` files in a folder replace the built-in grammars of the same name (`GrammarSources::from_dir`); they are re-read when they change, so grammars can be edited without recompiling. The grammar view shows that folder's `Cobol.kg`. |
| Java (Jaxen) compatible XPath (extension) | Done | Standard XPath 1.0 by default (`cobaltite-xpath`); this switches to `Mode::Java` for files parsed afterwards. |
| Per-file factory/settings (each Detail held its own copy) | TODO | The port uses one global settings object. |

## Navigation menu

| Swing feature | Status | Notes |
| --- | --- | --- |
| Find / Find again (Ctrl+F / Ctrl+G) | Done | CodeMirror search panel (Ctrl+F, F3 / Ctrl+G). |
| Go to line (Ctrl+L) | Done | CodeMirror `gotoLine`. |

## Syntax tree menu

| Swing feature | Status | Notes |
| --- | --- | --- |
| Show grammar (grammar view with rule lookup) | Done | Grammar tab: filterable rule list and read-only source with simple highlighting. Rule names in the token path, and double-clicked tree nodes, jump to the rule. The text comes from `Backend::grammar(settings)` (the grammar folder's `Cobol.kg`, or the built-in one); the mock serves a small fake excerpt. |
| Show AST (separate tree window following the token selection) | Done | A "Parse tree" panel next to the outline, rendered lazily. It follows the cursor, and clicking a node selects its source range. |
| Export AST to XML | Done | Built in the frontend from `TreeNode`. Tokens become `<t line col>` elements. The format is not identical to Java's `ToXml`. |
| Query using XPath (Ctrl+K): query field, results table (type, text, line, column, resource), double-click scrolls to the hit, all hits highlighted | Done | XPath panel per file, with all hits highlighted in the source. Full XPath 1.0 with `CobaltiteBackend`; the mock supports only a subset: `/`, `//`, names, `*`, `text()`, `node()`, `.`, `[n]`, `[childName]`, `count(...)`. |

## Logging menu

| Swing feature | Status | Notes |
| --- | --- | --- |
| Per-category log4j levels (grammar, line splitting, directives, COPY, REPLACE, …) | TODO | Needs backend logging (`tracing`) and a command to set filters. |
| Log output | Partial | The "Log" tab shows frontend events (parses, timings, queries, batch summaries). Backend log streaming is TODO. |

## Help menu

| Swing feature | Status | Notes |
| --- | --- | --- |
| Markdown views (README, Contributors, License) | Partial | One bundled Help page (`src/help.md`), rendered with `marked`. README/License pages are TODO. |

## Detail (per-file) view (`components/detail`, `sourceview`, `outline`, `highlights`)

| Swing feature | Status | Notes |
| --- | --- | --- |
| Source view with line numbers | Done | CodeMirror 6, read-only. |
| Styling by token tag: comment, string, compiler directive, water (bold blue), land, non-program-area (grey), replaced text (beige background) | Done | Mark decorations built from `TokenInfo.categories` (`tok-<category>` CSS classes), not from a CodeMirror language mode. Colours follow `GetStyle`. |
| Squiggly underlines for errors/warnings | Done | Wavy red/amber underline, with the message as a tooltip. |
| Current-line highlight (`LinePainter`) | Done | |
| Outline (programs, declaratives, sections, paragraphs) with icons; selecting an entry scrolls to it | Done | It also selects the range and the tree node. Beyond Java: divisions, files and level 01/77/78 data items, collapsible levels, and a filter box. |
| Messages table (status, line, char, token, message, resource); click jumps to the token | Done | |
| Selection panel: grammar path (clickable to grammar), tags, text, hex | Done | |
| Source panel: from/to location, chain of replaced locations | Done | Uses `TokenInfo.source` and `TokenInfo.replacing`. |
| Editing the source and re-parsing | TODO | The view is read-only. Editing would need an incremental or full re-parse API that takes the text. |

## Beyond the Swing application

| Feature | Status | Notes |
| --- | --- | --- |
| Go to definition (F12, Ctrl+click), also into copybooks | Done | `Backend::semantics`, from `cobaltite-semantics`. Not supported by the mock. |
| Find references (Shift+F12) | Done | Within one source file. The References panel also lists the candidates for an ambiguous name. |
| Layout panel: offset, length and clauses of every data item | Done | The Compiler setting picks the storage rules of IBM Enterprise COBOL, Micro Focus, Fujitsu NetCOBOL or Hitachi COBOL2002. |
| Check panel: undefined and ambiguous names, wrong data descriptions | Done | Certain problems are errors, others warnings. |

## Overview (batch) (`components/overview`, `batchit`)

| Swing feature | Status | Notes |
| --- | --- | --- |
| Recursive folder walk filtered by COBOL extensions | Done | `Backend::list_sources`. |
| Table: Status, Errors, Warnings, Tokens, Coverage, LOC, SLOC, CLOC, File, Path, Time + custom XPath columns | Done | Sortable by clicking a column header, with striped rows. |
| Progress bar with "n ok, n with warnings, n in error" | Done | Driven by `batch-progress` events. |
| Messages table for the selected row; clicking a message opens the file at it | Done | |
| Double-click a row to open the file | Done | |
| Singly opened files are added to the overview | Done | |

## Not applicable or dropped

- Mac screen menu bar and Swing look-and-feel tweaks.
- Splash icons from `resources/splashy`, replaced by CSS badges and letter icons.
