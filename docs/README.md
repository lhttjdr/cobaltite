# Documentation

English · [简体中文](zh/README.md#文档目录) · [日本語](ja/README.md#文書の目次)

All the docs of Cobaltite, by chapter, with one line on what each covers.

Related: [README](../README.md) · [compatibility](dialects/compatibility/README.md) · [todo](todo.md)

## 1. Start

- [README](../README.md): what Cobaltite does, the dialects, the command line, the crates and the tests.
- [Architecture](start/architecture.md): the whole system in six layers, and the processing pipeline of a source.

## 2. Using

- [Command line](../README.md#command-line): the `cobaltite` commands and their common options.
- [Desktop application and projects](using/gui-features.md): projects (`cobaltite.toml`) in the desktop application, compared with the Java version.
- [input](using/input/README.md): the input of a program for `cobaltite run`, and `EXEC SQL`: Pro*COBOL, an Oracle database, the PL/SQL interpreter, OpenESQL, finding dynamic SQL, directives of Micro Focus.
- [formatter](using/formatter.md): `cobaltite format`, which changes only the layout.
- [lint](using/lint.md): `cobaltite lint`, its rules, codes and suppressions.
- [json](using/json.md): the JSON output of `check`, `lint`, `run` and `test`.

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
- [todo](todo.md): the open items.
