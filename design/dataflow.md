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
4. `handles.rs` puts the ways of CICS to the labels of HANDLE into the copy of the flow: from the commands, not from the HANDLE as `flow.rs` has them for `check` and `lint`, which only ask what can be reached. What may be active at a command is a set of facts (condition, key or abend; what is said for it; how many PUSH HANDLE are above it), carried along the edges. New ways bring new facts, so it is repeated until there are no further ways. A statement which ends with a program check hands the facts on to the label of HANDLE ABEND, without an edge. What the entries of the program do not reach is looked at after that, from where all of it is reached, so that the order of the paragraphs does not count; it changes nothing for what is reached. `cics_conditions.tsv` has the conditions of each command, from its page in the reference, and which of them do not end the task by default, so that ERROR does not stand for them. DSIDERR is taken for FILENOTFOUND, and a condition which no row has is possible at every command (`handle-condition`).
5. `control.rs` leaves out the steps which are no statements and joins what is before and after them. For the data (`Cfg::nodes`) each `Round` stays: what a PERFORM adds and tests there comes after its body. The conditions of a PERFORM VARYING are a node after its statement (`Cfg::tests`): FROM comes once before them, and a round comes back to them only.
6. `data.rs` runs the reaching definitions over that graph: a write goes on until a statement surely gives all of its storage another value. The writes of one storage are a range of bits, ordered by the place in the record.
   - `address.rs` tells for each node which items a record of the linkage section stands for after SET ADDRESS OF. A write by its name is put into the storage of these too, and a read by its name looks there as well.
   - `again.rs` tells which programs of the file are called again. For these, one more node leads from where the program goes back to its entries; it lets only through what stays from one call to the next. `shared.rs` does so for a program that other files call. Where the source does not tell it, the flow is run a second time as if it were so, and `next-call` is told if that adds an edge.
   - `shared.rs` also has the data of classes and objects. What is there where a method goes back, and at each statement which can invoke another one (`again::leaves_file`), is one set for all methods: it is there when a method starts and after such a statement. The set grows until it does not change. Objects are not told apart (DFL-494 to 502, 506, 509 to 511, 516, 517, 519, 523).
   - `shared.rs` does the same for GLOBAL and EXTERNAL storage over all programs of the file. Each entry of a program has an effect: the writes it leaves, and which earlier ones it keeps. They are found from nothing upwards, so programs may call each other in a round. The storage of a program which can call itself is taken in this way too. A CALL applies the effect of the entries it can go to; the writes there at a CALL go into the entry only for the reads of the called program.
7. The set of the writes which reach a read becomes one `Definitions` vertex, shared by the reads with the same set.

## Decisions

- A write that may fail ends no earlier write: READ INTO, ACCEPT, STRING, arithmetic with ON SIZE ERROR. After an unsuccessful READ the record area is undefined (HRLHLHPDFB02), so its old contents are a possible source.
- What a clause of a file names is read, set or `Any` by the statement and the access mode (`Finder::role`). `Any` stays where the page of the statement does not say that it is read or set, as for the keys with CLOSE.
- What is not known is told (`unknown` of the statement), and its edges are left out.
- What `check` refuses is still exported, so the graph tells it. A dereference without known storage reads its pointer (`Program::unknown_dereferences`, `pointer`). A refused FDCLEAR makes the WRITE one which may clear (`Program::may_clear`, `option`). All other refused options are on the program (`refused_options`).
- FDCLEAR clears after WRITE and not after REWRITE: our reading, as no page names REWRITE ([search](../docs/evidence/micro-focus.md#fdclear-and-rewrite)). It is a write that may fail where the program goes on after a failure: with INVALID KEY, FILE STATUS or a USE procedure for errors (`Finder::goes_on_after_failure`), as the area is then unaffected (HRLHLHPDFC0E).
- SORT and MERGE perform the USE procedures for their own files at the place where they use them (HRLHLHPDFC04, HRLHLHPDFA01): `with_uses_of_sort` puts these `Perform` steps into a copy of the flow which only the graph has. The way in leads to the USE statement, the first of the section. The modes of USING and GIVING count for the SORT or MERGE alone, the modes of OPEN for the other statements.
- An argument of a stored procedure and a bind `IN OUT` are `Any` with `Use::in_out`: the graph gives `update` and `REACHES`; `check` takes neither a missing value before it nor a missing use after it as a fault (DFL-041 to 046, 332 to 346). So are the host variables of EXECUTE USING in Pro*COBOL, unless every PREPARE of that name in the file has a literal text which only reads (Guide 10.2, 9-22; DFL-233, 470 to 475); for Db2 they are read (DFL-476).
- ADDRESS OF an item which a CICS command gets (`Use::new_address`) is an address that is not known: `address` is told, and the link from before ends unless the program may go on after a condition (DFL-477 to 482). A CALL or INVOKE which passes it is told without a SET in the file too (DFL-483, 484).
- One storage passed by reference at two places is told at the CALL or INVOKE as `alias`, for programs of any file: only the caller knows it (DFL-489 to 493). The edges between the parameters are not drawn. Parts whose subscripts or reference modifiers are literals and which have no byte in common are not told (`are_apart` in `shared.rs`; DFL-556, 557); a called program which only reads both is.
- `SELF::N` is the item N of the object, not one of the method with the same name (`Resolver::member_of_own`; DFL-524 to 543); the name of a method or a property of the object comes first. What `::` is applied to and its subscripts are read, whatever is done with the member. An argument of a method, `OB::M(A)`, is that of the same INVOKE and the invocation need not say how it is taken (HRLHLHCLANU045F009, GUID-6B8BB4BF): `Any` with `in_out`, unless BY VALUE, BY CONTENT or in an expression (`Finder::is_method_argument`; DFL-535, 552 to 555).
- `C::N`, `N OF C` and `TYPE C::N` in the class C are its STATIC item or its level 78 (`Resolver::static_of_class`; HRLHLHCLANU911, GUID-CF8F85BD; DFL-540, 544 to 547). In another class or a program of the same file they are found if they are PUBLIC or INTERNAL, or PROTECTED for a class which inherits (`Resolver::open_static_of`; GUID-1DFADC8F; DFL-549, 564 to 567, 570); a private one is told as `member`. An item without STATIC is not named so, and `check` says that it is not defined (DFL-548). A method or property of that name in the class or its CLASS-OBJECT paragraph comes first, wherever the statement is (`Resolver::has_statements`; DFL-558, 559), and so does an item with the name of the class (DFL-561). `N OF C` for a method N is told as `member`: only after `::` it is taken as invoked. `run` refuses a reference modifier or a condition-name after the name of the class (`Lowerer::is_member`), and the name of the class before an item of the CLASS-OBJECT or OBJECT paragraph, of which each class which inherits, or each object, has its own (`Lowerer::one_for_the_class`).
- GETTER and SETTER of a property are entered each on its own, as the methods of a class are (`find_divisions` in `flow.rs`; DFL-518, 536 to 538, 542).
- A command goes to the label of HANDLE ABEND also with RESP, and each command with a condition does: the program which LINK starts may abend, and so may the command (SC34-7401-00, p. 372). An edge from each statement for a program check would make a block of each statement, so those are told by `abend` instead.
- A CALL has no edge to the labels: the called program has its own (CBLPSHPOP, SC34-7401-00, p. 27), or its condition is an error.
- `check` counts `Any` as use and as value, so it says nothing where the use is not known; the graph gives `any` and no `REACHES`.
- The expectations are written from the manual, before the output is looked at, and are compared by a test: `apps/cobaltite-cli/tests/graph_cases.rs`. The lines `defect` of `expected.tsv` are what the graph does not have yet; one that holds fails the test, so the table cannot stay behind the code.
- The edges of a case are compared for the statements and items which its lines name. Others in its program are not looked at; the whole output is pinned by the fixtures in `apps/cobaltite-cli/tests/graph/*/expected.jsonl`.

- A return goes only to a PERFORM whose range comes to its end (HRLHLHPDFB01): none through a PERFORM which is never executed, or which follows one that never comes back. The graph has one vertex for a statement, not one for each PERFORM: a paragraph performed from two places returns to both.
- The end of an outer range which a GO TO reaches out of an inner one counts as a return of the outer one, for every dialect. With PERFORM-TYPE"MF" only the innermost end does (HRCDRHCDIR53), so there the edge may be more than the run does.

## Refusals

None: a program that cannot be analysed has `analysed: false` and the reason in the manifest. A base layer of another format is refused (`apps/cobaltite-cli/src/analyze.rs`).

## Known limits

Not yet, with the rows (`defect`) which show each:

- Whether a program is called again by a program of another file, or while it, or a program of the file which it calls, calls one: told as `next-call` where it matters (DFL-379, 385, 399, 401, 485 to 488).
- Between programs: USE GLOBAL (DFL-289); EXTERNAL storage between source files, told as `external` (DFL-357, 386, 387); a program that is passed a GLOBAL item and uses it by its own name, told as `alias` (DFL-402).
- Between classes: inherited data, properties and items which are not private are told as `external` (DFL-503 to 505, 512, 513); an item of the object passed to a method which also uses it by its name as `alias` (DFL-507, 508).
- Data by WITH DATA of a class that is not found: told as `inherited-data` (DFL-514, 515).
- The member after `::` is not looked up in the class of the object: a name that is no item of the object itself is taken as a property which can have statements (DFL-516, 517, 519), so `REACHES` can have too much there, not too little.
- An item STATIC of a class of another file, `TYPE C::N`, is told as `member` (DFL-568), and so is one which a class inherits, by the name of that class (DFL-575).
- Index-names, screens, the Report Writer, OCCURS DEPENDING ON (DFL-002 to 008, 035, 064, 075, 204, 213).
- Options of CICS whose direction is not known (DFL-048, 050 to 062, 101).
- Places in the storage: writes are ended by item, not by bytes (DFL-009, 010, 012, 013, 065 to 069, 071, 074, 169).
