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
| `crates/cobaltite-semantics/src/initialize.rs`, `counts.rs` | What INITIALIZE sets, by category; the reads of the items of DEPENDING ON | `uses.rs`, graph |
| `crates/cobaltite-semantics/src/return_code.rs`, `registers.rs`, `areas.rs`, `report_groups.rs`, `index_items.rs` | What only the graph has: an item for RETURN-CODE and one for each other special register, with their uses; what statements do with CD areas, the items of reports, sections with parameters, and the ORACA, contexts and descriptors of Pro\*COBOL; an item for each index-name. They are added to the model before the graph is made | graph |
| `crates/cobaltite-graph/src/control.rs` | `Cfg`: the flow between statements only, basic blocks, `FLOWS_TO`, `PERFORMS` | graph |
| `crates/cobaltite-graph/src/returns.rs` | `Frames`: what the execution of each performed range reaches, and where it comes back to | graph |
| `crates/cobaltite-graph/src/data.rs` | `USES`, `OVERLAPS`, `REACHES` with `Definitions`, `READS`, `WRITES` of SQL and of files | graph |
| `crates/cobaltite-graph/src/pieces.rs` | The bytes of each write and read, and where the writes are cut | graph |
| `moved.rs`, beside `data.rs` | Which nodes change the count of a table, and whether one lies between two nodes | graph |
| `crates/cobaltite-graph/src/sql.rs`, `cics.rs`, `mq.rs`, `calls.rs` | tables and columns, containers, parameters of the MQI, `CALLS` and `PASSES` | graph |

## Data and states

- `Access`: `Read`, `Write`, `Update` (the old value only makes the new one), `ReadWrite`, `Length`, `Any` (it is not known, or its address is used). `REACHES` starts at writes and ends at reads; `Any` is neither, unless the item is passed by reference.
- `implicit`: the statement does not name the item; a clause of the file or of a table, SPECIAL-NAMES or the SQLCA does.
- `may_keep`: a write which may leave the old value: the records after a READ, or an item of a PERFORM which only gets a value when an inner one is done.
- Steps of the flow: `Statement`, `Start` and `End` of a procedure, `Perform`, `Round` (what a PERFORM does after each round; for TIMES the way back past the count), `Finish`. Only statements are vertices of the graph.
- Storage: level 01 and 77 items; one which REDEFINES another is in its storage. The records of a file, and of the files with SAME RECORD AREA, are one storage (`first_there`).

## Steps

1. Names are resolved (`resolve.rs`), the flow is built (`flow.rs`).
2. `uses.rs` walks the program. The environment and data divisions come first, and give what each file and SPECIAL-NAMES use behind the statements (`OfFile`, `Behind`). Then each name in a statement gives a use, by the place of the name in its statement (`access`).
3. `returns.rs` walks each performed range on its own, from its first procedure to the end of its last one, and goes on after a PERFORM in it only if that comes back. A range is left at its own end, and at the end of a range around it which a GO TO reaches. What follows a PERFORM is reached from the end of its range, and from the end of each range which is performed at its very end, however deep. An I/O statement with a USE procedure is such a PERFORM.
4. `handles.rs` puts the ways of CICS to the labels of HANDLE into the copy of the flow: from the commands, not from the HANDLE as `flow.rs` has them for `check` and `lint`, which only ask what can be reached. What may be active at a command is a set of facts (condition, key or abend; what is said for it; how many PUSH HANDLE are above it), carried along the edges. New ways bring new facts, so it is repeated until there are no further ways. A statement which ends with a program check hands the facts on to the label of HANDLE ABEND, without an edge. What the entries of the program do not reach is looked at after that, from where all of it is reached, so that the order of the paragraphs does not count; it changes nothing for what is reached. `cics_conditions.tsv` has the conditions of each command, from its page in the reference, and which of them do not end the task by default, so that ERROR does not stand for them. DSIDERR is taken for FILENOTFOUND, and a condition which no row has is possible at every command (`handle-condition`).
5. `control.rs` leaves out the steps which are no statements and joins what is before and after them. For the data (`Cfg::nodes`) each `Round` stays: what a PERFORM adds and tests there comes after its body. The conditions of a PERFORM VARYING are a node after its statement (`Cfg::tests`): FROM comes once before them, and a round comes back to them only.
6. `data.rs` runs the reaching definitions over that graph: a write goes on until a statement surely gives all of its storage another value. `pieces.rs` tells the bytes of each write and read: of an element or a part where literals say it (`shared::part`), else of the item, with all elements of its table. The writes are cut where a sure write begins or ends (`Cuts`), a bit for each piece, so that a sure write ends whole pieces. The pieces of one storage are a range of bits, ordered by the place; behind them are the writes of which the bytes are not known, which only a write of the item or of a group around it ends. The bits are solved in portions of at most 256 MB. Bytes alone do not tell for two items of one table, which can lie between each other: `share_storage` is asked too.
   - `address.rs` tells for each node which items a record of the linkage section stands for after SET ADDRESS OF. A write by its name is put into the storage of these too, and a read by its name looks there as well.
   - `again.rs` tells which programs of the file are called again. For these, one more node leads from where the program goes back to its entries; it lets only through what stays from one call to the next. `shared.rs` does so for a program that other files call. Where the source does not tell it, the flow is run a second time as if it were so, and `next-call` is told if that adds an edge.
   - `shared.rs` also has the data of classes and objects. What is there where a method goes back, and at each statement which can invoke another one (`again::leaves_file`), is one set for all methods: it is there when a method starts and after such a statement. The set grows until it does not change. Objects are not told apart (DFL-494 to 502, 506, 509 to 511, 516, 517, 519, 523).
   - `shared.rs` does the same for GLOBAL and EXTERNAL storage over all programs of the file. Each entry of a program has an effect: the writes it leaves, and which earlier ones it keeps. They are found from nothing upwards, so programs may call each other in a round. The storage of a program which can call itself is taken in this way too. A CALL applies the effect of the entries it can go to; the writes there at a CALL go into the entry only for the reads of the called program.
7. The set of the writes which reach a read becomes one `Definitions` vertex, shared by the reads with the same set.

## Decisions

- A write that may fail ends no earlier write: READ INTO, ACCEPT, STRING, arithmetic with ON SIZE ERROR. After an unsuccessful READ the record area is undefined (HRLHLHPDFB02), so its old contents are a possible source.
- INITIALIZE writes what it sets (`initialize.rs`): with REPLACING or VALUE and without DEFAULT there is a `Use` for each item of the categories, which `check` and `lint` have too; else one of the group, which the graph cuts into runs of bytes without FILLER, REDEFINES and index data items (HRLHLHPDF90B; DFL-009, 010, 614 to 617). Whether pointers are set depends on the level and on INITPTR, so they are written and end nothing.
- `MOVE T(1) TO T(2)` is one `Update` of T. The places read are those of the other names of T in the statement, all of T where one of them is not told by literals (DFL-610, 771).
- A contained program of Micro Focus has a RETURN-CODE of its own, as each program: it is zero when "that program is first entered", and the end of the CALL brings it to the program which called (HRLHLHCLANU020, HRLHLHPDF804; [CALL](calls.md)). So the graph has an item for each program which names it, and no edge goes from one to the other but by the CALL (DFL-634). No page tells it of the methods of a class: they are taken as having the register of the class, so that no edge is missing, and the item has `register` in `unknown` (DFL-821).
- The item of DEPENDING ON is an implicit read where the group is used (`counts.rs`; HRLHLHPDF40F; DFL-064, 204, 603 to 606, 618, 619, 625, JOD-035), also for its length. `NOODOSLIDE` counts a group with something behind the table as always of the greatest length; the graph has the read there too, as the same page has the other rule beside it, so there can be one too much and none too little (`defect`: DFL-954). `check` does not look at implicit uses.
- The subscript ALL stands for the occurrences of the table at its place, so the item of that table is read, and of no other one (`all_of` in `counts.rs`; HRLHLHPDF791; IBM SC27-8713-03, p. 503; DFL-933 to 938): `PE(ALL 2)` reads the count of the outer table, `PE(1 ALL)` does not. It goes by the subscript and not by the function, whose rules `run` has. In JSON GENERATE and PARSE of Micro Focus a table without its last subscript is the same (DFL-939). An element which has a table itself reads the count of that one, for its length (DFL-940).
- An item behind a table with DEPENDING ON is where the count puts it, with ODOSLIDE and for IBM (`placing` in `counts.rs`; HRLHLHPDF40F; IBM SC27-8713-03, p. 206), so each use of it but for its length reads the count, implicitly: a write, an address which is given, and what a clause names, too (DFL-941, 942, 944, 947, 949). So does an element of a table whose elements have such a table, for the distance between them (DFL-945, 946). It is asked where `layout` says that items move (`moves_what_follows`), so not with NOODOSLIDE (DFL-943), and also for GnuCOBOL with the rules of IBM (DFL-948). Where the rules do not tell it (Fujitsu, Hitachi, RM/COBOL, the standard of 1985, GnuCOBOL without `-std`) the read is there too. That is ours: what is not known must not lose an edge (DFL-953). A redefinition is counted from the item which it redefines (DFL-950 to 952). Below level 01 that item cannot have such a table (HRLHLHPDF40K; IBM SC27-8713-03, p. 226), but `check` does not say so.
- **A new count moves what is behind the table, so the bytes of one name are those of another one before it** (DFL-993 to 1011, 1028 to 1031, 1035 to 1041; Enterprise COBOL 6.4 Language Reference SC27-8713-03, p. 206; HRLHLHPDF40F: "The data these items contain can be lost"). See [An item which the count moves](#an-item-which-the-count-moves-dfl-993-to-1011-1028-to-1031-1035-to-1041).
- A write of a group whose tables an item outside counts is two pieces: up to the least number of occurrences it surely gives a value, behind that it may not (`counted_from_outside`, `counted_from` in `pieces.rs`; DFL-768). With the item in the group it is one write (DFL-769).
- **SORT and MERGE and the items which clauses of their files name** (`Finder::role`; DFL-1021 to 1023, 1032 to 1034). It goes by the clause of the statement which names the file, and by the item. The arms ask for each of these pairs, without `_`:

  | Item of the file | USING | GIVING | INPUT or OUTPUT PROCEDURE |
  | --- | --- | --- | --- |
  | RECORD VARYING of the SD | none: "regardless of the contents" | `MaySet`: undefined after a SORT or MERGE "for which the GIVING phrase is specified" | none: RELEASE reads it and RETURN sets it |
  | RECORD VARYING of the file | `MaySet`: undefined "upon completion" | none: "regardless of the contents"; `Read` for IBM and with the rule `sort.records = "whole-area"` of GnuCOBOL | |
  | RELATIVE KEY | `MaySet`: undefined after it | `MaySet`: 1, 2 and so on; then undefined, for IBM the last record | |
  | RECORD KEY, ALTERNATE RECORD KEY | none: the records are read in sequence | `Read`, as in WRITE | |
  | LINAGE | none | `Read`, as in OPEN OUTPUT | |

  With USING and OUTPUT PROCEDURE, or INPUT PROCEDURE and GIVING, each phrase has its own column. Pages: HRLHLHPDFC04, HRLHLHPDFA01, HRLHLHPDF40E; ISO/IEC FCD 1989:20xx (2010), SORT and MERGE, with the same words, for the dialects without a page here. IBM has other words: GIVING writes each record "as if a WRITE statement without any optional phrases had been executed", whose length is that of the item, and the relative key then "indicates the last record returned" (Enterprise COBOL 6.4 Language Reference SC27-8713-03, pp. 188, 453). For USING it says only that the records are read (p. 452), so the items get what READ gives them.
- **`any` means one of four things**: the address of the item is used; the called program, method or section decides; the page of the statement does not say what it does with an item which a clause names; or nobody has decided the place, and then the statement has `form` in `unknown` ([reads.md](reads.md#form)).
- What a clause of a file names is read, set or `Any` by the statement and the access mode (`Finder::role`). `Any` stays where the page of the statement does not say that it is read or set, as for the keys with CLOSE.
- What is not known is told (`unknown` of the statement), and its edges are left out.
- What `check` refuses is still exported, so the graph tells it. A dereference without known storage reads its pointer (`Program::unknown_dereferences`, `pointer`). A refused FDCLEAR makes the WRITE one which may clear (`Program::may_clear`, `option`). All other refused options are on the program (`refused_options`).
- FDCLEAR clears after WRITE and not after REWRITE: our reading, as no page names REWRITE ([search](../docs/evidence/micro-focus.md#fdclear-and-rewrite)). It is a write that may fail where the program goes on after a failure: with INVALID KEY, FILE STATUS or a USE procedure for errors (`Finder::goes_on_after_failure`), as the area is then unaffected (HRLHLHPDFC0E).
- SORT and MERGE perform the USE procedures for their own files at the place where they use them (HRLHLHPDFC04, HRLHLHPDFA01): `with_uses_of_sort` puts these `Perform` steps into a copy of the flow which only the graph has. The way in leads to the USE statement, the first of the section. The modes of USING and GIVING count for the SORT or MERGE alone, the modes of OPEN for the other statements.
- An argument of a stored procedure and a bind `IN OUT` are `Any` with `Use::in_out`: the graph gives `update` and `REACHES`; `check` takes neither a missing value before it nor a missing use after it as a fault (DFL-041 to 046, 332 to 346). So are the host variables of EXECUTE USING in Pro*COBOL, unless every PREPARE of that name in the file has a literal text which only reads (Guide 10.2, 9-22; DFL-233, 470 to 475), and in OpenESQL, where only a call with OUT, OUTPUT, INOUT or `? =` gives a value (cdz1742952471651 (VC 12.0 en); DFL-968, 969, 989 and 990); for Db2 they are read (DFL-476).
- ADDRESS OF an item which a CICS command gets (`Use::new_address`) is an address that is not known: `address` is told, and the link from before ends unless the program may go on after a condition (DFL-477 to 482). A CALL or INVOKE which passes it is told without a SET in the file too (DFL-483, 484).
- One storage passed by reference at two places is told at the CALL or INVOKE as `alias`, for programs of any file: only the caller knows it (DFL-489 to 493). The edges between the parameters are not drawn. Parts whose subscripts or reference modifiers are literals and which have no byte in common are not told (`are_apart` in `shared.rs`; DFL-556, 557); a called program which only reads both is.
- `SELF::N` is the item N of the object, not one of the method with the same name (`Resolver::member_of_own`; DFL-524 to 543); the name of a method or a property of the object comes first. What `::` is applied to and its subscripts are read, whatever is done with the member. An argument of a method, `OB::M(A)`, is that of the same INVOKE and the invocation need not say how it is taken (HRLHLHCLANU045F009, GUID-6B8BB4BF): `Any` with `in_out`, unless BY VALUE, BY CONTENT or in an expression (`Finder::is_method_argument`; DFL-535, 552 to 555).
- `C::N`, `N OF C` and `TYPE C::N` in the class C are its STATIC item or its level 78 (`Resolver::static_of_class`; HRLHLHCLANU911, GUID-CF8F85BD; DFL-540, 544 to 547). In another class or a program of the same file they are found if they are PUBLIC or INTERNAL, or PROTECTED for a class which inherits (`Resolver::open_static_of`; GUID-1DFADC8F; DFL-549, 564 to 567, 570); a private one is told as `member`. An item without STATIC is not named so, and `check` says that it is not defined (DFL-548). A method or property of that name in the class or its CLASS-OBJECT paragraph comes first, wherever the statement is (`Resolver::has_statements`; DFL-558, 559), and so does an item with the name of the class (DFL-561). `N OF C` for a method N is told as `member`: only after `::` it is taken as invoked. `run` refuses a reference modifier or a condition-name after the name of the class (`Lowerer::is_member`), and the name of the class before an item of the CLASS-OBJECT or OBJECT paragraph, of which each class which inherits, or each object, has its own (`Lowerer::one_for_the_class`).
- GETTER and SETTER of a property are entered each on its own, as the methods of a class are (`find_divisions` in `flow.rs`; DFL-518, 536 to 538, 542).
- **WAIT names an item** (DFL-1014, 1015; HRLHLHPDFC0D). `threadPointer` and `eventPointer` of `Cobol.kg` are a `qualifiedDataName` and no longer a word alone, so that the resolver knows the name and it can be qualified and subscripted. A name which is not defined is told by `check`. The resolver needs nothing else.
- The accesses of statements with one line in `decided`, each by its page: DFL-1012 to 1020, 1024. The arms are listed in [reads.md](reads.md#the-arms-which-are-new).
- A command goes to the label of HANDLE ABEND also with RESP, and each command with a condition does: the program which LINK starts may abend, and so may the command (SC34-7401-00, p. 372). An edge from each statement for a program check would make a block of each statement, so those are told by `abend` instead.
- A CALL has no edge to the labels: the called program has its own (CBLPSHPOP, SC34-7401-00, p. 27), or its condition is an error.
- RETURN-CODE is no item of the source, so `check`, `lint`, the run and `flow-trace` have none; `add_return_code` gives the model of a graph one, as the last item of the outermost program and with GLOBAL, so that no other id changes and `shared.rs` follows it through contained programs (DFL-588); for Micro Focus as the last one of each program, and not GLOBAL (DFL-634); that of a class is GLOBAL, for its methods (DFL-821). Only where it is named: a vertex for each program with a CALL would tell nothing. A CALL is a write which ends the earlier ones, whatever program it goes to (DFL-586 to 602): the rule is of the CALL, in each dialect. In a contained program it may keep, as what that writes is the same register.
- What a CALL does with RETURN-CODE is told on the CALL in every program (`sets_return_code`), and a program which hands a value on without a statement that reads it has `hands_on_return_code` (DFL-633 to 635, 762 to 767). What is not known is told in a program which does not name it too (DFL-775, 777). EXEC SQL in a program for IBM is such a statement (DFL-774 to 776), and a service of Language Environment with OMITTED may leave the register (DFL-772, 773). An item in each program with a CALL would be noise, and no mark a value lost without a word.
- An index-name is a `DataItem` of its own, not in the record of its table (HRLHLHPDF40F; DFL-002 to 008, 213, 622 to 626). `Program::index_uses` keeps its uses apart, so `check` and `lint` have no item more. SEARCH reads and sets the first index of the table, or the one after VARYING if it is of the table; SEARCH ALL ignores what was there (HRLHLHPDFC01).
- `FUNCTION LENGTH(X)` is `Length`, as `LENGTH OF X` (DFL-063, 211, 627), but `Read` for an item with DYNAMIC LENGTH, whose value has the length.
- The count of TIMES is a node of its own before the rounds, which come back behind it (HRLHLHPDFB01; DFL-071, 628).
- Writes in statements which `Flow::reach` does not reach are taken off the reads which it does reach, at the end (`never_executed`; DFL-077, 629). Not where the flow is not complete.
- USE GLOBAL is told and not followed: an I/O statement of a contained program without a procedure of its own has `use-global` (DFL-289).
- The entries of a screen are kept with their items (`ScreenEntry`); DISPLAY and ACCEPT of one take those from it to the next of the same level (DFL-035, 630). What ACCEPT sets may keep. The uses are implicit, so `check` says what it did. A screen has no vertex.
- Which ACCEPT sets the CRT STATUS follows `Lowerer::is_for_screen` of the run for Micro Focus (`Finder::is_on_screen`; DFL-183, 631, 632); for other dialects each of the format for screens does. The AT of Pointer Dereferencing is no position there either (DFL-917).
- An ACCEPT from the screen without UPDATE has an implicit `Read` of its item beside the `Write`, for Micro Focus (`Finder::shows_old_contents`; DFL-903 to 918, 926, 927): the field shows what is there, by default (uiadcf of Server Express 4.0 SP2). It asks `is_on_screen`, as the CRT STATUS does, and the setting MS, as `Lowerer` does (DFL-907, 908). With SECURE or NO-ECHO only spaces are shown (HRLHLHPDF50Q), so there is no read (DFL-915), but where CONTROL is there too, whose item can take that off (HRLHLHPDF509; DFL-931); no other option leaves the contents out (DFL-928). The options are those of the ACCEPT itself (DFL-932). Not for a source of another dialect for which the rules stand in: ACUCOBOL-GT shows the value with DEFAULT or UPDATE only (`Rules::source_is_of_micro_focus`; DFL-929). `Read` and not `ReadWrite`, so that an input field without a value has no `DAT003`; the program shows it on purpose, and only UPDATE asks for it (DFL-921). It is implicit as the statement says nothing of it, but its bytes are those of the name in the statement (`is_of_old_contents`; DFL-910). `DAT001` counts it as a use, also in a called program (DFL-921 to 924). A parameter which is only accepted into needs no value of the caller, as the item is written by the same statement (`Judge::effect`; DFL-924).
- GnuCOBOL and RM/COBOL have no such read: no page of Micro Focus is evidence for them (DFL-919, 920; the line `accept-old-contents` of `known.tsv`).
- `check` counts `Any` as use and as value, so it says nothing where the use is not known; the graph gives `any` and no `REACHES`.
- The program of a row is DFL and its number, of three or four digits; a program which it calls has a letter behind that (DFL261S, DFL1003S). `case` in `graph_cases.rs` cuts there, and not after six characters.
- The expectations are written from the manual, before the output is looked at, and are compared by a test: `apps/cobaltite-cli/tests/graph_cases.rs`. The lines `defect` of `expected.tsv` are what the graph does not have yet; one that holds fails the test, so the table cannot stay behind the code.
- The edges of a case are compared for the statements and items which its lines name. Others in its program are not looked at; the whole output is pinned by the fixtures in `apps/cobaltite-cli/tests/graph/*/expected.jsonl`.

- A return goes only to a PERFORM whose range comes to its end (HRLHLHPDFB01): none through a PERFORM which is never executed, or which follows one that never comes back. The graph has one vertex for a statement, not one for each PERFORM: a paragraph performed from two places returns to both.
- The end of an outer range which a GO TO reaches out of an inner one counts as a return of the outer one, for every dialect. With PERFORM-TYPE"MF" only the innermost end does (HRCDRHCDIR53), so there the edge may be more than the run does.

### Special registers and CD areas (DFL-640 to 657, 667 to 673, 681 to 693, 701 to 704, 778 to 784, 786, 788)

- **A register is an item of the graph where a program which shares it names it**: `data:P/SORT-RETURN` with `special_register`, by the same way as RETURN-CODE. Else each SORT and each command of CICS would have uses of items which nobody looks at.
- A register that is GLOBAL in the outermost program belongs to that one, also if only programs in it name it: SORT-RETURN, TALLY, the registers of SORT, XML and JSON of IBM (Language Reference 6.4, pp. 21 to 28; DFL-681, 683), JSON-CODE and JSON-STATUS of Micro Focus (HRLHLHCLANU020 of ED 10.0; DFL-684).
- No page of Micro Focus tells this for SORT-RETURN. The graph takes it as shared, so that no edge is missing, and tells `register` (DFL-682). RETURN-CODE differs: its page speaks of the register of each program, zero at the first entry and given back by a CALL, and that of SORT-RETURN has no such sentence.
- `LINAGE-COUNTER` is one for each file with `LINAGE` (HRLHLHPDF40E; DFL-644).
- WHEN-COMPILED, CURRENT-DATE, TIME-OF-DAY, SHIFT-IN and SHIFT-OUT are values and no items (DFL-650).
- PROGRAM-STATUS of NetCOBOL is RETURN-CODE by another name (Language Reference V11.1, 2.3.12; DFL-704).
- PAGE-COUNTER and LINE-COUNTER are one for each report (HRLHLHRWRI0K, HRLHLHRWRI0L): that of the qualifier, the one in whose entries the name is, or the only one (DFL-651, 751, 757).
- A register whose writers are not known here tells `register`: DEBUG-ITEM and its fields, and the fields of the EIB whose page names no command (DFL-656).

| Statement | Reads | Sets |
| --- | --- | --- |
| SORT and MERGE of files | for IBM SORT-CONTROL, SORT-MESSAGE, SORT-CORE-SIZE and SORT-MODE-SIZE, and SORT also SORT-FILE-SIZE | SORT-RETURN |
| RELEASE, RETURN | SORT-RETURN | |
| OPEN of a file with LINAGE, for any mode | | its LINAGE-COUNTER |
| WRITE of it; with ADVANCING PAGE | its LINAGE-COUNTER; nothing | the same |
| EXAMINE ... TALLYING | | TALLY |
| XML PARSE | XML-CODE, as the processing procedure left it | XML-CODE, XML-EVENT, XML-TEXT, XML-NTEXT and the others of the event |
| XML GENERATE; JSON GENERATE; JSON PARSE | | XML-CODE; JSON-CODE; JSON-CODE and JSON-STATUS |
| Each command of CICS | | EIBFN, EIBRCODE, EIBRESP, EIBRESP2 |
| RECEIVE, RECEIVE MAP, CONVERSE of CICS | | EIBAID, EIBCPOSN |
| RECEIVE of a terminal | | EIBCOMPL, EIBRECV (DFL-701) |
| START and POST without REQID; START with NOCHECK and START ATTACH, to nulls | | EIBREQID (DFL-702, 786) |
| commands with a resource (Table 19 of the reference, p. 904); commands for files | | EIBRSRCE; EIBDS (DFL-703). SYNCPOINT is not in the table, so it leaves EIBRSRCE: this follows from the table, no sentence says it |
| ASKTIME | | EIBDATE, EIBTIME |
| INITIATE | | PAGE-COUNTER, LINE-COUNTER |
| GENERATE, TERMINATE | PAGE-COUNTER, LINE-COUNTER | the same, or they stay as they were |

- SORT of a table reads and sets none of these (DFL-642, 689). For Micro Focus the five registers for SORT hold only spaces or zeros, so SORT has no use of them (HRLHLHCLANU020; DFL-690).

The fields of a CD are items already. Their uses are `implicit`, and those of a clause that is not written are left out:

| Statement | Reads | Sets |
| --- | --- | --- |
| RECEIVE of an input CD | queue and sub-queues | these, date, time, source, length, end key, status key |
| ACCEPT MESSAGE COUNT | queue and sub-queues | count, status key |
| ENABLE, DISABLE INPUT; with TERMINAL | queue and sub-queues; source | status key |
| SEND | destination count, length, destinations | status key, error keys |
| ENABLE, DISABLE OUTPUT, PURGE | destination count, destinations | status key, error keys |
| RECEIVE of an I-O CD | terminal | date, time, length, end key, status key |
| SEND of an I-O CD | terminal, length | status key |
| ENABLE, DISABLE I-O TERMINAL, PURGE of an I-O CD | terminal | status key |

- SEND also reads the item of its end indicator and that of ADVANCING (DFL-672, 784).
- That PURGE reads the destination count follows from the destinations which it reads; no page says it.
- An error key is set only where a destination is not known (General Rule 23), and RECEIVE may set nothing (NO DATA) or fill only a part of its item: the earlier write reaches the read after it too (DFL-782, 783, 788).
- With FOR INITIAL the MCS has set the queues before the first statement: the field tells `register` (DFL-780).
- Names by position, without clauses, are the same fields (DFL-781).

### Sections with parameters (DFL-663 to 665, 694, 695)

- PERFORM reads the argument and sets the parameter; at the return it reads the item of RETURNING in the header, and sets that of its own RETURNING.
- BY REFERENCE: the parameter is another name of the argument, so the use is `u`, as for CALL. PERFORM gives the parameter its value, and a write in the section reaches the reads of the argument after the PERFORM as a write of the PERFORM. BY CONTENT: a copy, so the item is only read.
- Where the modes of the two differ, that of the section counts (GUID-B798A606, example 6).
- What a program can reach beside an argument BY REFERENCE is told as `linkage-memory`: [mf-linkage-parts.md](mf-linkage-parts.md#check-lint-and-graph) (DFL-800 to 805).

### Pro\*COBOL: contexts, ORACA, descriptors (DFL-658 to 661, 674 to 680, 696 to 700, 705 to 709, 785, 787)

- CONTEXT USE is a directive: it counts for the statements behind it in the source, whatever the flow is, until the next one or DEFAULT, also in the next program of the file (guide, 12-6; DFL-785). It has a use of the context though it is not executed: it is the place where the source names the item.
- What the data flow has of a CD, the ORACA, contexts and descriptors is only in the model of a graph (`areas.rs`), as the registers (`registers.rs`): `run` and `check` do not see it.
- With `ORACA=YES` statements read the flags of the ORACA, which only the program sets, and set the fields which tell about the statement (8-18 to 8-20). Without it the ORACA has no uses (DFL-709).
- Only CONNECT reads ORAHCHF (8-19; DFL-705). COMMIT and ROLLBACK also set the numbers of the cursor cache (8-20).
- Whether the text is saved depends on ORASTXTF, so ORASTXT may keep that of an earlier statement (DFL-706). The text of CONNECT, FETCH and COMMIT is not saved, so they neither read ORASTXTF nor set ORASTXT (DFL-707).
- The page names these three as examples ("such as"). For ROLLBACK, OPEN and CLOSE it settles nothing: they are taken as statements which may save it, so that no edge is missing, and tell `oraca-text` (DFL-708).
- A descriptor of ANSI dynamic SQL is no item and has no vertex. SET DESCRIPTOR reads the items and copies their values, GET DESCRIPTOR sets items. With REF it has the address: the statements which use the descriptor use the items then, where its name is a literal; else `address` is told.
- That a value goes from SET DESCRIPTOR to EXECUTE, and from FETCH to GET DESCRIPTOR, is not shown.
- Nor is the value which CLOSE of the cursor of a prepared call of OpenESQL gives to the host variables of its OPEN USING.
- The SQLDA of Method 4 is a group of the program: DESCRIBE is `u`, OPEN and FETCH read it. The buffers are behind its addresses: `address`. That of Db2 and OpenESQL: [below](#what-a-statement-does-with-a-place-that-has-a-value-before-dfl-836-to-892).

### What a statement does with a place that has a value before (DFL-836 to 892)

Four kinds of statements read an item which they also change, or can. `check`, `lint`, the graph and `cobaltite uses` ask one place for each.

| Statement | Item | Access | Asked in |
| --- | --- | --- | --- |
| `INVOKE A AS C "m"` (Micro Focus) | A, an item which is no object reference | `Any` with `in_out`, in the graph `update` | `uses.rs`: `is_sent_to`, asked by `Finder::is_passed` |
| the same with an object reference | A | `Read` | `uses.rs`: `Finder::is_object_sent` |
| DESCRIBE and PREPARE ... INTO an SQLDA | the SQLDA | `Any` for `check`; `Update` in the graph | `embedded.rs`: `sql`; `areas.rs`: `names_of_descriptors` |
| OPEN, FETCH and EXECUTE with an SQLDA, after USING or INTO | the SQLDA | `Any` for `check`; `Read` in the graph, with `address` | the same |
| SELECT INTO, FETCH INTO and RETURNING INTO a locator or SQL-ROWID (Pro\*COBOL) | the locator | `Update` | `uses.rs`: `Finder::embedded` |
| any other statement which gives a value to a locator or SQL-ROWID, but the LOB statements | the locator | `Write`, as for any item | the same |

**INVOKE ... AS.** The method has the item as its instance data: "setValue" sets it (clintr0k; 18.2.2 of opfwin, Server Express 2.0).

- The method is not looked up, as for an argument of INVOKE. So a method which only reads, as "size", counts as one that can change the item: an edge more in the graph, and one DAT003 less (DFL-837, 867).
- `keyword_after` goes on over the children which do not count (spaces, comments) to the next word. A node which is no token ends it with `None`. `decided` then has `Any` for the item before AS.
- `is_sent_to(statement, node)`: AS stands behind the node of the INVOKE. `access` has then `Any` for the name, but `Read` in a `subscript` or `referenceModifier` and before `::`. `Finder::is_object_sent` is asked first: for an item with `Usage::ObjectReference` the finder adds `Read`. Else `Finder::is_passed` has `Any` with `in_out`, but not behind `addressOf` or `pointedAt`.
- The object reference: in `INVOKE OB AS KC "m"` of NetCOBOL AS names the class of the object (Language Reference V12.2, 11.3.3.3; DFL-844). Micro Focus has AS OBJECT inside of the identifier, so it does not come here (DFL-843).
- `invoke_phrase` stays `None` for this item: it is no operand of USING, GIVING or RETURNING, and others rely on that.
- This use with `in_out` is the one answer to what the method gets by AS. Who asks what a statement gives away takes it from there, and does not look for AS in the tree again.
- The method has the storage of the item twice if it is an argument or the item of RETURNING too: `INVOKE X AS C "m" USING X`. `twice` in `shared.rs` then tells `alias`, as for `USING X X`, without a change of its own. Not for BY VALUE, and not for occurrences or parts which literals say to be apart (DFL-880, 881).
- What follows without a further change: `texts.rs` takes the item as set by something it does not know, so the programs which `CALL A` names are not known (`call-target`, CAL001; DFL-845, 873). `cobaltite uses` has the item under "set or used".

**SQLDA.** DESCRIBE and PREPARE INTO fill it and keep SQLN, which the program has set; the other three read it (SC27-8859-02, pp. 1981, 1985, 2165). `Update` does not end the earlier writes, so SQLN keeps its writer (DFL-846).

- A name without a colon is the same item, and has the same access and the same words (DFL-849, 882, 890). For OpenESQL "the colon is optional" in DESCRIBE, FETCH, EXECUTE and OPEN (ELF1742952514882, WYI1742952484157, XHP1742952515067, XTH1742952515813 (ED 11.0 en)). For Db2 no page gives this form for COBOL: p. 233 of SC27-8859-02 demands the colon, and the example on p. 1948 is of a PL/I program. There it is ours, as `run` executes it. `embedded.rs` takes the bare word of `descriptorName` in Pro\*COBOL everywhere, and for the others where an SQLDA stands: in `prepareInto`, `describeInto`, `describeOracle` (SELECT LIST FOR and BIND VARIABLES FOR, which OpenESQL has too), `parameterList` and `fetchUsingDescriptor`, and there only without `SQL`, `GLOBAL` or `LOCAL` before the name. `parameterList` is that of EXECUTE and OPEN, after USING and after INTO. In ALLOCATE, DEALLOCATE, GET and SET DESCRIPTOR and in DESCRIBE ... USING DESCRIPTOR it is the name of a descriptor (DFL-878). `names` is asked by the resolver too, so an SQLDA which is not described is told as with a colon (DFL-877).
- `names_of_descriptors` runs for each model with EXEC SQL. In Pro\*COBOL an SQLDA is a group, and an elementary item has the name of a descriptor. For the others each item at these five places is an SQLDA, an elementary one too (DFL-852).
- In `sql_access` the arm of `descriptorName` stands before that of `executeInto`: in EXECUTE ... INTO DESCRIPTOR the item is `Any` for `check`, and `Read` in the graph with `address`, with and without a colon. `run` refuses this form for Db2 and OpenESQL; the graph has it all the same. In Pro\*COBOL an elementary item there has the name of a descriptor, which is read (10-17, 10-18; DFL-883).
- After `SQL DESCRIPTOR`, `GLOBAL` or `LOCAL`, and in DESCRIBE ... USING DESCRIPTOR, a host variable stays `any` for Db2 and OpenESQL: their pages do not have these forms, so nothing says whether it is an SQLDA or has a name (DFL-884).
- `address` is told for OPEN, FETCH and EXECUTE. For Db2 and OpenESQL it is not told for DESCRIBE and PREPARE: the program sets SQLDATA after them (p. 1985), so they use nothing there. Pro\*COBOL tells it for DESCRIBE too, whose SQLDA has the addresses of the buffers for names (DFL-680).

**Locators and SQL-ROWID.** ALLOCATE puts the locator there (13-5, E-7), and the examples have it before SELECT INTO (13-19, 13-24; for SQL-ROWID 4-26), FETCH INTO (SQL-ROWID, 5-13) and RETURNING INTO (13-6). `run` refuses INTO without it.

- The rule: a host variable of an EXEC SQL statement with `Write`, whose item has `SqlPseudo::Rowid`, `Blob`, `Clob`, `Nclob` or `Bfile`. In `into`, `fetchInto` and `returningInto` outside of a block of PL/SQL it gets `Update`. Elsewhere it stays `Write`: that the statement sets it is certain, and whether it also reads the locator which is there no page tells. These are GET DESCRIPTOR, EXECUTE ... INTO, CALL ... INTO, and in a block `:CL := ...`, an OUT bind and each INTO (DFL-857, 885 to 887).
- So the edge from these statements to a later LOB READ is there, and one from ALLOCATE to them is not: the graph does not tell that this read is not known.
- ALLOCATE, and a LOB statement, whose own table says it, stay as they are.
- `SqlPseudo::Cursor` and `Context` stay `Write`: no page of the guide has them as a target of INTO. An indicator and a character item for a ROWID stay `Write` (DFL-854, 855).
- INTO a group writes the group. For each locator in it, at any depth, there is an `Update` more, which is `implicit` (DFL-856); where the rule leaves `Write` there is none, as the group has it.
- `Update` and not `Any`, so that a remark on the group stays (DFL-879). `check` has no remark for an item of a pseudotype itself.
- The edges READS and WRITES of the statement have the locator under `from` too, and not only under `into`; an implicit one is under neither.

**HANDLE ABEND RESET.** In the program which HANDLE ABEND PROGRAM names, RESET makes the exit active again, and the next abend enters the same program with the COMMAREA as it left it (SC34-7401-00, p. 372). The graph has no edge for that. `abend-program` tells it at the RESET.

- It is told if control can come from an entry of the program to the RESET without a HANDLE ABEND with LABEL or PROGRAM on that way. After such a one the exit is that of the program itself: a LABEL has its edges (DFL-417, 419), and PROGRAM tells `abend-program` where it stands (DFL-864).
- `resets_of_outside(flow)` in `handles.rs` gives these steps and `cics::unknowns` tells them. It is a walk over the steps of the unchanged flow: from the entries and the declarative sections, which are entered at a statement that fails, along `next`; from `Perform` to the start of its first procedure; from `End(p)` along `next` and to what follows each `Perform` whose last procedure is p. It does not go on from a HANDLE ABEND with LABEL or PROGRAM. The words of a command are those of `command`.
- A declarative section is an entry, as what ran before it is not known: a HANDLE ABEND with LABEL in the main part does not count for a RESET there, one before it in the section does (DFL-891, 892).
- With a PUSH HANDLE or POP HANDLE anywhere in the program, each RESET which is reached is told: which exit comes back is not followed (DFL-863).
- The run and the edges stay as they are.

**What `check` and `lint` say otherwise**: DFL-866 to 879. False remarks which go: DAT003 for the item of INVOKE ... AS and what shares its storage, also through a CALL; CAL002 for a program which the item no longer names; DAT001 for SQLN and DAT003 for the fields of an SQLDA without a colon. New ones: DAT002 instead of DAT003 where the item is used before; CAL001; "DA is not defined" for an SQLDA without a colon. No program runs otherwise, compiled or in Java: the lowering does not ask for these accesses, and what `run` refuses it refuses with the same words.

### An item which the count moves (DFL-993 to 1011, 1028 to 1031, 1035 to 1041)

With `T OCCURS 2 TO 5 DEPENDING ON N` and TAIL behind it, `MOVE 2 TO N` puts TAIL where T(3) and T(4) were. TAIL then shows what was written to them, and T(3) later shows what was written to TAIL.

**An item moves** if `placing` (`counts.rs`) names a table for it and `moves_what_follows` holds: IBM, ODOSLIDE, GnuCOBOL with the rules of IBM, and each dialect whose rules do not tell it. With NOODOSLIDE none does. `cobaltite_semantics::moved(model)` gives, for each program and each item which moves, its **counts** (the items of DEPENDING ON of these tables, with their program) and its **room**, the bytes which it can be in: from the lowest place to the end which the layout gives, which is that of the greatest counts.

- The lowest place is the offset of the first of these tables and its least number of occurrences, if that table is in no other one; else the offset of the outermost table around it.
- An item in a table has the room of the whole outermost table, as `shared::range` has it.
- An item which does not move has its bytes as its room; the exact bytes if literals tell them.

**A change of the count lies between two nodes** x, a write, and y, a write or a read, if one can come after x and before y. It is asked **for the counts of the two items alone**: those by which one of them moves. A count of a table behind both changes nothing (DFL-1029); nor does one of another record of the file.

`Changes` in `moved.rs`, beside `data.rs`, has for each count two sets of nodes, found by one walk backwards and one forwards from the nodes which change it: `before`, from where one is reached, and `after`, what is reached from one. `between(x, y, counts)` holds if for one of the counts x is in `before` and y in `after`. It can be true where a write in the middle has ended the first one: then that does not come to y, and nothing is added.

**The node which changes the count itself** is in `before` or `after` for an item which the same statement uses, by the order of the two:

| The statement | The write of an item | The read of an item |
| --- | --- | --- |
| MOVE, SET, INITIALIZE and arithmetic: the receivers one after the other as they are written (p. 298) | the item stands before the count: in `before`, as `MOVE 4 TO TAIL N`. Behind it: in `after`, as `MOVE 4 TO N TAIL` | in `after` only for a receiver which is read as well and stands behind the count: `ADD 1 TO N TAIL`. A sender is read first: `MOVE TAIL TO N Y` |
| each other one: CALL, READ INTO, UNSTRING, STRING, ACCEPT, SQL, SORT | in both: the pages do not give the order in each case, or the place is found before | not in `after`: what is passed or sent is found before the statement changes anything |

A node in a loop is in both sets by the walk, whatever this table says.

**These nodes change a count:**

| Node | Why |
| --- | --- |
| each `Def` whose item shares storage with the count, sure or not, by its own name or by that of an item of the linkage section which stands for it (`through`) | MOVE, ACCEPT, READ of a record which has it, CALL which passes it by reference, SQL, a group with it |
| a statement which gives the record of the count another address (`addresses.renewed`) | the count is another one |
| each CALL, if the count is in storage which another program can name (`shared.has`) and the table is not | the called program changes it by its own name |
| the way from the end of a call to its next start, unless the count is in WORKING-STORAGE and in no shared storage | the caller has another count |

**Two things change in `data.rs`:**

1. *What a write ends.* A write by the name of an item which moves does not end one before it, if `between` holds for the two. It ends the others as before. `Bits::ended` gives ranges of bits; those of such a write are filtered as in the loop over `addresses.renewed`. A write by the name of an item which does not move, as the record or a group with the table and all that follows, ends what is in it as before: it covers each place (DFL-1002).
2. *What a read sees.* A write reaches a read if `share_storage` holds, as before, or if one of the two items moves, their rooms meet, and `between` holds. `of_read` already looks at the writes without known bytes; for these reads it looks at all bits of the storage.

An item which moves has no known bytes: `shared::range` gives none where `layout.moves` is set. `moved` and `layout.moves` have to agree, and an item which only one of the two names is an internal error in the tests.

**`shared.rs` does the same for GLOBAL and EXTERNAL storage without the order**: `between` is true for any two nodes, a node with itself too, if anything in the file changes one of the counts of the two items, or if such a count is EXTERNAL. So `ends` leaves such writes out, and the last loop, `shares`, adds the pairs whose rooms meet. A count of another table is not asked there either. That gives an edge too much where the change comes at another time, as for `MOVE TAIL TO N Y`, and none too little (DFL-1041).

**What it costs.** For each count two walks over the nodes, kept as bits. A write of an item which moves looks at the writes of that item and those in it, not at all of the storage. A read looks at the writes whose rooms meet: the bits of a storage are looked at only if one of its counts changes. DFL-1031 has the limit and the program for it.

**Without a write of the count nothing changes**, whatever its VALUE is (DFL-998). A program without an item which moves does not come here.

Ruled out: to follow each count by its value, which few programs tell; and to let a write of the count write all that follows, as then the graph names the wrong statement as the source.

`check` and `lint` do not know of it: they say that T is never used though TAIL shows it (`defect`: DFL-1011).

### Reports (DFL-075, 747 to 758)

What GENERATE and TERMINATE do with the items of the REPORT SECTION is only in the model of a graph (`report_groups.rs`). The uses are `implicit`, of all groups which the statement can present: whether a control breaks or a page is full is not known.

| Statement | Reads |
| --- | --- |
| GENERATE of a DETAIL | the controls; the addends of SUM without UPON and with UPON for this DETAIL; what the entries of the report, page and control headings, the page footing, the control footings but FINAL, and this DETAIL name |
| GENERATE of the report | the same without the entries of a DETAIL (HRLHLHRWRI11, rule 11d). SUM with UPON counts for the only DETAIL, "as though a GENERATE data-name statement were being executed" |
| TERMINATE | what the entries of the page heading and of all footings name; no addend |

- During TERMINATE a control in the SOURCE of a control footing or the report footing has the value which the last GENERATE saved (HRLHLHRWRI11): no read there (DFL-750).
- INITIATE has no use but those of the counters.
- USE BEFORE REPORTING is performed inside the statement, before the lines of its group: `use-reporting`, not followed (DFL-753, 754).

### Options of CICS (DFL-048 to 062, 101, 710 to 714)

- `cics_options.tsv` has for each command of the CICS TS 5.3 reference what its options do with their arguments, with the pages. The command is the longest one whose words are there. An option which that one does not have is looked up in the shorter ones; a command without its second word, as READQ, has what all of its forms agree on.
- What other options decide is in `cics_access`: a length is only set with SET, or with MAXLENGTH and MAXFLENGTH of RECEIVE and CONVERSE; RIDFLD of WRITE is set with RBA and XRBA; ITEM of WRITEQ TS is read with REWRITE.
- `run` and `check` have the same uses here.
- INQUIRE of the system programming interface reads the name after its second word, sets it with NEXT, and sets the rest. SYSID, POOLNAME, EXIT and ENTRYNAME, and the options of SET, stay `any`.

## Refusals

None: a program that cannot be analysed has `analysed: false` and the reason in the manifest. A base layer of another format is refused (`apps/cobaltite-cli/src/analyze.rs`).

## Known limits

Not yet, with the rows (`defect`) which show each:

- ACCEPT of a group without MODE IS BLOCK is one write and one read of the whole group, which is ours: only the elementary items whose names are not FILLER are accepted (HRLHLHPDF801, format 5; DFL-912). So `REACHES` can have too much there, for a FILLER.
- ACCEPT WITH UPDATE of `T(1)` or `X(1:2)` reads all of the item in `REACHES`, not only that part (DFL-930).
- An item of CONTROL which has SECURE at run time: the ACCEPT has the read all the same.
- Whether a program is called again by a program of another file, or while it, or a program of the file which it calls, calls one: told as `next-call` where it matters (DFL-379, 385, 399, 401, 485 to 488).
- Between programs: USE GLOBAL, told as `use-global` (DFL-289); EXTERNAL storage between source files, told as `external` (DFL-357, 386, 387); a program that is passed a GLOBAL item and uses it by its own name, told as `alias` (DFL-402).
- Between classes: inherited data, properties and items which are not private are told as `external` (DFL-503 to 505, 512, 513); an item of the object passed to a method which also uses it by its name as `alias` (DFL-507, 508).
- Data by WITH DATA of a class that is not found: told as `inherited-data` (DFL-514, 515).
- The member after `::` is not looked up in the class of the object: a name that is no item of the object itself is taken as a property which can have statements (DFL-516, 517, 519), so `REACHES` can have too much there, not too little.
- An item STATIC of a class of another file, `TYPE C::N`, is told as `member` (DFL-568), and so is one which a class inherits, by the name of that class (DFL-575).
- A sum counter of a report is no item, so what it takes from its addends and where it is shown is not in the graph. USE BEFORE REPORTING is told as `use-reporting`.
- A new count moves what is behind the table: the edges come from what was written to these bytes, and none from the write of the count to the item. Rooms and not places are compared, so an edge can be there which no values of the count give. For GLOBAL and EXTERNAL storage the order of the statements is not looked at.
- USE FOR DEBUGGING: not yet. What its section reads and sets reaches nothing, and the statements which perform it do not tell it.
- WRITE FILE and REWRITE FILE of GnuCOBOL do not name the record: told as `form`.
- About 260 places of names in the grammar have no answer yet, and neither has a name in text which the grammar skips: told as `form` ([reads.md](reads.md#each-place-of-a-name-in-the-grammar)).
- For IBM a group which gets a value, has its count in it and is followed by an item has the length by the count (SC27-8713-03, p. 206): the graph has the greatest length there too, so the read of the count lacks (`depending-on` of `known.tsv`, EXEC DLI).
- FREE of a locator or SQL-ROWID is `any`: no edge ends there. DESCRIBE TABLE and PROCEDURE, and CALL ... USING DESCRIPTOR are not in the grammar.
- Options of CICS which are not in the reference: those of SET and some of INQUIRE stay `any`.
- A paragraph performed from two places gives what is written before the second PERFORM to what follows the first: one edge too much (DFL-068).
