# Documentation

English · [简体中文](zh/README.md#文档目录) · [日本語](ja/README.md#文書の目次)

All the docs of Cobaltite, by chapter, with one line on what each covers.

Related: [README](../README.md) · [compatibility](compatibility.md) · [todo](todo.md)

## 1. Start

- [README](../README.md): what Cobaltite does, the dialects, the command line, the crates and the tests.
- [Architecture](architecture.md): the whole system in six layers, and the processing pipeline of a source.

## 2. Using

- [Command line](../README.md#command-line): the `cobaltite` commands and their common options.
- [Desktop application and projects](gui-features.md): projects (`cobaltite.toml`) in the desktop application, compared with the Java version.
- [input](input.md): the input of a program for `cobaltite run`, and `EXEC SQL`: Pro*COBOL, an Oracle database, the PL/SQL interpreter, OpenESQL, finding dynamic SQL, directives of Micro Focus.
- [formatter](formatter.md): `cobaltite format`, which changes only the layout.
- [lint](lint.md): `cobaltite lint`, its rules, codes and suppressions.
- [json](json.md): the JSON output of `check`, `lint`, `run` and `test`.

## 3. For AI and the indexer

- [ai-loop](ai-loop.md): the feedback loop of an AI agent, rehearsed on a sample project.
- [graph-export](graph-export.md): control flow and data flow as JSON lines, from `cobaltite analyze`.
- [corpus](corpus.md): the public COBOL repositories on which changes are tried.

## 4. Execution

- [semantic-rules](semantic-rules.md): the rule files of what compilers do differently.
- [cics](cics.md): programs with `EXEC CICS`, without a CICS.
- [dli](dli.md): programs with DL/I of IMS, without an IMS.
- [communication](communication.md): the communication module of COBOL 85.
- [precompilers](precompilers.md): precompiler, compiler, dialect, database and subsystems.
- [mfunit](mfunit.md): Micro Focus unit tests with `cobaltite test`.
- [coverage](coverage.md): coverage of runs and its reports.
- [performance](performance.md): measurements of speed and memory.

## 5. Translation and compilation

- [java](java.md): translating COBOL to Java.
- [native](native.md): native programs with LLVM, `cobaltite compile`.

## 6. Dialects and compatibility

- [compatibility](compatibility.md): what is supported, per dialect and version.
- [compatibility-notes](compatibility-notes.md): the reasoning and sources behind single cells of the versions tables, by note.
- [dialect-versions](dialect-versions.md): how versions of dialects work and where they come from.
- [dialect-history](dialect-history.md): when each compiler and version came out.
- [syntax-diagrams](syntax-diagrams.md): the transcribed syntax diagrams of the Language References.
- [gnucobol-layout](gnucobol-layout.md): record layouts of GnuCOBOL 3.2.
- [typedef](typedef.md): `TYPEDEF` and `SAME AS`.

## 7. Evidence and progress

- [evidence](evidence.md): where manuals and pages were searched for.
- [unspecified-behaviour](unspecified-behaviour.md): what Cobaltite does where no manual settles the behaviour: refuse, measured or unguaranteed.
- [todo](todo.md): the open items.
