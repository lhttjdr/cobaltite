# Desktop application: compared with the Java version

The desktop application and its projects (`cobaltite.toml`), compared with the Swing application of Koopa.

Related: [desktop application](../../README.md#desktop-application-1) · [compatibility](../dialects/compatibility/README.md) · [all docs](../README.md)

This compares the Swing application of Koopa (`koopa/src/apps/koopa/app`) with
`apps/cobaltite-gui`, which is made with Tauri 2. Java opens files, and parses them
or a folder with settings from its menus. Cobaltite opens a folder as a project: its
settings are in a `cobaltite.toml`, and all of its programs are indexed, and again
when they change. So some features are found elsewhere, or are not needed.

The frontend is TypeScript (`src`). The commands it calls are in
`src-tauri/src/main.rs`, `project.rs` and `run.rs` next to it. These use
`cobaltite-project` and the `cobaltite_api::Backend` trait, which is implemented by
`CobaltiteBackend` (`crates/cobaltite-backend`). With `COBALTITE_MOCK=1` it is
`MockBackend` instead, a heuristic tokenizer which does without grammars and cannot
resolve names or check calls.

## Running

```sh
cd apps/cobaltite-gui
npm install
npm run tauri dev                          # dev window with hot reload (Vite on :1420)
npm run build                              # frontend only (tsc + vite -> dist/)
npx tauri build --debug --no-bundle        # standalone debug exe, no installer
cargo build -p cobaltite-cli               # what runs programs; has to be next to the application
npm run bundle                             # installers, with that in them
cargo build -p cobaltite-gui               # from the workspace root; dist/ must exist first
```

A plain `cargo build` of the debug binary loads the pages from `devUrl`, so start
`npm run dev` alongside it, or use `npm run tauri dev`.

## Running programs

Java has nothing like this. **Run** (F9) starts `cobaltite run --project .` in the folder
of the project, with the file which is shown and those with the programs it calls, as
far as the index knows them. It knows names in literals, and those in items which only
get literals; others can be added in the options (**…** beside **Run**), which also have
the description of the input, or the arguments, the switches and `--debugging` which it would have,
and the message control system (`--mcs`). These are kept for each file in the
preferences of the application, not in `cobaltite.toml`. It is a process of its own, so it can be stopped whatever
it does, in a pseudoterminal (`cobaltite-terminal`: ConPTY on Windows, a PTY elsewhere)
which xterm.js shows. So `ACCEPT` works as in any terminal. The page tells how much of the
output it has shown, and the program waits if that is too far behind.

Two more commands work the same way. **Translate to Java…** starts `cobaltite java`, and
**Execute to find SQL…** starts `cobaltite sql -o`, which also writes what it found as
JSON. The application shows that in the picture of data until the sources change.

Only Windows was tried by hand. The terminal, without the window, is also tested on
Linux by the workflow, and on macOS when that is started by hand.

Legend: **Yes** = it has that. **Other** = there is something else for it.
**No** = it does not have it.

## Main window (`Koopa.java`)

| Swing feature | | In Cobaltite |
| --- | --- | --- |
| A tab for the overview, and one for each file | Other | One view at a time, with a history (Alt+←, Alt+→, buttons of the mouse). Files are chosen from the tree at the left, or by name with Ctrl+P. The last 10 are kept ready. |
| Title of a tab with the coverage below 100% | Other | Above the source, and in the overview. |
| Opening a folder parses all of it | Yes | Opens it as a project (Ctrl+O). For a folder without `cobaltite.toml`, settings are proposed first. |
| Progress while parsing | Yes | In the overview and at the bottom; files can be opened meanwhile. |
| File to open on the command line | Yes | `cobaltite-gui PROG.CBL`, or a folder. A file is opened with its project: the nearest folder around it with a `cobaltite.toml`, or else its own folder. |
| Other options on the command line: format, preprocessing, copybook paths, tabs | Other | They are in `cobaltite.toml`. |
| Drag and drop (commented out in Java) | Yes | A folder, or a file as on the command line. If several are dropped, only the first is opened. |

## File menu

| Swing feature | | In Cobaltite |
| --- | --- | --- |
| Parse… (choose a file) | Other | The dialog only opens folders. A single file can be dropped on the window. |
| Reload (Ctrl+R) | Yes | Ctrl+R or F5; not needed for changes, as these are noticed. |
| Close (Ctrl+W, Esc) | No | There are no tabs to close. The project can be closed. |
| Quit parsing (Ctrl+B) | No | Indexing only stops when the project is closed, another one is opened, or its settings change. |
| Clear results | Other | Close the project. |
| Export the results as CSV (Ctrl+E) | Yes | A button in the overview, or with Ctrl+P. The columns are others than in Java. |
| Debug (Ctrl+D): the trace of the grammar, with the stack and code (`debug/*`) | No | Not planned. |

## Parser settings

All settings are in `cobaltite.toml`, and can be edited in **Project settings** as a
form or as text. `[[override]]` has other ones for some of the files.

| Swing feature | | In Cobaltite |
| --- | --- | --- |
| Source format: fixed, free, variable | Yes | Also tandem, and auto: found out for each file. |
| Preprocessing on or off | Yes | On unless `expand = false`. |
| Copybook paths | Yes | `paths`; built-in copybooks come after these. |
| File extensions of sources and copybooks | Yes | |
| Line endings, and sticky ones | Yes | |
| Tab length and tab stops | Yes | With the dialect of Micro Focus those of `SOURCETABSTOP` (HRCDRHCDIRCE); others are refused ([compatibility.md](../dialects/compatibility/README.md)). |
| Longest word, extra characters in words of copybooks | Yes | |
| Custom columns in the overview (`koopa.properties`) | Yes | `[[column]]`, or in the form. |
| Settings of their own for each file | Yes | `[[override]]`. |

Not in Java's menus: the compiler whose rules hold, checking the syntax for it, the
SQL precompiler, the mode of Dialog System, the encoding, a folder with other grammars, and XPath as in
Java (otherwise it is standard XPath 1.0).

The dialect is also at the bottom of the window. For the file which is shown it is
the one of its settings, with those of `[[override]]`, and the file is looked through
for what tells the compiler, as `cobaltite detect` does; where the two differ, both are
shown, marked, and the tooltip tells what was found and on which line. A click gives
the list of dialects. One chosen there is written into `cobaltite.toml` as `dialect`
of `[source]`, as **Project settings** would do it: it holds for the whole project and
stays, and the project is indexed again and the file parsed again with it. A file with
a dialect of its own in `[[override]]` keeps it; the list says so.

## Navigation and syntax tree menus

| Swing feature | | In Cobaltite |
| --- | --- | --- |
| Find, find again (Ctrl+F, Ctrl+G) | Yes | Also F3. Not in the text of copybooks which is shown in a program. |
| Go to line (Ctrl+L) | Yes | Also a number after Ctrl+P. |
| Show grammar, with its rules | Yes | With Ctrl+P. Clicking "Syntax" of a name or double-clicking a node of the tree leads to the rule. It is `Cobol.kg` of the grammar folder, if one is set. |
| Show the syntax tree, following the cursor | Yes | Beside the source. Clicking a node marks its text. |
| Export the syntax tree as XML | Yes | With Ctrl+P. The format is not the one of Java's `ToXml`. |
| Query using XPath (Ctrl+K), with a table of what is found | Yes | All of it is marked in the source. |

## Logging and help menus

| Swing feature | | In Cobaltite |
| --- | --- | --- |
| Levels for the log of each category | No | Not planned. |
| Log | Other | What was opened, parsed and went wrong, with Ctrl+P; nothing from within the parser. |
| README, contributors, licence | Other | A help page (F1) in English, Japanese and Chinese. The others are not shown. |

## A file (`components/detail`, `sourceview`, `outline`, `highlights`)

| Swing feature | | In Cobaltite |
| --- | --- | --- |
| Source with line numbers and the current line marked | Yes | CodeMirror 6, read-only. Also the areas of COBOL and a ruler. |
| Colours for comments, strings, directives, skipped and replaced text | Yes | From the tokens of the parser, not from a mode of the editor. |
| Squiggly lines for errors and warnings | Yes | With the message as a tooltip. What is wrong in calls between programs is only in the list of problems. |
| Outline which follows the source | Yes | Also divisions, files, and data at levels 01, 77 and 78, with a filter. |
| Table of messages | Yes | **Problems**, also with the passages which were skipped. |
| Selection: path in the grammar, tags, text, hex | Yes | In the panel beside the source, under **Token** and **Syntax tree**. |
| Where a token comes from, and what it replaced | Yes | Under **Token**. |
| Editing the source | No | The [language server](../../README.md#language-server) does this for editors. |

## Overview (`components/overview`, `batchit`)

| Swing feature | | In Cobaltite |
| --- | --- | --- |
| All sources in a folder and those below it | Yes | `sources` and `exclude` in `cobaltite.toml` choose them. |
| Table with status, errors, warnings, tokens, coverage, lines, time | Other | Name, a picture from the first line to the last, understood, problems and lines; the rest is in the CSV export. |
| Sorting, and custom columns | Yes | Also filters for programs with problems or skipped code. |
| Numbers of files which are right, with warnings, with errors | Other | How many have problems, and how many could not be parsed. |
| Messages of the selected row, which lead to the file | Yes | |
| Double-click opens the file | Yes | |
| Files which are opened get added | Other | All programs of the project are there from the start. |

## Not in Java

How to use these is in the help of the application.

- The text of copybooks within the program.
- What a name is, where it is defined and used, the bytes it takes, who calls a
  program and who uses a copybook; go to definition with F12 or Ctrl+click.
- Wrong and undefined names, data descriptions which are wrong, code which is
  never executed, and calls which do not fit the program.
- Record layouts by the rules of a compiler.
- Pictures of the flow of control and of the flow of data.
- Skipped code and missing copybooks of the whole project.
- Recent projects, a dark theme, and three languages.
