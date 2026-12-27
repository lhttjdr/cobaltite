# Cobaltite

Cobaltite reads COBOL programs, shows what is in them and tells what it did not
understand. It only ever writes one file to your folder, `cobaltite.toml`, and
only when you save it.

## Projects

**Open folder** (Ctrl+O, or drop a folder on the window) opens a project. All
of its programs are indexed, and again when they change. A folder without a
`cobaltite.toml` is looked through first; Cobaltite then proposes settings for it. A single file, dropped or given when starting
`cobaltite-gui`, is opened with the nearest folder around it which has a
`cobaltite.toml`, or else with its own.

```toml
[project]
sources = ["src"]
exclude = ["src/old/**"]

[source]
format = "fixed"       # fixed, free, variable, tandem or auto
dialect = "ibm"        # whose storage rules apply: ibm, mf, fujitsu, fujitsu64, hitachi, hitachi64, gc, iso:1985; with a version, as "MF:VC-2.3-U2", it is that dialect with syntax = "MF:VC-2.3-U2"
strict = false         # true: warn about syntax which that compiler does not have
syntax = ""            # for strict, if not the dialect above: ISO:1985, IBM:6.2, MF:LEVEL-12, ACU, ...
directives = []        # only with dialect = "mf": its directives, as on its command line, e.g. ["IBMCOMP", "USE\"proj\""]
sql = "none"           # the SQL precompiler: none, oracle, db2, hirdb or openesql
precompiler-options = []  # only with sql = "oracle": its options, as on its command line, e.g. ["MODE=ANSI"]
encoding = "UTF-8"     # or GBK, Shift_JIS, ...

[copybooks]
paths = ["copy", "../shared/copy"]

[[override]]           # other options for some files; the last one wins
files = "src/online/**"
format = "free"

[[column]]             # an extra column in the overview
title = "Paragraphs"
xpath = "count(//paragraph)"
```

Paths are relative to the file. **Project settings** has a form for all
options. The form and the text change each other, and comments stay.

The dialect is at the bottom of the window. With a file open, it is the one this file
has in the settings, and what is in the file is detected as well: where they differ,
both are shown, marked. Click it to choose another dialect: it is written into
`cobaltite.toml`, for the whole project, and the files are parsed again with it. A file
whose `[[override]]` gives it a dialect of its own keeps that one.

## Overview

One row for each program. The strip shows the program from its first line to
its last: skipped code is blue, problems are red or yellow. Click a mark to go
there, or double-click a row to open the program. At the right are the
problems of the selected program, the statements which were skipped anywhere
in the project, and the copybooks which were not found.

## Files

- The **ruler** above the source has the column numbers, and vertical lines
  separate the areas of COBOL. In fixed format these are the sequence number
  (columns 1-6), the indicator (7), area A (8-11), area B (12-72) and the
  identification (73-80). At the top right are the line, column and area of
  the cursor. A tab goes to the next tab stop, and full width characters
  take two columns. Free format has no areas, only column numbers.
- The **text of copybooks** is shown below the COPY or EXEC SQL INCLUDE
  statement, with a violet background, which is darker for nested copybooks.
  The line numbers are those of the copybook, and what REPLACING put there is
  underlined. Click the title to close or open one; those of more than 300
  lines are closed at first. A command under Ctrl+P hides them all. Find
  (Ctrl+F) only searches the file itself.
- With `sql = "oracle"` (Pro*COBOL) or `sql = "db2"` (Db2 for z/OS), a program which includes **SQLCA**, **ORACA** (Oracle) or **SQLDA** (Db2) gets a built-in version if the project has none. It is marked "built in". Copybooks in the project's own folders always come first.
- With `sql = "hirdb"` (Hitachi HiRDB) the names of SQLCA (`SQLCODE`, `SQLERRMC`, …) are known in programs which have EXEC SQL, as its preprocessor adds them. `SQLDA` and `SQLCSNA` are built in, and so are `SQLDA64` and `SQLCSNA64` for 64-bit UNIX.
- With `sql = "openesql"` (OpenESQL of Micro Focus) a program which includes **SQLCA** gets the built-in one of OpenESQL, and `cobaltite run` executes its statements of OpenESQL with the answers of the description of the input.
- For **CICS** programs no setting is needed. `DFHAID` and `DFHBMSCA` are built in as well, and the EIB fields (`EIBAID`, `EIBCALEN`, …) and `DFHCOMMAREA` are known in programs which have EXEC CICS or copy a `DFH…` copybook.
- For the date and other services of **Language Environment** (`CEEDAYS`, …) the feedback codes `CEEIGZCT` are built in, and so are those of the COBOL run-time, `IGZIGZCT`.
- For **IBM MQ** programs no setting is needed. Built in are the constants (`CMQV`) and, with and without initial values (`…V` and `…L`), `CMQMD`, `CMQOD`, `CMQGMO`, `CMQPMO`, `CMQTM`, `CMQTMC2` and `CMQDLH`. The constants for PCF commands are not.
- Programs which call **Dialog System** of Micro Focus mostly need no setting. Its control blocks are built in: `DS-CNTRL.MF`, and `DS-CNTRL.ANS` for character mode. `DS-CNTRL.MF` has other items for character mode than for graphical screens, and the names which the program uses, such as `DS-PANEL-NAME`, tell which one is taken. `dialog-system = "graphical"` or `"character"` under `[source]` says it for all.
- For **OpenTP1** programs no setting is needed either. The copybooks of its XATMI and TX interfaces are built in: `TPSTATUS`, `TPSVCDEF`, `TPSVCRET`, `TPTYPE`, `TXSTATUS` and `TXINFDEF`, and `TPRETURN`, which ends a service program. The templates `DCTRN`, `DCRPC`, `DCMCF` and the other `DC…` are not, as each site completes its own: add their folder (or `examples/COBOL` of OpenTP1) to the copybook folders.
- Code with a blue background was **skipped**: the grammar does not know it.
- Click a **name** to see what it is, where it is defined and used, and which
  bytes of its record it takes. On a program name or a CALL you see where it
  is called from, on a COPY statement which programs use the copybook.
- **Problems** lists what is wrong. Errors are certain. Warnings may be due to
  a missing copybook or to syntax Cobaltite does not know.
- **Layout** has the offset and length of every data item, in bytes. `~` marks
  offsets which vary with an OCCURS DEPENDING ON, `?` what cannot be told, `!`
  what follows from a rule of the compiler which is only assumed.
- **Flow** draws how control goes between sections and paragraphs: PERFORM to
  the right, GO TO and going on to what is next downwards. What is never
  executed is grey. Click a paragraph or a line to go to its source; Ctrl and
  the wheel zoom, dragging moves the picture, **Enlarge** hides the source.
- **Data** draws where data comes from and goes to: files, also by way of
  reports, SQL tables, CICS files, queues, containers and maps, segments of
  IMS, ACCEPT and DISPLAY, and other programs. What is only read is at the
  left, the rest at the right. **Whole program** puts all paragraphs into one
  box. What a program which is called does with its arguments is known if it is
  in the project; otherwise the lines go both ways, and say so when pointed at.
  The tables of dynamic SQL are shown as far as its text can be told from
  literals, MOVE, STRING and groups. A part which is not known, as it comes from
  a file or the user, is a `?`, such as `ORDERS_?`; what is put in there may
  name further tables. Segments are only shown for EXEC
  DLI, not for calls of CBLTDLI.
- **XPath** queries the syntax tree, for example `//paragraph/paragraphName`
  or `count(//dataDescriptionEntry)`.

## Running a program

**Run** (F9) executes the program you are looking at, by the rules of the dialect in the project settings, which can be `ibm`, `mf`, `gc` or `iso:1985` (the COBOL 85 standard). Programs it calls come along if they are in the project and their names are in the sources, also by way of MOVE or VALUE. **Stop** or Ctrl+C ends it.

- It runs in the folder of the project, and really reads and writes its files there. An environment variable with the name after ASSIGN can say where a file is.
- ACCEPT reads what you type in the terminal. Ctrl+Z and Enter end the input on Windows, Ctrl+D elsewhere.
- If something is not supported yet, nothing is executed, and the terminal lists where it is. Click a place to go there. Programs with EXEC SQL need a description of what they get. EXEC CICS cannot be executed.
- **…** beside **Run** has the options, kept for each file: a description of the input (the `.toml` file for `cobaltite run --input`), or the arguments, the switches (`--switches`) and the one for `USE FOR DEBUGGING` (`--debugging`); the message control system (`--mcs`); and programs which are called by a name only known at run time.
- **Translate to Java…** under Ctrl+P writes Java for the program and those it calls. What is not supported is listed in the terminal, and then nothing is written.
- **Execute to find SQL…** under **Data** executes the program once with each description you choose, and adds the tables of the SQL which it puts together in violet. Other inputs can lead to others. They are gone when the sources change.

## Keyboard

| | |
| --- | --- |
| Go to a file, name or command | Ctrl+P |
| Open folder | Ctrl+O |
| Back, forward | Alt+←, Alt+→ |
| Go to definition | F12 or Ctrl+click |
| Find, find next | Ctrl+F, F3 |
| Go to line | Ctrl+L, or a number after Ctrl+P |
| XPath query | Ctrl+K |
| Parse the file or index the project again | F5 |
| Run the program | F9 |
