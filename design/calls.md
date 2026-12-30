# CALL, parameters and the end of the run

Cases: [cases/calls.tsv](cases/calls.tsv). What a user sees: [docs/execution/semantic-rules.md](../docs/execution/semantic-rules.md).

## Purpose and limits

`CALL`, `CANCEL`, `ENTRY`, `GOBACK` and `EXIT PROGRAM`, the header of the procedure division, `RETURN-CODE`, the state of a program between calls, and which program a name stands for. The table is for Micro Focus; a few rows are for IBM and GnuCOBOL. `INVOKE` passes its arguments in the same way, but its cases are not in this table. Calls of CICS, IMS and MQ come in before the lookup of a program and have areas of their own. The operand of `GIVING` after `GOBACK`, `EXIT PROGRAM` and `STOP RUN` is in [giving.md](giving.md), the item after `RETURNING` in the data flow in [returning-item-flow.md](returning-item-flow.md).

The programs are in `apps/cobaltite-cli/tests/call_cases.txt`: the case `calls-012` there is the row CALLS-012. A case which is a known defect in one of the three ways has `wrong` for it.

## Parts

| Part | Where | Used by |
| --- | --- | --- |
| Which programs, parameters and arguments a source has, and what a program does with each parameter | `crates/cobaltite-semantics/src/calls.rs`, `uses.rs` | check, lint, graph |
| Call prototypes | `crates/cobaltite-semantics/src/prototypes.rs` | check, and the lowering |
| Lowering of the header and of `CALL` | `crates/cobaltite-ir/src/calls.rs`, `lower.rs`, `entries.rs`, `conventions.rs` | run, compiled programs, Java |
| What a parameter gets and what comes back (`passed`, `check_returning`, `not_of_type`) | `crates/cobaltite-ir/src/calls.rs` | run and compiled programs; Java for the texts |
| Which program or entry point a name finds | `crates/cobaltite-runtime/src/programs.rs` | run, compiled programs, Java |
| The call | `crates/cobaltite-interp/src/lib.rs`; `crates/cobaltite-llvm/src/emit.rs` with `crates/cobaltite-native/src/programs.rs`; `crates/cobaltite-java/src/calls.rs`, `sharing.rs`, `missing.rs`, `recursion.rs` | run (`call`, `leave`, `cancel`); compiled programs (`call_program`, `call_found_to`); Java (`call_one`: what is given, the call, what comes back; `moves_of_given`: the MOVE to RETURN-CODE) |
| Which arguments something else can see during the call (`find_held`), and which of these have to be a `Cobol.Area` | `crates/cobaltite-java/src/sharing.rs` | Java |
| The end of the run | `cobaltite-interp` and `cobaltite-native`; `crates/cobaltite-java/src/procedures.rs` (`main` of a translated program, `StopRun`), `Cobol.java` (`Cobol.ends`) | run; compiled programs; Java |

Java finds programs while it translates, with the same function (`programs_named`). The semantics has the scope of a name again for its summaries (`Linker::find`).

## Data and states

- An `Argument` has a place, how it is passed (`Passing`: by reference, by value, omitted) and whether the place is a copy. `BY CONTENT` is a copy passed by reference.
- `ADDRESS OF` a record of the linkage section is passed as its pointer, which the called program can change; of any other item it is a copy.
- `OMITTED` after `BY VALUE` is `Passing::Omitted` with a place that has 0. Only the header of the called program tells which it is: `omitted_value` makes it a value for a parameter `BY VALUE`, and else it is a null address. The omitted-argument condition is true in both cases (`Frame::omitted_values`).
- An address of a program stands for a program, a name which a `CALL` looks up (an entry point, or a program that is only described) or a program which was missing at `SET` (`Callable`).
- A program has its parameters by number (`Program::parameters`). `Area::Parameter(n)` is the storage of the argument, so nothing is copied back in run and compiled programs. The item of `RETURNING` of the header is one more parameter after them.
- A parameter which is a level 01 or 77 of the WORKING-STORAGE or FILE SECTION (`CopiedParameter`) has two storages: `Area::Parameter(n)`, which has no name, and the item. The entry block of the program copies the bytes, so an entry point does not, and nothing goes back. Not in the WORKING-STORAGE of an INITIAL program, whose first values overwrite it (HRLHLHDPF602). In Java the `CALL` sets the field of the item; it is never shared, and a recursive call does not give it back.
- A program is not loaded, loaded, or active. `CANCEL` and the end of an INITIAL program make it not loaded; the next call starts from the first values. A recursive program which is active gets an activation with its own LOCAL-STORAGE.
- The name of a program or an entry point is that of its literal in the same way: PROGRAM-ID `z"SUB"` and ENTRY `z"E1"` are SUB and E1. `name_with_prefix` of `cobaltite-semantics` gives it to `Program::name`, the graph, the index and the prototypes, and that of `crates/cobaltite-ir/src/entries.rs` to the run. Where the analysis does not know the characters (digits beyond ASCII, or with CHARSET"EBCDIC"), its name stays the literal as it is written, and a CALL of it is unknown. A control character in the name, or no character, is refused (HRLHLHPDFX02, HRLHLHPDF902; Enterprise COBOL 6.4 Language Reference, p. 102; for GnuCOBOL measured with cobc 3.2).
- The name in a literal of a CALL is without the spaces and nulls around it, so `z"SUB"` is SUB and `c"SUB\n"` is not. `name_in` of `crates/cobaltite-semantics/src/calls.rs` tells the graph and `check` the same name as the run takes (`called_name` of `cobaltite-rules`), or that it is not known.
- RETURN-CODE of Micro Focus is an item of each program, also of a contained one. It is zero when the program is first entered (HRLHLHCLANU020), which calls `JSON-CODE` and `JSON-STATUS` implicitly GLOBAL, but not RETURN-CODE. So what a contained program sets reaches its container only by the end of the CALL, and GIVING keeps it away (CALLS-012, CALLS-955 to CALLS-971). For IBM it is implicitly GLOBAL in the outermost program (Enterprise COBOL 6.4 Language Reference, p. 24), and GnuCOBOL shares it too (cobc 3.2, measured): CALLS-972 to CALLS-974.
- An EXTERNAL record is made by the program which is first loaded with it: `External::first` is the byte of its DEFAULTBYTE for Micro Focus, 0 for the other dialects, and `External::nulls` the places of its object references, which are null (CALLS-648, 649, 653 to 656). For Micro Focus it is as long as the longest record which redefines it, so each program needs one of that length (HRLHLHPDF409; CALLS-659, 660); the others allow none which is longer (CALLS-661 to 663). Where the programs of a run have another DEFAULTBYTE, that of the first one counts (CALLS-658).
- **An EXTERNAL record is found by its external name**: the literal of AS or BY as it is written, or its own name in capitals (`External::external_name`). For Micro Focus the letters count (`run.external-record-names`, HRLHLHCLANU005; DAT-750 to DAT-773), for IBM, X3.23-1985 and GnuCOBOL not. `externals::is_same_record` answers it for run, compiled programs and the items of an EXTERNAL file, and `externals::key` gives Java one name for all programs which have the record; `calls::external_name` of cobaltite-semantics is for the refusal of two such names in a program and for the graph (DFL-900 to DFL-902). Before Net Express 3.0 and Server Express 1.0 no page tells of the letters: the same rule is ours there. Files have a rule of their own, as their literal with small letters is refused. A rule file without the rule is refused only at a record with a literal (`SELDOM_NEEDED`). Two programs with different rules in one run: each pair of their records is asked by both rules, and only a pair with two answers is refused, before anything runs and alike in run, compiled programs and Java (`externals::refused_records`; DAT-771 to DAT-773). The items of an EXTERNAL file, as the one with its name, are the same by the same function (DAT-762, DAT-763).
- The system area has the size of an address (4 or 8 bytes). It takes what a program gives back: `GIVING` of `GOBACK` and `EXIT PROGRAM`, or else `RETURN-CODE`; it is described in [giving.md](giving.md).
- In Java a program is an object with fields. An argument is copied into a field and back, unless both are known to be one storage: then they share a `Cobol.Area`. They are when two names of the storage can be used during the call and one of them changes it. `sharing.rs` follows the storage of each argument through all `CALL` and `INVOKE` of the run until nothing is added: the same item twice, records in SAME RECORD AREA, GLOBAL and EXTERNAL items, data of an object, and WORKING-STORAGE of a program which is called again. READ of an EXTERNAL file fills the record which the programs share, also in a program which does not name it (CALLS-438).

## Steps

1. The arguments are passed, then the program runs from its start or its ENTRY.
2. When it comes back, the item after GIVING gets the system area. Without GIVING, RETURN-CODE of the caller gets it as a MOVE. In Java the parameters which are copies are stored back before that, so that an argument which also is after GIVING, or RETURN-CODE as an argument, has what was given back. A parameter which only EXEC SQL sets comes back too (`changed_in`, `Sql::each_changed`).
3. In Java an argument with a subscript which the call can change (`can_move`) is found before the call, and its subscript kept in a local variable (`held_place`), as the parameter is the occurrence of the time of the CALL.
   What can be executed during a CALL is found in one place, `executed.rs`: what is called and invoked, and the GLOBAL declaratives of the programs around, each a piece of its own with what it performs and calls (CALLS-448 to 451). `can_move`, `tells_register`, what decides on sharing, the rules of a run and `Running` all use it.
   `Running` has what can be called or cancelled while it is running. By CALL alone that is refused before the run (`World::reached`); through a declarative, a method or the class library it is only known then, so Java counts these programs (`Cobol.enters`) and ends the run with the words of the interpreter (CALLS-464, 465, 470 to 472, 499 to 501). All which starts a program counts it: a CALL, `enter` for an entryCallback, `main` (CALLS-503) and the test runner (CALLS-504). A RECURSIVE one gets a frame of its own (CALLS-467, 502).
   The item after RETURNING or GIVING is looked at before the program runs too, where the header has `RETURNING` for Micro Focus (`returning_storage`): it is the storage of the item of the header (HRLHLHDPF602).
   - In `run` and compiled programs finding the parameter does it (`place_returning`). Java copies or shares, and `check_returned_is_there` of `pointers.rs` asks `Cobol.behind` whether all of the item, or its part, is in the storage at the address of its record.
   - It comes once the program is found, so `ON EXCEPTION` is executed as without it (CALLS-1454). It holds for a CALL by a literal, a name in an item and a pointer, for a method, and for a program which never uses the item (CALLS-1445 to 1453, 1459 to 1463, 1465 to 1468). Of an item with a part only the part has to be there (CALLS-1464).
   - It comes after the arguments (CALLS-1466, 1474), but for a part which starts in an item, or whose length is in one: that is found before them, with the storage which it needs (`held_subscripts` in `run`, `held_returning` in Java; CALLS-1473). Java also reads the subscripts of the item before the arguments, `run` after them: where a subscript and an argument are both wrong, Java can name the subscript, and `run` the argument.
   - An item which RENAMES others (level 66) has no area of its own in Java: it is counted from the start of its record (CALLS-1469 to 1472, 1477). Java refuses it, as before, where the program called names its item, and, unless SSRANGE keeps the part within the item (CALLS-1477), where a part of it starts in an item (`CALL with LR`).
   - A parameter or item of the header which the program never names has no field in Java, so nothing is shared with it (`find_shared` in `sharing.rs`; CALLS-1473, 1475, 1476), but the storage of the item after RETURNING is looked at all the same. Not yet: a parameter which has OCCURS UNBOUNDED itself gets an area in any case (`areas.rs`), so javac refuses the class (CALLS-1478); and an argument after USING which is beyond the storage at its address, for a parameter never named, is not looked at (CALLS-1479).
   - Not where the item gets its value by a MOVE after the end of the program: no `RETURNING` in the header (CALLS-1456), IBM (CALLS-1457), GnuCOBOL (CALLS-1458).
   - An item outside the LINKAGE SECTION always has storage. One in a parameter without a new address is in the argument, which Java compares with the header; the first program without its parameter ends before the CALL (`missing.rs`). A routine of the run-time system looks at its item itself (`check_storage_of`). A function of the user gives its value to a temporary.
4. The end of the first program or STOP RUN in any program ends the run: files are closed, and the system gets the exit status.

A name is looked for in the program which has the `CALL`, then in each program around it from the inside out, where only COMMON programs count, and only recursive ones of those which are that program or have it in them, then among the separate programs (HRLHLHPDF804, HRLHLHCLANU008). For GnuCOBOL a contained program is found inside itself in any case (`finding-programs`).

A program with AS has the literal as its only name (`outside_name`; HRLHLHPDFX02, CALLS-750 to 752, 795). A contained program has AS only for GnuCOBOL (CALLS-287). A name which AS gives to one program and which is that of another one is refused before the run where a literal has it (CALLS-289, 390, 391, 774); one which several programs or entry points have without AS ends the run at the statement (CALLS-761 to 767).

A CALL does this in order: the copies of `BY CONTENT` and `BY VALUE` are made, the name is looked up (the programs of the run, then entry points of programs called before, then what is no COBOL program; `ON EXCEPTION` is executed if there is none), each argument is compared with the header, and a program which is active and not recursive ends the run.

## Pointers in Java

What a pointer has is not followed. A record which is where a pointer says can be each storage whose address some program takes, and each other such record (`by_pointer` in `sharing.rs`). An argument which can be so is shared where the called program, or one which that calls, uses such a record and one of the two is changed (CALLS-475 to 481, 485 to 496, 498); the subscript of an argument is kept from before the CALL (CALLS-479, CALLS-488). An argument with an address which no pointer reaches there is shared without need, which changes no result (CALLS-493).

The names are not taken as names of one storage inside the called program, as that would refuse programs whose pointers never say so. DIVIDE only takes another order (CALLS-497). MOVE and STRING do this (`can_touch`):

1. MOVE takes the sender once, before the first item, where an item before the last can change it (`sent.rs`; CALLS-560 to 567, 580 to 585, 610 to 612). For GnuCOBOL a plain item is read again for each target, in all three ways, and its length found again where an OCCURS DEPENDING ON tells it (`Operand::is_read_again` of cobaltite-ir; CALLS-603 to 605, 616, 617). One with a subscript or reference modification is taken once (CALLS-606, 618).
2. MOVE of Micro Focus asks when the program runs whether the item starts within the sender (HRCDRHCDIR8G; CALLS-568 to 579, 613, 614). An item before that one can have changed what is moved then (CALLS-608).
3. STRING puts one item after the other into the target, and sets the pointer at the end (`string_by_items`; CALLS-586 to 594). Its subscripts and functions are those of the beginning.
4. A MOVE which clears the target of a STRING, or the counter of INSPECT, stays (CALLS-595, 596).
5. A zoned number which a pointer can reach keeps its characters (CALLS-597).
6. Whether a zoned number of GnuCOBOL shares bytes with the item is asked when the program runs (`Cobol.shareBytes`, CALLS-609).

IBM calls the result unpredictable where a sender and an item share storage, and Micro Focus undefined. That is the point URR061, asked when the program runs, also for storage at an address (CALLS-580 to 596), and for one item given twice after USING (CALLS-651) or after USING and RETURNING (CALLS-840).

A pointer can also be in a table, EXTERNAL, redefined, of ALLOCATE or from `SQLADR` (CALLS-511 to 514, 516). SET ADDRESS OF and ADDRESS OF a GLOBAL record in a contained program are refused (CALLS-483, CALLS-484), and so is passing it to a parameter whose address is used (CALLS-507).

## Parameters named twice, and parameters which redefine

HRLHLHDPF602 lets a name stand twice in `USING` of the header, and lets a parameter have `REDEFINES`. It does not tell which argument counts where a name, or one storage, has two. HRLHLHPDF307 lets only what is in `USING`, and what is below it, be referenced: the form in the header does not allow every use of the item.

| Form | Micro Focus | IBM | GnuCOBOL |
| --- | --- | --- | --- |
| A name twice, two different arguments | the point UCA066, by default refused at the CALL; `unguaranteed`: the last argument (CALLS-073, CALLS-900) | the last value passed, p. 261 (CALLS-923) | refused before the run (CALLS-930) |
| `USING A B`, B redefines A, two different arguments | the point UCA067, by default refused at the CALL; `unguaranteed`: each name has its own (CALLS-072, CALLS-934) | each name has its own, p. 261 (CALLS-952) | refused before the run (CALLS-953) |
| `USING R1 R2`, two records of one FD, or of files with SAME RECORD AREA | the point UCA067 (CALLS-1040, CALLS-1044); `unguaranteed`: they stay one storage, which has the last argument (CALLS-1046) | refused before the run: a parameter has to be in the LINKAGE SECTION, p. 260 (CALLS-1146) | the same, as by cobc 3.2 (CALLS-1147) |
| Only B is a parameter | a program which uses A is refused, HRLHLHPDF307 (CALLS-936); one which does not runs (CALLS-937) | the same, p. 264 (CALLS-938) | refused before the run (CALLS-953) |

- **The point is at the CALL, not at the header.** The program is valid, and only a CALL with two storages for the name leaves something open. One argument, the same argument twice, or two which begin at the same byte are no doubt. `check` does not warn at the header yet (CALLS-933).
- A copy (`BY CONTENT`, `BY VALUE`, a parameter in WORKING-STORAGE) is a storage of its own, so two of them are two storages, also with the same value (CALLS-908, CALLS-909, CALLS-912).
- The message is given before the called program starts, and after the arguments are compared with the header, so that a missing or wrong argument is told first.
- **Before the run where it is known.** For a CALL of a literal whose arguments are items of the program itself, literals or copies, `refused_calls` compares them. A subscript, reference modification, an item of the linkage section, a name in an item or a pointer is only known at the CALL, and is asked there (CALLS-907, CALLS-918). So is OMITTED beside a parameter of the caller, or a copy of one: that may be omitted itself (HRLHLHPDF60L), and then both are nowhere (CALLS-1047 to CALLS-1049). So a CALL known to be doubtful stops the program also where control never reaches it.
- `taken` (`crates/cobaltite-ir/src/taking.rs`) puts the arguments in the order of `Program::parameters`, where each item is once. All three ways take them from there. Java cannot compare addresses while it runs, and refuses what is not known before (`crates/cobaltite-java/src/repeated.rs`). Java refuses the level `unguaranteed` of both points. `compile` refuses it where the source shows the two storages; otherwise the compiled program ends at the CALL.
- An item which is no parameter has the storage of the item it redefines, if that is a parameter (CALLS-940). A parameter which redefines has its own. The address of the item beside such a parameter is a section of its own, below.
- Outside the LINKAGE SECTION items with the same place stay one storage: the arguments are moved into it, one after the other (CALLS-947, CALLS-1041 to CALLS-1043).

## The address of an item which a parameter redefines

`01 A`, `01 B REDEFINES A`, `USING B`, and the program sets or reads `ADDRESS OF A`. IBM and Micro Focus do the same. What the pages tell:

- REDEFINES describes "the same computer storage area" (Enterprise COBOL 6.4 Language Reference, p. 225), and `ADDRESS OF` a sending item of the LINKAGE SECTION is the address of that item (6.4, p. 443). So with one parameter which redefines A, both have one address. An older book says the same of the register itself (Enterprise COBOL 3.2 Language Reference, SC27-1408-01, September 2002, p. 11).
- Micro Focus says both as well: REDEFINES allows "the same computer storage area to be described by different data description entries" (HRLHLHPDF40K), and after SET "the area of storage referenced by identifier-1 is located at the address" (HRLHLHPDFC03). HRLHLHPDF307 says two things apart. "Except as described in the topic The SET Statement", the Linkage Section is meaningful only under a CALL with USING. And items of it "can be referenced within the Procedure Division of that program only if they are specified as operands of the USING phrase of the PROCEDURE DIVISION header or are subordinate to such operands", without an exception. That an item which SET names can be used too rests on HRLHLHPDFC03, which gives it a storage.
- An item of the LINKAGE SECTION can be referenced if it is in USING, if it is an operand of SET ADDRESS OF, ALLOCATE, or CALL or INVOKE with BY REFERENCE ADDRESS OF, or if it redefines such an item (6.4, p. 264).
- ALLOCATE gives the address as SET ADDRESS OF does (6.4, p. 313).

| Use of the address of A | Only B is a parameter | Only A is a parameter | Two or more parameters have this storage |
| --- | --- | --- | --- |
| Set: `SET ADDRESS OF A TO`, ALLOCATE A, for Micro Focus also CALL with RETURNING or GIVING ADDRESS OF A | A, B and all which redefine A move together, and can be used (CALLS-946, CALLS-1059, CALLS-1114 to CALLS-1122, CALLS-1126, CALLS-1136, CALLS-1143, CALLS-1250) | the same (CALLS-1171) | another of them is used too: the point UCA078 (CALLS-1061, CALLS-1140, CALLS-1141, CALLS-1251). None is: A is at the address (CALLS-1165, CALLS-1177, CALLS-1253, CALLS-1263) |
| Set by another program: BY REFERENCE ADDRESS OF A, an option of EXEC CICS | the same (CALLS-1135, CALLS-1137, CALLS-1160) | the same | another of them is used too: refused, not yet, with a text of its own (CALLS-1161); so is BY REFERENCE ADDRESS OF A where A is none of them, as T also gets the address which A has (CALLS-1262). None is: A is at the address (CALLS-1167). A program for CICS with such a header is refused for its names in any case |
| Only read: `SET Q TO ADDRESS OF A`, a comparison, BY VALUE or BY CONTENT ADDRESS OF A | the address of the argument of B (CALLS-1123, CALLS-1124, CALLS-1160) | the address of its argument (CALLS-1172) | another of them is used too, or A is none of them: UCA078 (CALLS-1139, CALLS-1142, CALLS-1154). Else the address of its argument (CALLS-1166, CALLS-1260) |
| Its length: `FUNCTION LENGTH(ADDRESS OF A)` | no use of the address | the same | the same (CALLS-1168, CALLS-1169) |

- **A mere read does not count as an operand of SET ADDRESS OF.** Page 264 names the statements which give an item an address. A sending `ADDRESS OF A` gives A none, so A is then refused as data, as without it (CALLS-1125, CALLS-938); so is a further item D which redefines A (CALLS-1127). For Micro Focus it is the same by HRLHLHPDF307 (CALLS-1176). The value of the register is known all the same, as it is that of B.
- Which uses give an address: `receives_address(node)` in the IR, one function for SET (the receiving side), ALLOCATE, CALL and INVOKE with BY REFERENCE ADDRESS OF, CALL with RETURNING or GIVING ADDRESS OF (HRLHLHPDF804), and `Use::new_address` of the semantics for EXEC CICS. `addressed` keeps what is set or read, as storage needs a pointer for both; the new set `given` has the first kind only. `A` as data is refused where it is placed (`lower.rs`: the two places with "does not have storage of its own, nor is it a parameter", and `place_by_items`, which JSON and XML ask for an item with NOODOSLIDE, CALLS-1273).
- The kind of the items does not matter to `run` and to compiled programs: both use the pointer of the based record and the offset and size of the item. Java has a class or accessors by kind, so the rows have an elementary item, a group, a table and another length for it.
- After `SET ADDRESS OF A TO NULL`, or for an omitted argument, a use of A or B ends the run with "B is used, but it has no address": the based record has one name, that of the parameter (CALLS-1133, CALLS-1152); Java does not name the record, as elsewhere (`three_ways/messages.tsv`).
- INVOKE of IBM has only BY VALUE (6.4, p. 363), so `BY REFERENCE ADDRESS OF A` is refused there as in each INVOKE (CALLS-1153). Micro Focus allows it (HRLHLHPDF90D); it is refused for each item, not yet, before UCA078 is asked (CALLS-1255). IBM has no RETURNING ADDRESS OF (CALLS-1254).

### One parameter with STICKY-LINKAGE

`"1"` and `"2"`, for Micro Focus. The pages are against each other for an A which the only parameter B redefines. By HRCDRHCDIR6S an item which is not after USING of the program called keeps its link, so a later CALL moves B and not A. By HRLHLHPDF40K they are one storage. One pointer for both would show another value of A after a second CALL without a word. So:

| Used in the program | What is done |
| --- | --- |
| The address of A is only read: no statement gives it one | the point UCA078, also if B is not used (CALLS-1271) |
| A statement gives A an address, B is used, and A is used too: as data, or its address is read or passed BY REFERENCE | the point UCA078 (CALLS-1267, CALLS-1271) |
| A statement gives A an address, and B is not used | no point: A has a based record of its own without a number, and keeps its link, also where its address is read or passed. So the usual test for the first CALL, `IF ADDRESS OF A = NULL`, works (CALLS-1269, CALLS-1274, CALLS-1275) |
| A statement gives A an address, A is not used otherwise, and B is used | no point: one based record with the number of B, which each CALL links again (CALLS-1270) |
| A is the parameter, and B, which redefines it, is none | no point: B has no link of its own and is where A is (CALLS-1272) |

- "Gives" is `receives_address`: SET, ALLOCATE, CALL with RETURNING or GIVING, an option of EXEC CICS, and BY REFERENCE ADDRESS OF. B is used as for UCA078 below: as data, or by its address; the order of the statements is not looked at. What belongs to no parameter counts as A does.
- At `unguaranteed` both have one based record, with the number of B: the link is that of the parameter (CALLS-1268). `BY REFERENCE ADDRESS OF A` runs then, as there is one pointer; the text of CALLS-1161 is not used here.
- It is decided in `decide_addresses`, where `settings.keeps_links` is `Some(true)`; `redefining_parameter(A)` gives none in the third line. The run time does not change: a based record without a number keeps its address already. (`Based::unlinked` is only set without STICKY-LINKAGE.)
- Two kinds of programs are refused though their result is certain, and `unguaranteed` gives it: with `"2"`, every later CALL passes nothing; and, with either, A is given an address in every CALL before A and B are used.
- Nothing changes for Micro Focus without STICKY-LINKAGE, where every CALL ends all links (CALLS-1179), and for IBM, which has no such directive.

### The point UCA078: an address beside parameters with one storage

`unspecified.calls.address-beside-redefined-parameters`, for IBM and Micro Focus. It is for programs where the readings of the pages can give different results. With one parameter it counts only for STICKY-LINKAGE, as told above. With several, all of these have to hold:

- **Two or more parameters have one storage** of the LINKAGE SECTION by REDEFINES: `USING A B`, or `USING B C` where both redefine A. For Micro Focus the names of the header and of all ENTRY statements count together (CALLS-1164); IBM's ENTRY with USING is refused before (CALLS-1018).
- **The address of a record of that storage is set or read**, by the program or one contained in it (CALLS-1174). A length of an address does not count (CALLS-1168); `LENGTH OF ADDRESS OF A` is refused for each item, whatever redefines it.
- **Where the other parameter is matters**: a record which belongs to another parameter than that record is used too, or its address. An item which is no parameter belongs to the parameter which it redefines (D redefines A, `USING A B`: D belongs to A). One which redefines none belongs to no single parameter (A, `USING B C`): a mere read of its address always counts, as it is at one argument or the other (CALLS-1139).

What "used" is: each reference in the program or one contained in it, by name, by an item in the record, a condition-name, RENAMES, OCCURS DEPENDING ON, EXEC SQL or EXEC CICS (CALLS-1178). Its name after USING of the header or ENTRY, and its length, are no use (CALLS-1165, CALLS-1170). The order of the statements and the entry points are not looked at.

**No page settles it.** For IBM the books are against each other: one register for all (3.2, p. 11), or an argument for each name (6.4, p. 261). For Micro Focus HRLHLHPDFC03 tells only the address of the item named.

- `refuse`, the default: refused before the run by run, compile and Java alike, also where the CALL passes one argument for both, which only the caller tells. The text is below.
- `unguaranteed`, with a warning: each parameter has its own argument first. A statement which gives an address gives it to all records of the storage. A read gives the address of the item's own argument; that of an item which is no parameter is the storage of the parameter it redefines, or else of the last parameter after USING which redefines it (CALLS-1155 to CALLS-1159, CALLS-1252, CALLS-1257).
- `BY REFERENCE ADDRESS OF A` and the options of EXEC CICS which set it are not of the point: under the same conditions they are refused at each level with "not supported yet: ... the called program sets one address, and each of them has its own". This text takes the place of UCA078 for that storage, so nobody is told to accept a point which does not help (CALLS-1161).
- It is decided while the program is lowered (`Lowerer::decide`), before `storage`, which needs the answer, and in place of the refusals of `addressed_beside_parameters`. UCA067 stays a point of its own, asked at the CALL (CALLS-1162).
- Java refuses the header `USING A B` at each level, as without an address.
- The readings differ in each row of the point but those of the next list: with one register B moves by `SET ADDRESS OF A`, with two it stays (CALLS-1061, CALLS-1140, CALLS-1141, CALLS-1164, CALLS-1174, CALLS-1178, CALLS-1251); with one register ADDRESS OF A is ADDRESS OF B, with two it is not (CALLS-1139, CALLS-1142, CALLS-1154).

**The text.** One for both headers with several parameters, and one for STICKY-LINKAGE, given to `decide` as the place; what the registry adds follows it in brackets:

| | Text |
| --- | --- |
| `USING A B` | `not supported: the address of A, as the parameters A and B have one storage by REDEFINES: no page tells where each of them is then` (CALLS-1140) |
| `USING B C`, both redefine A | `not supported: the address of A, as the parameters B and C have one storage by REDEFINES: no page tells where each of them is then` (CALLS-1061, CALLS-1139) |
| One parameter with STICKY-LINKAGE | `not supported: the address of A, as the parameter B has the same storage by REDEFINES and STICKY-LINKAGE keeps the link of A apart from that of B: no page tells where each of them is then` (CALLS-1267) |
| `what` of the registry | `where the records are which have one storage by REDEFINES, when the address of one is set or read, and several of them are parameters or STICKY-LINKAGE keeps the link of one` |
| `searched` of the registry | `docs/evidence/micro-focus.md#mf-parameter-which-redefines: one register for all (Enterprise COBOL 3.2 Language Reference, p. 11) or an argument for each name (Enterprise COBOL 6.4 Language Reference, p. 261); HRLHLHPDFC03 tells only the address of the item named; with STICKY-LINKAGE, a link for each item (HRCDRHCDIR6S) or one storage (HRLHLHPDF40K)` |
| `value` and `why` of `unguaranteed` | `own-until-set`; `each parameter has its own argument until a statement gives an address, which all records of the storage then have; with STICKY-LINKAGE their link is that of the parameter` |

- The item is the first one in the order of the descriptions whose address counts, also for a further item D. The parameters are those of that storage in the order of `Program::parameters`; three are written `A, B and C`.
- It points at the description of that item in the program which has it, also if only a contained program uses the address: one place for a rule which looks at the whole program.
- The refusal comes once for each storage, in the order of the descriptions (CALLS-1266). The texts of CALLS-1161 and CALLS-1262 are given at the same place, also once for each storage, and name the first such statement.
- The warning at `unguaranteed` is that of the registry, `UCA078 unspecified.calls.address-beside-redefined-parameters, unknown: <what>: own-until-set is used, which no manual guarantees (<why>)`. It comes once for the program, as `decide` keeps one notice for each code.

**Which records share a `Based`, and how an address reaches all.** `storage` (`lower.rs`) makes them:

| Case | Based records | A statement which gives an address |
| --- | --- | --- |
| One parameter has the storage | one, with all records of the storage and the number of the parameter; with STICKY-LINKAGE, where A is given an address and B is not used, A has one of its own without a number (CALLS-1269, CALLS-1274) | sets its pointer |
| Several, and the point does not count | a parameter is based if the address of it, or of what belongs to it, is used; else it stays `Area::Parameter`. What belongs to it shares its place. A which belongs to none has a based record of its own without a number, with what redefines it and is no parameter (CALLS-1177, CALLS-1253, CALLS-1264) | sets the pointer of the item named |
| Several, and UCA078 is accepted | each parameter of the storage is based, also if its own address is not used (CALLS-1156). A which belongs to none is in that of the last parameter after USING which redefines it (CALLS-1159, CALLS-1258) | sets the pointers of all parameters of the storage |

- The answer of the point is kept for each storage by the record which the others redefine. `storage` meets A before the parameters which redefine it: as with one parameter, `redefining_parameter(A)` then gives the last parameter, and the based record is made at A with its name and number. The others get one of their own.
- `register_of` gives one pointer. `registers_of` beside it gives all, the one of the item named first, for the three places which set an address here: `set_pointers`, the record of `allocate`, and `returning_phrase`. `passed_register` (BY REFERENCE) and FREE, which takes no ADDRESS OF for IBM and Micro Focus, keep `register_of`. For an item of an outer program it asks the lowerer which owns the item, and takes each pointer with `seen(pointer, up)`, so a SET in a contained program sets all pointers of the outer one (CALLS-1265).
- SET and ALLOCATE have a list, `to` of `Operation::Point` and `Operation::Allocate`: all pointers go into it. The address is found once, before any is set.
- `Returning::Item` has one place. The pointer of the item named gets what comes back, and a `Point` of the others to `Address::In` of that pointer is the first operation of the block `then` of `End::Call`, where `call` already puts the check of an object which came back: before NOT ON EXCEPTION, and not if the program could not be called (CALLS-1252). `Returning` stays as it is.
- A CALL of the program sets each pointer by the number of its parameter, as before; so each has its own argument again (CALLS-1155, CALLS-1257).

**Refused though the result is certain.** The rule looks at the whole program, not at the order of its statements nor at its callers. The guide names these kinds, with `unguaranteed` as the way out, which gives the certain result; not for `BY REFERENCE ADDRESS OF A` and the options of EXEC CICS, which stay refused (CALLS-1161, CALLS-1262):

- `USING B C`, both redefine A, and the address of A is read after a SET of it (CALLS-1258);
- another parameter is used only before the SET (CALLS-1259);
- one parameter is in the header and the other in an ENTRY, and each is used only after its own CALL, for Micro Focus (CALLS-1256, CALLS-1257). To take one out of `USING` does not help there;
- every CALL passes one argument for both, and the address is only read (CALLS-1142, CALLS-1154, CALLS-1155).

**Programs which run without these rules and stop with them.** The guide names each, with what to do:

- `USING A B`, B redefines A, or `USING B C`, both redefine A, for IBM and Micro Focus: UCA078, where the address of A is set (SET, ALLOCATE, CALL with RETURNING or GIVING) or read, and another of the parameters is used; and `USING B C` where the address of A is only read, also if neither B nor C is used (CALLS-1139). Accept the point, or take one of them out of `USING`. At `unguaranteed` a program which passes one argument for both gives the same result.
- The same with `BY REFERENCE ADDRESS OF A` or an option of EXEC CICS which sets it (CALLS-1161), and `BY REFERENCE ADDRESS OF A` for `USING B C`, also if neither B nor C is used (CALLS-1262): refused at each level. Accepting the point does not help; take one of them out of `USING`.
- `USING B` where the address of A is only read and A is used as data in a statement which the run does not reach: refused (CALLS-1125, CALLS-1176). Use B. Where the run reaches it, it ends there without these rules.

**With STICKY-LINKAGE `"1"` and `"2"`, for Micro Focus.** `USING B`, B redefines A, and the address of A is set or read. The paragraph of the guide on STICKY-LINKAGE says this in place of "such an item follows its parameter":

- A is given an address, B is used, and A is used too: as data, or its address is read, also by the test for NULL, or passed BY REFERENCE; or the address of A is only read: such a program runs without these rules and stops now, UCA078 (CALLS-1267, CALLS-1271). Accept the point: both then have the link of the parameter, so a second CALL moves A too. Or, where A is given an address, use only one of the two names.
- Of these, the result is certain where with `"2"` every later CALL passes nothing, or where A is given an address in every CALL before both are used. Accepting the point gives it.
- B is used, and A is named only where it is set: after a second CALL it is at its argument, and with `"1"` the run ends if there is none. Without these rules it stayed at the address of the SET (CALLS-1270).
- A is given an address and B is not used: as before, A keeps its address, also with a test of ADDRESS OF A for NULL (CALLS-1269, CALLS-1274).

### One mapping from an item to its record

`Based` has `records`: all records which are at its pointer, the first one being that which the others redefine. It takes the place of the single `record`. `storage` of `lower.rs` fills it when all records have their place, for each based record: a BASED or LOCAL-STORAGE item, a parameter, and an item without a parameter alike. The rest asks only these two:

- `Based::has(record)`: whether a record is at this pointer.
- `Program::based_with(record)`: the based record which has it, if any.

With the field gone, a place which compares one id does not compile. The places, and what each asks:

| Place | Asks |
| --- | --- |
| `whole_parameter` of the interpreter, `passed_on` of `emit.rs`, and `passes_on_omittable` of `calls.rs` in Java (an omitted parameter passed on) | `has(item)`: A stands for the parameter as B does (CALLS-1128 to CALLS-1132) |
| Java `based_records`: used by `check_not_parameter`, `pointed_records`, `pointer_value`, `piece_code`, `check_have_storage`, `based_part`, `area_in_use`, `declare_area`, `frame_methods` | the set of all `records`, so A, B and D are in it (CALLS-1122, CALLS-1128, CALLS-1144) |
| Java `is_based_outside` | `has(record)`: a contained program which uses the address, or passes the record on, is refused for A, B and D alike, as CALLS-483; one which uses only the data runs (CALLS-1138) |
| Java `based_at`: the record of a pointer of the IR, whose area gets the address | the first of `records` which the program has in an area; all are in the same one |
| Java `is_based` in `needed` and `call_one`, and the callee's side of `tell_addresses` | `based_with(item of the parameter)` with a number: the CALL gives an address and no value |
| Java `tell_addresses`, the caller's side: the argument is a parameter of the caller, or has its storage | `based_with(record of the argument)` with a number: A and B alike, and the message has the name of the parameter (CALLS-1151) |
| Java `check_have_storage`, its lookup for the name | `based_with(record of the argument)` without a number |
| Java `shared_parameter_area`: a parameter which is passed to a program that uses its address. It does not use `Based`, so the compiler does not show it | the parameter whose area is that of the record, not the one whose item is the first of the area: B is found where A is the first (CALLS-1150) |
| Java `interface`: the field of a parameter | for a based one always the area which has any of `records`, never the view of a group and never the item: the address is set in the area, and all views go with it (CALLS-1114 to CALLS-1121) |
| Java `sharing.rs`: `find_pointed`, and an argument in storage of a pointer | the first of `records`, which is what `firsts` has; `has(root)` |
| Java `data.rs`: records which are there when only their address is used | the first of `records` which the program has |
| Java `sections.rs`, `addressed_places`, `is_section_parameter_addressed` | the first of `records`: a parameter of a section is redefined by nothing |
| Java `nest.rs` | shifts all of `records` |

Ruled out: to keep `record` as A or as B and to map at each place. Either way one of the names is not found where only the other is looked for, and Java then moves a view (B a group) or refuses the address of A.

This also covers records without a parameter: `ADDRESS OF B` where only the address of A is set (CALLS-1144) is refused by Java without it.

### Check, lint and graph

- `check` without `--for`, and `lint`, do not lower a program, and tell nothing of what only the lowering refuses. That does not depend on the kind of the items or the use; CALLS-1148 is the tested statement for CALLS-1114 to CALLS-1179 and CALLS-1250 to CALLS-1275.
- `check --for run,compile,java` tells these refusals, each with the commands which refuse (CALLS-1149).
- The graph has one holder of an address for all records which redefine each other (`storage_root` in `address.rs`), whatever their kind: a write through B after SET ADDRESS OF A reaches a read of the item which is there. DFL-820 of [dataflow.tsv](cases/dataflow.tsv) is the tested statement for the same rows.

### Not yet

`SET ADDRESS OF B`, where B has REDEFINES, is refused in every dialect: CALLS-1145.

## Parameters of a program for CICS

The CALL gives DFHEIBLK, DFHCOMMAREA and then the names written after USING, whatever the header has. `Program::parameters` has DFHCOMMAREA first, also where the header does not name it or names it later (CALLS-1034 to CALLS-1037).

- A header which names an item that redefines DFHCOMMAREA, and not DFHCOMMAREA, has two parameters with one storage: refused by `no_repeated_names` (CALLS-1062). With DFHCOMMAREA, or without USING, the item is the COMMAREA (CALLS-1063).
- The EIB is no parameter, and with it every number would be one too high. `run` drops it before `taken` puts the arguments in order; compiled programs drop it after that, which is the same, as `taken` leaves arguments alone that are in the order of the parameters.
- The names of the header are numbered in the order of `parameters`, so that the order of the CALL is kept.
- An ENTRY without USING takes no arguments, also not the EIB; the program uses that of its last CALL (CALLS-1038, CALLS-1039). An ENTRY with USING is refused in such a program.

## Entry points with USING

- `Program::parameters` has the names of the header, each once; the number after them is the item of RETURNING, and then come the parameters which only ENTRY statements name, `Program::entry_parameters`. So what counts `parameters` as those of the header stays right. The header and each `Entry` have a list of their own (`Takes`): the number of the parameter, and `BY REFERENCE` or `BY VALUE`.
- Java refuses a program which has an ENTRY with USING: its parameters are fields of one object, which the header fills. The name of a call convention may stand before or after the literal (CALLS-1006). Not yet: a name of C and digits after the literal, of which the grammar takes the C alone (CALLS-1054).
- A CALL compares its arguments with the list of the entry point it found, by the same `passed` as for the header. The numbers which that list does not have get no argument.
- STICKY-LINKAGE (HRCDRHCDIR6S): without it all links go at each CALL; with `"1"` only those of the items in the list of the entry called; with `"2"` none (CALLS-990 to CALLS-996).
- An omitted argument is asked for by the list of the entry which is active (CALLS-986).
- Copies to WORKING-STORAGE and the FILE SECTION are made in a block in front of the first statement after the ENTRY, those of the header only when the program is called by its name (CALLS-272).
- Control which runs into an ENTRY ends the run, with USING as without it (CALLS-1012).
- IBM and GnuCOBOL: `ENTRY` is not executed, with or without USING (CALLS-1018, CALLS-1019).

`CALL PROGRAM` is the statement CHAIN of ACUCOBOL-GT, RM/COBOL and, with the directive DG, of Micro Focus (HRLHLHDDGI01U914). It is refused in every dialect: where the form does not exist, and everywhere (also Micro Focus, where CHAIN itself executes from this slice on: see "CHAIN and the CHAINING header" above; CALLS-1020, CALLS-1023, CALLS-1050 to CALLS-1052).

What a dialect has of this is told by three rules of `crates/cobaltite-rules/dialects/*.toml`: `repeated-parameters` (a name twice, or beside the item which it redefines: the last argument, the points UCA066 and UCA067, or not executed), `most-parameters` (62 names for Micro Focus) and `call-program` (why `CALL PROGRAM` is refused).

## Valid programs which look like refused ones

These have to go on running, or have to run, whatever is refused beside them.

| Looks like | But | Rows |
| --- | --- | --- |
| A parameter named twice | the same argument twice; one argument; none, and not used; the name once in the header and once in an ENTRY; a program which is never called; the name twice in the CALL and not in the header | CALLS-901, CALLS-902, CALLS-903, CALLS-904, CALLS-914, CALLS-916, CALLS-917, CALLS-920, CALLS-932, CALLS-931 |
| A parameter for CICS out of the order of the CALL | the header names DFHCOMMAREA last, first or not at all; an ENTRY without USING | CALLS-1034 to CALLS-1039 |
| An item which redefines DFHCOMMAREA in a program for CICS | DFHCOMMAREA is after USING, or nothing is | CALLS-1063 |
| SET ADDRESS OF an item which a parameter redefines | there is one such parameter, of any kind and in any use; the address is only read; a called program takes the address | CALLS-946, CALLS-1059, CALLS-1060, CALLS-1114 to CALLS-1124, CALLS-1126, CALLS-1128 to CALLS-1138, CALLS-1143, CALLS-1150, CALLS-1151, CALLS-1160, CALLS-1175, CALLS-1250 |
| SET ADDRESS OF a parameter which another item redefines | the other item is no parameter, or it is DFHCOMMAREA which is redefined | CALLS-1171 to CALLS-1173 |
| `USING A B`, B redefines A, and the address of A is set or read | B is named only after USING, or only its length is asked; only the length of the address of A is asked | CALLS-1165 to CALLS-1170, CALLS-1177, CALLS-1253, CALLS-1260, CALLS-1263 |
| SET ADDRESS OF an item which a parameter redefines, with STICKY-LINKAGE | only one of the two is used, also with a test of the address for NULL; the item is the parameter | CALLS-1269, CALLS-1270, CALLS-1272, CALLS-1274, CALLS-1275 |
| `USING A B`, B redefines A, and no address of either is used by the program | the address of another item is set; a called program takes that of its parameter | CALLS-1163 |
| ADDRESS OF an item beside one which redefines it | neither is a parameter | CALLS-1144 |
| Two records as parameters | the same argument for both; only one of them is a parameter; two files with an area each | CALLS-1041, CALLS-1042, CALLS-1043, CALLS-1045 |
| OMITTED beside an argument | the other one is a parameter which is omitted itself | CALLS-1047, CALLS-1049 |
| ENTRY with the name of a call convention and USING | the convention is that of the header | CALLS-1006 |
| A parameter which redefines another one | only one of the two is a parameter and the other is not used; the item which is redefined is the parameter; the same argument for both; one in the header and the other in an ENTRY; never called | CALLS-935, CALLS-937, CALLS-940, CALLS-954, CALLS-947, CALLS-948, CALLS-949 |
| A register of the container used in a contained program | the container reads it after a CALL without GIVING; IBM and GnuCOBOL share it | CALLS-965, CALLS-966, CALLS-972, CALLS-973, CALLS-974 |
| An argument missing after ENTRY | it is not used; more arguments than names; STICKY-LINKAGE keeps the link | CALLS-988, CALLS-989, CALLS-991, CALLS-993, CALLS-994 |
| A parameter passed in another way than the header has | the ENTRY has it that way | CALLS-980 |
| The word PROGRAM after CALL | a mnemonic name before the name of the program; an item with that name after REMOVE | CALLS-1021, CALLS-1022 |
| ENTRY with RETURNING | format 2 in a prototype | CALLS-1013 |
| SET TO FALSE without a FALSE phrase | the name without it is set to TRUE | CALLS-1028 |

## The exit status

| End of the run | Status |
| --- | --- |
| GOBACK, or the end of the text, of the first program | what it gives back, else its RETURN-CODE |
| STOP RUN | RETURN-CODE of the program which has the statement, whatever the first one has (HRLHLHPDFC06) |
| STOP RUN GIVING | the number given |
| A run-time error | 3, whatever RETURN-CODE has |

On UNIX the system keeps the low 8 bits. Windows takes the whole number: `run` gives it with `std::process::exit` at the very end (`run::ended`), as `ExitCode` has only 8 bits; compiled programs and Java give the number to the system on both. The page leaves the size of the number to the system (HRLHLHPDFC06: as by a `MOVE` of RETURN-CODE to a `COMP-5` item whose size the operating environment decides):

| System | What a caller gets | Rule |
| --- | --- | --- |
| Linux, macOS | the low 8 bits: 263 is 7, 300 is 44, -1 is 255 | POSIX `exit()`: only `status & 0377` is available from `wait()` |
| Windows | all 32 bits: 263, 300, -1 | Microsoft, `ExitProcess(UINT uExitCode)`, read with `GetExitCodeProcess` into a DWORD |

The numbers on Windows are not measured with cobc (CALLS-326, CALLS-330): they follow from that rule. A case whose number is below 0 or above 255 has both, `--- status 7 windows 263`, and its row `status 7 (Windows: 263)`. `table_and_cases` compares the two on every system, so a row which tells a number of Windows cannot have a case without it.

In Java, `StopRun` carries the status through the programs which are still active to `main`. `main` takes it whenever any program of the run can give one, as the first program need not name RETURN-CODE itself. The class library does not know a RETURN-CODE, so the program or method which called it puts in its own (`StopRun.in`).

## Decisions

| Decision | Reason |
| --- | --- |
| A parameter without an argument stops the run when it is used, not when the program is called | "They must not be referenced within the called program" (HRLHLHPDF804) |
| An argument shorter than its parameter is accepted until a byte after it is used | The page wants the same number of character positions (HRLHLHPDF804); programs which pass less and use less are common |
| A parameter outside the linkage section without an argument stops the run before the first statement | The implied MOVE refers to it (HRLHLHDPF602) |
| More arguments than parameters are ignored | HRLHLHPDF804 |
| A `CALL` of the address of a missing program stops the run, also with `ON EXCEPTION` | The address is that of a procedure which is there, the system error procedure (HRLHLHPDFC03). For a routine of the run-time system: [mf-program-address.md](mf-program-address.md#set--to-entry-of-a-routine-of-the-run-time-system) |
| `RETURN-CODE` of a program is zero when it is first entered | HRLHLHCLANU020 |
| The item after `GIVING` must have the size, type and usage of what is given back; else the run stops | HRLHLHPDF804, HRLHLHPDF907 |
| Micro Focus has a value `BY VALUE` only for a parameter `BY VALUE`, and the reverse | HRLHLHPDF804 |
| A parameter named twice, or beside the item it redefines, is refused where a CALL gives it two storages | The form is valid (HRLHLHDPF602); a message of the compiler (0345, `emsynt.htm` of Server Express 4.0 SP2) forbids the name twice, and neither page tells the argument |

- **A CALL by a name in an item is not refused in Java for a program it may never reach.** What a program gives back is moved by its kind when it has come back; one which is no number ends the run there and not before it.
- **A compiled program looks whether the called one is active after the arguments** (`cbl_called_again`), as the interpreter does, so that a missing argument is told first. How the program is called is noted before them (`cbl_calls`).
- **What a run needs of the description is looked at before the first program starts**, in the order of the interpreter: EXEC CICS and EXEC DLI program by program, then EXEC SQL (`needs` of the metadata), then the EIB of the first program (`first_needs_cics`). Ruled out: to end at the first EXEC, which runs what is before it.
- **The nesting of CALLs has no number as its limit**: it is "limited by the stack space allocated by the operating system" (4.1.2 of prlimi, Server Express 2.0). Before a call of a RECURSIVE program or a method which has not come back, `run` counts what all open calls have taken, their frames and what `activation` gave each, up to 1 GiB (`MOST_FOR_CALLS`). What the called program has once, as its WORKING-STORAGE, is not charged to the open calls of others (CALLS-669). A compiled program counts the LOCAL-STORAGE of the open calls of the called program up to the same number and looks at what is left of its stack (`end_of_stack`, at most 1 GiB), and Java, with a stack of 512 MB (`Cobol.nesting`), finds the program in the trace. The run ends with the name of the program (CALLS-664 to 667, 669).
- **The storage of a call of a recursive program is forgotten where that call has it** (`forget_local`): in the program's memory for the first call, else in the last of its `activations`.
- **An INVOKE which goes on after a method has its own position.** After the initialization of a class, and after each method in COBOL which the class library calls, the run goes back to the block of the INVOKE (`Frame::again`, `Machine::repeats`) and executes only its end again; compiled programs tell the position anew at the label `again`. Ruled out: to go on within the end of the method, whose position the message then had.
- **Nothing is written in Java behind a CALL which cannot come back**, as `javac` refuses statements which are never reached. The same holds behind a loop whose condition has only numeric literals and never ends it (`go_on`, CALLS-425); one which `constant` does not compute goes through `Cobol.holds`, whose value `javac` does not know (CALLS-445).
- **An error of what comes back has the place where the program was left**, as `run` finds it there: that of the `GOBACK` or `EXIT PROGRAM`, or the last character of the statements where control comes to their end (`end_of_statements` of cobaltite-ir). In Java the CALL finds it, so the program called keeps the place (`leftAt`), but only one which can give back something that a CALL cannot take (`World::find_told`).
- **The first program has no arguments** unless a description of the input gives them. In Java `main` sets the field `argumentsGiven` to the number which is given, as a CALL does, and the checks of `missing.rs` do the rest before a statement which gets to the parameter in any case. A parameter which is not given is also a `Cobol.Area` with `calledWithout`, which ends the run where its bytes are read or written, in the contained programs too. So a statement which need not get to all of its operands is written such that it reads each in its turn (`area_which_can_miss`), and `Cobol.there` stands where `run` finds a place without reading it, as a target before a size error. What the statement evaluates before that place ends the run first (`Cobol.inOrder`, CALLS-897 to 899). A description can also give a parameter with fewer bytes than its record has. Then each place is looked at (`reach.rs`, `Cobol.reach`) before the statement if control gets there in any case, else where its operand is evaluated: in its comparison, at its turn in `STRING` and `UNSTRING`, after the test of a divisor, at the `MOVE` of `INTO`, at the turn of a receiver whose subscript the statement changes (CALLS-891 to 896, 1106 to 1113). The looks at bytes which are not known or undefined come first and leave out a place which is not there (CALLS-1100 to 1105). The section "How Java looks at places" has the rules for all looks. Ruled out: to look at all places of a statement before it, which ends the run at `K > 0 AND T(K)`. Only beside a class library which can call programs `main` refuses the run (CALLS-732).
- **What `BY CONTENT` or `BY VALUE` copies is looked for in Java also where the program called does not use the parameter** (`check_given_operand`), as Java makes no copy then and `run` does (CALLS-1386).
- **A compiled program looks for the places which can have undefined bytes only while there are such bytes** (`cbl_some_undefined`), as `run`: else a place to which the statement does not come would end the run (CALLS-1105).
- **A check put before a statement does not overtake an error which `run` finds earlier**: `missing.rs` lists what the interpreter does up to the use of the parameter (`Step`), and where the argument is missing Java does that first (`Cobol.missing`, `Cobol.failure`).
- **What only a CALL which is made refuses, Java refuses when it is made**: an argument which is not passed as the header has it (`passed` of cobaltite-ir) becomes a `throw` at the CALL, so that a program which never gets there runs.

## How Java looks at places

`run` looks at a place when an operation uses it. Java writes these looks into the program. **One module writes them all** (`looks.rs`): a caller gives it the place, the question, the moment and the form, and no other code writes a look before a use. Outside of it stand:

- the looks of a CALL of a library routine, whose order is that of [mf-library-memory.md](mf-library-memory.md), "The order before a routine";
- what goes with the RETURN-CODE when a CALL comes back (`Cobol.passes`, `Cobol.used` in `calls.rs`);
- the marks which are set or forgotten where a statement stores: `Cobol.readTo` and `Cobol.defines` in `files.rs` for READ, `Cobol.defines` in `library.rs` for the status of a routine. They ask nothing.

### Two kinds

| Kind | Questions | Where |
| --- | --- | --- |
| `Look::Bytes` | Are the bytes undefined? Are they not known: by the description of the input, after EXEC SQL, or as new memory of `CBL_ALLOC_MEM` into which nothing was put (`UCA072`)? | first, at every place of the operation or comparison, also at one which control does not come to |
| `Look::Place` | Is the parameter given (`given`)? Is the place within the bytes given (`reach`, and `unbounded` for `OCCURS UNBOUNDED`)? Has the record of an argument storage (`storage`, `Cobol.hasStorage`)? | after that, only where control comes to the place |

These are the two phases of [checks-of-operations.md](checks-of-operations.md), section 5. HOSTFD asks about a file and not about a place, so it stands before both.

### When

The moment is the later of two answers: that of `known(statement, operations, operation, which, place, look)` ([evaluate-when.md](evaluate-when.md), section 6), and where control comes to the operand. `which` is `Sent` or `Receiver(n)`.

| Moment | `Look::Bytes` | `Look::Place` |
| --- | --- | --- |
| `Before`, a statement | lines before its operation, for all places of that | lines behind those, up to the first place which control need not come to; for the others where the operand is evaluated |
| `Before`, a condition | in the expression, before each comparison on its own: the right side of `AND` is not looked at when the left side is false | behind the bytes, in the same comparison |
| `Before`, `PERFORM VARYING` | `FROM`, `BY` and `UNTIL`, each where it is evaluated | the same |
| `Filled` | behind the variables of the hidden items, the sender first; which looks these are says [evaluate-when.md](evaluate-when.md), section 11 | the same |
| `Turn` of receiver 0 | as `Before`: lines before its operation | the same |
| `Evaluated`, `Turn` of a later receiver | behind `Look::Place`, at that turn | given, reach, subscript |

- **A look before a statement or comparison says nothing about a place which cannot be found**: a subscript outside its table or without a valid number, a division by zero in it, a part outside its item, a record without an address, a missing parameter, a place beyond the bytes given. The operation ends the run there if control comes to it (CALLS-1214, 1220 to 1223, 1232).
- **Bytes come before a missing parameter, also in the same operation or comparison** (CALLS-1225, 1228).
- **What a subscript, position, length or number of occurrences reads is asked before the place itself.** `E(TN(2))` ends the run for TN if TN(2) is not known (CALLS-1213).
- **A place which is always there is asked plainly**, without the form for one that may not be found.

### At a turn

A receiver whose place an earlier receiver of the same operation changes, and each receiver behind it, is looked at between the storing of the receiver before it and its own (WHN-150 to 153, 170).

- The looks at the turn of a receiver behind the first one are lines in the order given, reach, subscript, known, defined. Nothing is left out: control is there, so a place which cannot be found ends the run.
- `known` alone says which receivers have a turn, also in ADD, SUBTRACT, MULTIPLY, DIVIDE, COMPUTE and SET (WHN-270 to 278). The writer has no question of its own for it: there is no `is_placed_late`.
- **Each operation of a statement has its own looks, and they stand before that operation:** first at the bytes of all its places, then at the places, as for a statement with one operation. The lists of the bytes are made for one operation, not for the statement. So a later operation is looked at with what the earlier ones have changed, and an error of an earlier one comes first, as in `run` (CALLS-1361).
  - These statements have several: SET with several items, MOVE, ADD and SUBTRACT CORRESPONDING, MOVE to receivers of several kinds, INITIALIZE, and DIVIDE with CHECKDIV"ACOS", whose operations stand in two branches.
  - INITIALIZE has at least one operation for each identifier-1 of which something is set: a `Fill`, or with REPLACING by an item a MOVE for each item, and what FASTINIT and `CheckOccurrences` add. Java does not ask `known` for them: the looks stand before the operation, behind what the earlier ones have set (CALLS-1245, 1363, 1366). Java writes the copies of FASTINIT with the `Fill` behind them, so their looks stand there, in the order of the operations. An item of which nothing is set has no operation, and is not looked at. If the subscripts are held, as they are but for GnuCOBOL ([evaluate-when.md](evaluate-when.md), section 12), the looks stand behind the hidden items, as for CORRESPONDING.
  - The `Turn` of receiver 0 is this moment, for the sender, for what is computed and for the receiver: **what an operation is sent is looked at before its receiver 0, whatever the statement is** (CALLS-1360, 1362). There are both phases there, and not the order of a turn below. No operation is left out for the number of them in the statement.
  - INITIALIZE forgets the marks of what an operation fills at that operation, and each receiver of a move gets those of what is sent right behind its own store: a later one can change a subscript of it (CALLS-1368, 1370). READ INTO, WRITE FROM and each pair of CORRESPONDING have one receiver, and a program with STRING or UNSTRING carries no marks.
  - A receiver behind the first one of its operation has a turn within the operation if `known` says so, with the order below. SET of several pointers is one operation with several receivers (CALLS-1367).
  - `Filled` is an operation before, which fills the hidden items: the looks of MF, IBM, ISO 1985 and RM/COBOL for the subscripts of the groups of CORRESPONDING stand behind it (WHN-275, 277).
  - A turn belongs to an operation and the number of a receiver in it. Whoever writes an operation notes which one it is (`moving`) and writes its looks first: `operation`, and also `arithmetic` and `divide_of_acos`, for `Compute` and `Divide`, with ON SIZE ERROR and without. `look_late(n)` takes only a turn of that operation.
  - `all_shares_asked` proves it: an operation or a turn whose looks were not written is an internal error, and no Java is written. No statement is left out.
- Where GnuCOBOL reads the sender again for each receiver (`Operand::is_read_again`), the sender is asked about with `Receiver(n)`. If the answer is a turn, its looks stand at that turn, before those of the receiver (WHN-175).
- `ADD 1 TO K TN(K)` looks at the TN(K) of the new K (CALLS-1230, 1231). `run` does not yet: it asks in the first phase, with the old K, and not again.
- What a statement changes is no longer undefined: `defines` is written by the same module, behind the looks at bytes, and for a receiver with a turn at that turn (CALLS-1234).
- Where control does not come to a receiver, as after a division by zero, its looks at a turn are not done either: they stand in the same branch as the storing.

### How a subscript is read

1. **`Look::Place` is a list of steps**, as `missing.rs` has them (`Step`): each subscript with its checks, the part, the place, in the order of `run`. They are written as lines, or in a condition as arguments of `Cobol.inOrder`. There is no lambda, so every variable of Java can be read.
2. **`Look::Bytes` before a statement or comparison evaluates the place in a lambda**, `Cobol.knownIfFound(() -> …)`, as an expression of Java cannot go on after an error in another way. The lambda has the same code for the place as the operation, so bounds, numbers and lengths have one rule and not two. At a turn there is no lambda.

A lambda reads only variables which are never set again. Hence:

- **A variable of `PERFORM VARYING` which such a lambda reads is a field, not a local of the `for`.** `find_loop_variables` takes a variable or index-name out of `locals` if a subscript, position, length or number of occurrences of a place with a look of form 2 reads it. It asks the finished operations, by the lists which the writer uses. All variables of one loop with `AFTER` are fields if one is. So `for (i = 1; i <= 3; i++)` stands where `for (int i = 1; …)` stood, and the condition of the `for` can have the look too.
- **The other variables of Java are set once, where they are declared**: hidden items, positions of `STRING` and `UNSTRING`, `sqlIndex`. A new kind of variable keeps to that.
- **The writer proves it.** If a place in form 2 reads a variable which is in `locals`, the translation ends with an internal error which names it, and no Java is written that `javac` refuses.
- **A line which the code of a place needs first**, as the test of a number of occurrences, goes into the body of the lambda. Before it, it would end the run for a place which control does not come to (CALLS-1214).
- **A look changes nothing.** `FUNCTION RANDOM` and user functions in a subscript are refused already.
- **It costs nothing where nothing is marked.** The runtime returns before it evaluates the lambda if this run has no unknown or undefined bytes, as `run` does with an empty list. New memory counts: its characters come from `Cobol.unknownChar`, as those of the description do, so the first block ends the short way for the rest of the run.

### Which programs get other Java

- The loop variables above become fields in programs which have looks of form 2: the first program with `USING`; every program of a run in which one can call `CBL_ALLOC_MEM` (`can_allocate`), with or without `USING` and also if it does not call it itself, as the memory can be passed on (CALLS-1235); programs which can have undefined bytes (`undefined::has_tracked_items` and `of_byte_files`); and with EXEC SQL, for the arguments of an `INVOKE` or of a `CALL` of a program which is not among those translated. The arguments of a library routine called by a literal are among them, also a number `BY VALUE`, as the item which is copied (`BY VALUE LN(I)`).
- In all other programs, and for a loop variable which no such place reads, the Java stays as it is (CALLS-1240, 1241).

### Not yet

- Java evaluates a subscript of an item in WORKING-STORAGE before `STRING` and `UNSTRING`, also where its turn does not come (CALLS-1221, 1222).
- The items of `INTO` in EXEC SQL are looked at before the statement, also where no row is found (CALLS-1229).
- `run` looks for a place in the first phase, while bytes are not known: CALLS-1220, 1223, 1225, 1227, 1230, 1231, 1236, 1364 and 1365. It asks within one operation, with the old subscript; from one operation to the next it is right. Java is right there. The guide tells both messages (CALLS-1249). Compiled programs refuse `rest = "unknown"` at their start (CALLS-1369); new memory in them is not looked at.

### Ruled out

- **An explicit test of the bounds in the expression** (`i >= 1 && i <= 3 ? … : true`). It needs a second form of each rule: bounds, numbers with invalid digits, `OCCURS DEPENDING ON`, parts, addresses, divisions and functions in a subscript. Each could differ from the first.
- **A copy of the loop variable for the lambda.** The condition of a `for` or `if` has no place for a declaration.
- **A lambda with the subscripts as parameters.** They would be evaluated outside it, where an error ends the run.
- **Looks at bytes only where control comes.** `COMPUTE C = 1 / K + TN(2)` ends the run for a TN(2) which is not known, also if K is 0 (CALLS-1224).

### What the others say, and one source for the checks

- `check`, `lint` and the graph say nothing about these looks: they read neither what is in the items of a run nor the generated Java (CALLS-1242).
- The list of checks in [checks-of-operations.md](checks-of-operations.md) can take three things from here. The writer is its way *emitted*, whoever lists the checks, so `missing.rs`, `reach.rs`, `undefined.rs` and `unknown.rs` can give up their lists one by one. The `Step` list is its order on the way. "A place which cannot be found says nothing in the first phase" is the rule for `run` and compiled programs too.

## CHAIN and the CHAINING header (Micro Focus)

Cases: CALLS-145 to CALLS-147, CALLS-1793 to CALLS-1810, CALLS-1825 to CALLS-1845 and STR-189 of [cases/calls.tsv](cases/calls.tsv) and [cases/program-structure.tsv](cases/program-structure.tsv). What a user sees: `docs/using/calls.md`, "CHAIN".

### Purpose and limits of the slice

`CHAIN` passes control to another program of the run as the main program of a new run unit, without return; `USING` moves the values of its identifiers to the corresponding parameters of the header; `PROCEDURE DIVISION CHAINING` is the header's word for `USING` (HRLHLHDPF602, "CHAINING and USING are equivalent"). Micro Focus only: the rule `chain` of `crates/cobaltite-rules/dialects/*.toml` is `"micro-focus"` in `MF.toml` and `"refused"` in `common.toml`, so GnuCOBOL and ACUCOBOL-GT, whose grammar takes CHAIN, keep the lowering refusal `not supported: chain …` of today (CALLS-145 and the neighbours of P14). What this slice executes: a literal or an alphanumeric item naming a separate PROGRAM-ID of the run, with no USING or with USING identifiers BY REFERENCE (with or without the words `BY REFERENCE`); the `ON EXCEPTION` / `ON OVERFLOW` phrase (VC 4.0 on); the target's header with exactly as many parameters as the operands. It refuses "not yet" the rest of the USING forms and the open points (below). Java does not execute CHAIN yet and refuses it in the translation (D7), with a line in `three_ways/not_yet.tsv`.

The pages contradict each other on what USING passes, and the decision is D1 (2026-12-31): the CHAIN page HRLHLHPDF806 (VC 11.0 ja) says the chain operation **moves the value** from each data item of the USING phrase to the data item of the corresponding data-name of the chained program's header; the common rule of HRLHLHPDF804 (VC 11.0 ja), which CHAIN refers to, says BY REFERENCE, the default, occupies the same storage. No page joins them. HRLHLHPDF806, the page of the statement, governs: the value is **moved** (a COBOL MOVE) into storage of the new run unit. The guide states the contradiction and the choice.

### Parts

| Part | Where | Used by |
| --- | --- | --- |
| Dialect rule `chain` | `crates/cobaltite-rules/src/of_dialect.rs` (`Chain { Refused, MicroFocus }`), `dialects/common.toml`, `dialects/MF.toml` | lowering of all ways |
| `End::Chain` | `crates/cobaltite-ir/src/lib.rs` (`End::Chain { program: Operand, arguments: Vec<Argument>, otherwise: Option<BlockId> }`) | lowering, readers below, run, compiled, Java |
| Lowering | `crates/cobaltite-ir/src/calls.rs` (`chain`, header at line 430, shared name helper), a new module `chains.rs` of the ir crate (pre-run refusals, target parameter descriptors), `crates/cobaltite-ir/src/library.rs` (`refused_routines` for CHAIN) | all ways, check --for |
| Messages | `crates/cobaltite-runtime/src/statements.rs` (one builder for every message shared by ir, run and compiled) | all ways |
| The statement | `crates/cobaltite-interp/src/lib.rs` (`Machine::chain`, `next`), `crates/cobaltite-interp/src/letters.rs` (settling of CHAIN names) | run |
| The "compiled statement" and its runtime | `crates/cobaltite-llvm/src/emit.rs` (`chain_program`, `@main` dispatch loop, per-program stop), `crates/cobaltite-llvm/src/emit/library.rs`; `crates/cobaltite-native/src/programs.rs`, `lib.rs`, `cics.rs` (`ChainNext`, `cbl_chain_*`, cancel-all, `cbl_unwinding`) | compiled programs |
| Refusal of Java | `crates/cobaltite-java/src/lib.rs` (`chains_unsupported` at the start of `translate_lowered`), compiling arms in the matches below | Java |

The semantics passes (`crates/cobaltite-semantics`), lint (scope TERMINATORS, D6) and the graph do not read CHAIN in this slice: S3.

### Data and states

- `End::Chain` has `otherwise: Option<BlockId>` like `End::Call` (the `ON EXCEPTION`/`ON OVERFLOW` phrase block, followed by a `Jump` to the block after the statement); `None` means a missing target ends the run as a fatal error (HRLHLHPDF806). Unlike `End::Call` it has no `then` and no `returning`: CHAIN never comes back. `letters: Option<Box<CallLetters>>` is not needed: prototypes are CALL's; open names without quotation marks use the same `letters` reading of the run.
- Lowering accepts a header node named `using` whose upper-case text starts with `CHAINING ` exactly as one starting `USING ` (the `header` function of `calls.rs` at its `groups` match); everything after that line is unchanged, so WORKING-STORAGE level-01/77 copied parameters (`copied_parameter`, CALLS-145), LINKAGE items (`linkage_item`, STR-189), `BY VALUE` groups, several groups, repeated names (point UCA066) and the 62-name limit work for CHAINING as for USING. A program with CHAINING which is called by CALL or run alone changes from a lowering refusal to that result (CALLS-1809, CALLS-1810).
- The new-run-unit buffer of D1 is storage owned by the run unit, not by the cancelled program. In run it is `Machine.chain_buffer: Range<usize>`: bytes at the end of `Machine.memory`, outside every program's range, grown when needed and reused at the next CHAIN (the former main is already cancelled then). A slot for parameter `n` is `datum.size` bytes (see below); all slots are zeroed before the moves.
- In compiled programs the storage is the module globals `@chainarg{id}.{n} = internal global [size x i8] zeroinitializer` for each parameter `n` of program `id`, with `@chainptrs{id}` and `@chainlens{id}` as constant arrays of the pointers and sizes of these slots. They exist for every program with parameters if any program has a CHAIN. No `Meta` field is added: a literal target's parameter kinds and sizes are known to the emitter from `self.programs[id].data`; a name in an item with USING is refused in this slice, so no runtime kind lookup is needed. `Meta::kinds` gets the kinds of the parameter datums through `Tables::kind`; `cobaltite_native::VERSION` stays 55 (the meta layout and the functions' signatures it guards are unchanged).
- The parameter descriptors come from `Program::data`: for parameter `n` of program `P`, the `Datum` whose `item` is `P.parameter_items[n]` when that is present (Micro Focus), else the `Datum` whose `name` is `P.parameters[n]` with `groups.is_empty()` and `!redefines` (as `cobaltite_description::given::parameter_record` does). Its `kind` and `size` are the target's description: for a LINKAGE parameter that is the LINKAGE item's (`Datum.area == Area::Parameter(n)`), for a WORKING-STORAGE parameter the copied item's (the entry block copies `Area::Parameter(n)` bytes into it). A parameter with no such datum, or without a size, is refused at the statement (`not supported: CHAIN: the parameter … of … is not described here`).
- Native `Ctx` (in `crates/cobaltite-native/src/lib.rs` and `programs.rs`): `chain_next: Option<ChainNext>`, `ChainNext { program: usize, args: Vec<*const u8>, lens: Vec<u64> }`, `last_program: usize` (set by `cbl_main_started`, starts 0). `Ctx.unit` (already there for `cobaltite test --compiled`) and `Machine.unit_test` are the D3 flag. `ctx.meta.library_refused` (already there) carries the CHAIN literal routine refusal.
- LLVM `Gen`: `has_chain: bool` (some block has `End::Chain`); `cancels` includes it (so `enter_program` emits the `cbl_enter` renew branch: `cbl_chain` marks every program to renew) and `unwinds` includes it (so `leaves_if_unwinding` is emitted after every CALL, and `cbl_unwinding` answers `LEAVES` while `chain_next.is_some()` or CICS unwinds, as the CICS XCTL precedent).
- Java: `translate_lowered` calls `chains_unsupported(&lowered)` before the other analyses and adds the errors to the refusal list; the message is `not supported in Java: CHAIN is not executed yet` at the CHAIN statement's position. After that refusal Java analyzes nothing with a CHAIN; the arms in the matches below only keep the code compiling and treat `End::Chain` as a terminal end that does not return (like `End::Stop`), with its argument places read where a pass records reads, no call and no return.

### Steps at a CHAIN statement

The order is the same in run and in compiled programs; the messages are the builders of `cobaltite_runtime::statements` in both.

1. **Static refusals in lowering**, so that nothing is generated or executed: a dialect whose `chain` rule is `refused` keeps `unsupported(&s)` (`not supported: chain …`); a chaining program inside another (`self.program.parent.is_some()`, D9, `not supported: CHAIN in a program inside another is not yet executed: …`); a USING form other than identifiers BY REFERENCE, naming the form (BY CONTENT, BY VALUE, a literal, OMITTED, ADDRESS OF, a POINTER or PROCEDURE-POINTER item); a target in an item together with USING (`not supported: CHAIN of a name in an item with USING is not yet executed`); a literal target which is the chaining program itself (self, HRLHLHPDF806), a contained program (`parent.is_some()`, HRLHLHPDF806), or an ENTRY point name of a program of the source (`entry_number`/`find_entry`, HRLHLHPDF806), found by `findings` of the source's programs. Lowering also accepts CHAINING in the header (above).
2. **Pre-run refusals of the source** (end of `lower`, over the programs of that source, and in `cobaltite_ir::chains::refused` over all programs of a run in `cobaltite_interp::refused` and at the top of `cobaltite_llvm::compile` for several sources): a CHAIN in a program for CICS (`Program.cics.is_some()`), in a run which has any EXTERNAL record (`Program.externals` not empty) or EXTERNAL file (any file with an external name), or in a run with any `Operation::Sql`, is refused at the CHAIN statement's position with `not supported: CHAIN in a program for CICS / in a run with EXTERNAL data or files / in a run with EXEC SQL is not yet executed: …` (D2; the pages searched are in the message). `crates/cobaltite-ir/src/library.rs::refused_routines` also takes a CHAIN literal whose name is a routine of the library (`libraries::what` Some) for which no program of the run is found, with `libraries::refused(library, name, "CHAIN", …)` (ON EXCEPTION not taken, as for a CALL of a routine lost). All of these stop before the first statement in all three ways (the Java refusal of CHAIN is its own when it gets that far).
3. **At the statement, before any side effect** (run and compiled): the D3 flag (a unit-test run: `Machine.unit_test`, `Ctx.unit.is_some()`) refuses `not supported: CHAIN in a test run of cobaltite test is not yet executed: no page tells what the MFUnit runner does with CHAIN`. Any D2 condition from another source is checked here by the same `chains::refused` data (`cobaltite_ir::chains::refused` in run before start, `cbl_chain_check` in compiled using meta's externals, external_files, sql and cics).
4. **Look up the target.** A literal takes the path of CALL's literal name: `run.program-names`, `CASE`/`FOLD-CALL-NAME` letters (a name without quotation marks with small letters under `CASE` is the point UCA082, settled as for CALL, with `has_phrase = otherwise.is_some()`), `MAPNAME` and `TRUNCCALLNAME` through the shared name helper (`named_program(node, "CHAIN")`, generalized from `called_program` with its `what` in the messages); the emitter resolves `findings` (and `cbl_letters` at run time when the readings disagree, like `call_program`). An item is read at run time (Micro Focus: the bytes in the source encoding and, for EBCDIC, the name as for CALL; `Machine.name_of_program`+`called_by`, `cbl_chain_item`). There is no pointer target, no CALL PROGRAM, no prototype: those lowerings do not reach here.
   - Found a program `id`: step 5.
   - Not found: first a function of the user named so (`is_no_function("CHAIN", name)`, point UCA079), then `lacks_routine(&name, "CHAIN")` (a routine of the library: refused as a CALL of a lost routine, ON EXCEPTION not taken), then an entry point (`entry_number`/`find_entry`: `CHAIN of NAME: NAME is an entry point of P, and the name of a chained program is that of its PROGRAM-ID paragraph (HRLHLHPDF806)`), else the program is missing: with `otherwise` Some, control goes to the phrase block and continues after `END-CHAIN`, nothing is cancelled and no data changes (CALLS-1799 to 1800); with `otherwise` None the run ends with `CHAIN: there is no program NAME` (HRLHLHPDF806: fatal run-time error; CALLS-147).
5. **Check the target**: `id` is the chaining program (self), is a contained program (`parent.is_some()`), or is not `Unit::Program` (a class, method, function) → refused with the page's words (`CHAIN of NAME: … (HRLHLHPDF806)`); `arguments.len() != programs[id].parameters.len()` → refused `not supported: CHAIN to NAME has {A} operands after USING, but its header has {P} parameters: a different number is not yet executed` (L 1798/1799; CALLS-1839, 1841); each parameter needs its datum (above).
6. **Move the values (D1).** For each operand `i`, in order: find the place of the operand in the chaining program now (its subscripts and reference modification are evaluated before the program is cancelled); check that its bytes are known and defined as a MOVE's sender is checked (`check_known`/`check_all` in run, `check_used`/`knows` in compiled); copy its bytes; put them into slot `i` of the new-run-unit buffer, whose kind is the target parameter's datum kind, with `move_to` (run) / `cbl_move_from`+`cbl_move_to` with the kind's index (compiled). This is a COBOL MOVE: X(5) to X(3) takes the first three characters, X(2) to X(5) fills with spaces, a numeric item is converted by picture and usage, a numeric with decimals is truncated toward zero as MOVE does (CALLS-1794, 1795). The slot's bytes are marked defined. The chaining program's storage is not passed to the chained program and is cancelled in step 7 (CALLS-1796, STR-189).
7. **Cancel all programs** (HRLHLHPDF805, HRLHLHPDF806: the chaining program and every COBOL program it called are cancelled). This is a chain-specific cancel-all, because the programs are active on the call stack and `unload`/`ctx.unload` refuse active programs:
   - run (`Machine::cancel_all_for_chain`): for every program with a `Loaded` not yet cancelled: mark `is_cancelled`, drop its kept copies (`kept_copies`), `close_files(id)` (no options, no declarative; the rule `cancel_closes_externals` as for CANCEL), mark its own memory defined and forget its marks (`undefined.defines`, `forget`), `give_back` every CBL_ALLOC_MEM address `owned_by(id)`; clear `sticky` and `altered` and `spare` (the next `load` takes the first bytes and first switches as `load_data` does); then the run-unit state: `callers.clear()`, `given = None`, `has_stopped = false`, `letters.set(None)`, `outcome = Succeeded`, `for_calls = 0`, `returned_at`/`pending_*` None, `is_back`/`repeats`/`is_area_kept` false, `cics.left(0)`; objects and class state of a former unit (`objects`, `class_objects`, `initialized`, `shared`, `delegates`, `dependents`) cleared. EXTERNAL records and SQL are not touched because step 2/3 refused them.
   - compiled (`cobaltite_native::programs::chain_cancel_all`, called by `cbl_chain` after `cbl_chain_target`): for every program with `called[id]` or `loaded[id]`: `renew[id] = true`, clear `sticky[id]`, `forget_program(id)`, `undefined.defines(memories[id], size)`, `close_files(id)`, `give_back` of `storage.addresses.owned_by(id)`; also `kept_copies` entries; `callers.clear()`, reset the settled letters reading as the interpreter, reset objects state; do not refuse on `active[id] > 0` (the frames are still on the stack and unwind in step 9). `cbl_came_back` from the unwind and the dispatch brings every `active` to 0.
8. **Enter the new main.** run: `let base = self.load(id)?` (the program is cancelled or new: its memory is at first values, `set_initial`); build a `Frame` for `id` as main: `parameters` = the parameter slots (one `Some(range)` per target parameter, equal in number to the arguments), `returning = None`, `performs` empty, `then = 0`, `local = base`, `copies` empty, `declarative = None`, `again = None`; `self.current = frame`, `tell_addresses_at(None, &[])`; return `Ok(Some(programs[id].entry))` from `next`, so `run_at` continues with the new program. A frame with empty `callers` gives main semantics for free: `Condition::Called` is false; `EXIT PROGRAM` (`End::Leave { or: Some }` with `callers.len() == cics.depth()`) runs its continuation, no effect (CALLS-145); `GOBACK`/fall-off end ends the run with the program's RETURN-CODE or GIVING (`leave` gives `None`); `STOP RUN` ends with its own.
9. **Compiled: unwind and dispatch.** `End::Chain` in program `i` first calls `cbl_chain_target(ctx, i, id, count)` (checks of step 5), emits the moves of step 6 into `@chainarg{id}.{n}`, then `call void @cbl_chain(ctx, id, count, ptr @chainptrs{id}, ptr @chainlens{id})` and `leave_function()` (`ret void`). Every CALL on the stack above `i` returns through its emitted `leaves_if_unwinding`: `cbl_unwinding` gives `LEAVES` while `chain_next` is set, so `goes_to` runs `cbl_came_back` for its callee and the copies' `cbl_forget_copy`, then `leave_function()` (the CICS XCTL path). In `@main`: before the first program `call void @cbl_main_started(ptr %ctx, i32 0)`; after `call void @p0(ptr %ctx, ptr %pa, ptr %pl, i64 %n, i1 true, i32 -1)` comes `br label %dispatch`. `%dispatch` calls `cbl_chain_main(ptr %ctx) -> i32`; `-1` goes to `%end`, any other value `id` to a case per program: `enter_program(id)` (memcpy `@first` when renew, activations), `cbl_main_started(ctx,id)`, `cbl_chain_arguments(ctx, ptr %ca, ptr %cl) -> i64 %c`, `call void @p{id}(ptr %ctx, ptr %ca, ptr %cl, i64 %c, i1 true, i32 -1)`, `call void @cbl_came_back(ptr %ctx, i32 {id})`, `br label %dispatch`. `%end` loads `cbl_chain_last(ptr %ctx)` and switches per program to a block which calls `cbl_stop(ctx, kind_i, area_i, size_i)` with that program's own RETURN-CODE (`@m{i}` at its return-code address and its kind) or, if the program has GIVING, `@sa{i}` with its kind and size; `unreachable`. So the exit status comes from the last program, with its own kind and size (CALLS-1804 to 1806), and `STOP RUN` keeps its own `cbl_stop` with the current program's area. A chained target which is INITIAL or was entered before starts anew because `cbl_chain` set `renew` for all and `cancels` is true.
10. **Chained program as main**: it may CHAIN again to any program except itself (CALLS-1801 to 1803); its own CHAIN runs the same steps; a target called before the first CHAIN (CALLS-146) or a contained program (CALLS-1808) starts at its first values because step 7 cancelled them.

### Readers of `End::Chain`

| Place | What it does with `End::Chain` |
| --- | --- |
| `crates/cobaltite-ir/src/ebcdic.rs`, the arm of ends without conversion | in the arm of ends without conversion (no literal data in the end; arguments are places) |
| `crates/cobaltite-ir/src/checks.rs`, `uses_of_end` | like `End::Call` without returning: `call_uses`, `told(program)`, each argument place checked `Known` (the move reads them); the phrase block is checked as a block |
| `crates/cobaltite-ir/src/hostfd.rs`, the returning arm and the argument arm | returning arm: none; argument arm: the argument places are read (UFI039 reach to the record area) |
| `crates/cobaltite-ir/src/looked_at.rs` | program item and arguments as used places |
| `crates/cobaltite-ir/src/undefined.rs`, the uses and reached functions | `call_uses`/`uses`: argument places read (defined check as MOVE sender); `called()`: none (control never returns, no callee changes the chaining program); `is_value`, `is_call`, `call_forgotten` are false for Chain; traversal pushes only `otherwise` (no `then`; `None` ends control like `Stop`) |
| `crates/cobaltite-ir/src/unknown.rs`, `end_places` and `checked` | program item and argument places checked known (a MOVE sender must be known) |
| `crates/cobaltite-ir/src/debugging.rs` | argument places at the statement for USE FOR DEBUGGING, as for `Call` |
| `crates/cobaltite-ir/src/show.rs` | prints `chain <program> using <arguments>` and `or go to <otherwise>` |
| `crates/cobaltite-ir/src/conventions.rs` | S3: no refusal, warning or shared-name/open-letters analysis of CHAIN names in this slice (arms match only `End::Call`; arms for Chain do nothing) |
| `crates/cobaltite-ir/src/programs.rs`, `findings` and the routine warnings | `findings` of a CALL only (Chain arm `None`: no call edge); routine pre-run warnings: CHAIN literal routine refusal comes from `library::refused_routines`, not here |
| `crates/cobaltite-ir/src/library.rs` | byte-file status following is about CALLs that return (no Chain); `refused_routines` adds the CHAIN literal branch; `byte_file_call` only Call |
| `crates/cobaltite-ir/src/calls.rs` and `crates/cobaltite-ir/src/sorting.rs` | ends scanned for GIVING/byte-files: Chain is not one |
| `crates/cobaltite-interp/src/lib.rs` (`next`) | the `End::Chain` arm calls `Machine::chain`; the end-of-block checks (`check_hostfd_end`, `undefined`, `unknown`, `memory.listed`) run before it as for any end |
| `crates/cobaltite-interp/src/unknown.rs`, `library.rs`, `mq.rs`, `opentp1.rs`, `sorting.rs` | `end_places`: program item and arguments; the other matches: no action (nothing of CICS, MQ, OpenTP1 or SORT) |
| `crates/cobaltite-llvm/src/emit.rs`, the `End::Chain` arm | `End::Chain` → `chain_program` (steps 4–9) |
| `crates/cobaltite-llvm/src/emit/undefined.rs`, `emit/mq.rs`, `emit/library.rs` | ends which may leave through unwinding: Chain included where "after a CALL"; no MQ action; library refusal for CHAIN literal as above |
| the Java crate files `areas.rs`, `assigned.rs`, `calls.rs`, `data.rs`, `executed.rs`, `filled.rs`, `letters.rs`, `lib.rs`, `library.rs`, `looks.rs`, `missing.rs`, `nest.rs`, `pointers.rs`, `procedures.rs`, `reach.rs`, `repeated.rs`, `sharing.rs`, `sql.rs`, `statements.rs`, `undefined.rs`, `unit.rs`, `unknown.rs` | early refusal in `translate_lowered`; each compiling arm treats `End::Chain` as terminal, not returning, name not a call, arguments read where reads are recorded; `statements.rs` returns the refusal at the place (defense) |
| `apps/cobaltite-cli/src/coverage_java.rs`, `apps/cobaltite-cli/src/flow_trace.rs`, `crates/cobaltite-terminal/src/lib.rs`, `crates/cobaltite-terminal/src/unix.rs`, `apps/cobaltite-gui/src-tauri/src/run.rs` | matches on `End`: Chain as an end without return (flow trace: arguments read, control ends or goes to `otherwise`; no edge in coverage) |
| the semantics, lint and graph crates | unchanged in this slice (S3; lint follows check, D6) |
| `apps/cobaltite-cli/src/refusals.rs` | `check --json --for run,compile,java` reports what lowering and Java report: after the change a CHAIN/CHAINING program has no `run.program.not-executable` diagnostic for run or compile; for java the Java refusal `not supported in Java: CHAIN is not executed yet` is its `not-executable` error (test in `apps/cobaltite-cli/tests/check_for.rs`) |

### Refusals

Messages of `cobaltite_runtime::statements` (one place, same text in run, compiled, Java, check):

| When | Words | Place | Page |
| --- | --- | --- | --- |
| CHAIN of itself, literal (found by `findings` in the source) | `CHAIN of NAME: the program which CHAIN passes control to can be any program except itself (HRLHLHPDF806)` | lowering | HRLHLHPDF806 |
| CHAIN of a contained program, literal | `CHAIN of NAME: the program which CHAIN passes control to must not be a program in another (HRLHLHPDF806)` | lowering | HRLHLHPDF806 |
| same by item, or literal across sources | same texts | at the CHAIN statement before side effects | HRLHLHPDF806 |
| target is not a program (class, method, function) | `CHAIN of NAME: the program which CHAIN passes control to must be a COBOL program (HRLHLHPDF806)` | at the statement | HRLHLHPDF806 |
| target name is an ENTRY point | `CHAIN of NAME: NAME is an entry point of P, and the name of a chained program is that of its PROGRAM-ID paragraph (HRLHLHPDF806)` | lowering for a literal (programs of the source), at the statement for an item or another source | HRLHLHPDF806 |
| target name is a routine of the library | `not supported: CHAIN "NAME", a routine of the …, which Cobaltite does not have. It is not known whether the system of the program has it, so ON EXCEPTION is not taken. …` (`libraries::refused` with statement CHAIN) | before the run for a literal (`refused_routines`), at the statement for an item (`lacks_routine`) | HRLHLHPDF806, HRCLRHCALL5R |
| USING form other than identifiers BY REFERENCE | `not supported: CHAIN USING BY CONTENT / BY VALUE / a literal / OMITTED / ADDRESS OF / NAME, a pointer item, is not yet executed: CHAIN USING takes identifiers BY REFERENCE here` | lowering | ours (S2) |
| name in an item with USING | `not supported: CHAIN of a name in an item with USING is not yet executed` | lowering | ours (S2) |
| number of operands differs from header parameters (incl. no USING) | `not supported: CHAIN to NAME has A operands after USING, but its header has P parameters: a different number is not yet executed` | at the statement before side effects | ours (S2) |
| program has CICS | `not supported: CHAIN in a program for CICS is not yet executed: no page tells what CHAIN does under CICS` | end of lowering (same source) / before run / at the statement (other source) | D2 page search (docs/evidence in S4) |
| run has EXTERNAL record or file | `not supported: CHAIN in a run with EXTERNAL data or files is not yet executed: HRLHLHPDF805 and HRLHLHPDF806 do not tell whether EXTERNAL data is kept and EXTERNAL files stay open` | same | HRLHLHPDF805, HRLHLHPDF806 |
| run has EXEC SQL | `not supported: CHAIN in a run with EXEC SQL is not yet executed: no page tells what CHAIN does with an open connection or transaction` | same | D2 |
| `cobaltite test` run | `not supported: CHAIN in a test run of cobaltite test is not yet executed: no page tells what the MFUnit runner does with CHAIN` | at the statement (D3 flag) | D3 |
| chaining program inside another | `not supported: CHAIN in a program inside another is not yet executed: no page tells what a contained program does by CHAIN` | lowering | D9 |
| dialect other than MF | `not supported: chain …` (unchanged) | lowering | HRLHLHPDF806 is MF |
| Java, any CHAIN | `not supported in Java: CHAIN is not executed yet` | translation, before analysis | D7, line in `three_ways/not_yet.tsv` |
| missing target without phrase | `CHAIN: there is no program NAME` (fatal) | at the statement | HRLHLHPDF806 |
| missing target with phrase | none: the phrase runs, then execution continues after `END-CHAIN` | at the statement | HRLHLHPDF806 |

ON EXCEPTION/ON OVERFLOW is taken only for a program which is not there; the refusals of this table (self, contained, entry, library routine, counts, flags) end the run even with the phrase.

### Valid programs which look like refused ones

| Looks like | But | Rows |
| --- | --- | --- |
| A CHAIN refused including USING | `CHAIN "S"` without USING to a program without parameters; `CHAIN "S" USING X` identifiers BY REFERENCE; `BY REFERENCE` written; `CHAIN "NOPE" ON EXCEPTION` | CALLS-1793, 1794, 1799 |
| A target with USING refused by count | the target has exactly as many parameters as operands (one, two, a group) | CALLS-1794, 1797, 1798 |
| An EXTERNAL refusal | the run has no EXTERNAL item or file; a program with `CHAIN` in another source and EXTERNAL only in a program never loaded is still refused (run-wide condition, stated) | CALLS-1793, 1842, 1843 |
| A nested program refusal | the target is separate; a contained program of a called program is cancelled and starts anew when called again | CALLS-1808, 146 |
| CHAIN of a routine refused | a program of the run of that name takes its place (the literal finds the program first) | LIB-052, CALLS-1793 |
| Self CHAIN refused | calling the former chaining program by CHAIN from the chained program (a different program), and by CALL | CALLS-1803, 1802 |
| CALL PROGRAM refused | CALL "S" (CALLS-144, 148, 1020, 1023, 1050 to 1052; DG and NOCANCEL as today) | CALLS-1020, 1023, 1050 to 1052 |
| A program with PROCEDURE DIVISION USING run alone | CHAINING run alone is USING run alone: status 3, "A is used, but the program was called without it" | CALLS-1810, 721 |
| CHAIN parsed under GC/ACU | `chain` rule `refused`: same lowering refusal `not supported: chain …` as today | line 159 of `crates/cobaltite-semantics/tests/understood/gnucobol.txt`; CALLS-145 neighbours |

### Known limits

- Not yet executed (S2): USING BY REFERENCE of literals, OMITTED, ADDRESS OF, BY CONTENT, BY VALUE, the pointer operand rule for POINTER and PROCEDURE-POINTER operands, a different number of operands than parameters (positional correspondence, excess ignored, missing not referenced). All refused above.
- Not yet executed (S1 boundary): a CHAIN target named in an item together with USING is refused (a compiled program would need the target's parameter kinds at run time, or meta with them; S2). CHAIN of a routine by item is refused at the statement; the literal is refused before the run.
- Name analysis for CHAIN (S3): `run.program.shared-name` warnings, the pre-run `refused_calls` refusal of a literal shared only by AS, `run.program.not-executable` for open letters of CHAIN names, semantic call edges, dataflow, graph and lint diagnostics. At run time a CHAIN name that finds several programs or two readings that disagree ends the run with the error of `find_program`/letters, as a CALL would.
- Java (S1j): refuses CHAIN; no parity yet. `three_ways/not_yet.tsv` has `java  CHAIN is not executed yet` and the guide says so.
- D2/D3 and D9 are refused with "not yet"; evidence record and open points are S4. The guide, compatibility tables and design pages are in this slice.
- Cross-source D2 (CHAIN in one source, CICS or EXEC SQL in another): refused before the run when the run has no description (EXTERNAL), or at the CHAIN statement/`refused` when it has; with no description a program with EXEC CICS or EXEC SQL stops before the run with the existing message of the description (`EXEC CICS/SQL is only executed with a description of the input`), not the CHAIN message.

### Docs and tests of this slice

- `docs/using/calls.md` (en, zh, ja): a new section `CHAIN` after "The word PROGRAM after CALL", with: what it does; D1 and the contradiction (HRLHLHPDF806 "moves the value" governs over HRLHLHPDF804 BY REFERENCE); cancel of the chaining and called programs (files closed, CBL_ALLOC_MEM freed, data at first values); EXIT PROGRAM no effect; chaining again except itself; ON EXCEPTION/ON OVERFLOW and fatal missing; CHAINING equal to USING; the refusals and "not yet" table with the exact messages; Java refuses CHAIN not yet; a tested example (M chains S using X(5) to P X(3), EXIT PROGRAM no effect; output `M ABC after`; plus the quoted refusals self, USING BY CONTENT, item with USING, EXTERNAL, Java) that a new test file `guide_chains.rs` beside `guide_assign.rs` in `apps/cobaltite-cli/tests` (test `the_example_of_the_page`) extracts from all three pages, runs in run and compiled and compares.
- `docs/dialects/compatibility/README.md` (en line 1010, zh/ja line 804): replace "Not yet: `CHAIN` with `CHAINING`" with the state of the slice: CHAIN and CHAINING execute in run and compiled programs (USING identifiers BY REFERENCE); Java and the S2 forms not yet.
- `design/program-structure.md` (line 90), `design/mf-names-of-programs.md` (line 11), `design/mf-library-memory.md` (line 335), `design/calls.md` (Parts, Refusals, Known limits): update to the state above.
- `apps/cobaltite-cli/tests/three_ways/not_yet.tsv`: `java	CHAIN is not executed yet	the Java back end does not execute CHAIN yet` (no count).
- Commit message lines `Changed-results:` for the three_ways programs whose run result changes: `call_cases.txt::calls-145`, `calls-146`, `calls-147`, `structure_cases.txt::STR-189` and `library_cases.txt::lib-052` (Micro Focus): the CHAIN statement is executed (docs/using/calls.md, "CHAIN").
- Unit tests in `crates/cobaltite-interp` and `crates/cobaltite-native`: the new-run-unit buffer range is outside every program's memory and reused at the next CHAIN; cancel-all frees CBL_ALLOC_MEM (`addresses.owned_by` empty after the chain), closes files, and resets switches/letters; a stale `chain_buffer` of a former run unit is not read.
- `apps/cobaltite-cli/tests/check_for.rs`: a CHAIN and a CHAINING program have no `run.program.not-executable` for run and compile, and for java the diagnostic is `not supported in Java: CHAIN is not executed yet` (one error).

## Refusals

- In the lowering, so that nothing is executed: AS in a program within another one (HRLHLHPDFX02) or with a name which `MAPNAME` would change, a parameter in LOCAL-STORAGE (HRLHLHPDF306) or below level 01, one outside the linkage section with `STICKY-LINKAGE"2"` or for CICS, more than 62 names after USING for Micro Focus (CALLS-1015), `CALL PROGRAM` (CALLS-1020), `ENTRY` with `RETURNING`; of `CHAIN` the forms and points refused in "CHAIN and the CHAINING header" above (CALLS-1825 to CALLS-1845), while its core executes (CALLS-145 to 147, CALLS-1793 to 1810, STR-189).
- Before the run, in `refused_calls` of `crates/cobaltite-ir/src/conventions.rs`: a `CALL`, `CANCEL` or `SET … TO ENTRY` with a literal which is the name of several programs only because of AS (HRLHLHPDFX02; `is_shared_by_as`). Two such programs which nothing calls by that name are not refused: HRLHLHCLANU008 forbids two programs with the same program-name, and the literal after AS is not one. Two copies of a program with the same AS are the same case as two without it, so the run decides (CALLS-771 to 773). The translation to Java refuses the same statements.
- In the run, where the statement is executed, in Java too (`lookup`, `case_of_several`): a name in an item which several programs have, a name which several separate programs (HRLHLHCLANU008), contained programs (HRLHLHPDFX02) or entry points have without AS, no such program, a program called again while it is active, a parameter passed in another way than the header has.
- `check --for run,compile` warns of each such statement without AS (`shared_names`, ID `run.program.shared-name`), as two files can each bring their own copy of a program and the statement may never be executed.
- A `CANCEL` of a program which is active ends the run (HRLHLHPDF805; CALLS-032, 033, 384, 388, 389, 400), in Java too: `Running::is_cancelled` tells which programs can be active there, and `Cobol.checkNotRunning` asks in the run. For IBM a program which nothing calls dynamically, as the main program, is left as it is (CALLS-760).
- Java refuses in the translation what its fields cannot show, such as arguments shorter than their parameters and null addresses. In the table such rows have `no` for Java.

Java alone refuses a CALL which gives an object reference that would have to be shared, as it is no `Cobol.Area` (CALLS-433). For INVOKE, and for a CALL of a name in an item, the run stops there, as the method or program is only known then (CALLS-434, CALLS-455, CALLS-463). It also refuses RETURN-CODE BY REFERENCE where the copy can be told (`tells_register`): where the programs share it, as for IBM and GnuCOBOL, a contained program changes one of the two and uses the other, by the name, by a CALL without RETURNING or GIVING, which sets it, or by STOP RUN or the end of a further contained program, which read it; or it is given twice (CALLS-442, CALLS-447). The other registers and index-names are refused by the same check (CALLS-457 to 459, 473, 474). Each file has a LINAGE-COUNTER of its own (CALLS-468), which Java cannot set by a parameter (CALLS-469). The order of the statements does not count, so that some programs which would be right are refused too. With a register of its own in each program of Micro Focus a contained program can use only the parameter, so of these only CALLS-451 (the declarative is of the container) and a register given twice stay refused; for IBM and GnuCOBOL, which share it, the check stays.

## Known limits

The rows with the state `defect` are wrong or not yet executed; the page of each tells what is expected. Rows with `unsettled` have no page which decides them; `no-test` are forms which are not looked at.
