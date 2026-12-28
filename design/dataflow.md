# Data flow and graph export

## Purpose and limits

Which data items each statement reads and writes, which write may reach which read, and where the control goes: as remarks of `check` and rules of `lint`, and as the graph which `cobaltite analyze` writes ([graph-export](../docs/ai/graph-export/README.md) says what a user gets). For all dialects. Nothing is executed: an edge says "may", and a missing one is a wrong answer as much as a false one.

Cases: [cases/dataflow.tsv](cases/dataflow.tsv); the item after RETURNING of a CALL: [cases/returning-item-flow.tsv](cases/returning-item-flow.tsv).

## Parts

| File | What | Read by |
| --- | --- | --- |
| `crates/cobaltite-semantics/src/uses.rs` | `Use`: item, access, statement, implicit or named. `Judge`: the remarks on items never used, never set, used too early | check, lint, graph, Java translation, `calls.rs` (names of programs in items) |
| `crates/cobaltite-semantics/src/flow.rs` | `Flow`: the steps of a program and what follows each, with the case of the link | check, lint, graph, uses |
| `crates/cobaltite-semantics/src/dataflow.rs` | Stores (files, tables, queues, maps, terminal) which a program reads and writes, and what goes in a CALL | `cobaltite dataflow`, graph |
| `crates/cobaltite-graph/src/control.rs` | `Cfg`: the flow between statements only, basic blocks, `FLOWS_TO`, `PERFORMS` | graph |
| `crates/cobaltite-graph/src/returns.rs` | `Frames`: what the execution of each performed range reaches, and where it comes back to | graph |
| `crates/cobaltite-graph/src/data.rs` | `USES`, `OVERLAPS`, `REACHES` with `Definitions`, `READS`, `WRITES` of SQL and of files | graph |
| `crates/cobaltite-graph/src/sql.rs`, `cics.rs`, `mq.rs`, `calls.rs` | tables and columns, containers, parameters of the MQI, `CALLS` and `PASSES` | graph |

## Data and states

- `Access`: `Read`, `Write`, `Update` (the old value only makes the new one), `ReadWrite`, `Length`, `Any` (it is not known, or its address is used). `REACHES` starts at writes and ends at reads; `Any` is neither, unless the item is passed by reference.
- `implicit`: the statement does not name the item; a clause of the file, SPECIAL-NAMES or the SQLCA does.
- `may_keep`: a write which may leave the old value: the records after a READ, or an item of a PERFORM which only gets a value when an inner one is done.
- Steps of the flow: `Statement`, `Start` and `End` of a procedure, `Perform`, `Round` (what a PERFORM does after each round), `Finish`. Only statements are vertices of the graph.
- Storage: level 01 and 77 items; one which REDEFINES another is in its storage. The records of a file, and of the files with SAME RECORD AREA, are one storage (`first_there`).

## Steps

1. Names are resolved (`resolve.rs`), the flow is built (`flow.rs`).
2. `uses.rs` walks the program. The environment and data divisions come first, and give what each file and SPECIAL-NAMES use behind the statements (`OfFile`, `Behind`). Then each name in a statement gives a use, by the place of the name in its statement (`access`).
3. `returns.rs` walks each performed range on its own, from its first procedure to the end of its last one, and goes on after a PERFORM in it only if that comes back. A range is left at its own end, and at the end of a range around it which a GO TO reaches. What follows a PERFORM is reached from the end of its range, and from the end of each range which is performed at its very end, however deep. An I/O statement with a USE procedure is such a PERFORM.
4. `control.rs` leaves out the steps which are no statements and joins what is before and after them. For the data (`Cfg::nodes`) each `Round` stays: what a PERFORM adds and tests there comes after its body.
5. `data.rs` runs the reaching definitions over that graph: a write goes on until a statement surely gives all of its storage another value. The writes of one storage are a range of bits, ordered by the place in the record.
6. The set of the writes which reach a read becomes one `Definitions` vertex, shared by the reads with the same set.

## Decisions

- A write that may fail ends no earlier write: READ INTO, ACCEPT, STRING, arithmetic with ON SIZE ERROR. After an unsuccessful READ the record area is undefined (HRLHLHPDFB02), so its old contents are a possible source.
- What a clause of a file names is read, set or `Any` by the statement and the access mode (`Finder::role`). `Any` stays where the page of the statement does not say that it is read or set, as for the keys with CLOSE.
- What is not known is told (`unknown` of the statement), and its edges are left out.
- SORT and MERGE perform the USE procedures for their own files at the place where they use them (HRLHLHPDFC04, HRLHLHPDFA01): `with_uses_of_sort` puts these `Perform` steps into a copy of the flow which only the graph has. The way in leads to the USE statement, the first of the section. The modes of USING and GIVING count for the SORT or MERGE alone, the modes of OPEN for the other statements.
- `check` counts `Any` as use and as value, so it says nothing where the use is not known; the graph gives `any` and no `REACHES`.
- The expectations are written from the manual, before the output is looked at, and are compared by a test: `apps/cobaltite-cli/tests/graph_cases.rs`. The lines `defect` of `expected.tsv` are what the graph does not have yet; one that holds fails the test, so the table cannot stay behind the code.
- The edges of a case are compared for the statements and items which its lines name. Others in its program are not looked at; the whole output is pinned by the fixtures in `apps/cobaltite-cli/tests/graph/*/expected.jsonl`.

- A return goes only to a PERFORM whose range comes to its end (HRLHLHPDFB01): none through a PERFORM which is never executed, or which follows one that never comes back. The graph has one vertex for a statement, not one for each PERFORM: a paragraph performed from two places returns to both.
- The end of an outer range which a GO TO reaches out of an inner one counts as a return of the outer one, for every dialect. With PERFORM-TYPE"MF" only the innermost end does (HRCDRHCDIR53), so there the edge may be more than the run does.

## Refusals

None: a program that cannot be analysed has `analysed: false` and the reason in the manifest. A base layer of another format is refused (`apps/cobaltite-cli/src/analyze.rs`).

## Known limits

Not yet, with the rows (`defect`) which show each:

- PERFORM: the FROM value is taken as read again in each round (DFL-011), and the first test as reached by what the item had before FROM (DFL-300): FROM and the test are one node.
- Between programs: GLOBAL and EXTERNAL items and files, USE GLOBAL (DFL-015, 261, 288, 289).
- Index-names, screens, the Report Writer, OCCURS DEPENDING ON (DFL-002 to 008, 035, 064, 075, 204, 213).
- PL/SQL blocks and CALL of SQL, FINAL TABLE of Db2 (DFL-040 to 047, 082).
- Options of CICS whose direction is not known, HANDLE CONDITION (DFL-048 to 062, 101).
- Places in the storage: writes are ended by item, not by bytes (DFL-009, 010, 012, 013, 065 to 069, 071, 074, 169).
