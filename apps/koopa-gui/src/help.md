# Koopa

Koopa is a COBOL island-parser generator. This application lets you parse
COBOL sources and inspect the results.

## Getting started

- **Open file…** (Ctrl+O) parses a single file and opens it in a new tab.
- **Parse folder…** (Ctrl+Shift+O) batch-parses every COBOL source below a
  folder and lists the results in the **Overview** tab.
- **Settings** configures the parser: source format, preprocessing and
  copybook paths, file extensions, COBOL word length, line endings, tabs,
  custom XPath columns for the overview, a **grammar folder** whose `.kg`
  files (`Cobol.kg`, `SQL.kg`, ...) replace the built-in grammars (edit them
  and reload a file to see the effect), and Java (Jaxen) compatible XPath.

## File view

- The source view is highlighted from the parser's tokens: comments, strings,
  compiler directives, *water* (code the grammar skipped) and *land* (code the
  grammar recognised). Text outside the program area is grey.
- Errors and warnings are underlined; hover for the message. The **Messages**
  panel lists them; click one to jump to it.
- Click in the source to see the token's grammar **path**, tags, text and hex
  dump (**Selection**) and its origin (**Source**). The parse tree follows the
  cursor.
- The **Outline** lists programs, divisions, sections and paragraphs, and in
  the data division files (FD/SD) and level 01, 77 and 78 items. Statements are
  in the parse tree. Type in the box above it to filter by name.
- The **XPath** panel (Ctrl+K) queries the syntax tree; hits are highlighted.
  Example queries: `//paragraph/paragraphName`, `count(//dataDescriptionEntry)`.

## Keyboard shortcuts

| Action | Shortcut |
| --- | --- |
| Open file | Ctrl+O |
| Parse folder | Ctrl+Shift+O |
| Reload file | Ctrl+R |
| Close tab | Ctrl+W |
| Stop batch parsing | Ctrl+B |
| Export overview as CSV | Ctrl+E |
| Find / find next | Ctrl+F / F3 |
| Go to line | Ctrl+L |
| XPath query | Ctrl+K |

## Backend

Files are parsed with the Koopa COBOL grammars. Switch on preprocessing in Settings to expand COPY, REPLACE and SQL INCLUDE
(copybooks are looked up in the copybook paths). Starting the application with
`KOOPA_MOCK=1` selects a **mock backend** that tokenizes COBOL heuristically
instead.
