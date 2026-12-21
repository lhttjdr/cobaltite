# Architecture

This page shows how Cobaltite is built: the layers of the whole system, and the stages which a source goes through.

Related: [README](../README.md#architecture) · [input](input.md) · [graph-export](graph-export.md) · [java](java.md) · [native](native.md) · [all docs](README.md)

## The layers

![Overall architecture](architecture.svg)

The whole system in six layers, from the front ends to the stand-ins for middleware and databases. The README explains it in [Architecture](../README.md#architecture).

## The processing pipeline

![Cobaltite processing pipeline](pipeline.svg)

A source goes down one line of stages; each stage takes inputs from the left and gives outputs to the right.

- **Lines and directives** (`cobaltite-cobol`): the source format, compiler directives such as `$SET` and `>>`, conditional compilation, the program area and comments.
- **COPY and REPLACE** (`cobaltite-parser`, preprocessing): `COPY` and `EXEC SQL INCLUDE` from the copybook paths and the built-in copybooks, continuation lines, then `REPLACING` and `REPLACE`. The order is that of `cobol_tokens` in `crates/cobaltite-parser/src/tokens.rs`.
- **Parser**: an island parser with the `.kg` grammars of COBOL, SQL and CICS. What the grammar does not know is skipped and reported.
- **Semantic model** (`cobaltite-semantics`), with the compiler rules: record layouts, names, flow, data use and calls. What cannot be known is left out or marked unsure, never guessed.
- **Intermediate representation** (`cobaltite-ir`): all or nothing. What is not supported is an error, and the program is not executed.
- **Back ends**: the interpreter, the native compiler (LLVM, [native.md](native.md)) and the translation to Java ([java.md](java.md)), which takes its structure from the syntax tree and its meaning from the intermediate representation. All three take the [input description](input.md): `--input` for the interpreter, the environment variable `COBALTITE_INPUT` for compiled programs and Java.

Outputs along the way:

- the [formatter](formatter.md), which parses the file itself without preprocessing;
- `check` and [lint](lint.md), with [JSON](json.md) for tools and agents;
- the [CFG and DFD export](graph-export.md) of `analyze`, incremental by unit.
