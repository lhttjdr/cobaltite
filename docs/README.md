# Documentation

English · [简体中文](zh/README.md#文档目录) · [日本語](ja/README.md#文書の目次)

All the docs of Cobaltite, by chapter, with one line on what each covers.

Related: [README](../README.md) · [compatibility](dialects/compatibility/README.md)

## 1. Start

- [README](../README.md): what Cobaltite does, the dialects, the command line, the crates and the tests.
- [Architecture](start/architecture.md): the whole system in six layers, and the processing pipeline of a source.
- [R&D and delivery system](start/delivery.md): who runs on which machine in the AI agent team, the shared development machine, the PM service, the board, the EC2 Spot pool and GitHub, and the comparison with a human team.

## 2. Using

- [Command line](../README.md#command-line): the `cobaltite` commands and their common options.
- [Desktop application and projects](using/gui-features.md): projects (`cobaltite.toml`) in the desktop application, compared with the Java version.
- [copybooks](using/copybooks.md): what to set when a copybook of a Micro Focus project is not found: letters, folders, extensions; why a program stops at a `COPY` which is not done; and `COPY` with `OLDCOPY`.
- [replace](using/replace.md): which text `REPLACE` and `COPY … REPLACING` of Micro Focus change, up to where, and what to do when `REPLACE` in `EXEC SQL`, or in the entry of a host variable, is refused.
- [input](using/input/README.md): the input of a program for `cobaltite run`, and `EXEC SQL`: Pro*COBOL, an Oracle database, the PL/SQL interpreter, OpenESQL, finding dynamic SQL, directives of Micro Focus.
- [calls](using/calls.md): what to change or set when a `CALL` of Micro Focus is refused because of a prototype or of two arguments for one parameter, or the first program because of its `RETURNING`; `SET ADDRESS OF` an item with `REDEFINES`; and `CHAIN`.
- [program names](using/program-names.md): which program a `CALL` finds, and what to change when it finds none or another one than with an earlier Cobaltite, as with `CASE`, the default of Micro Focus on UNIX.
- [calls of contained programs in the lists of a project](using/contained-calls.md): which program `export` and `find` give for a `CALL` when a program is in another one, and what to change in a tool which reads their CSV.
- [sources which execute nothing](using/source-units.md): what to change when a source of Micro Focus with text before its program is refused, or when there is no program; headers behind the program name and in comments; how to check a copybook which is only a part of an entry; and what `check` and `lint` do with text of an entry which is not understood.
- [routines of the compiler's library](using/library-routines.md): what to do when a program calls a routine such as `PC_PRINT_FILE`, `X"91"` or `CEEDAYS` which Cobaltite does not have, how to use memory of `CBL_ALLOC_MEM`, and what differs from earlier builds.
- [calls in Java](using/java-calls.md): which programs give another result when they are translated to Java again, and what to change when a call is refused there.
- [status](using/status.md): what to change or set when the item after `GIVING` of `STOP RUN` or `GOBACK` of Micro Focus is refused, and which results of test suites and exit codes of translated Java programs differ from an earlier Cobaltite. Also the exit code 255 of a run-time error of Micro Focus, and what `EXTERNAL` records and record areas of Micro Focus start with.
- [values given back](using/returning.md): why the item after `RETURNING` or `GIVING` of a `CALL` or `INVOKE`, or `RETURN-CODE`, differs from earlier versions, and what to write.
- [functions of the user](using/functions.md): how a program of Micro Focus refers to a function of its source (`FUNCTION-ID`), when a function in a condition or in `EVALUATE` is activated, and what to write where one is refused.
- [methods](using/methods.md): what to write instead when a phrase of `METHOD-ID` or an `OPERATOR-ID` of Micro Focus is refused.
- [control flow](using/control-flow.md): what to change when `PERFORM`, `NOT` or `SET … TO TRUE` of Micro Focus does something unexpected or stops the run.
- [`VALUE` with two numbers](using/value.md): what to change when `VALUE 10 -1` or `VALUE 1 1` is refused.
- [`CONSTANT`, `REDEFINES`, `VALUE`, `EXTERNAL` and level 78](using/data-descriptions.md): what to change or set when one of them is refused in a program of Micro Focus.
- [`WITH DATA`](using/with-data.md): why a class of Micro Focus with a digit in its name gives another result than in older versions, or runs now.
- [move](using/move.md): why a `MOVE` to several items of GnuCOBOL gives another value than in older versions, and what to do.
- [The `PROCEDURE DIVISION` of a class](using/class-initialization.md): why the statements which initialize a class of Micro Focus run now, and which methods can no longer use the `LOCAL-STORAGE` of the class.
- [numbers](using/numbers.md): what to change or set when a `MOVE` or a comparison of a number stops a program of Micro Focus, is refused before the run, or gives zero, and what `DISPLAY` shows of numbers; for every dialect, a `COMP-3` or `COMP-6` item whose unused half byte is not zero, and `BLANK WHEN ZERO` which is refused.
- [overlapping-operands](using/overlapping-operands.md): what to change or set when two operands of a statement share storage, also an own item which comes back as a parameter, and on IBM `INSPECT TALLYING` when the inspected item shares storage with a text after `BEFORE` or `AFTER` (Micro Focus, IBM).
- [floating-moves](using/floating-moves.md): why a `MOVE` of a `COMP-1` or `COMP-2` item of Micro Focus gives 8.6 for 8.7, and what to write instead; and external floating-point items, as `PIC +9.9(3)E+99`.
- [literals](using/literals.md): what to change when a data item `O` right before a literal stops a program of Micro Focus.
- [bitwise operators](using/bitwise.md): what to change when an operand of `B-AND`, `B-OR`, `B-XOR` or `B-NOT` of Micro Focus is refused.
- [strings and functions](using/strings-functions.md): what to change when a function or a string statement is refused or stops a program, for Micro Focus, IBM, ISO 1985, RM/COBOL and GnuCOBOL; and which functions of Micro Focus have an approximate result.
- [`EXHIBIT`](using/exhibit.md): what to write or set when `EXHIBIT NAMED` or `EXHIBIT CHANGED` of Micro Focus is refused or stops the run.
- [`ACCEPT` on the screen](using/screens.md): `TIME-OUT AFTER` of Micro Focus, how to set its unit, and when it stops the run; where Tab, Backtab, the arrows, Home, End and Undo go, and the keys which are not there yet.
- [other results](using/other-results.md): which programs compute, write or show something else than with an earlier Cobaltite, and what to do.
- [directives](using/directives.md): what to change or set when a directive of Micro Focus, or a value of one, is refused, how far a part of an item of `LINKAGE` can go (`SSRANGE`), and in which order `NATIVE"EBCDIC"` compares and sorts.
- [results with directives](using/directive-results.md): which programs of Micro Focus give another result than with an older Cobaltite because of their directives, and what to do.
- [strict mode](using/strict.md): what to write or set when `--strict` reports syntax of a later version of Micro Focus, and the names which Micro Focus 9.0 reserves.
- [names of versions](using/versions.md): how the versions of Micro Focus are named in settings, with a table from the old names to the new ones.
- [a program of 2.3 Update 2 at 9.0](using/from-2-3-to-9-0.md): what gives another result or is refused at 9.0 than at 2.3 Update 2, with examples.
- [indexed files and their keys](using/indexed-files.md): the status 39 for other keys than those of the file (Micro Focus), who is affected, and how to make a file anew.
- [indexed files written by Java](using/java-files.md): how to convert an indexed file with records of several lengths which an older Java runtime wrote.
- [compiled programs](using/compiled.md): why a program made with `cobaltite compile` stops or shows something else than with an earlier version, and what to do.
- [`STRING`, `UNSTRING` and `INSPECT` which change their own subscripts](using/string-subscripts.md): why the result differs from older versions, and what to write.
- [`MOVE`, also with `CORRESPONDING`, `INITIALIZE` and `SET` which change their own subscripts](using/move-subscripts.md): why the result differs from older versions, what stops, and what to write.
- [`READ INTO`](using/read-into.md): why the result differs from older versions, and what to write or set.
- [`WRITE FROM`](using/write-from.md), `REWRITE FROM` and `RELEASE FROM`: why a program is refused, stops or writes another number than with older versions, and what to write.
- [files of Micro Focus](using/files.md): which status `OPEN OUTPUT` gives for a folder, what to write when `WRITE ADVANCING` is refused, what a report with `WRITE` with and without `ADVANCING` has, which `USE` procedure `SORT`, `MERGE` and a second `OPEN` execute, the statuses of the relative record 0 and of `OPEN EXTEND` with `NOT OPTIONAL`, which file statements end the run, and how `$`, `dd_` and `EXTERNAL` map the names of files.
- [`RECORD DELIMITER` of Micro Focus](using/record-delimiter.md): why a program stops with `UFI053`, and what to write or set.
- [suppressed values of alternate keys of Micro Focus](using/sparse-keys.md): what `SUPPRESS` does, and why a program stops with `UFI057` or `UFI058`.
- [Files of a Micro Focus program for RM/COBOL](using/rm-files.md): the statuses with `FILETYPE"21"`, `INTEROP=RM`, `CODE-SET` and `CLOSE WITH NO REWIND`.
- [unused values](using/unused-values.md): why `check` and `lint` have other remarks about them than older versions.
- [`INITIALIZE` of a group with `OCCURS DEPENDING ON`](using/initialize-depending.md): which dialects refuse it, how many occurrences the others set, and what to write or set.
- [A run which stops at a table with `OCCURS DEPENDING ON`](using/occurs-count.md): which numbers of occurrences each dialect allows, how long the group of the table is, and what to write or set.
- [Tables without a greatest number, `OCCURS UNBOUNDED`](using/occurs-unbounded.md): which dialects have them, how to give them storage, and what to write where one is refused.
- [`ANY LENGTH`: a parameter whose length is that of the argument](using/any-length.md): who can use it, what is refused, and what to write instead.
- [A program which stops at `SORT` or `MERGE` of files](using/sort-files.md): where they cannot be, what an error in a file of `USING` or `GIVING` does, and what to write.
- [A subscript outside its table, for Micro Focus](using/table-bounds.md): what `BOUND`, `NOBOUND` and `BOUNDOPT` do, in which order they stand with `SSRANGE`, and which programs go on now.
- [`GO TO` in programs translated to Java](using/java-go-to.md): why a translated program goes on where the Java code of older versions ended.
- [A file with `VALUE OF FILE-ID`](using/file-id.md): why a program opens another file than in older versions, and what to write.
- [data names with `#` in JSON and XML](using/json-names.md): why a Micro Focus program reads or writes other names than before, and how to keep the `#`.
- [null in JSON](using/json-null.md): what `JSON GENERATE` and `JSON PARSE` do with `null` for Micro Focus and IBM, what `JSON GENERATE` writes where `SUPPRESS` leaves nothing, and why an IBM program now stops where it reads `JSON-STATUS`.
- [the number of occurrences in JSON and XML](using/json-tables.md): why a Micro Focus program now stops at `JSON GENERATE`, `JSON PARSE` or `XML GENERATE`, and what to write.
- [A `MOVE` of characters to a number with GnuCOBOL](using/characters-to-numbers.md): why the result differs from older versions, and when the program stops.
- [file statuses](using/file-statuses.md): which file statuses of Micro Focus differ from older versions, and what to do when an `OPEN` or a `REWRITE` stops a program.
- [`GENERATE` with the name of a report](using/report-totals.md): why a report has other totals than with an older version, or a program with several DETAILs is refused, what to write, and how to name a group which two reports have.
- [your own rule files](using/rule-files.md): how to add a release, rules by release or a directive which Cobaltite does not know, and where a rule is from.
- [programs of Hitachi COBOL2002](using/hitachi.md): what `run`, `compile` and `java` do with them.
- [files written over](using/written-files.md): which files `-o` writes over, and what to do when a command refuses to write.
- [formatter](using/formatter.md): `cobaltite format`, which changes only the layout.
- [lint](using/lint.md): `cobaltite lint`, its rules, codes and suppressions.
- [json](using/json.md): the JSON output of `check`, `lint`, `run`, `test` and `rules`.

## 3. For AI and the indexer

- [ai-loop](ai/ai-loop.md): the feedback loop of an AI agent, rehearsed on a sample project.
- [graph-export](ai/graph-export/README.md): control flow and data flow as JSON lines, from `cobaltite analyze`.
- [corpus](ai/corpus.md): the public COBOL repositories on which changes are tried.

## 4. Execution

- [semantic-rules](execution/semantic-rules.md): the rule files of what compilers do differently.
- [cics](execution/cics.md): programs with `EXEC CICS`, without a CICS.
- [dli](execution/dli.md): programs with DL/I of IMS, without an IMS.
- [communication](execution/communication.md): the communication module of COBOL 85.
- [precompilers](execution/precompilers.md): precompiler, compiler, dialect, database and subsystems.
- [mfunit](execution/mfunit.md): Micro Focus unit tests with `cobaltite test`.
- [coverage](execution/coverage.md): coverage of runs and its reports.
- [performance](execution/performance.md): measurements of speed and memory.

## 5. Translation and compilation

- [java](translation/java.md): translating COBOL to Java.
- [native](translation/native.md): native programs with LLVM, `cobaltite compile`.

## 6. Dialects and compatibility

- [compatibility](dialects/compatibility/README.md): what is supported, per dialect and version.
- [compatibility-notes](dialects/compatibility-notes/README.md): the reasoning and sources behind single cells of the versions tables, by note.
- [dialect-versions](dialects/dialect-versions.md): how versions of dialects work and where they come from.
- [dialect-history](dialects/dialect-history.md): when each compiler and version came out.
- [syntax-diagrams](dialects/syntax-diagrams.md): the transcribed syntax diagrams of the Language References.
- [gnucobol-layout](dialects/gnucobol-layout.md): record layouts of GnuCOBOL 3.2.
- [typedef](dialects/typedef.md): `TYPEDEF` and `SAME AS`.

## 7. Evidence and progress

- [evidence](evidence/README.md): where manuals and pages were searched for.
- [unspecified-behaviour](unspecified-behaviour.md): what Cobaltite does where no manual settles the behaviour: refuse, measured or unguaranteed.
- [design](../design/README.md): how each area works inside, with a table of its cases (English only).
- Open work is kept in the maintainers' work ledger, not in the docs.

## Translations

The translations in `docs/zh` and `docs/ja` follow the English, which is authoritative, and change in the same commit.
`docs/evidence` and `docs/unspecified-inventory.tsv` are kept in English only: the copies of the evidence in `docs/zh` and `docs/ja` are not brought up to date.

To update a translation after the English changes:

- translate the diff of the English file;
- keep code blocks, tables and the number of headings as in the English;
- check every relative link and anchor (GitHub anchors keep CJK characters and drop punctuation);
- do not wrap lines inside Chinese or Japanese paragraphs, as GitHub shows the line break as a space;
- put a half-width space between Chinese or Japanese characters and Latin letters, digits or inline code
  (`Micro Focus の画面`, `Micro Focus 的屏幕`, `3 つ`), and none next to full-width punctuation.
