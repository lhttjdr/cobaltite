# Cobaltite

English · [简体中文](README.zh.md) · [日本語](README.ja.md)

Reads, analyses, executes and translates COBOL programs, on the command line and
in a desktop application. The parser began as a Rust port of
[Koopa](https://sourceforge.net/projects/koopa/); the rest is built on top of it.

It is an *island* parser: it parses what its grammar knows ("land") and skips
what it does not ("water"). It reads single source files without needing
their copybooks or a compiler, and copes with embedded SQL, CICS and DLI.

## Documentation

All the docs are listed by chapter in [docs/README.md](docs/README.md): using Cobaltite, its output for AI agents and indexers, execution, translation, dialects and the evidence.

## Features

### Parsing

- Fixed, free, variable and TANDEM (HP NonStop) format, to syntax trees, XML
  and XPath 1.0 queries.
- One grammar for IBM Enterprise COBOL, ILE, Micro Focus (managed code
  included), GnuCOBOL, ACUCOBOL-GT, RM/COBOL, Fujitsu NetCOBOL, Hitachi
  COBOL2002, HP NonStop and ISO COBOL.
- Expands `COPY` (with `REPLACING`), `REPLACE` and `EXEC SQL INCLUDE`, if asked,
  and follows conditional compilation.
- Tells which text it had to skip because the grammar does not know it.
- Strict mode: warns about syntax which the chosen dialect does not have. See
  [Dialects](#dialects).
- Sources in UTF-8, GBK, Shift_JIS and other encodings.

### Analysis

- Record layouts: the offset and length of every data item, by the storage rules
  of IBM Enterprise COBOL (default), Micro Focus, Fujitsu NetCOBOL, Hitachi
  COBOL2002, GnuCOBOL or RM/COBOL.
- Names: what every data, file, section and paragraph name stands for, and which
  are undefined or ambiguous.
- Flow of control: `PERFORM`, `GO TO`, falling through, and code which is never
  executed.
- Use of data: where items are set and used, values which are never used, and
  items which are used without having a value.
- Types: items and constants which are of the wrong type or length for what is
  done with them, by what each compiler accepts.
- Calls between programs: whether the arguments of `CALL` fit the `USING` of the
  program, the `COMMAREA` of `EXEC CICS LINK` and `XCTL` its `DFHCOMMAREA`, and what
  it does with them.
- Executes programs (`cobaltite run`), by the rules of IBM, Micro Focus, Hitachi COBOL2002, GnuCOBOL or the COBOL 85
  standard (`--dialect ISO:1985`), and those which are known of RM/COBOL (`--dialect RM`), with ASCII
  instead of EBCDIC characters: arithmetic, `STRING`, `UNSTRING`, `INSPECT`,
  `ACCEPT`, common intrinsic functions, tables of variable length, sequential,
  indexed and relative files, `SORT`, reports, `CALL` between the given sources, for IBM and Micro Focus classes and methods written in COBOL, and for Micro Focus
  [functions of the user](docs/using/functions.md) (`FUNCTION-ID`). What is [missing](#in-progress) is
  reported, and then nothing is executed; only a `CALL` of a [routine of the compiler's library](docs/using/library-routines.md)
  which is missing is told as a warning, and ends the run where it is reached. The input can be
  [described in a file](docs/using/input/README.md): `ACCEPT`, files, parameters, the date, what
  programs return which are not there, and what `EXEC SQL` gives.
- Executes the [communication module](docs/execution/communication.md) of COBOL 85, not for IBM: `RECEIVE`,
  `SEND` and queues, also between programs which run at the same time (`cobaltite mcs`).
- Finds dynamic SQL by [executing a program](docs/using/input/README.md#finding-dynamic-sql) with such
  inputs (`cobaltite sql`), and tells it apart from what the program itself tells.
- Translates programs to Java (`cobaltite java`) which is meant to be read and
  maintained: paragraphs become methods, groups classes, and comments are kept.
  This is for calculations, conditions, loops, paragraphs, files, `SORT`, reports,
  `CALL` and `EXEC SQL`, by the rules of IBM, Micro Focus, Hitachi COBOL2002, GnuCOBOL or the COBOL 85 standard;
  [what is supported](docs/dialects/compatibility/README.md#translating-to-java).
  Notes tell where the program can lose digits.
- Compiles programs to native programs with LLVM (`cobaltite compile`), which do what
  `cobaltite run` does: calculations, conditions, loops, paragraphs, `CALL`, files, `SORT`, reports,
  and `EXEC SQL` and `EXEC CICS` with a description of the input. What is not supported is refused; [what is supported](docs/dialects/compatibility/README.md#compiling-programs)
  and [how it works](docs/translation/native.md).
- Runs the unit tests of the Micro Focus Unit Testing Framework with the interpreter (`cobaltite test`):
  test cases as entry points, set-up and teardown, the assertions, and the text and JUnit reports of
  `mfurun`; [what it does](docs/execution/mfunit.md).
- Exports the calls, external programs, missing copybooks and the users of copybooks of a project
  to CSV (`cobaltite export`), and finds callers, callees, a path between two programs, the
  programs which use a table, and who copies a copybook (`cobaltite find`), with the index of the
  desktop application; [the columns](docs/dialects/compatibility/README.md#exporting-a-project-and-finding-in-it).
- Reports what is legal but doubtful (`cobaltite lint`, [rules](docs/using/lint.md)), and lays out sources without
  changing what they say (`cobaltite format`, [formatter](docs/using/formatter.md)).
- For tools and AI agents: the outcome of `check`, `lint`, `run`, `test` and `rules` as [JSON](docs/using/json.md), and the
  control flow and data flow of a project as JSON lines for a graph database
  (`cobaltite analyze`, [format](docs/ai/graph-export/README.md)).
- Built-in copybooks for CICS, Db2, Pro\*COBOL, HiRDB, IBM MQ, OpenTP1,
  Dialog System of Micro Focus and Language Environment, for when the vendor's are not at hand. Those of a project
  always come first. The SQL precompiler has to be chosen: `sql` in a
  `cobaltite.toml`, or `--sql`.

### Desktop application

- Opens a folder as a project, proposes a `cobaltite.toml` for it, indexes all
  programs, and does so again when they change.
- Overview of the project: problems, skipped code, missing copybooks, columns of
  your own by XPath, export to CSV.
- Source with the text of copybooks in place, COBOL's columns and areas, outline,
  syntax tree, tokens and grammar rules.
- Go to definition, references, callers of a program, users of a copybook, and
  search for names in the whole project.
- Record layouts, problems, XPath, and diagrams of the flow of control and of
  the flow of data: files, tables, CICS resources, IMS segments and programs.
- In English, Japanese and Chinese; light and dark.

### In editors

- A language server, `cobaltite-lsp`: problems while typing, the outline, go
  to definition, also into copybooks and from `CALL` to the program, hover with the
  declaration, and completion of names and reserved words. Calls
  between the programs of a project are checked. See [Language server](#language-server).

### In progress

Not finished, and may be missing from the version you have:

- Executing programs: some of `EXEC CICS` and of DL/I, screens other than those of Micro Focus and GnuCOBOL, the national items of GnuCOBOL and those with `USAGE NATIONAL` of Micro Focus,
  and some intrinsic functions are not supported yet. All of it is in
  [docs/dialects/compatibility/README.md](docs/dialects/compatibility/execution.md#executing-programs).
- Translating to Java has less than that, such as no `EXEC CICS`.

### Compared with the Java version

| | Java Koopa | Cobaltite |
| --- | --- | --- |
| Island parser, grammars in `.kg` files | yes | yes, also with changed grammars without compiling |
| Formats | fixed, free, variable | also TANDEM |
| `COPY`, `REPLACE`, `EXEC SQL INCLUDE` | yes | yes |
| Conditional compilation | no | yes |
| XML and XPath | yes; XPath in the GUI | yes, also on the command line |
| Viewer with outline, syntax tree, batch overview, CSV | yes | yes |
| Dialects told apart, strict mode | no | yes |
| Record layouts, names, flow of control, use of data | no | yes |
| Built-in copybooks | no | yes |
| Projects with an index, definitions and references | no | yes |
| Debug window: a recorded parse with its grammar trace and stack | yes | no |
| Log levels for parts of the parser | yes | no |
| Opening the GUI with a file from the command line | yes, with options | yes; options are in `cobaltite.toml` |

Results are compared with those of the Java version, see [Tests](#tests).

All features, with what is supported of each and where, are listed in
[docs/dialects/compatibility/README.md](docs/dialects/compatibility/README.md).

### What to rely on

What cannot be known for sure, for instance because a copybook is missing, is
reported as uncertain rather than guessed. The layouts follow the compilers'
documentation; only those of GnuCOBOL were compared with its compiler. Some vendors do not
permit that, see [which](docs/dialects/compatibility/README.md#compilers-which-are-not-compared).
What is known of each dialect, and from where, is under [Dialects](#dialects).
The desktop application has only been run on Windows 11.

## Dialects

Sources of all dialects are parsed, whatever dialect is chosen. The choice
matters for strict mode and for record layouts:

| Dialect ([versions](#versions)) | `--dialect` | Strict mode | Reserved words | Record layouts |
| --- | --- | --- | --- | --- |
| IBM Enterprise COBOL for z/OS | `IBM` (default) | yes | yes | yes |
| IBM ILE COBOL | `ILE` | yes | yes | no |
| Micro Focus | `MF` | yes | yes | yes |
| GnuCOBOL | `GC` | yes | yes | yes, 64-bit |
| ACUCOBOL-GT | `ACU` | yes | no | no |
| RM/COBOL | `RM` | yes | no | yes |
| Fujitsu NetCOBOL | `FUJITSU`, `FUJITSU64` | yes | yes | yes, 32 and 64-bit |
| Hitachi COBOL2002 | `HITACHI`, `HITACHI64` | yes | no | yes, 32 and 64-bit |
| HP NonStop COBOL | `TANDEM` | yes | yes | no |
| ISO standard COBOL | `ISO` | yes | yes, up to 2014 | `ISO:1985`: as GnuCOBOL |

Programs of Hitachi COBOL2002 are executed by the rules which are known; one with a file, a `CALL` or a division is
refused ([what runs](docs/using/hitachi.md)).

- **Strict mode** objects only to syntax which is known to be missing from a
  dialect, so no warning does not prove that a program compiles. Little is known
  of what only RM/COBOL and ACUCOBOL-GT have or lack.
- **Reserved words**: whether strict mode also reports names which the dialect
  reserves.
- **Record layouts**: a version has the storage rules of its dialect only where its
  storage pages were read: `MF:VC-2.1` to `MF:VC-2.3-U2`, `MF:VC-8.0` to `MF:VC-12.0`, `IBM:6.4` and `FUJITSU:10.2`
  ([dialect-versions.md](docs/dialects/dialect-versions.md)). So `--dialect MF:VC-2.3-U2`
  needs no `--rules`. `cobaltite layout`, `run` and `rules` refuse other versions and
  dialects without storage rules (ILE, ACU, TANDEM, ISO after 1985), and the message
  names `--rules`, which gives them. `cobaltite check` then uses the nearest ones: those
  of Micro Focus for ACUCOBOL-GT and levels of Micro Focus, those of Fujitsu for versions of
  Fujitsu, and those of IBM for the others;
  at a version it warns that they are not known to hold there.
- In projects (`cobaltite.toml`) and the desktop application, `dialect` chooses the
  record layouts, and `syntax` the dialect and version for strict mode if it is
  another one. The version can be written in `dialect` instead: `dialect = "MF:VC-2.3-U2"`
  is `dialect = "mf"` with `syntax = "MF:VC-2.3-U2"` (`ibm:` and `fujitsu:` alike). `run`
  refuses a version of the dialect whose storage rules are not known, as on the command
  line, unless `rules` gives them.

### Syntax beyond common COBOL

Some of what the grammar knows of each. Other dialects may have some of it too:

| Dialect | Examples |
| --- | --- |
| IBM Enterprise COBOL | `VOLATILE`, `POINTER-31` and `POINTER-32`, UTF-8 items (`PIC U`) |
| IBM ILE COBOL | `LIKE`, `INDICATORS`, `FORMAT` and `STARTING AT LINE` for displays, null maps, commitment control |
| Micro Focus | managed COBOL: classes, methods, enums, `TRY`; `START ... WHILE LIKE` |
| GnuCOBOL | `SWITCH`es, `CALL-CONVENTION`, `FLOAT-DECIMAL` and `FLOAT-BINARY` items |
| ACUCOBOL-GT | `DISPLAY MESSAGE BOX`, handles, threads, `MASS-UPDATE` |
| Fujitsu NetCOBOL | `BASED-STORAGE` and `CONSTANT SECTION`, `P->X`, `CHARACTER TYPE`, `NC"..."` |
| Hitachi COBOL2002 | `WINDOW` and `SUBSCHEMA SECTION`, CSV and RDB files, OLE objects, `ND"..."` |
| HP NonStop | TANDEM format, `RECEIVE-CONTROL`, `CHECKPOINT`, `EXTENDED-STORAGE SECTION`, `NATIVE-2`, `-4`, `-8` |

Many more are in `crates/cobaltite-semantics/tests/understood`.

### SQL, CICS and other products

| Product | What is known | Setting |
| --- | --- | --- |
| CICS | `EXEC CICS`; the EIB fields and `DFHCOMMAREA`; copybooks `DFHAID`, `DFHBMSCA` | none needed |
| Db2 for z/OS | `EXEC SQL`; items with `SQL TYPE IS`; copybooks `SQLCA`, `SQLDA` | `sql = "db2"` |
| Oracle Pro\*COBOL | `EXEC SQL`; `VARYING` strings; copybooks `SQLCA`, `ORACA` | `sql = "oracle"` |
| Hitachi HiRDB | `EXEC SQL`; the SQLCA which its preprocessor adds; copybooks `SQLDA`, `SQLCSNA` | `sql = "hirdb"` |
| Micro Focus OpenESQL | `EXEC SQL` with the statements of OpenESQL; copybook `SQLCA` | `sql = "openesql"` |
| IBM MQ | copybooks `CMQV`, `CMQMD`, `CMQOD`, `CMQGMO`, `CMQPMO` and others; [calls to a real queue manager](docs/execution/communication.md#ibm-mq-the-mode-ibm-mq) | none for the copybooks; `[mq]` in the description of the input |
| Language Environment, COBOL run-time | copybooks `CEEIGZCT`, `IGZIGZCT` | none needed |
| OpenTP1 | copybooks of XATMI and TX, such as `TPSTATUS` and `TXINFDEF`; its [`CALL` interface](docs/using/input/README.md#opentp1) in `cobaltite run` and compiled programs | none for the copybooks; `[opentp1]` in the description of the input |
| Micro Focus Dialog System | copybooks `DS-CNTRL.MF` and, for character mode, `DS-CNTRL.ANS`. Its screens are not executed. | none needed, or `dialog-system` |
| Micro Focus Unit Testing Framework | copybook `mfunit.cpy`, for `cobaltite test` ([mfunit.md](docs/execution/mfunit.md)) | none needed |

The setting is for `cobaltite.toml`. On the command line it is `--sql`, and the copybooks
are there with `--preprocess`. They were written after the vendors' public
documentation, `DS-CNTRL.MF` for graphical screens after [a listing of a program](reference/README.md), and those in a project's own folders always come first.

### Versions

Of some dialects a version can be chosen for strict mode, as in `--dialect IBM:6.2`.
Without one it is the latest:

| Dialect | Versions | Source |
| --- | --- | --- |
| ISO | `ISO:1985`, `ISO:2002`, `ISO:2014`, `ISO:2023` | a draft of 2014; lists of new features for 2023, which nothing was compared with |
| IBM Enterprise COBOL | `IBM:4.2`, `5.1`, `5.2`, `6.1`, `6.2`, `6.3`, `6.4` | language references and migration guide. Each with what its updates (PTFs) added |
| Micro Focus | products, such as `MF:NE-5.1` (Net Express), `MF:SX-5.0` (Server Express) and `MF:VC-2.1` to `MF:VC-12.0` (Visual COBOL and Enterprise Developer), and `MF:LEVEL-1` to `MF:LEVEL-24`, the levels of the directive `MFLEVEL` ([names](docs/using/versions.md)) | reserved words from its manuals, and release notes |
| Fujitsu NetCOBOL | `FUJITSU:10.2`, `10.4`, `11`, `11.1`, `12`, `13` | reserved words of V10.2 to V12.2 and release notes; what V13 added is not checked |

The others have one set of syntax, put together from their manuals. Which versions the manuals are for, what was
compared with a compiler, and what is supported of each feature is listed in
[docs/dialects/compatibility/README.md](docs/dialects/compatibility/README.md). When each version came out is in
[docs/dialects/dialect-history.md](docs/dialects/dialect-history.md).

The layouts of GnuCOBOL are those of version 3.2 with its default configuration;
`-std=ibm`, `-std=mf` and others store binary items in other sizes.

## Command line

Building needs Rust 1.91.1 or later.

```
cargo build --release -p cobaltite-cli

cobaltite parse PROG.CBL                       # syntax tree as XML
cobaltite query "//paragraphName" PROG.CBL     # XPath
cobaltite batch -r src/                        # statistics per file
cobaltite layout --preprocess -I copy PROG.CBL # record layouts
cobaltite check --preprocess -I copy PROG.CBL  # wrong names, dead code, unused values
cobaltite check -r src/                        # also calls between these programs
cobaltite flow --preprocess -I copy PROG.CBL   # PERFORM, GO TO, what falls through
cobaltite uses --preprocess -I copy PROG.CBL   # where data items are set and used
cobaltite sql --input in.toml PROG.CBL         # SQL which is put together, by executing it
cobaltite unknown -r src/                      # text the grammar does not know
cobaltite dialects -r src/                     # syntax which not all dialects have
cobaltite detect -r src/                       # for which compiler these were written
cobaltite lint -r src/                         # what is legal but doubtful
cobaltite format PROG.CBL                      # lay out, without changing what it says
cobaltite run --input in.toml PROG.CBL         # execute a program
cobaltite java -o out/ PROG.CBL                # translate to Java
cobaltite compile PROG.CBL -o prog             # native program, with clang
cobaltite analyze --project . -o graph/        # control flow and data flow as JSON lines
cobaltite rules --dialect MF --why run.quote   # where the value of a rule is from
cobaltite check --strict --dialect GC PROG.CBL # also what GnuCOBOL does not have
cobaltite check --strict --dialect ISO:1985 PROG.CBL # ... or the standard of 1985
cobaltite help                                 # all options
```

Lines which conditional compilation (`>>IF`, `$IF`) leaves out are skipped;
`-D NAME=VALUE` defines its variables. Tab stops are 8 columns apart and words
at most 63 characters long, unless `--tab-length` and `--word-length` say
otherwise; with `--dialect MF` the tab stops are those of `SOURCETABSTOP`, and
another `--tab-length` or any `--tab-stops` is refused. Managed COBOL usually
needs `--format VARIABLE`, as its lines go on past column 72.

`-I` adds a folder of copybooks. Which folder is looked in before these depends on the
dialect: IBM, the default, and GnuCOBOL look in the current folder, not in that of the program,
so run Cobaltite from the folder of the program or add it with `-I`; Micro Focus looks in the
folder of the program. See
[Where copybooks are looked for](docs/dialects/compatibility/sources.md#where-copybooks-are-looked-for).

## Desktop application

Built with [Tauri 2](https://tauri.app/); needs Node.js 20 or later.

```
cd apps/cobaltite-gui
npm install
npm run tauri dev      # run it
npm run bundle         # make installers, in target/release/bundle
```

`cobaltite-gui PROG.CBL` opens a file with its project, and `cobaltite-gui <folder>`
a folder. **Run** (F9) executes the program which is shown, in a terminal in the window;
`cobaltite` does that, which the installers bring along. The Help button in the application explains its features. How they compare with
those of the Java application is listed in [docs/using/gui-features.md](docs/using/gui-features.md).

## Language server

```
cargo build --release -p cobaltite-lsp
```

This makes `target/release/cobaltite-lsp`, for editors which support the Language
Server Protocol. They start it and talk to it on standard input and output. For
Neovim 0.11 or later, for instance:

```lua
vim.lsp.config("cobaltite", {
  cmd = { "/path/to/cobaltite-lsp" },
  filetypes = { "cobol" },
  root_markers = { "cobaltite.toml", ".git" },
})
vim.lsp.enable("cobaltite")
```

For VS Code there is an extension which starts it, in
[apps/cobaltite-vscode](apps/cobaltite-vscode). It is not published, and has to be
packed and installed as described there.

- Settings come from the nearest `cobaltite.toml` around a file. Without one they
  are guessed from the files in the folder which is open, as in the application.
- A problem in a copybook is shown at the `COPY` statement, with a link to it.
- Go to definition works for data, files, sections and paragraphs, and from
  `COPY` and `EXEC SQL INCLUDE` to the copybook. From a literal in `CALL`, or in
  `EXEC CICS LINK` and `XCTL`, it goes to the program in the same project.
- Hover on a name shows its declaration: what it is, its level and clauses (`PICTURE`,
  `USAGE`, `OCCURS` and the like), its offset and length where they are known, and the file
  and line where it is declared, also in a copybook. An ambiguous name shows all of its
  declarations; a name which comes with the compiler, CICS or HiRDB shows what is known of it.
- Completion offers the names which the program at the cursor declares (data, conditions,
  indexes, files, sections and paragraphs), those of its copybooks too, and the reserved
  words of the dialect.
  - Reserved words are offered only where the parser knows the dialect's list (ISO 2023 has
    none). For Micro Focus it is the table of the version (`syntax = "MF:VC-11.0"`), at its `MFLEVEL`.
    Directives from outside the source (`cobol.dir`, `directives` in `cobaltite.toml`) count,
    also the words which `ADDRSV`, `ADDSYN` and `MAKESYN` add; those in the source, such as
    `$SET`, do not.
  - In a nested program, the `GLOBAL` names of the programs which contain it are not offered.
- Calls are checked as in the application. The programs of the project are read in
  the background once one of them is opened, so what is wrong between them shows a
  little later. Those which are open count as they are in the editor.
- Programs see changes to a copybook once it is saved.
- After a change only what it can reach is parsed again, but names and the flow of control
  are found anew for the whole file. For 15,000 lines that is about a second altogether.

## Rules of compilers

How much storage items take, and some other rules which differ between compilers, are
in files as well. For a compiler or an option which is not built in, write a `.toml`
file with what is different, and pass it with `--rules <file>` or name it in
`cobaltite.toml`. The command `probe` writes programs which find out the rules of
your compiler, and makes such a file from what they display. The command `rules` lists
the rules of a dialect, and whether each was measured with a compiler, is from its
manual or from the standard it names, is only assumed, or is left open by the standard; `rules --why <key>` tells where one is
from. See [docs/using/rule-files.md](docs/using/rule-files.md) for a file of your own, and
[docs/execution/semantic-rules.md](docs/execution/semantic-rules.md) for the rules.

## Grammars

The grammars are `.kg` files, which come from Koopa, in
[crates/cobaltite-grammars/kg](crates/cobaltite-grammars/kg). The built-in ones are
prepared when Cobaltite is built; files of your own are read at run time:
to change them, copy the folder and pass it with `--grammars <folder>`, or set
it as the grammar folder in the application. No compilation is needed. To add a
statement or change a rule, a small file which extends the built-in ones is enough, see
[docs/execution/semantic-rules.md](docs/execution/semantic-rules.md#changing-only-a-part-of-the-grammar).

They are in step with Koopa's own as of 31 October 2026
([4fa7939](https://github.com/krisds/koopa/commit/4fa7939)), plus fixes for
[issue 8](https://github.com/krisds/koopa/issues/8) (`PROCEDURE DIVISION USING`
a `COPY` statement) and [issue 15](https://github.com/krisds/koopa/issues/15)
(`XML GENERATE` phrases, and subscripts in function arguments), and for the
issues in `crates/cobaltite-parser/tests/issues.rs`. Much syntax was added which
Koopa skips as water; `crates/cobaltite-semantics/tests/understood` has examples of
it. The syntax of the dialects was taken from their manuals. Only for GnuCOBOL was
it compared with what the compiler accepts.

All dialects share the grammar, and everything gets parsed whatever the dialect.
The grammar marks what not all of them have: `%only(MF GC)` or `%except(IBM)`
before a part of a rule. `%except(ISO<2002)` is for what came with the standard of
2002, and `%except(ISO>=2002)` for what that removed. With `--strict` the syntax
which the chosen dialect does not have gets reported, as do names which are its
reserved words (known for all but ACUCOBOL-GT, RM/COBOL, Hitachi and the
standard of 2023). This is not complete: syntax without a mark may be missing
from some dialects too.

The names of the dialects are in `crates/cobaltite-grammars/src/dialects.rs`, and the [versions](#versions) of IBM, Micro Focus, Fujitsu and ISO in `crates/cobaltite-rules/releases`.

## Source encoding

Sources are read as UTF-8. For others pass `--encoding` (`GBK`, `Shift_JIS`,
`windows-1252`, ...), or choose the encoding in the settings of the application.

## Architecture

![Overall architecture](docs/start/architecture.svg)

[docs/start/architecture.svg](docs/start/architecture.svg) shows the whole system in six layers: front ends, parsing,
analysis, execution and translation, the subsystems which programs use, and the stand-ins: the parts of
Cobaltite that take the place of the middleware and the databases when there are none. Below them, in a dashed area, is what lies outside Cobaltite: the databases.

- The interpreter executes `EXEC CICS`, DL/I of IMS, the communication module and `EXEC SQL` without
  the real middleware. What they would give comes from the input description; SQL can also go to an
  Oracle database. Procedural SQL (PL/SQL of Oracle; later SQL PL of Db2 and T-SQL) can go to
  Cobaltite's interpreter of that language, which takes the place of the database's engine and is checked
  against the real database.
- Solid arrows are calls or uses; dashed ones lead to the external databases.
- Grey dashed boxes are planned and not built yet: the debugger for IDEs (DAP), IMS TM, the interpreters of SQL PL and T-SQL, and Db2. ODBC is there for OpenESQL only, in part and with the cargo feature `odbc` ([what runs](docs/using/input/openesql.md#a-database-through-odbc)).


## Crates

The programs are in [apps](apps), and the libraries they are made of in
[crates](crates).

| Crate | Contents |
| --- | --- |
| `cobaltite-core` | Tokens, sources, trees, the parsing machinery |
| `cobaltite-kg` | Reads `.kg` grammars |
| `cobaltite-grammars` | The grammars |
| `cobaltite-cobol` | COBOL source formats, lexing, text replacement |
| `cobaltite-copybooks` | Copybooks of CICS, MQ, SQL precompilers and others |
| `cobaltite-parser` | The COBOL parser with preprocessing: start here to use it as a library |
| `cobaltite-xpath` | XPath 1.0 on syntax trees |
| `cobaltite-mcs` | Queues of messages for the [communication module](docs/execution/communication.md), in one process or as a service |
| `cobaltite-rules` | What compilers do differently, as [rule files](docs/execution/semantic-rules.md) |
| `cobaltite-semantics` | Data items, record layouts, name resolution |
| `cobaltite-project` | Projects: `cobaltite.toml`, and the index of their programs |
| `cobaltite-lint` | The rules of `cobaltite lint` |
| `cobaltite-graph` | The graph of control flow and data flow which `cobaltite analyze` writes |
| `cobaltite-description` | The [description of the input](docs/using/input/README.md) of a program |
| `cobaltite-plsql`, `cobaltite-plsql-base` | The interpreter of PL/SQL, and what it shares with the grammars and the database |
| `cobaltite-ir`, `cobaltite-interp`, `cobaltite-runtime` | Executing programs: intermediate representation, interpreter, arithmetic and `MOVE` |
| `cobaltite-java` | Translating programs to Java |
| `cobaltite-llvm`, `cobaltite-native` | Compiling programs with LLVM, and the runtime of compiled programs |
| `cobaltite-console` | The terminal as the screen of `ACCEPT` and `DISPLAY`, for `cobaltite run` and compiled programs |
| `cobaltite-stage` | Runs the grammar tests (`.stage` files) |
| `cobaltite-api`, `cobaltite-backend` | What the desktop application and the language server talk to |
| `cobaltite-cli` | The `cobaltite` command |
| `cobaltite-terminal` | Runs a program in a pseudoterminal, for the desktop application |
| `cobaltite-gui` | The desktop application |
| `cobaltite-lsp` | The language server |
| `cobaltite-vscode` | The extension for VS Code, in JavaScript |

## Tests

```
cargo test
COBALTITE_GOLDEN=full cargo test --release     # the whole COBOL 85 test suite
```

The programs of that suite are also executed, and the results of their tests
compared with tables: see [nist.rs](apps/cobaltite-cli/tests/nist.rs), and
[the results and the tests which fail](docs/dialects/compatibility/README.md#the-cobol-85-test-suite).

Programs of the tests also run in each of the three ways (`run`, `compile`, `java`), and
what can be seen is compared: see [three_ways.rs](apps/cobaltite-cli/tests/three_ways.rs) and
[its design](design/three-ways.md).

Many tests compare results with the Java version, and need its sources: in a
folder `koopa` next to this one, or in the folder `KOOPA_JAVA` names. Where
Java's result was a defect, the expected result has been corrected. Koopa's
grammar tests are in `testdata/koopa`.

## License

BSD, as Koopa, which the parser comes from: see [LICENSE.md](LICENSE.md).
