# Koopa

Koopa is a COBOL island-parser generator. This application lets you parse
COBOL sources and inspect the results.

## Getting started

- **Open file…** (Ctrl+O) parses a single file and opens it in a new tab.
- **Parse folder…** (Ctrl+Shift+O) batch-parses every COBOL source below a
  folder and lists the results in the **Overview** tab.
- You can also drop files and folders onto the window.
- **Settings** configures the parser: source format and encoding, preprocessing and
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

## Names, layouts and problems

Koopa works out what the names in a file stand for, and where data items are
in storage. Switch on preprocessing so that it sees the copybooks.

- **F12** or Ctrl+click on a name goes to its definition, in the copybook if it
  is there. **Shift+F12** lists all its uses in the **References** panel and
  highlights them. The **Selection** panel shows what a clicked name is.
- The **Layout** panel has the offset and length of every data item, in bytes.
  `~` marks offsets which vary with an OCCURS DEPENDING ON, `?` what cannot be
  told, e.g. after a copybook which was not found. The **Compiler** setting
  selects whose storage rules apply.
- The **Check** panel lists undefined and ambiguous names and wrong data
  descriptions. Its *errors* are certain; *warnings* may be due to a missing
  copybook, or to syntax Koopa does not know.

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
| Go to definition | F12 or Ctrl+click |
| Find references | Shift+F12 |

## Backend

Files are parsed with the Koopa COBOL grammars. Switch on preprocessing in Settings to expand COPY, REPLACE and SQL INCLUDE
(copybooks are looked up in the copybook paths). Starting the application with
`KOOPA_MOCK=1` selects a **mock backend** that tokenizes COBOL heuristically
instead.
