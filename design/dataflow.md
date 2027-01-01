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
| `crates/cobaltite-semantics/src/initialize.rs`, `counts.rs` | What INITIALIZE sets, by category; the reads of the items of DEPENDING ON; `moved`, `lowest_place` | `uses.rs`, `moved_use.rs`, graph |
| `moved_use.rs`, in `crates/cobaltite-semantics/src` | The bytes and rooms of the items a count moves, the count changes and covering writes of one program; the relation which `check` and `lint` ask | `uses.rs` (`Judge::remarks`) |
| `crates/cobaltite-semantics/src/return_code.rs`, `registers.rs`, `areas.rs`, `report_groups.rs`, `index_items.rs` | What only the graph has: an item for RETURN-CODE and one for each other special register, with their uses; what statements do with CD areas, the items of reports, sections with parameters, and the ORACA, contexts and descriptors of Pro\*COBOL; an item for each index-name. They are added to the model before the graph is made | graph |
| `crates/cobaltite-graph/src/control.rs` | `Cfg`: the flow between statements only, basic blocks, `FLOWS_TO`, `PERFORMS` | graph |
| `crates/cobaltite-graph/src/returns.rs` | `Frames`: what the execution of each performed range reaches, and where it comes back to | graph |
| `crates/cobaltite-graph/src/data.rs` | `USES`, `OVERLAPS`, `REACHES` with `Definitions`, `READS`, `WRITES` of SQL and of files | graph |
| `crates/cobaltite-graph/src/pieces.rs` | The bytes of each write and read, and where the writes are cut | graph |
| `moved.rs`, beside `data.rs` | Which items a count moves and where they can be; which nodes change a count; what a node does, in its order | graph |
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
- The item of DEPENDING ON is an implicit read where the group is used (`counts.rs`; HRLHLHPDF40F; DFL-064, 204, 603 to 606, 618, 619, 625, JOD-035), also for its length. `NOODOSLIDE` counts a group with something behind the table as always of the greatest length; the graph has the read there too, as the same page has the other rule beside it, so there can be one too much and none too little (`defect`: DFL-954). `check` does not look at these implicit reads in its own uses (`Judge::own` skips implicit uses); the moved relation below reads implicit writes as steps which change a count (a READ's `may_set`, an ACCEPT's implicit write), not these added reads (DFL-1093).
- The subscript ALL stands for the occurrences of the table at its place, so the item of that table is read, and of no other one (`all_of` in `counts.rs`; HRLHLHPDF791; IBM SC27-8713-03, p. 503; DFL-933 to 938): `PE(ALL 2)` reads the count of the outer table, `PE(1 ALL)` does not. It goes by the subscript and not by the function, whose rules `run` has. In JSON GENERATE and PARSE of Micro Focus a table without its last subscript is the same (DFL-939). An element which has a table itself reads the count of that one, for its length (DFL-940).
- An item behind a table with DEPENDING ON is where the count puts it, with ODOSLIDE and for IBM (`placing` in `counts.rs`; HRLHLHPDF40F; IBM SC27-8713-03, p. 206), so each use of it but for its length reads the count, implicitly: a write, an address which is given, and what a clause names, too (DFL-941, 942, 944, 947, 949). So does an element of a table whose elements have such a table, for the distance between them (DFL-945, 946). It is asked where `layout` says that items move (`moves_what_follows`), so not with NOODOSLIDE (DFL-943), and also for GnuCOBOL with the rules of IBM (DFL-948). Where the rules do not tell it (Fujitsu, Hitachi, RM/COBOL, the standard of 1985, GnuCOBOL without `-std`) the read is there too. That is ours: what is not known must not lose an edge (DFL-953). A redefinition is counted from the item which it redefines (DFL-950 to 952). Below level 01 that item cannot have such a table (HRLHLHPDF40K; IBM SC27-8713-03, p. 226), but `check` does not say so.
- **A new count moves what is behind the table, so the bytes of one name are those of another one before it** (DFL-993 to 1011, 1028 to 1031, 1035 to 1049, 1055 to 1063, 1068 to 1079; Enterprise COBOL 6.4 Language Reference SC27-8713-03, p. 206; HRLHLHPDF40F: "The data these items contain can be lost"). See [An item which the count moves](#an-item-which-the-count-moves-dfl-993-to-1011-1028-to-1031-1035-to-1049-1055-to-1063-1068-to-1079).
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
- **A CONSTANT item is refused where the answer of `access` changes it** (`forbidden.rs`, `gives_value`: `Write`, `Update`, `ReadWrite`; reads and lengths do not, and an open place gives `Any`). So DFL-1053 and DFL-1080 change the refusals: new ones for `SET LENGTH OF` on a DYNAMIC LENGTH item, `ACCEPT ... ON EXCEPTION`, `ACCEPT ... CURSOR` and the new write arms; lost ones for `ACCEPT A FROM B`, `ENTER "f" OF B`, `JSON PARSE ... SUPPRESS X`, and ON EXCEPTION of START and INVOKE when a phrase before it made it a write. For `JSON PARSE ... SUPPRESS X` the write of the group G does not count X, which the page excludes from assignment, so `forbidden.rs` `changed` skips an item named in SUPPRESS of that statement; neither X nor G is refused for X.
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

### An item which the count moves (DFL-993 to 1011, 1028 to 1031, 1035 to 1049, 1055 to 1063, 1068 to 1079)

With `T OCCURS 2 TO 5 DEPENDING ON N` and TAIL behind it, `MOVE 2 TO N` puts TAIL where T(3) and T(4) were. TAIL then shows what was written to them, and T(3) later shows what was written to TAIL.

**An item moves** if `placing` (`counts.rs`) names a table for it and `moves_what_follows` holds: IBM, ODOSLIDE, GnuCOBOL with the rules of IBM, and each dialect whose rules do not tell it. With NOODOSLIDE none does. `cobaltite_semantics::moved(model)` gives, for each program and each item which moves, its **counts** (the items of DEPENDING ON of these tables, with their program) and its **room**, the bytes which it can be in: from the lowest place to the end which the layout gives, which is that of the greatest counts.

- The lowest place is computed recursively from the record down: an item's least place is the least place of its group plus the least totals of the items before it in that group; a table's least total is its own least number of occurrences times the least size of its element, and so on for the tables in it (`least_total` and `least_offsets` in `counts.rs`). A redefinition starts at the least place of the item it redefines; if it is longer, what follows starts at the greater end, the maximum over the redefinition chain, as the layout gives (DFL-1075, DFL-1077). Where an item is SYNCHRONIZED (`synchronized` or `synchronized_itself`), it and what follows in its group have no least place; an item before it, and a group containing it, keep their computed least place, and the room of the group is ANYWHERE only when the group's own layout is assumed, bit or unknown. Where an item's own layout is assumed (`layout.assumed`, any assumed rule or UDT066), bit (`USAGE BIT`, `layout.bits`) or not known, its room stays ANYWHERE; an item in a table takes the room of its outermost table, so a `USAGE BIT` table inside a clean outer table gets the outer table's room. Where the item's least place is `None`, its room stays ANYWHERE, so a write before the table still reaches an item behind it (DFL-1076).
- An item in a table has the room of the whole outermost table, from its least place to its highest end; one occurrence with literal subscripts has that from its lowest to its highest place.
- An item which does not move has its bytes as its room; the exact bytes if literals tell them.
- **`placing` decides, and not `layout.moves`.** The layout marks what is behind a table, but not the elements of a table which have a table in them, whose distance depends on the count (DFL-1006). Each item which `layout.moves` marks has to be in `moved`; a test asks this for all programs. The other way round it does not hold.
- **Level 66 moves as the first item which it renames**, and its room goes from the lowest place of that to the highest end of the last one. `RENAMES A THRU T` does not move, as A does not (DFL-1059). The reads of the count which `add_counts` gives a name of level 66 stay, as they are for its length too.

**For each write the data flow keeps whether a count has changed since.** A write has one bit as before, "it is there", and for each count of its storage which the program changes one more, "it is there, and this count has changed since". So a write in two ways which meet is kept apart by what happened on each. The two questions about a pair of items ask **for the counts by which one of the two moves**, and no other (DFL-1029):

- *no such count has changed since*: both are where they were. If both move by the same counts, or neither moves, all is as without this section, by the bytes which the layout and literals tell. **If only one of them moves, or they move by other counts, its room counts and not the bytes of the layout**, which are those of the greatest counts: `C(2 1)` and a redefinition of the record (DFL-1069). That holds also where no count ever changes;
- *one has changed*: the bytes of one can be those of the other if their rooms meet.

**What a later write has taken the place of is not seen.** Without this the write of a table would stay beside each later write of the item behind it:

- *By its own name*: each write has one bit more, "it can still be seen by its own name". A sure write of the same item, or of one around it, which does not end it since a count has changed, takes the bit away; a change of a count by which the first one moves gives it back. A read of that item, or of one in it, asks for it (DFL-1068).
- *By another name*: for each item R which is read and each count there is a mark "on every way R was surely written whole, and this count has not changed since". A sure write of R or of one around it sets it for all counts, a change of a count takes that of the count away, and where ways meet both need it. If the marks of all counts by which E or R moves are there, R does not see E by its room (DFL-1059). As a mark holds only if it does on every way, the solver begins with all marks at a node which no way has reached yet, and with none at an entry of the program and at a node without a way to it (DFL-1060).

What a node does to the bits, in this order for each of its steps:

| Step | Bits |
| --- | --- |
| the count c changes | each write which is there gets the bit of c, and can be seen by its own name again if c moves it; the marks of c go |
| a write W | It ends each earlier write E which it surely covers, unless a count by which W moves has changed since E: of E only the bits stay which say so; "there" stays if one of them does. Of the ones which stay, those of the same item lose "by its own name". Then W is there, without a bit of a count, and the marks of what it covers are set. What W wrote in an earlier round is an earlier write as any other (DFL-1061) |
| a read R | It sees E if E is there and `share_storage` holds, with the bytes as above; and if a count by which E or R moves has changed since E and the rooms meet, whether they share storage by their names or not. Neither, if a later write has taken the place |

**What a write surely covers:** the same item, and what is in it, of the same occurrence. A group which moves and has a table in it which an item outside of it counts covers what is before that table alone (DFL-1068). A group whose length depends on a count outside of it covers only its least length, as before (`counted_from_outside`); with the count in it, all of it (DFL-1002). An item which does not move, as a redefinition of the record, covers another one only if it has the whole room of that; and one which moves covers nothing by its bytes alone, though literals tell them, so `Bits::ended` does not ask them there (DFL-1072).

**This is nearly what each way on its own gives.** The bits lose no way. They can add one where ways meet: a mark is there only if all ways have it, and with several counts a write can keep a bit which only another way has. Nothing which a run shows is lost.

**The nodes which change a count:**

| Node | Why |
| --- | --- |
| each `Def` whose item shares storage with the count, sure or not, by its own name or by that of an item of the linkage section which stands for it (`through`) | MOVE, ACCEPT, READ of a record which has it, CALL which passes it by reference, SQL, a group with it |
| each statement which gives the record of the count another address, **known or not** | the count is another one. `addresses.renewed` leaves out an address which is not known; `addresses.given_at` is new and has all of them (DFL-1003, 1062) |
| each CALL, if the count is in storage which another program can name (`shared.has`) and the table is not | the called program changes it by its own name |
| the way from the end of a call to its next start, unless the count is in WORKING-STORAGE or in a file of the program, is no shared storage, and `Again::is_kept` keeps it | the caller has another count; that of an INITIAL program has its VALUE again (DFL-1009, 1058) |

**The order of the steps in one node.** One statement can write, change a count and read. What each of its names does is sorted by its place:

| What | When |
| --- | --- |
| *Read first*, before anything changes: what is sent and evaluated once, with its own subscripts. MOVE without CORRESPONDING: the sender. Arithmetic: each operand which is no receiver. SET: the value behind TO, UP BY or DOWN BY, **of its own group** (RM/COBOL has several, one after the other; DFL-1057). CALL and INVOKE: the arguments. WRITE, REWRITE and RELEASE: the item of FROM. XML and JSON GENERATE: the item of FROM. EXEC SQL, CICS and DLI: what they take | the first step (DFL-1030, 1040, 1049) |
| *In the order of the source*: the receivers of MOVE without CORRESPONDING, of arithmetic without it, of SET, and those of INITIALIZE. **Each with its subscripts and reference modifiers, which are read right before it** ("evaluated immediately before the data is moved"), and with the read of its old value if it has one | one after the other: `MOVE 4 TO TAIL N` writes TAIL, then N changes; `MOVE 4 TO N TAIL` the other way; `MOVE 2 TO N Y(TAIL)` reads TAIL after the change (DFL-1008, 1028, 1035, 1055) |
| **Everything else**, of these statements and of all others | no order is known: a read sees what is there before the statement, and all of it with the counts changed; what the statement itself writes it sees only by the room and not by the name, as a statement has no edge to itself today (DFL-1044); a write is there with and without the change, and ends no earlier one which the change could have moved |

The exemption is one of the operand, and not of the statement: ADVANCING TAIL LINES of WRITE FROM is of the last line (DFL-1056), and so is the item after REPLACING BY of INITIALIZE (DFL-1046). What is of the last line gives an edge too much and none too little. These are there for a reason:

| Statement | What it reads after its change | Row |
| --- | --- | --- |
| SEARCH ... VARYING N | the conditions of WHEN, in each round. They are at the node of the SEARCH, and no way leads round | DFL-1042 |
| MOVE, ADD and SUBTRACT CORRESPONDING | the sender of a later pair; "as if each pair were referenced in a separate statement". The count and the item are not named, so the order of the names tells nothing | DFL-1043, 1047 |
| INSPECT TALLYING N ... REPLACING | the item, for the second part | DFL-1044 |
| PERFORM VARYING N ... AFTER J FROM TAIL | FROM and BY of what is after AFTER, at the node of the statement. UNTIL and what a round adds have nodes of their own | DFL-1045 |
| INITIALIZE ... REPLACING NUMERIC BY TAIL | the value for each receiver in turn | DFL-1046 |
| STRING and UNSTRING with N as POINTER, COUNT, TALLYING or a target | what comes behind it in the statement | DFL-1048 |
| ACCEPT of several items, READ and RETURN INTO, SORT, EXAMINE and all others | not looked at one by one | |

SEARCH ALL sets only an index, which is no count.

**In `data.rs`** `events` gives for each node its steps in this order, beside `Def` and `Read`. The bits of a storage with a count which changes are planes of one length: the pieces of `Bits` once for "there", once for "by its own name", and once for each such count. The marks are a set of their own for each node, a bit for each item of the storage which is read and each count; where ways meet they are intersected. A change of the count is `plane[c] |= there` over the range of the storage. A write's marks are computed for every read of the storage: `sets_marks` asks `covers` for each read, with no span prefilter, because a redefinition is a sibling whose span in the tree is disjoint although its bytes share storage. The solver takes the same pieces of all planes of a storage in one portion, so `MOST_WORDS` counts them together. All other storages stay as they are, with `gen` and `kill`.

**`shared.rs` has GLOBAL and EXTERNAL storage without the order.** Its effects of a program say which writes are left and which are kept, and cannot say that a count changes on the way. **The whole table of the nodes counts here too**: a count which any node of the file changes, an address which is not known (DFL-1071), a call of a program which has the count as its own shared storage, and the way to the next call, so each count in the LINKAGE SECTION and that of an INITIAL program (DFL-1070). Such a count, and one which is EXTERNAL, counts as changed since each write, before each read: a write of an item which it moves ends nothing, and the pairs whose rooms meet are there. Nothing is hidden by a later write. A count which nothing changes, or which moves neither of the two, is not asked. That gives an edge too much, as for `MOVE TAIL TO N Y`, and none too little (DFL-1041).

**What it costs.** A storage has one plane more, and one for each count which changes in it, one or two in most programs; nothing is kept for each change. 6,000 pieces, 3,000 nodes and one count are 7 MB, the marks of 300 items 0.1 MB. A change of the count is one pass over the words of a plane. A read looks at the writes whose rooms meet. DFL-1031 has the program.

**The bound of DFL-1031 is our own aim, not a manual fact: at most 2.5 times the time without moving counts and at most 500 MB of peak memory for 300 items with up to three counts, including GLOBAL, and at most 1.5 times for 3,000 items.** The ratio depends on machine load; the bounds leave margin above the measured values. Measured in release on a 32-core machine with `cobaltite analyze` and `graph.ndjson` uncompressed (`/usr/bin/time -v`), for 3,000 statements and 30 changes: 300 items behind one table take 1.15, 1.05, 1.29 and 1.70 times at one, three, GLOBAL one and GLOBAL three counts, peak 377 MB; 3,000 items take 1.18, 1.24 and 1.11 times. The test `cost_of_items_which_a_count_moves` asserts this bound; it is ignored by default and run by name in release (`cargo test --release -p cobaltite-cli --test graph_cases -- --ignored --nocapture cost_of_items_which_a_count_moves`). With a room which began at the start of the first table for every item behind it, 300 items gave 1,078,530 `DEFINES_INTO` edges, 362 MB and 7.33 s; the room of the item itself, as above, gives 4,449 `REACHES` and 14.9 MB.

**Without a change of the count no edge comes by a room**, whatever its VALUE is (DFL-998), but for an item which moves beside one which does not (DFL-1069). A program without an item which moves does not come here.

Ruled out: two sets of nodes for each count, before and behind a change of it, or for each single change. They ask whether some way leads from one write over a change to the next, and not whether the first write is still there on that way: in a loop which changes the count, writes twice and reads, the second write would not end the first (DFL-1060). To follow each count by its value, which few programs tell; and to let a write of the count write all that follows, as then the graph names the wrong statement as the source.

`check` and `lint` use the same item relation for a record whose item a count moves: see [What check and lint say about an item a count moves](#what-check-and-lint-say-about-an-item-a-count-moves-dfl-1011-dfl-1081-to-1100-and-dfl-1121-to-1134). They add no `Use` to `Program::uses`.

### What check and lint say about an item a count moves (DFL-1011, DFL-1081 to 1100 and DFL-1121 to 1134)

**For a write of one item and a read of another item of the same record which share no storage by name, the write is a source of the read when a count by which one of them moves changes on a way from the write to the read, the rooms of the two meet, and no sure covering write ends the first write on that way.** The pages say the bytes are those of the other item (SC27-8713-03 p. 206; HRLHLHPDF40F for ODOSLIDE); DAT001, DAT002 and DAT003 are ours. So a write of T(3) makes T used when a read of TAIL can show it (DAT001 withheld), and T(3) is a source of TAIL (DAT003 withheld); the other direction (`MOVE "bb" TO TAIL`, `DISPLAY T(3)` after the count changes) is the same rule. `check` and `lint` take the same remarks (`cobaltite-lint` reads `p.issues`); `run`, compiled programs, Java, the graph and the message words do not change (P13).

**Where it lives.** One new module, `moved_use.rs` in `crates/cobaltite-semantics/src`, answers the question; `Judge` asks it and no other place does.

- `MovedUses<'a>` is built for one program by `MovedUses::new(p, id, moved, &is_own, ways)`: `p` the program, `id` its `ProgramId`, `moved` the entry of `cobaltite_semantics::moved(model)` for it (`HashMap<ItemId, Moved>`), `is_own` the Judge predicate, `ways` the `Ways { returns, leaves }` of the flow of the Judge (`Judge::returns` and `Judge::leaves`, as `following` asks for them). It gives `sources_of(item) -> &[&'a Use]` (own write uses of other items whose bytes reach an own read of `item`) and `used_by_read(item) -> bool` (an own write of `item` reaches an own read of another item). When `moved` is empty, or no count of an `is_own` moved item changes, both give no source and false (P2).
- `uses.rs`: `Judge` gets `moved: &'a HashMap<ItemId, Moved>`. `analyze` computes `let moved = counts::moved(model);` once after `counts::add_counts` and passes `&moved[id]` to `Judge::new`; no `Use` is added to `Program::uses` (P5). `Judge::facts(item, reach, moved: Option<&MovedUses>)` appends `moved.sources_of(item)` to `sources`; `all_written`, `passed`, `gets`, `has_value`, `sharing`, `overlap`, `bytes_used` and `effect` stay as they are (P6). `remarks` builds `MovedUses` only when `moved` is not empty and passes it to `facts`.
- In `remarks`, an item with `f.all_written` (P7): `let used = moved.as_ref().is_some_and(|m| m.used_by_read(item));` and the `say` calls of the DAT001 branch (both the `sets.next()` arm and the `is_returned` loop) run only when `!used`. The existing `if passed.is_empty() { unused.push(item); continue; }` stays unconditional, so a used item is still pushed to `unused` and a descendant such as A in DFL-1095 keeps the parent suppression it has today; after that `if used { continue; }` ends the item without a DAT001, a `Pending` or any later remark. An item whose `sources` became non-empty through `moved.sources_of(item)` skips the DAT003 branch; `order` then runs over the source steps as for any other source, so a read which cannot follow them gets DAT002 as today (DFL-1094). The tests of `uses.rs` which call `Judge::new` (`later_answers_as_the_walks_of_after` and `remarks_and_effects_as_with_walks`, lines 3116 and 3148; `remarks_by_walks` at line 3194) compute `let moved = counts::moved(&m);` and pass `&moved[id]`; `remarks_by_walks` stays as it is, as its sources have no variable table.

**Which items take part.** Only items for which `is_own` holds (WORKING-STORAGE or LOCAL-STORAGE, layout known, no EXTERNAL or incomplete item, GLOBAL only if all files complete); items of a FILE or LINKAGE record and GLOBAL items with incomplete files stay as today (DFL-1069, 1072, 1097; P10). `Judge::remarks` visits only `is_own` items; `MovedUses` applies the same predicate to both sides of a pair. A valid partner which is not `is_own` is dropped by it: row DFL-1097 has `MOVE "x" TO T(3)`, a count change, `IF P = NULL` and `P REDEFINES PW USAGE POINTER`, PW the own item after the table whose place moves; with the predicate P's read is dropped and T keeps DAT001, without it P's read would pair with T and drop it (control `isown`). A record whose moved items are all not `is_own` is not visited at all (`records` takes only `is_own` items), so a `USAGE POINTER` alone behind the table leaves every remark as today. A write use is an own, non-implicit use in this program (`u.program == id`, `u.step` some) with access `Write`, `Update` or `ReadWrite`; a read use is one with access `Read`, `Update` or `ReadWrite`. `Access::Any` (passed by reference) is left to the existing `passed` logic and is not in this relation (row DFL-1099). A use with `Update` is both a write and a read. The relation is asked only for two items of the same record root (`first_there(p, p.record_of(item))`) which share no storage by name (`!share_storage(p, w.item, r.item)`); when they do, the existing `sharing` relation already answers (P6; no row changes by it, so it is no separate red control). Items of level 66 share by name (`overlap` is true for them), so they are in no pair (matrix: none).

**Counts and the steps which change them.** For each `count = (owner, item)` of a moved item for which `is_own` holds, take those with `owner == id`. A count owned by another program (a GLOBAL or EXTERNAL item declared in an outer program, even where this program writes it directly, as `MOVE 2 TO N` in the inner program of DFL-1099) is not followed: `Moved::counts` names its `ItemId` in the owner's program and the relation works within one program. This is S2, not handled, and the remarks stay as today (P10; rows DFL-1099 and DFL-1128). Its change steps are the steps of uses in `p.uses` with `u.program == id`, `u.step` some and access `Write`, `Update` or `ReadWrite`, whose item shares storage with the count (`share_storage`) and whose bytes meet the count's bytes: `named(p, u)` and `range(p, count_item)`, where either is `None` means they may meet. Implicit uses take part here (a READ's `may_set` writes and an ACCEPT's implicit write change the count; DFL-1003, row DFL-1093), and a `may_keep` write counts as a possible change, as in the graph (row DFL-1093; P3). A count item need not be `is_own`: one in the LINKAGE SECTION or EXTERNAL is still a count (row DFL-1097; matrix). A count with no change step is not a changed count. Counts that change only by CALL passing the count by reference (`Access::Any`), by another program on GLOBAL or EXTERNAL storage (DFL-1099, DFL-1128), by SET ADDRESS renewal or by a new call of an INITIAL program are not changed in S1 (P3: S2; row DFL-1099).

**Bytes and rooms.** The helpers copy the graph's semantics and live in `moved_use.rs` (P12; `cobaltite-graph` cannot be called from semantics):

- `part(p, u) -> Option<(u64, u64)>`: the first byte and the one after the last which literals tell: one literal positive subscript per table around the item, from the outermost to the innermost (the count of subscripts equals the tables around the item; a subscript beyond `layout.occurrences` gives `None`, row DFL-1133), added to the item's layout offset by `(k - 1) * table.layout.size` per table with checked arithmetic; a reference modifier only on a group without PICTURE, or on a DISPLAY item of category alphabetic or alphanumeric (`Category`), with literal expressions (`graph/src/shared.rs:187`; rows DFL-1092, DFL-1130 and DFL-1134).
- `range(p, item)`: the layout bytes `(offset, offset + total())` of the item's outermost table or itself, only where its layout is not `moves`, not `assumed` and has no `bits` (`graph/src/shared.rs:422`).
- `named(p, u) -> Option<(u64, u64)>` (the alias `Bytes`): `exact` is `part(p, u)` unless the use is implicit and not the read of what an ACCEPT shows before anything is typed (`is_of_old_contents`; a READ's `may_set` write and an ACCEPT's write can cover more than the name tells), or it is in a CICS statement (a command of CICS can write more than the item, as its LENGTH says); the bytes are `exact.or_else(|| range(p, item))`, kept only where `from < to` (`graph/src/pieces.rs:21`).
- `element(p, item, at) -> Option<(u64, u64)>`: for a moved item with exact bytes, as in `graph/src/moved.rs:193`: the tables around the item from outermost to innermost; if `tables.is_empty()` or `at.1 - at.0 > layout.size`, return `None`; recover the subscripts from `at.0 - layout.offset` by each table's `size.max(1)`; return `lowest_place(p, item, &subscripts).map(|low| (low, at.1))`. `lowest_place` is already public in `counts.rs`.
- `meet((a, b), (c, d))`: `a < d && c < b`.

For a use u its **spot** (`Spot`) has: `at = named(p, u)`; `room`: when the item is in `moved`, `element(p, item, at)` intersected with `m.room` (max of starts, min of ends), or `m.room` when `element` gives `None`; otherwise `at.unwrap_or(ANYWHERE)` (a moved item, whether its count changes or not, keeps its room and is not `ANYWHERE`). `changed` is the mask of the counts of `m.counts` with `owner == id` (a bit is 0 when the count is not a changed count of the record). So a moved item like TAIL which nothing changes keeps its room: in a record `R: N, T ODO N, TAIL, M, T2 ODO M, TAIL2` with `MOVE "aa" TO TAIL; MOVE 4 TO M; DISPLAY TAIL2` and N unchanged, `TAIL2`'s room starts after TAIL's end when `T` is `OCCURS 2 TO 4`, so no pair is made and the true remarks stay (matrix). The pair condition and the covering exemption use `changed`; `room` is used in `meet` only. A write to T(3) has bytes `(3, 4)` by its literal subscript, TAIL has its room from `moved` (least place to greatest end), and a write of T(N) with a non-literal subscript has `range(T)`.

**The condition for a pair (write W, read R).** W and R are uses as above, same root, `!share_storage(w.item, r.item)`, `w.changed | r.changed != 0`, and `meet(w.room, r.room)`. Then a walk from `w.step` to `r.step` in the flow of `p` (`following(flow, returns, leaves, false, step)`: a PERFORM enters the first procedure of its range, an End goes to its `next` and to what follows each PERFORM ending there, Round and Statement go to `next`; no edge to a next call, that is S2) carries a mask of the changed counts of this record (one bit each; at most 64 in one record, with more the relation is not applied to that record and the remarks stay as today; DFL-1132):

1. At the start, `w.step` has the mask with the count changes of that statement applied (a count changed in the statement of the write counts as changed after it). No read is tested at the start and no covering write at `w.step` is asked (a statement's own writes do not end W). The successors of `w.step` are queued.
2. Entering a step t (also a return to `w.step` through a loop, where a whole MOVE writes the item anew and so ends the old value): first each covering write U at t is asked; if `covers(U, W)` and `U.changed & mask == 0` (before t's changes), the walk ends (W is no longer there). Then the count changes of t set their bits. Then, if `t == r.step` and **`w.step != r.step`** (the single guard against a pair inside one statement) and the mask has a bit of W's or R's changed counts, the pair holds.
3. The successors of t are visited with the new mask; states `(step, mask)` are kept in a set, so loops terminate. A pair can have several walks; one that holds is enough.

Dropping the one guard `w.step != r.step` turns row DFL-1096 red: the loop writes T(3) and reads TAIL in one MOVE step, the Round changes N, and on the return to `w.step` the trigger sees the changed mask and makes the pair; with the guard the pair is refused (control line; model DFL-1096).

**Whether a write U surely covers W** (`covers` in `moved_use.rs`; the design above, "What a write surely covers", and `covers` in `graph/src/moved.rs`; P4):

- U is an own non-implicit use with access `Write` in this program, whose statement is a MOVE without CORRESPONDING (`moveStatement` without a `corresponding` child; row DFL-1131, where the count N2 changed before the CORRESPONDING MOVE moves TAIL and not W: without this guard the matching write of W which the CORRESPONDING MOVE gives itself would be a covering write and end W's earlier write, so no pair would be made and the remarks would stay, W DAT001 and TAIL DAT003; control line), and `whole(p, U)` holds (no table around U's item and no reference modifier on the name; `graph/src/data.rs:725`). `is_in` is `U.item == W.item` or U.item is an ancestor of W.item by parents (not through REDEFINES). A level 66 item shares storage by name with each item of its record, so it is in no pair, and no rule of its own is needed for it (matrix none).
- `by_moved = moved.contains_key(U.item)`. Not moved: `covers = is_in`. Moved: `is_before = moved[U.item].counted.iter().all(|&t| spans[W.item].1 <= spans[t].0)` where `spans(p)` is the graph's walk of the records (`graph/src/data.rs:750`); `covers = is_in && is_before`. So `MOVE X TO G` over T(3) ends T(3)'s write (DFL-1090), and TG, which moves behind T and has T2 counted from outside, covers B before T2 and not T2(3) (DFL-1091; that row has `MOVE "z" TO T2(3)`, `MOVE 1 TO M`, `MOVE "ab" TO TG`, `MOVE 3 TO M`, `DISPLAY TAIL`: with `is_before` T2's write survives and no remark is said, without it DAT001 T2 stays red). A MOVE to an element or a part (`MOVE "3" TO T(3)`, `MOVE "x" TO T(3)(1:1)`) is not `whole` and does not cover.
- If any changed count of U (`U.changed`, the mask in `Spot`) has its bit in the mask, U does not end W (`Planes::end`: a write does not end what a count by which it moves may have moved away; row DFL-1123); otherwise U ends all of the above coverage.
- **Covering writes are only a whole MOVE in S1 (a narrowing of the graph's `covers`).** A sure write by INITIALIZE, SET, arithmetic without SIZE ERROR, PERFORM VARYING or SEARCH ALL is not a covering write here; nor is a MOVE whose exact bytes cover W's room without containing W's item, as a MOVE to a REDEFINES sibling or a reference-modified part (`sets && at contains` in `graph/src/moved.rs:240` is dropped; D2's literal byte kills). The graph has both (`graph/src/moved.rs:240`, `always_stores` in `graph/src/data.rs:706`), so check can withhold a remark the graph would not have (an edge too much) but never keeps a false remark (matrix: none for each kind and for the REDEFINES/part byte cover). INITIALIZE of a group with a variable table is a group of runs in the graph (`initialized_runs`), not one write; it is left to S2.

The rows (P1, P4, P8, P11): DFL-1121 (MF ODOSLIDE, the DFL-993 program; the reverse direction is DFL-1084/995 with IBM), 1081 (MF NOODOSLIDE), 1082 (GC), 1083 (ISO:1985), 1084 (reverse, DFL-995), 1085 (two items behind, DFL-1000), 1086 (PERFORM VARYING, DFL-1001), 1087 (nested table, DFL-1006), 1088 (literal T(1)), 1089 (no count change), 1090 (covering group write, DFL-1002), 1091 (moved group's counted table behind, DFL-1068), 1092 (two records: G1 qualified reference-modified T1 OF G1 (1) (1:1) bytes (1,2) disjoint from TAIL1's room: remarks stay, tests part reading the qualified subscript and refmod; G2 T2(3) bytes (3,4) meet TAIL2's room and the only count change is ACCEPT N2, which may keep but counts as a possible change: T2 and TAIL2 lose their remarks), 1093 (READ of a file record whose count it changes: implicit and may_keep count change), 1094 (DAT002), 1095 (group write used through a read behind the table, with descendant A and `unused`), 1096 (same-statement write and read in a loop: the single guard w.step != r.step refuses the pair on return; dropping it turns this row red), 1097 (FILE and LINKAGE items excluded; non-is_own POINTER partner P redefining the own item PW after the table; count in LINKAGE and EXTERNAL), 1098 (reverse order `SUBTRACT 2 FROM TAIL N`, known limit), 1099 (nested program: GLOBAL count owned by the outer program, u.program != id, CALL by reference; S2), 1100 (same-statement change before read, `SUBTRACT 2 FROM N TAIL`, DFL-1008). The variants at the edge of a condition are rows DFL-1122 to 1134: 1122 (a group read by name: no pair, sharing answers), 1123 (a moved item written again: a covering write whose count changed has its bit set in the mask, so it does not end the earlier write), 1124 (an ACCEPT of the group is not a covering write), 1125 (a part of the group is not whole), 1126 (a write beside the bytes of the count changes no count), 1127 (a MOVE of all of the item in a loop ends its own write on return to w.step), 1128 (a count owned by the outer program is not followed: S2, the remarks stay), 1129 (the first element: the room of an element comes from its literals, not of every element), 1130 (a part of a group with a table has only its own bytes), 1131 (MOVE CORRESPONDING of an item which the count moves: not a covering write; another count N2, changed before the CORRESPONDING MOVE, moves TAIL and not W, so the pair holds), 1132 (a record with more than 64 changed counts: the relation is not applied, the remarks stay), 1133 (a literal signed subscript T(+7) beyond the occurrences: no bytes of a part, the room is the whole table's, the pair holds), 1134 (a reference modification of a numeric DISPLAY item: no bytes of a part, the bytes are those of the whole item, the pair holds). DFL-1011 changes from `defect` to `ok` and names both DAT001 for T and DAT003 for TAIL.

**Known limits (S2, not done here; none refuses a program).**

- Count changes by CALL (by-reference or INOUT argument, `Access::Any`), by another program on GLOBAL or EXTERNAL storage, by SET ADDRESS or a new call of an INITIAL program; and a count owned by another program than the table (`count.owner != id`, P10). The remarks stay as today, false ones included: in DFL-1099 the inner program writes the outer GLOBAL N directly (`MOVE 2 TO N`) and the DAT001 for T2 and DAT003 for TAIL2 remain; this is S2, not handled (rows DFL-1099 and DFL-1128).
- The order inside one statement is not looked at: all uses of a statement are at one step. A count changed in the statement of the write counts after it; a count changed in the statement of the read counts before it; a covering write in the same statement as W does not end W; a write and read in the same statement make no pair (DFL-1096). So `SUBTRACT 2 FROM N TAIL` gives the edge which the graph has (DFL-1100), and `SUBTRACT 2 FROM TAIL N` withholds DAT001 T where the graph has no edge (DFL-1098); it never keeps a false remark (an edge too much).
- The marks of the graph ("a sure write of the read item after the last change of a count hides an earlier write by its room") are not applied: check can withhold a remark where the graph has no edge; it never keeps a false remark (matrix none).
- A use with `Access::Any` is not in the relation; a level 66 item is in no pair, as it shares storage by name with its record; a record with more than 64 changed counts is left as today (DFL-1132); covering writes are only a whole MOVE containing W (above; a REDEFINES/part byte cover and INITIALIZE/SET/arithmetic/PERFORM VARYING/SEARCH ALL are not covering writes in S1, matrix none).

**The guide (`docs/using/unused-values.md`, en, zh and ja).** Add one row to "Who is affected" (same three columns) and one section at the end of the page; the program block is identical in the three languages. For the DFL-1095 program with a descendant write, the remark for the descendant is suppressed the same way by `unused`, so the row's "Now: nothing" stays true.

- English row (the table's three columns):

| Statement | Older versions | Now |
| --- | --- | --- |
| A table with `OCCURS DEPENDING ON` whose count changes between a write of one item and a read of another in the same record, as in [the example below](#remarks-which-are-gone-an-item-in-a-record-a-count-moves) | `DAT001` for the item written and `DAT003` for the item read, although a run shows the bytes of one in the other | nothing: a count which changes on a way between a write and a read can put the bytes of one where the other is (SC27-8713-03, p. 206; HRLHLHPDF40F) |
- Chinese and Japanese row: the same statement, older versions and now, with the same page IDs, in the words of those pages (`docs/zh/using/unused-values.md`, `docs/ja/using/unused-values.md`); a half-width space between CJK and Latin, digits or code.
- English heading: `## Remarks which are gone: an item in a record a count moves`; Chinese: `## 减少的提示：记录中计数移动的项`; Japanese: `## 減る指摘：レコードで件数が項目を動かすとき`. The row's link goes to this heading.
- The program (exactly this text in the three pages):

```cobol
       identification division.
       program-id. moves.
       data division.
       working-storage section.
       01 n    pic 9 value 3.
       01 g.
          05 t    pic x occurs 2 to 5 depending on n.
          05 tail pic xx.
       procedure division.
       main-paragraph.
           move 4 to n
           move "3" to t(3)
           move 2 to n
           display tail
           stop run.
```

- The table under it (English; the same messages and the backticked command in zh and ja):

| Item | `cobaltite check --dialect IBM` | Older versions |
| --- | --- | --- |
| `t` | nothing | `T is given a value, but it is never used` |
| `tail` | nothing | `TAIL is used, but never given a value` |

- The paragraph after the table: with `n` 4 the write of `t(3)` is in byte 3, and after `move 2 to n` `tail` shows bytes 3 and 4; a count which changes on a way between a write and a read can put the bytes of one where the other is (SC27-8713-03 p. 206; HRLHLHPDF40F for ODOSLIDE). Give the same conclusion in zh and ja.
- `docs/using/lint.md` and the words of the remarks do not change; the rules DAT001 and DAT003 stay (P13).

**The tests.**

- `apps/cobaltite-cli/tests/check_for.rs::unused_values_as_the_guide_tells` (around line 707): `programs[0].len()` becomes 7; the `of` array becomes `[(&str, &[&str]); 7]` with `("--dialect IBM", &[])` as its seventh entry (the new section is the seventh block after the filter, which keeps the five program-ids `pays`, `asks`, `enters`, `sends`, `gives`); the filter does not name `moves`. `programs[0].len()` is asserted at line 641; the `of` array is at lines 648-649. The test's filter at line 658 keeps only lines containing `[DAT001]` or `[DAT003]` (not `[DAT002]`), and line 659 asserts found lines against the expected array; lines 653-654 assert that each page contains the backticked command string `cobaltite check {options}` (`cobaltite check --dialect IBM`) and the table row `| `{e}` |` for each expected message, so the section's table header in en, zh and ja must carry that backticked command. (P9)
- `apps/cobaltite-cli/tests/check_for.rs::counts_of_tables_in_check_and_lint_p206_hrlhlhpdf40f` (around line 818) keeps its six existing runs (3 dialect/directive settings: IBM, MF with ODOSLIDE, MF default, times 2 statements: MOVE TAIL after a count change, and DISPLAY TAIL then `FUNCTION SUM(E(ALL))`), and is extended to run each program of DFL-1081 to 1100 and 1121 to 1134 and of the extended rows DFL-993, 994, 995, 1000, 1001, 1006, 1007, 1011 with `check` and `lint` (free format, the dialect and options of the row), comparing the lines that end in `[DAT001]`, `[DAT002]` or `[DAT003]` with the row: nothing, or the messages the row gives (remark in `check`, warning in `lint`; the test compares the item word and the rule code of each such line, not the message text, and requires exit status 0 from `check`, and from `lint` 0, or 1 where the row has remarks, with no `error:`, `panicked` or `Could not parse` in the output). The expected remarks are what the rows say, not today's output.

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
- **Within one statement which changes a count** the order is known only for the receivers of MOVE, SET, INITIALIZE and arithmetic, and for what is sent once. For each other operand, and with CORRESPONDING, there can be an edge too much. The guide says so.
- A new count moves what is behind the table: the edges come from what was written to these bytes, and none from the write of the count to the item. Rooms and not places are compared, so an edge can be there which no values of the count give. For GLOBAL and EXTERNAL storage the order of the statements is not looked at, so there a write of the table stays beside a later one of the item behind it. Where ways meet, and with several counts in one record, there can be an edge which no single way gives.
- WRITE FILE and REWRITE FILE of GnuCOBOL do not name the record: told as `form`.
- About 165 places of names in the statements have no answer, as none has today, and neither has a name in text which the grammar skips: told as `form` ([reads.md](reads.md#each-place-of-a-name-in-the-grammar)).
- USE FOR DEBUGGING: not yet. What its section reads and sets reaches nothing, and the statements which perform it do not tell it.
- For IBM a group which gets a value, has its count in it and is followed by an item has the length by the count (SC27-8713-03, p. 206): the graph has the greatest length there too, so the read of the count lacks (`depending-on` of `known.tsv`, EXEC DLI).
- FREE of a locator or SQL-ROWID is `any`: no edge ends there. DESCRIBE TABLE and PROCEDURE, and CALL ... USING DESCRIPTOR are not in the grammar.
- Options of CICS which are not in the reference: those of SET and some of INQUIRE stay `any`.
- A paragraph performed from two places gives what is written before the second PERFORM to what follows the first: one edge too much (DFL-068).
