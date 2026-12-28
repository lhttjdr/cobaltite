---
id: T0888
title: The data flow graph is checked against what a run really reads and writes
short: 数据流和实际运行对照
state: running
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0888-flow-trace
branch: t0888-flow-trace
depends: []
claims: [a recorder of reads and writes in cobaltite-interp, a new test file of cobaltite-cli]
size: L
estimate_h: 5
actual_min: 0
progress: 40
updated: 2026-12-29
---

## Brief

The audit T0871 found 25 defects of the graph, most of them edges missing without a word. A run knows the truth for its own path:

- The interpreter can record, for tests, which statement reads and writes which bytes of which item (off by default, no cost then).
- For each program of a corpus (NIST, the test programs, testdata): each value read by a statement was written last by some statement; the static graph must have that edge (REACHES), and USES for each read and write. An edge the run shows and the graph lacks is a defect, unless `unknown` of the output tells it. Edges the graph has and the run lacks are fine: they are counted, not failed.
- Known defects are a list by cause (task T0878 to T0881); it gets shorter, and a line that no longer applies fails the test.
- Findings that are not among the 25 of tasks/T0871-audit-dataflow.md: under "## Defects" here with the smallest program.
T0878 changes uses.rs, dataflow.rs and cobaltite-graph: do not edit these.

## Time
- 2026-12-29 01:24 → (open) runtime-engineer

## Design

- **What is recorded.** The storage of the interpreter becomes a type (`cobaltite-interp/src/memory.rs`): each index into it is a read, each mutable index a write, so nothing the run does to storage escapes (files, SQL, CICS, SORT, screens too). With no recorder it is one test of an `Option` for each access. An access is: statement (program and position of the operation), item (the last place found for the statement which contains the bytes: `Place::item`), byte range in the item, read or write. Looks the interpreter takes for itself (the old record before READ, a check whether a number fits) use `peek` and are not recorded; STRING and INITIALIZE tell the bytes which they really write.
- **Last writer.** For each byte the number of a node: activation of the program, statement, execution of the statement, and the node of the CALL above it. The first contents (VALUE, CANCEL, INITIAL) have no writer.
- **Across CALL.** A read or write in a called program is also one of the CALL in each program above it, for bytes which that program can name (its arguments, its own data for GLOBAL, EXTERNAL). Writer and reader are compared in the innermost program activation which both have: `CALL` -> `DISPLAY` in the caller, `MOVE` -> `MOVE` in the callee. A byte last written by an earlier activation is a flow from call to call.
- **Files, SQL.** The writer of a record area or host variable is the READ or EXEC SQL; contents are not followed through the file or the database.
- **Matching.** The position of an operation is that of its statement, in the graph `file`, `line`, `column`, `copy`; else the innermost statement around it.
- **Expected.** USES: the statement has an edge with an access which covers the read or write (`update` both) to an item which overlaps the bytes. REACHES: a `Definitions` of an overlapping item with `DEFINES_INTO` from the writer and `REACHES` to the reader. Within one execution of a statement nothing is expected.
- **Told.** `analysed: false`; `alter` in the program (REACHES); `sql-text` and `mq-arguments` on the statement; `layout` or `storage-rules` on the item. `any` is not told: it has no flow and says nothing of it.
- **Where.** `COBALTITE_FLOW_TRACE=<file>` of `cobaltite run` writes graph and record of one run from the same model; `tests/flow/mod.rs` compares; `tests/flow_trace.rs` runs `tests/compile` and one small program for each known defect; `tests/nist.rs` compares its runs too. `tests/flow/known.tsv` has the known defects by cause: a finding which no line covers fails, and a line whose own program no longer shows it fails.

## Cases

## Defects

High

1. **What follows a PERFORM is lost if the performed paragraph ends with a PERFORM** (FLOWS_TO, and so REACHES). `P0. PERFORM A. DISPLAY X. STOP RUN. A. MOVE 1 TO X. PERFORM B. B. CONTINUE.`: the end of B goes to what follows `PERFORM B` in A, and that is the end of A, but there is no `return` from there to the DISPLAY; so 1 does not reach DISPLAY. By reading: crates/cobaltite-graph/src/control.rs, "Back from the end of what is performed": `ends` which `follow` finds after a return is thrown away, so exits are not carried on (a fixpoint is needed; the same for the declaratives below it). Most NIST programs have it (PRINT-DETAIL -> WRITE-LINE -> WRT-LN). Not in tasks/T0871-audit-dataflow.md; concerns T0899 too.

## Log
- 2026-12-29 01:24 runtime-engineer: started; design written. Also touches run.rs and nist.rs of cobaltite-cli (no other claim)

- 2026-12-29 01:36 runtime-engineer: recorder, dump and comparison work; first run over tests/compile: 396 programs, 11975 uses, 5204 reaches; sorting the findings by cause
- 2026-12-29 01:52 runtime-engineer: the large group of missing REACHES in NIST is a defect of the control flow of the graph (Defects 1); the test tells it apart as `no-path`

## Result
