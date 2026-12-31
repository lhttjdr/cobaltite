# CALL, parameters and the end of the run

Cases: [cases/calls.tsv](cases/calls.tsv). What a user sees: [docs/execution/semantic-rules.md](../docs/execution/semantic-rules.md).

## Purpose and limits

`CALL`, `CANCEL`, `ENTRY`, `GOBACK` and `EXIT PROGRAM`, the header of the procedure division, `RETURN-CODE`, the state of a program between calls, and which program a name stands for. The table is for Micro Focus; a few rows are for IBM and GnuCOBOL. `INVOKE` passes its arguments in the same way, but its cases are not in this table. Calls of CICS, IMS and MQ come in before the lookup of a program and have areas of their own. The operand of `GIVING` after `GOBACK`, `EXIT PROGRAM` and `STOP RUN` is in [giving.md](giving.md), the item after `RETURNING` in the data flow in [returning-item-flow.md](returning-item-flow.md).

The programs are in `apps/cobaltite-cli/tests/call_cases.txt`: the case `calls-012` there is the row CALLS-012. A case which is a known defect in one of the three ways has `wrong` for it. Those with programs of two dialects are in `mixed_dialects_cases.txt`, several for a row: `calls-1740-a`.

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
   - **RETURN-CODE of a program of another dialect goes to the caller by its value.** "The RETURN-CODE special register in the calling program is set to the value of the RETURN-CODE special register in the called program", and it is `S9(4) BINARY` there (Enterprise COBOL 6.4 Language Reference, p. 24); `S9(9) COMP-5` for GnuCOBOL and ISO 1985 (CALLS-1740 to 1752). How the program is called, by a literal, an item, a pointer or an `ENTRY`, makes no difference, as all come back through these places.
     - `cobaltite_ir::is_same_number(from, to)` answers it, by the `kind` and the `size` of the two places, which have the byte order too, and not by names of dialects. Alike: the bytes are copied. Else: a MOVE, so a number of more than four digits loses its first ones in an `S9(4)` (CALLS-1741).
     - It is asked where the called program gives no system area: `leave` of the interpreter in the branch `is_area`, which is the MOVE, also where the two are not alike (`is_other_number`); `emit.rs` in the branch behind that of `area_of`, with `cbl_move_from` on the place of `return_code_at` and `cbl_move_to`. `passes_status` stays in the branch of the copy: only programs of Micro Focus have such marks, and as called programs they give a system area.
     - Java, `call_one`, where it sets `returnCode`: if the caller is no program of Micro Focus and the two are not alike, the value goes through `stored_any` to the description of the caller, as that after RETURNING does. This holds for a called program of Micro Focus too (CALLS-1741 c), but not yet for what it gives with `GIVING` of `GOBACK` or `EXIT PROGRAM`: that neither reaches `RETURN-CODE` of the caller nor the item after `RETURNING`, which gets the `RETURN-CODE` of the called program (0 where it sets none) (CALLS-1766). A caller of Micro Focus keeps its line.
     - A caller of Micro Focus stops at the CALL, as a program of another dialect has no system area: `check_return_codes` asks `system_area(called)` first where the called program is not of Micro Focus (`by_value`), with its words, so that Java stops where `run` does (CALLS-1746). So no way executes a caller of Micro Focus with a program of another dialect; `run` and compiled programs ask it before, in `check_returning`.
     - **A program of GnuCOBOL or ISO 1985 calls, without `RETURNING`, one of another dialect whose header has it.** `leave` then has the item and not the RETURN-CODE. This branch stays as it is where the item has now, with OCCURS DEPENDING ON, the size of RETURN-CODE: the bytes are copied. Where it has not, `run` stops there with words, also if nobody looks at RETURN-CODE (CALLS-1749). Compiled programs give the RETURN-CODE of the called program, by the rule above, and Java refuses the CALL. Not yet: the value of the item where both sides agree on it, and a RETURN-CODE which is not known otherwise (CALLS-1753 to 1755).
       - Asked in `leave` before the copy, by `cobaltite_ir::refused_returning_item`: `program.returning` is there, and the bytes given, those of now, are not as many as those of RETURN-CODE. Words: `not supported: B has RETURNING in its header, and is called without it: R has 2 bytes, and RETURN-CODE has 4. Give the CALL the phrase RETURNING, with a numeric item described as R, or with PIC 9 of its length where R has digits as characters`.
       - Not at the CALL, and not in `check_returning`: compiled programs ask that too, and a program in which nobody looks at RETURN-CODE runs there without a fault (CALLS-1755).
       - The phrase takes a number alone, so a header with a group, or with characters which are no digits, has no remedy but another header (CALLS-1756).
     - `CALL ... RETURNING`, `EXEC CICS LINK` and functions of the user do not come here.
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

### Setting the address of the item which redefines another

`SET ADDRESS OF B` where B is a whole level-01 or level-77 item of the LINKAGE SECTION with `REDEFINES` is valid in IBM and Micro Focus (Enterprise COBOL 6.4 Language Reference, p. 443; HRLHLHPDFC03, ED 2.1 en, formats 3 and 4). `register_for` (`crates/cobaltite-ir/src/pointers.rs`) does not refuse an item with `redefines`, so SET (`set_pointers`), ALLOCATE, BY REFERENCE ADDRESS OF (`passed_register`), CALL with RETURNING or GIVING ADDRESS OF (`returning_phrase`) and EXEC CICS `SET(ADDRESS OF …)` (`cics_pointer`) work as for any other LINKAGE record.

**The storage has the address, not the item.** A *storage* is a level-01 or level-77 record of the LINKAGE SECTION and all which redefine it, directly or through another (p. 225; HRLHLHPDF40K, ED 2.1 en). It has one address, whichever of its items is set, allocated or asked, and whether the first item is a parameter, used as data or neither. A layout which cannot give that is refused; it is never split.

Two questions are separate:

| Question | IBM and Micro Focus | GnuCOBOL (measured with cobc 3.2) |
| --- | --- | --- |
| Which items share the pointer | All of the storage which the program sets, asks or uses as data | All of the storage |
| Which items can be used as data | A parameter; an item which a statement gives an address; an item whose REDEFINES chain leads to one of these (p. 264; HRLHLHPDF307, ED 2.1 en) | All of the storage |

A statement gives an address (`Addresses::given`) with: SET ADDRESS OF, ALLOCATE, BY REFERENCE ADDRESS OF, `SET(ADDRESS OF …)` of EXEC CICS (CICS TS 5.3 Application Programming Guide, p. 30), and for Micro Focus CALL with RETURNING or GIVING ADDRESS OF, which is a SET (HRLHLHPDF804, VC 11.0 ja).

So with B and D redefining A, and `SET ADDRESS OF B` only: D shares B's pointer (`SET Q TO ADDRESS OF D` gives it) but cannot be used as data, nor can A. `SET ADDRESS OF B TO ADDRESS OF W`, `SET ADDRESS OF D TO ADDRESS OF V` makes B and D show V. With several parameters on one storage the rules of UCA078 below apply.

**`lower.rs::storage`.** The first record of a storage gets its place first, as it is first in the source.

1. A record which is after USING keeps its rules (`taking.rs`, `redefining_parameter`, `is_moved_with_others`).
2. A redefining record takes the place of the record which it redefines, where that one has a place.
3. Else, a redefining record whose address is set or asked (`is_addressed`) gets a `Based` record. **It is new for the first such record of the storage and the same for each further one** (`without_first`, a map from the first record of the storage to the place; also in a method without a parameter on the storage, CALLS-1928). The first record gets no place by this, so IBM and Micro Focus still refuse it as data.
4. IBM and Micro Focus: 3 holds for a storage of which a statement gives some record an address (`Addresses::given`). A storage where addresses are only read is as it was: every pointer is NULL.
5. GnuCOBOL: the first record gets a `Based` record also where only another record of the storage is addressed (`shares_address_gc`: GnuCOBOL, a LINKAGE record which redefines none, not after RETURNING, and `is_addressed` of some record of `of_storage(record)`). With the parameter number where the first record is a parameter. Rule 2 then gives all the others the same pointer. No use of the data and no kind of address use is left out: cobc 3.2 has one address also where the address is only asked (`SET Q TO ADDRESS OF B`, `IF Q NOT = NULL DISPLAY A`: Q is NULL, status 0).

`Based::records` has what has the place, so A is not in it where A has none. Java and compiled programs read `records`.

**Use as data.** `is_only_asked_for` (`one_storage.rs`), which refuses data use of a record whose address is only read where a parameter has the storage, holds also for a storage without a parameter of which a statement gives some record an address. A record which has a place by rule 3 but is not of the second row of the table is refused with `not supported: D, as it does not have storage of its own, nor is it a parameter`. It does not hold for GnuCOBOL, nor for a method where a parameter has the storage, which are as they were.

**Several parameters on one storage.** UCA078 is counted as it is: nothing is added. `Addresses::used` has the operand of ADDRESS OF too, so with `USING B C`, B and C redefining A, a SET of A or of a further D and a read of `ADDRESS OF B` is already refused with UCA078 (CALLS-1917, CALLS-1919), and accepted gives one address. Where the point is not counted (only B used, as in `USING A B C`), each parameter has its own argument and A stays `Area::Parameter` (CALLS-1186); the records which belong to no parameter share one `Based` record by rule 3. Where UCA078 is accepted, each parameter has its own `Based` record, and a statement which gives an address sets all of them (`moved_with`).

**The storage has a place but no pointer of its own.** Here there is no one address to set for B, and the reason (`address_not_given`) is told before the whole-record message of `register_for`. The programs of the first three lines are valid (Enterprise COBOL 6.4 Language Reference, pp. 225, 261, 443; HRLHLHDPF602, HRLHLHPDFC03): that they are refused is a limit of Cobaltite, not a rule of a page:

| Case | Result |
| --- | --- |
| A after RETURNING of a program's header (IBM, Micro Focus), B redefines A | `not supported yet: setting the address of B, as it redefines A, which is after RETURNING` (CALLS-1922). SET ADDRESS OF A keeps its own message |
| A a parameter of a method (IBM BY VALUE, Micro Focus), only B set | `not supported yet: setting the address of B, as it redefines A, which is a parameter of a method` (CALLS-1923). Micro Focus: `SET ADDRESS OF A` runs, and B follows it. IBM: use a LINKAGE record which is no parameter |
| B a parameter of a method, B and D redefine A; SET ADDRESS OF B or of D | `not supported yet: setting the address of D, as it redefines A, and the parameter B of the method has the same storage` (CALLS-1927): D and B would have two addresses. In a method no rule of `redefining_parameter` gives the first record the place of the parameter |
| FUNCTION-ID with RETURNING A, B redefines A | unchanged: Micro Focus refuses it at the header (`the function F gives back A, which B redefines`); user functions of IBM and GnuCOBOL are not executed |
| PROGRAM-ID with RETURNING, GnuCOBOL | unchanged: refused at the header |

An IBM method which has `SET ADDRESS OF A`, A a BY VALUE parameter, is not changed by this: A has no value from the ENTRY on, also where the statement is never reached. That is a defect of its own.

**A second CALL.** The layout changes nothing of it. A parameter is at its argument again. For an item which is none, the address is one for the whole storage, and it lasts as it does for any LINKAGE record:

| Program | Page | Cobaltite |
| --- | --- | --- |
| IBM, no INITIAL, RECURSIVE or THREAD, not cancelled | unchanged from the CALL before (Enterprise COBOL 6.4 Language Reference, p. 18) | keeps it |
| IBM, INITIAL | only for the invocation (p. 18) | NULL |
| IBM, RECURSIVE, THREAD, a method | only for the invocation (p. 18; Programming Guide 6.4, p. 16) | keeps it: a defect of its own (CALLS-1925) |
| IBM, after CANCEL of a program called dynamically (`DYNAM`, or the name in an item) | the special registers start anew (p. 18) | NULL |
| IBM, after CANCEL of a program called statically | CANCEL takes no action (p. 327), so unchanged | keeps it |
| Micro Focus without STICKY-LINKAGE | HRCDRHCDIR6S (VC 11.0 ja) | NULL |
| GnuCOBOL | cobc 3.2 keeps it, also with INITIAL and after CANCEL | keeps it; NULL with INITIAL and after CANCEL (CALLS-1926) |

**The name in a run-time message.** The pointer is named after its `Based` record. GnuCOBOL gives it to the first item of the storage, so a program which only asks for `ADDRESS OF B` and then uses B says `A is used, but it has no address`, where it said B (CALLS-1924). cobc 3.2 ends there by a signal.

**Refused.**

- IBM and Micro Focus, data use of A or D where only B is given: `not supported: D, as it does not have storage of its own, nor is it a parameter` (Enterprise COBOL 6.4 Language Reference, p. 264; HRLHLHPDF307; CALLS-1180, 1185, 1912). The remedy is `SET ADDRESS OF` that item too, or to use B.
- A subordinate item, a renamed item and a record outside the LINKAGE SECTION: `the address of X cannot be set: it has to be a whole record, one of the LINKAGE SECTION` (GnuCOBOL: `a BASED one or one of the LINKAGE SECTION`), also where the item has `REDEFINES` (CALLS-1196, 1197, 1891, 1899).
- UCA078, UCA067, the texts of `BY REFERENCE ADDRESS OF` and the header refusals of Java (`repeated.rs`) (CALLS-1186 to 1188, 1193).
- Java: `BY REFERENCE ADDRESS OF B`, `CALL ... RETURNING/GIVING ADDRESS OF B` and `EXEC CICS` (CALLS-1192, 1194, 1195); for Micro Focus a program with a LINKAGE record which is no parameter and gets an address (`lib.rs`; CALLS-1184, 1189, 1898). The separate Java LINKAGE-address change removes the last one; then these rows are `yes` for Java.
- Compiled programs: a Micro Focus CALL with UCA067 accepted (CALLS-1186 to 1188).

**ALLOCATE and BY REFERENCE ADDRESS OF B.** `ALLOCATE B` gives B new storage, at which all of the storage is (p. 313); for GnuCOBOL it needs BASED. For IBM and Micro Focus `BY REFERENCE ADDRESS OF B` passes the pointer of the storage, so the called program moves all of it (CALLS-1192); GnuCOBOL passes a copy of the address (CALLS-1885, 1897).

**CICS and RETURNING/GIVING ADDRESS OF B** go through `cics_pointer` (CICS TS 5.3 Application Programming Guide, pp. 30, 799; CALLS-1194) and `returning_phrase` (HRLHLHPDF804, VC 11.0 ja; CALLS-1195).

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
- The graph has one holder of an address for all records which redefine each other (`storage_root` in `address.rs`), whatever their kind: a write through B after SET ADDRESS OF A reaches a read of the item which is there. DFL-820 of [dataflow.tsv](cases/dataflow.tsv) is the tested statement for the same rows; CALLS-1199 is the same for SET ADDRESS OF B, where `storage_root` already maps B to A (`address.rs`).

### Not yet

`LENGTH OF ADDRESS OF x` is refused for each item (`not supported: address of a`); it is a point of its own.

## Parameters of a program for CICS

The CALL gives DFHEIBLK, DFHCOMMAREA and then the names written after USING, whatever the header has. `Program::parameters` has DFHCOMMAREA first, also where the header does not name it or names it later (CALLS-1034 to CALLS-1037).

- A header which names an item that redefines DFHCOMMAREA, and not DFHCOMMAREA, has two parameters with one storage: refused by `no_repeated_names` (CALLS-1062). With DFHCOMMAREA, or without USING, the item is the COMMAREA (CALLS-1063).
- The EIB is no parameter, and with it every number would be one too high. `run` drops it before `taken` puts the arguments in order; compiled programs drop it after that, which is the same, as `taken` leaves arguments alone that are in the order of the parameters.
- The names of the header are numbered in the order of `parameters`, so that the order of the CALL is kept.
- An ENTRY without USING takes no arguments, also not the EIB; the program uses that of its last CALL (CALLS-1038, CALLS-1039). An ENTRY with USING is refused in such a program.

## Programs within another one

What the header of a contained program names, and that it can have `RETURNING`.

Cases: CALLS-1500 to 1516 and 1548 to 1551 (an item of the container), CALLS-1517 and 1520 to 1547 (RETURNING). The programs are in `contained_cases.txt`; what `check`, `lint` and the graph tell is in `lint.rs` and `graph.rs` of cobaltite-cli.

### An item of the container in the header

**An item after `USING` or `RETURNING` of a header, or in `ENTRY`, is a parameter only if it is an item of that program itself.** A name can also find a GLOBAL item of a program around it, whose number counts in that program. For all dialects.

- `headers` (`crates/cobaltite-semantics/src/calls.rs`) gets the number of the program beside the program, `headers (p, id)`, and takes a reference into its map only if `Target::program` is `id`. An item of another program is then a `Declared` with `item: None`, as a name which is not defined: `entry` gives it an unknown effect, no size and no number, so nothing is told of it.
- Who calls `headers`: `uses.rs` (the entries, and a test), `calls::within` (which program of the file a CALL reaches; by the names and steps alone), `prototypes.rs` (the headers beside their prototype), `calls::parameters`, which gets the number too and is called by `graph/src/again.rs`. `differs` of `prototypes.rs`, `commarea_parameter` and `parameters` take `None` already.
- The other parameters of the header are compared as before (CALLS-1503).
- **No dialect panics** in check, lint, `analyze`, run, compile or java: the scope of names is that of all dialects (CALLS-1512 to 1515), also with `GIVING` in the header of RM/COBOL and with `CHAINING`.
- **The lowering refuses it before the run**, in one place for `USING`, `RETURNING` and `GIVING` of a header (`header_definition`, which `linkage_item` and `copied_parameter` ask instead of `definition`): `not supported: R, which belongs to another program: describe R in the LINKAGE SECTION of S`. `CHAINING` of Micro Focus is `USING` here; for the other dialects a header with it is refused as a whole before that.
  - IBM wants the item "in the LINKAGE SECTION of the called subprogram" (6.4, PDF p. 288), ANSI X3.23-1985 "in the Linkage Section of that program's Data Division" (FIPS 21-2, PDF p. 107).
  - Micro Focus: HRLHLHDPF602 says "in the Linkage Section", and does not tell whose. The refusal is ours, and [what was searched](../docs/evidence/micro-focus.md#mf-parameter-of-the-container) is recorded.
  - GnuCOBOL: cobc 3.2 executes it: R of the container is the parameter, with the storage of the argument (CALLS-1510). **Not executed yet**: a parameter is an item of the program itself in the lowering (`Program::parameters`), and here every program around and beside, which uses R too, would see the argument of the last `CALL`. The rows keep the measured results as `defect`.
- **`check` and `lint` tell that something is not known**, once for each such name in a header, and end with status 0: `uncertain: R after USING is an item of M, a program around S: what S does with its argument is not known`. It is an `Issue` with `Certainty::Unsure` and the id `check.calls.parameter`, pushed in `uses.rs` (`parameters_of_others`), which goes through the references of the program and not through its headers: so a name is told once, also where CICS gives a program two headers for one step. The word is that of the phrase, `USING`, `CHAINING`, `GIVING` or `RETURNING`; for the ENTRY statement `USING of ENTRY` (CALLS-1507). `docs/using/json.md` (en, zh, ja) lists the id. `check --json --for run` tells the refusal too.
- **The graph tells it at the CALL**: the statement has the reason `parameter` in `unknown`, once, where the argument is an item and the parameter is `null` in `using` of the entry, so that its `PASSES` is missing (`links`, `crates/cobaltite-graph/src/calls.rs`). A name which is not described anywhere gets it too (CALLS-1516), and one which the program called describes but not at level 01 or 77, as R of `01 G. 05 R` (CALLS-1551): a parameter is a record, and the entry has `null` for it. Such a program runs in each way while it does not use R nor G (CALLS-1906, CALLS-1907), and is refused before the run where it does (CALLS-1908); Java has such a parameter as one without a field. In the program which is started the others keep their numbers, and a value for R in the description of the input is refused (CALLS-1909). The graph of one program (`--program`) has the reason as well (CALLS-1501).
  - For `RETURNING` and `GIVING` the entry says `returns_elsewhere` when the item of the header is none of the program, or no record of it: without it `links` cannot tell such a header from one without the phrase. The `CALL` has its item in `returning`, or in `result` for the dialects in which no `PASSES` goes by the phrase (CALLS-1505, 1514).
  - Not for a literal, nor for a name which neither program describes, as `DFHEIBLK`: there no item is passed, and no `PASSES` is missing (CALLS-1549).
  - The graph is format 28, and `parameter` is in the table of older graphs from format 27 on (`docs/ai/graph-export/README.md`). The statements are listed in the manifest as `unknown_parameters`, beside `not_found`, and the reason is put in when the unit files are read. So a run with `--base` gives the graph of a whole one when only the called program changes (CALLS-1550).
  - `docs/ai/graph-export/README.md` (en, zh, ja) has the value in the section "Unknown" and in the table of older graphs, `units.md` the list of the manifest.
- `ENTRY` in a contained program is refused by itself (HRLHLHPDF902), so its message stays (CALLS-1507).

### RETURNING in the header of a contained program

**For Micro Focus a contained program has `RETURNING` as a separate one.** "The RETURNING phrase may be specified in a method definition, a program definition or a program prototype" (HRLHLHDPF602), and the item with ANY LENGTH "of a contained program" can be "the returning item" (HRLHLHPDF403).

- `returned_by_header` (`crates/cobaltite-ir/src/calls.rs`) refuses it only with the rule `ByValue::AsDescribed`, which is IBM: its page has "Nested programs" in the list of where the phrase must not be (6.4, pp. 263-264, PDF p. 292). It asks whether the program has a parent and is no method. With the call convention 1024, which only Micro Focus has, nothing else holds.
- The dialects which do not come there: GnuCOBOL is refused before it, for each program (`passes_integers`); RM/COBOL has `GIVING` as one more parameter (`giving_in_header`), which asks for no parent. Others have no rules to run.
- Message for IBM: `a program in another one cannot have RETURNING in its header (Enterprise COBOL 6.4 Language Reference, pp. 263-264, "Nested programs"): give R back as a parameter after USING`, with the name of the item.
- Nothing else changes. The item is one more `Area::Parameter` with the storage of the item of the `CALL`, whichever program has it. Who may call is asked by the lookup of the name, before the arguments. What a separate program is refused for is asked behind the condition, with the same words (CALLS-1538, 1539).
- A call prototype of the contained program changes nothing: the `CALL` and the header are compared with it as for a separate program, and `RETURNING` of the prototype is the same phrase (CALLS-1546). A contained program with `RETURNING` and the call convention 1024 (`RMCALL`) is one of `micro_focus_conventions.rs` of cobaltite-interp, with no prototype (`mnemonic_names_of_call_convention_hrlhlhpdf205_hrlhlhdpf602`).
- RECURSIVE counts as without `RETURNING` (CALLS-1547): HRLHLHPDFX02 forbids the word in a contained program, and Cobaltite takes it with a LOCAL-STORAGE SECTION, which makes the program recursive by itself.
- A GLOBAL item given as `RETURNING` is one storage under two names in the contained program. `shared.rs` keeps the pairs of a GLOBAL item and a parameter, and the item of `RETURNING` is a parameter there: each name sees what the other stores (CALLS-1526), and a `MOVE` between parts which overlap is as with a parameter after `USING` (CALLS-1517).
- Java: `nest.rs` moves the number of the item to those of the source unit (`for_each_place`), `interface` describes it for each program, and `give_returning` takes the object of the program called. Java checks the item of the `CALL` before the program runs (`check_returned_is_there` of `crates/cobaltite-java/src/pointers.rs`, called at `calls.rs:2192`), so a `CALL` whose item has no address stops before S runs (CALLS-1537), as for a separate program.
- The program RHOUT of `micro_focus.rs` of cobaltite-java is that of CALLS-1527 with another number.

What changes for users: programs with an item of the container in a header, which crashed, are refused with a message; none which runs is touched. Programs of Micro Focus with `RETURNING` in a contained one, which were refused, run. The row `BY VALUE`, `RETURNING` of the [compatibility tables](../docs/dialects/compatibility/README.md) and the bullet on `RETURNING` of Micro Focus say so (en, zh, ja).

Not here: `check` does not tell the refusal of IBM, and a header which is refused brings a second message for each statement with its items.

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
- `ADD 1 TO K TN(K)` looks at the TN(K) of the new K, as `run` and compiled programs (CALLS-1230, 1231; [checks-of-operations.md](checks-of-operations.md), "When an operand is asked").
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

- The items of `INTO` in EXEC SQL are looked at before the statement, also where no row is found (CALLS-1229).
- Compiled programs refuse `rest = "unknown"` at their start (CALLS-1369).

### Ruled out

- **An explicit test of the bounds in the expression** (`i >= 1 && i <= 3 ? … : true`). It needs a second form of each rule: bounds, numbers with invalid digits, `OCCURS DEPENDING ON`, parts, addresses, divisions and functions in a subscript. Each could differ from the first.
- **A copy of the loop variable for the lambda.** The condition of a `for` or `if` has no place for a declaration.
- **A lambda with the subscripts as parameters.** They would be evaluated outside it, where an error ends the run.
- **Looks at bytes only where control comes.** `COMPUTE C = 1 / K + TN(2)` ends the run for a TN(2) which is not known, also if K is 0 (CALLS-1224).

### What the others say, and one source for the checks

- `check`, `lint` and the graph say nothing about these looks: they read neither what is in the items of a run nor the generated Java (CALLS-1242).
- The list of checks in [checks-of-operations.md](checks-of-operations.md) can take three things from here. The writer is its way *emitted*, whoever lists the checks, so `missing.rs`, `reach.rs`, `undefined.rs` and `unknown.rs` can give up their lists one by one. The `Step` list is its order on the way. "A place which cannot be found says nothing in the first phase" is the rule for `run` and compiled programs too.

## CHAIN and the CHAINING header (Micro Focus)

Cases: CALLS-145 to CALLS-147, CALLS-1793 to CALLS-1810, CALLS-1825 to CALLS-1869, CALLS-1901 to CALLS-1905, CALLS-2010 to CALLS-2091 (the parameter which a longer record redefines: CALLS-2049 to CALLS-2064) and STR-189 of [cases/calls.tsv](cases/calls.tsv) and [cases/program-structure.tsv](cases/program-structure.tsv). What a user sees: `docs/using/calls.md`, "CHAIN".

### Purpose and limits of the slice

`CHAIN` passes control to another program of the run as the main program of a new run unit, without return; `USING` moves the values of its identifiers to the corresponding parameters of the header; `PROCEDURE DIVISION CHAINING` is the header's word for `USING` (HRLHLHDPF602, "CHAINING and USING are equivalent"). Micro Focus only.

- The dialect rule `chain` is new: `cobaltite_rules::of_dialect::Chain { Refused, MicroFocus }`, key `chain`, `"refused"` in `crates/cobaltite-rules/dialects/common.toml` and `"micro-focus"` in `MF.toml`. Today no such rule exists: CHAIN in every dialect is refused by the generic lowering fallback (`statements.rs`, `_ => unsupported(&s)`). With the rule, GnuCOBOL, ACUCOBOL-GT and the other dialects whose grammar takes CHAIN (FLAGOSVS, FLAGDOSVS, FLAGVSC2, ICONMF) keep that `not supported: chain …` refusal; Micro Focus executes it.
- The header's `CHAINING` is accepted only when `self.dialect().chain == Chain::MicroFocus`. The grammar (`Cobol.kg` line 4224) enables `CHAINING` for MF>=3, GC, ACU, FLAGOSVS, FLAGDOSVS, FLAGVSC2 and ICONMF; for all but Micro Focus the header keeps the `unsupported(&header)` refusal it has today, so nothing changes for them. For Micro Focus, `CHAINING` is read as `USING` (all its groups: BY REFERENCE by default, BY VALUE, several groups, copied WORKING-STORAGE parameters, LINKAGE items, repeated names point UCA066, 62-name limit). Programs with CHAINING which were refused before now run or are refused as USING would be (CALLS-1809, 1810, STR-189).
- S1 executes: a literal or an alphanumeric item naming a separate PROGRAM-ID of the run, with no USING or with USING identifiers BY REFERENCE (words `BY REFERENCE` optional), the target's header with exactly as many parameters as operands; the `ON EXCEPTION` / `ON OVERFLOW` phrase (VC 4.0 on). Everything else is refused "not yet" below. Java refuses CHAIN in this slice (D7).

The pages contradict each other on USING, and D1 (2026-12-31) decides: HRLHLHPDF806 (VC 11.0 ja) says the chain operation **moves the value** of each USING operand to the data item of the corresponding data-name of the chained program's header; the common rule of HRLHLHPDF804 (VC 11.0 ja), to which CHAIN refers, says BY REFERENCE (default) shares the storage. HRLHLHPDF806, the page of the statement, governs: **a COBOL MOVE into storage of the new run unit**. The guide states the contradiction and the choice.

### Parts

| Part | Where | Used by |
| --- | --- | --- |
| The values of USING | `moved.rs` of `cobaltite-ir` (the pair of an item and a parameter, for MOVE too), `chains.rs` (`values`, `certain`), `moves.rs` of `cobaltite-semantics` (the table of kinds and its words) | run, compiled, `check --for` |
| Dialect rule `chain` (new key) | `crates/cobaltite-rules/src/of_dialect.rs` (`Chain`), `dialects/common.toml` (`"refused"`), `dialects/MF.toml` (`"micro-focus"`) | lowering of all ways |
| Library refusal for CHAIN (new) | `crates/cobaltite-rules/src/libraries.rs`: `chain_refused(library, name, is_given) -> Option<String>`; `refused_in_ebcdic` uses it when `statement == "CHAIN"`; `refused`/`warned` for CALL, CANCEL, SET stay as they are | `refused_routines` (run start and `Gen::all`), `lacks_routine` and `number_for_letter`/`refused_in_ebcdic` (run and compiled, item and EBCDIC letter) |
| Name letters of CHAIN | `crates/cobaltite-runtime/src/programs.rs`: new `By::Chain` (in `wanted` like `Call`, so `CASE`/`FOLD-CALL-NAME`/MAPNAME/TRUNCCALLNAME rules apply; `find_program` as CALL; `find_entry` also finds entries so CHAIN can refuse them); `crates/cobaltite-runtime/src/letters.rs`: `statement(By::Chain) = "CHAIN of"`; `By` gains serde derives for `LettersMeta::by` | runtime, ir findings, interp/llvm letters helpers |
| `End::Chain` | `crates/cobaltite-ir/src/lib.rs`: `End::Chain { program: Operand, arguments: Vec<Argument>, otherwise: Option<BlockId> }`; `Program::parameter_places: Vec<Option<Place>>` (new, see Data) | lowering, readers, run, compiled, Java |
| Lowering | `crates/cobaltite-ir/src/calls.rs` (`chain`, header `groups` line 430, shared name helper), new module `chains.rs` in the ir crate (`refused(programs)` for the D2 refusals only), `crates/cobaltite-ir/src/library.rs::refused_routines` for CHAIN literals (consumed by `cobaltite_interp::refused`, `emit/library.rs::library_refused` in `Gen::all`, and Java `routines` after `chains_unsupported` — not by `lower`), `crates/cobaltite-ir/src/statements.rs` case probe of ON EXCEPTION | run start/check --for run, compiled/check --for compile, Java |
| Messages | `crates/cobaltite-runtime/src/statements.rs`: one builder for every message of the CHAIN rules shared by ir, run and compiled; library message from `cobaltite_rules::libraries::chain_refused`; Java refusal from the Java crate | all ways |
| The statement in run | `crates/cobaltite-interp/src/lib.rs` (`Machine::chain`, `next`), `crates/cobaltite-interp/src/letters.rs` (settling with `By::Chain`/`"CHAIN"`) | run |
| Statement and runtime in compiled | `crates/cobaltite-llvm/src/emit.rs` (`chain_program`, `@main` dispatch loop, per-program stops, `@chainarg` globals), `crates/cobaltite-llvm/src/lib.rs` (`Gen::all` includes `chains::refused`, so `compile` and `refused` for check --for compile both see it), `emit/library.rs`, `emit/unit.rs` (unchanged, see Steps); `crates/cobaltite-native/src/programs.rs`, `lib.rs`, `cics.rs` | compiled programs |
| Native meta | `crates/cobaltite-native/src/meta.rs`: `ProgramMeta::returning: Option<String>` (name of the header item after RETURNING, published as `Program::returned_by_header`), `ProgramMeta::parameter_sizes: Vec<Option<u64>>` (from `Program::chain_parameter_size`, `None` for OCCURS UNBOUNDED/no layout), `LettersMeta::by: By` (Call or Chain); `VERSION` from 55 to 56 for these three additions | compiled programs |
| Refusal of Java | `crates/cobaltite-java/src/lib.rs`: `chains_unsupported` at the start of `translate_lowered`, before `rules::unsupported` and before `routines`, so any lowered CHAIN program gets only `not supported in Java: CHAIN is not executed yet`, or for a literal which is the name of a file the words of run ([mf-file-names-of-programs.md](mf-file-names-of-programs.md), Known limits); the lowering errors of the other sources are still told with it, each in its file; compiling arms in the matches below | Java |

The semantics passes, lint (TERMINATORS; D6) and the graph do not read CHAIN in this slice: S3. `analyze`, the CFG/DFD JSON of the indexer and its incremental key are unchanged: CHAIN has no CALLS/PASSES edge and no new item.

### Data and states

- `End::Chain`: `otherwise: Option<BlockId>` = the `ON EXCEPTION`/`ON OVERFLOW` phrase block, followed by a `Jump` to the block after the statement; `None` = a missing target ends the run (HRLHLHPDF806). No `then` and no `returning`: CHAIN never returns. No `letters`: a CHAIN literal has no call prototype; open names use the reading of the run.
- `Program::parameter_places: Vec<Option<Described>>` (the place with its `Traits`, in the ir Program, filled by `Lowerer::parameter_places()` in `lower.rs` for each name of `parameters` by `self.record(item, node, Length::Returned).ok()`); `Program::parameter_sizes[n]` gives the maximum size of a LINKAGE parameter, and for a parameter copied into WORKING-STORAGE or the FILE SECTION (`Program::copied_parameters`) it is `None`, so `Program::chain_parameter_size(n)` gives `parameter_sizes[n]` or, for such a copied parameter, `parameter_places[n].size`. Together with `parameter_places[n]` it describes parameter `n` for the D1 MOVE: kind and traits of `parameter_places[n]`, size = that of the place, or more where [a longer record redefines it](#a-parameter-which-a-longer-record-redefines). `parameter_sizes[n]` is `None` for a parameter with OCCURS UNBOUNDED (or without a layout); `parameter_places[n]` is `None` when the parameter item has no layout. Both make the refusal "whose kind and fixed length are not known" below (CALLS-1859).
- New-run-unit buffer (D1): in run, `Machine.chain_buffer: Range<usize>`, bytes at the end of `Machine.memory`, outside every program's range, grown when needed and reused at the next CHAIN. In compiled programs, module globals `@chainarg{id}.{n} = internal global [size x i8] zeroinitializer` for parameter `n` of each program `id` that has parameters, plus constant arrays `@chainptrs{id}` (pointers) and `@chainlens{id}` (sizes). Slot sizes and kinds are known to the emitter from `self.programs[id].parameter_places`/`parameter_sizes`, and the kinds enter `Meta::kinds` with `Tables::kind`. `cobaltite_native::VERSION` is 56 because `ProgramMeta` gains `returning` and `parameter_sizes` and `LettersMeta` gains `by`.
- Run: `Machine.unit_test` (already there) is the D3 flag. `Machine::chain` uses it; no other persistent state is added.
- Native `Ctx`: `chain_next: Option<ChainNext>` with `ChainNext { program: usize, args: Vec<*const u8>, lens: Vec<u64> }`, `current_args: Vec<*const u8>`, `current_lens: Vec<u64>`, `main_program: usize` (0 at start), `last_program: usize` (0 at start). `Ctx.unit` (already there) is the D3 flag. `active` is 0-based counts as today: `Ctx` starts with `active[0] = 1` and `called[0] = false` (`lib.rs:349`); `cbl_enter` increments and `cbl_came_back` decrements. `cbl_letters` uses `of.by` (`LettersMeta::by`) in `Wanted { by: of.by, .. }` instead of `By::Call`; `cbl_counts_prototype` stays CALL (prototypes are CALL's). In interp `letters.rs`, `wanted` and `settles_call` take `by: By` (and `names_open` takes `by`, no pointer for Call/Chain; CALL passes `By::Call`, CHAIN `By::Chain`).
- LLVM `Gen`: `has_chain` (some block has `End::Chain`); `cancels` includes it (so `enter_program` emits the `cbl_enter` renew branch); `unwinds` includes it (so every CALL gets `leaves_if_unwinding`). `comp_overflow_undefined` is refused by `Gen::all` for any compiled program (emit.rs:661), so compiled programs cannot contain a program with COMP without a value; only the interpreter applies the D1 move check of CALLS-1858. `levels` and `has_chain` cannot both hold: `chains::refused` refuses a run with CICS and a CHAIN; `Gen::all` returns that error before any emission (and `self.refuse("CHAIN in a program for CICS")` if both flags were set, unreachable). `unit_enter` is emitted unchanged.

### Steps at a CHAIN statement

The order is the same in run and compiled; messages are the builders of `cobaltite_runtime::statements` unless named otherwise.

1. **Lowering (nothing generated or executed)**: dialect whose `chain` rule is `refused` → `unsupported(&s)` (`not supported: chain …`, yesterday's message); `self.program.parent.is_some()` (D9) → refusal; header `CHAINING` accepted only for `Chain::MicroFocus`; the USING node is walked as described below; forms other than identifiers BY REFERENCE → refusal naming the form (BY CONTENT, BY VALUE, a literal, OMITTED, ADDRESS OF, a POINTER or PROCEDURE-POINTER item); a target in an item together with USING → refusal; a target name, literal or in an item, goes through the same helpers as CALL's `called_program`: `is_no_cut_program` (IDENTIFIERLEN), `mapped_what` (MAPNAME; a literal only), `cut_name_what` (TRUNCCALLNAME: a literal as CALL cuts it; an item is cut to its first `most` characters, and refused when a program of the source is longer than `most` or its reference modification can be longer, as for CALL) (CALLS-1857, 1865, 1866, 1867); a literal target found by `findings` (with `By::Chain`) in the source's programs as the chaining program itself, a contained program, or an ENTRY point of a program of the source → refusal with the HRLHLHPDF806 text; several ENTRY points of the name → refused with `there are several entry points NAME` (`programs::several_entries`), as the run and compiled programs tell it (CALLS-1868); one ENTRY point names the program which has it (CALLS-1869). `self.cases = Some(Cases::yes("exception"))` is set before the end when `otherwise` is Some, so coverage counts the exception path (`counted` gains the `End::Chain` arm with `Cases::Two(y, _)`: edge `y` on `otherwise`).
2. **USING of CHAIN** (`chainUsing`, `Cobol.kg` 5535-5541, whose alternatives are unnamed nodes): walk `using.children()` in order. A token child `BY`, `REFERENCE`, `CONTENT` or `VALUE` sets the mode (start: Reference; `BY REFERENCE`/`REFERENCE`: Reference; `BY CONTENT`/`CONTENT`: Content; `BY VALUE`/`VALUE`: Value). A node child is an operand: in mode Reference, a node named `identifier` is lowered with `argument_of(node, By::Reference, None, s)` and its kind checked (a POINTER/PROCEDURE-POINTER item is refused as pointer operand); a node `addressOf`, `omitted`, a literal node (`literal`, `alphanumericLiteral`, `numericLiteral`, `figurativeConstant`), `integer` or `size`, or any identifier in mode Content/Value, is refused naming that form. The order of groups is kept; several groups and operands may follow.
3. **Pre-run refusals over programs**: `cobaltite_ir::chains::refused(programs)` (returns `(usize, Position, String)` per refusal) is called at the end of `lower` for the programs of one source, in `cobaltite_interp::refused` for all programs of a run (`start` and `check --for run`), and in `cobaltite_llvm::refused`/`compile` through `Gen::all` (so `check --for compile` sees it): each CHAIN whose run has (a) a program for CICS (`any Program.cics.is_some()` — the chaining program or another), (b) an EXTERNAL record (`any Program.externals` not empty) or an EXTERNAL file (any file whose external name is Some), or (c) any `Operation::Sql`, is refused at the CHAIN block's position with the CICS / EXTERNAL / SQL message (D2). Because the check is over all programs, CHAIN from a non-CICS program to a CICS program, or with CICS elsewhere, is refused too (CALLS-1845, 1851); cross-source EXTERNAL/SQL/CICS is refused for run (before start; EXTERNAL without description, SQL/CICS see Known limits), compiled (Gen::all) and Java (see order below) (CALLS-1850).
   `crates/cobaltite-ir/src/library.rs::refused_routines` also takes a CHAIN literal whose name is a routine of the library (`libraries::what` Some) and which no program or entry of the run is found to be, with `libraries::chain_refused(library, name, is_given)` (below). It is **not** called by `lower`: its consumers are `cobaltite_interp::refused` (run start, `check --for run`), `emit/library.rs::library_refused` inside `Gen::all` (compile, `check --for compile`), and `cobaltite_java::lib` `routines` in `translate_lowered`, which runs after `chains_unsupported` (below), so Java refuses every CHAIN program with its own message first.
4. **At the statement, before any side effect** (run and compiled): the D3 flag (`Machine.unit_test`, `ctx.unit.is_some()`) refuses `not supported: CHAIN in a test run of cobaltite test is not yet executed: no page tells what the MFUnit runner does with CHAIN` (CALLS-1840).
5. **Look up the target.** Literal: the path of CALL's literal name: `run.program-names`, `CASE`/`FOLD-CALL-NAME` (HRCDRHCDIR3F names CHAIN), `MAPNAME`, `TRUNCCALLNAME` through the shared name helper `called_program`/`named_program(node, "CHAIN")` generalized with its `what`; `is_dynamic = !programs[program].calls_statically` (as CALL with a literal); `findings(programs, program, Wanted { by: By::Chain, ... })`. When the readings of a name without quotation marks disagree with `CASE` (point UCA082), the run settles the reading as for CALL (`settles_call`/`cbl_letters` with `has_phrase = otherwise.is_some()`, `in_capitals = None`, `prototype = None`; `LettersMeta { is_dynamic, has_phrase, in_capitals: None, prototype: None }`; the point message says `CHAIN of` through `By::Chain`). Item (alphanumeric `Kind::Text` only; another kind refused in lowering by `name_of_program`, a pointer item included): read at run time (bytes in the source encoding, EBCDIC names as CALL; `is_dynamic = true`); in compiled programs `%id = call i32 @cbl_chain_item(ptr %ctx, i32 {program}, ptr {name}, i64 {len}, i1 true, i1 {has_phrase})`, which converts the name, settles letters, calls `find_program(By::Chain)`, and on none checks the library routine and the entry point (below) and fails or returns `-1` for missing. Literal in compiled: `findings` at emit time (with `By::Chain`); `[Nothing]` calls `cbl_chain_no_program_check(ctx, program, name_global, len)` (UCA079 is not used) and goes to `otherwise` or `cbl_no_chain_program`; `[Program(id)]` goes to the target; `[Entry..]` emits `self.fail(entry text)` — a runtime stop at the CHAIN statement, not a compile refusal, as the run stops there (CALLS-1847); `[SeveralEntries]` emits `self.fail(several_entries(name))`, and `[SeveralPrograms]` emits `self.fail(several_programs(name))`, likewise; the `cbl_letters` switch handles disagreeing readings as in `call_program` (with `LettersMeta.by = By::Chain`).
   - Found a program `id`: step 6.
   - Not found: no UCA079 for CHAIN (a FUNCTION-ID is not a program name; CHAIN does not name functions); `lacks_routine(&name, "CHAIN")` (a routine of the library by item or at run: `chain_refused`, ON EXCEPTION not taken); an item of EBCDIC data whose byte is both a letter and a routine number goes through `number_for_letter(operand, name, "CHAIN")` (interp; compiled `cbl_chain_item` calls `ctx.number_for_letter(..., "CHAIN")`), which uses `refused_in_ebcdic` with `chain_refused(library, number, false)` and appends ` In an item with EBCDIC data the byte is also the letter {letter}.` (the `what` of the number has its book and page: for X"91", `a routine of the Micro Focus library (prcblr, Object COBOL 4.1)`; CALLS-1861); `entry_number(By::Chain, ...)`/`find_entry(By::Chain)` finds an ENTRY point → `CHAIN of NAME: NAME is an entry point of P, and the name of a chained program is that of its PROGRAM-ID paragraph (HRLHLHPDF806)` where P is the program which has that entry; several entry points end the run with `there are several entry points NAME`; else missing: `otherwise` Some → the phrase block, then after `END-CHAIN`, nothing cancelled and no data changed (CALLS-1799, 1800, 1849); `otherwise` None → run ends with `CHAIN: there is no program NAME` (CALLS-147).
6. **Check the target** (`cbl_chain_target` in compiled; `Machine::chain` in run): `id` is the chaining program (self), a contained program (`parent.is_some()`), or `arguments.len() != programs[id].parameters.len()` → refused with the self/contained/count text (the count text for 0 or more: CALLS-1839, 1841). `programs[id].returned_by_header()` Some → refused at the statement with `{name} gives back {R} with RETURNING, so it has to be called by another program` — run checks `returned_by_header`, compiled `meta.programs[id].returning`; for literal and item, also across sources (CALLS-1852, 1862). A plain `GIVING` in the header does not reach here: `Lowerer::header` sets `giving` only under `ByValue::GivingByReference` (RM), and Micro Focus lowering refuses `PROCEDURE DIVISION GIVING A` as an unsupported header (`not supported: procedure division giving a.`) and `PROCEDURE DIVISION USING X GIVING A` at its GIVING node (`not supported: giving a`) before any CHAIN (CALLS-1860); the MF `has_giving` case with call convention 1024 has `returning_is_first` and is covered by `returned_by_header`. For each parameter `n < count`: `Program::chain_parameter_size(n)` and `parameter_places[n]` Some, else refused `not supported: CHAIN cannot give a value to parameter {name} of {program}, whose kind and fixed length are not known (HRLHLHPDF620S007, HRLHLHPDF40F)` (CALLS-1859: OCCURS UNBOUNDED or no layout; in compiled `meta.programs[id].parameter_sizes[n]` for the check, and for a literal target with `None` the emitter emits `self.fail(text)` at the CHAIN statement instead of a slot of unknown size; the item target with USING is refused in lowering, so it never moves by an unknown size). Each argument against the target parameter: `cobaltite_ir::passed(rule, target, &target.by_value, i, argument, true)` must be `Ok`; a target parameter BY VALUE with an operand BY REFERENCE is refused with its text `{operand} is passed BY REFERENCE or BY CONTENT, but {target} has the parameter {name} BY VALUE` (CALLS-1863; in compiled emitted as `self.fail(text)` for a literal target). `find_program` and `find_entry` only return programs (`Named::is_program`), so a class, method or function is never found and there is no "not a program" refusal.
7. **Move the values (D1)**: [The values of CHAIN USING](#the-values-of-chain-using).
8. **Cancel all programs** (HRLHLHPDF805, HRLHLHPDF806: the chaining program and every COBOL program it called are cancelled). A chain-specific cancel-all, as `unload`/`ctx.unload` refuse active programs:
   - run (`Machine::cancel_all_for_chain`): for every program whose `Loaded` is not cancelled: `is_cancelled = true`, drop kept copies (`kept_copies`), `close_files(id)` (as CANCEL: no options, no declarative, rule `cancel_closes_externals`), define and forget its marks (`undefined.defines(own)`, `forget(own)`), `give_back` every address `owned_by(id)`, clear `sticky`/`altered`/`spare`; then run-unit state: `callers.clear()`, `given = None`, `has_stopped = false`, `letters.set(None)`, `outcome = Succeeded`, `for_calls = 0`, `returned_at`/`pending_*` None, `is_back`/`repeats`/`is_area_kept` false, `cics.left(0)`, object/class state cleared (`objects`, `class_objects`, `initialized`, `shared`, `delegates`, `dependents`). EXTERNAL and SQL are not touched because step 3 refused them.
   - compiled (`cobaltite_native::programs::chain_cancel_all`, called by `cbl_chain`): for every program with `called[id]` or `loaded[id]`: `renew[id] = true`, `sticky[id].clear()`, `forget_program(id)`, `undefined.defines(memories[id], size)`, `close_files(id)`, `give_back` of `storage.addresses.owned_by(id)`; then `callers.clear()` and the run-unit state as in run (settled letters reading reset, objects cleared). It does **not** touch `active`: every increment keeps its decrement (the callees' by `leaves_if_unwinding` during the unwinding, the leaving main's by `@main` after its `p` returns, see step 9). Zeroing `active` here would make later `cbl_came_back` underflow.
9. **Enter the new main.** run: `let base = self.load(id)?` (cancelled or new: first bytes and `set_initial`); `Frame { program: id, base, parameters: slots, returning: None, performs: empty, then: 0, local: base, copies: empty, declarative: None, again: None, ... }`; `self.current = frame`, `callers` is empty; `tell_addresses_at(None, &[])`; `next` returns `Ok(Some(programs[id].entry))` and `run_at` continues there. Main semantics follow: `Condition::Called` false; `EXIT PROGRAM` (`End::Leave { or: Some }` with `callers.len() == cics.depth()`) runs its continuation, no effect (CALLS-145); `GOBACK`/fall-off end ends the run with the program's RETURN-CODE or GIVING; `STOP RUN` ends with its own.
10. **Compiled: unwind, clear, dispatch, stop.** In `End::Chain` of program `i`: `call void @cbl_chain_unit_check(ptr %ctx)` (D3 only), then target resolution (step 5), `call void @cbl_chain_target(ptr %ctx, i32 {i}, i32 {id}, i64 {count})` (step 6 over `meta.programs[id]`: parent, parameters.len, returning, parameter_sizes; the emitter before the moves also emits `self.fail` for a literal target parameter with no size or BY VALUE that `passed` refuses), the moves (step 7) into `@chainarg{id}.{n}`, `call void @cbl_chain(ptr %ctx, i32 {id}, i64 {count}, ptr @chainptrs{id}, ptr @chainlens{id})` (step 8 and sets `chain_next` with the argument pointers), and `leave_function()`.
    - Unwinding: every CALL on the stack returns through `leaves_if_unwinding`; `cbl_unwinding` answers `LEAVES` while `ctx.chain_next.is_some()` (or CICS unwinds); `goes_to` runs `cbl_came_back` for its callee and `cbl_forget_copy`, then `leave_function()`. A called program which executed CHAIN is its caller's callee and gets its `cbl_came_back` there; the main program is not a callee of any CALL.
    - `@main` (when `has_chain`): after `cbl_start`, `cbl_memories`, alters, `cbl_unit_test` (which calls `@unit_enter`; unchanged), `cbl_parameters`: `call void @cbl_main_started(ptr %ctx, i32 0)` is implicit (`last_program = 0`), `call void @p0(ptr %ctx, ptr %pa, ptr %pl, i64 %n, i1 true, i32 -1)`, then `call void @cbl_came_back(ptr %ctx, i32 0)` — this clears the `active[0] = 1` which `Ctx` started with, whether p0 came back or left by CHAIN — then `br label %dispatch`. `%dispatch`: `%k = call i32 @cbl_chain_main(ptr %ctx)`; `switch i32 %k, label %end [ per program id ]`. `cbl_chain_main` **takes** `ctx.chain_next` (sets it to `None` before control goes to the next main, so `cbl_unwinding` is `GOES_ON` during it): if `Some(n)` it moves `n.args`/`n.lens` into `current_args`/`current_lens`, sets `main_program = n.program`, `last_program = n.program` and returns `n.program`; if `None` it returns `-1`. Case `id`: `enter_program(id)` (`cbl_enter` increments `active[id]`, memcpy `@first` when `renew`), `%c = call i64 @cbl_chain_arguments(ptr %ctx, ptr %ca, ptr %cl)` (fills `%ca`/`%cl` from `current_args`/`current_lens`), `%a = load ptr, ptr %ca`, `%l = load ptr, ptr %cl`, `call void @p{id}(ptr %ctx, ptr %a, ptr %l, i64 %c, i1 true, i32 -1)`, `call void @cbl_came_back(ptr %ctx, i32 {id})` (clears the `active[id]` that `cbl_enter` set, whether it came back or left by CHAIN), `br label %dispatch`. `%end`: `%last = call i32 @cbl_chain_last(ptr %ctx)` (= `last_program`) and a switch per program id to a block `stop{id}` which calls `cbl_stop(ctx, kind, ptr, len)` with `@sa{id}` and its kind/size when the program has GIVING or `@m{id}` at its RETURN-CODE address, kind and size; `unreachable`. `STOP RUN` keeps its own `cbl_stop` with the current program's area. So the exit status is the last program's, with its own kind and size (CALLS-1804 to 1806). A chaining main which executes CHAIN again runs the same path; its `active` was set by `cbl_enter` and is cleared by the dispatch case after it returns.
    - Thus after CHAIN all `active` are 0: each callee by `leaves_if_unwinding`, the old main by `cbl_came_back` in `%dispatch`/entry. A CALL of the former main by the chained program (CALLS-1796, 1803) finds `active[0] == 0` and `renew[0] == true`, and starts it at its first bytes.

### The values of CHAIN USING

**CHAIN USING does what MOVE from the item to the parameter does, in run and compiled, by one function.** `HRLHLHPDF806` (VC 11.0 ja) moves the value of each operand to the parameter; the rules are those of MOVE (`HRLHLHPDFA02`, ED 2.1 en) with the directives of the chaining program.

- **The group rule.** "Any move that is not an elementary move is treated exactly as if it were an alphanumeric to alphanumeric elementary move, except that no conversion of data ... takes place" (`HRLHLHPDFA02`): with a group on either side the parameter gets the bytes, filled with spaces or cut at the right. A part of a group (`A(2:3)`) is an alphanumeric item, no group.
- **What the page refuses for MOVE, CHAIN refuses**, with the words of MOVE. What the page allows and only our MOVE does not do yet goes on at CHAIN as before: characters and numeric-edited items to COMP-1 and COMP-2 ("Yes/4b" in the table of `HRLHLHPDFA02`), a binary number to an external floating-point item, an object reference to an object reference ("of the same type", CALLS-2023 to CALLS-2025, CALLS-2027). A point of the policy (UAR021, UDI033) is refused by default and can be accepted by its code.
- A level 66 which renames several items is a group, and one which renames a single item has the attributes of that item, a group too (`HRLHLHPDF40L`, ED 2.1 en).
- The refusals are at the statement. A MOVE stops the program before it runs; a CHAIN which is not reached stops nothing, and what was displayed before it stays.

#### One function

The new module `moved.rs` of `cobaltite-ir` has it. It takes no `Lowerer`: the files of a run are lowered one by one and joined, so the parameter is not known when the CHAIN is lowered, and the items are not known where it is executed.

| Name | What it is | Made by |
| --- | --- | --- |
| `Traits` | what MOVE asks of an item and its `Place` does not tell: `is_group` (the closure of that name in `move_to`) and `is_plain_group` (`national.rs`), which both ask `is_group_item` below, `sends_group` (`is_group_of`), `is_binary_char` (`is_binary_char_to_double`), `is_comp_5` (usage COMP-5 and a numeric picture: `is_cut_comp_5` without its question for the directive), `in_table` (the kind for the table of MOVE, below) | `Lowerer::traits(&Place)`, the only place which asks the items |
| `MoveRules` | the settings which a MOVE at this statement asks: Micro Focus or not, `sign_discard`, `rm`, `nchar`, `cuts_comp_5_moves`, `mf_eight_bytes_have_18_digits()`, `settings_at(s)` for `de_edit_ignores_picture` and `host_num_move`, `spaces_zero` as it is at the statement, `is_ebcdic`, and the table `moves` (`Pairs`) | `Lowerer::move_rules(s)` |
| `of_items(from, to, rules, policy)` | `from` and `to` are a `Place` with its `Traits`. One of three answers: `Moves` with the two kinds for the runtime, and whether the sender has to be all digits (`DE-EDIT"1"`); `NotInMove` with the same and the words of MOVE, for what the page allows and the runtime does; `Refused` with the words | `move_to` for each receiver of an item; `of_chain` |
| `stops(from, rules, policy)` | the conditions at which the statement ends before it moves, each with its words: `HOST-NUMMOVE`, with `SPZERO` its own | `check_moved`; `of_chain` |
| `cut_number(from, to, rules)` | the packed number through which a COMP-5 receiver gets its value with `TRUNC"ACU"`; none if a group is sent | `cut_numbers`; `of_chain` |
| `is_comp_5(item, kind)`, `packed_number(n)` | the two questions of the cut, for who has a `DataItem` and no `Place`: whether the item is a `COMP-5` number with a numeric picture, and the packed number for it | `Traits::is_comp_5`; `cut_number` |
| `of_chain(from, to, rules, policy)` | all of it for one operand: `Value { stops, from, through, to }` | `chains::values` alone |

`of_items` does these steps in this order, which is that of `move_to` today; they leave `move_to` for an item as the sender:

1. `binary_to_characters`. 2. `dbcs_move` with `nchar_move`; a DBCS move keeps both kinds and skips 3 to 6. 3. The group rule: `raw`, `is_wide`, and the exception of `SIGNDISCARD`. 4. `DE-EDIT"1"` to a numeric or numeric-edited receiver (`digits_as_they_stand`). 5. `RM` (`right_text_with_rm`): characters to a number of USAGE DISPLAY as to `RightText`, to another number refused. 6. `can_move`, which `check_move` has the words of. 7. `digits_of_eight_bytes`. 8. The shorter item to a DBCS item of an unknown code page.

- **`NotInMove`** is for exactly these pairs, neither side a group, whichever step refuses them: `Text`, `RightText` or a numeric-edited item to `Floating`; `Number` to an external floating-point item, which step 1 (BINARY-LONG) or step 7 (UAR021) refuses. The steps are gone through first, as today, and give the words; `only_not_in_move` then looks at the pair alone, so the order of the steps is the same for every pair. `move_to` makes the error of today of it, `of_chain` moves. A MOVE which is done later turns `NotInMove` into `Moves` in one place.
- All else is `Refused`, also what neither does yet: characters to an external floating-point item (CALLS-1901), a floating-point item to characters. So is a numeric-edited item to `Floating` with `DE-EDIT"1"` whose picture always has another character than a digit: UDI033, as at any number (CALLS-2034).
- Two object references are `Moves`: `move_one` refuses a written MOVE of one before, and what gives one to the parameter of a section goes through `move_to` as well.
- **`is_group_item(program, item, rules)`** is one function for "is this item a group": `item.is_group()`; for a level 66 of several items yes; for one of a single item that item, again. The first two are what `is_plain_group` has today, the closure in `move_to` has only the first. It asks the rule `run.renames-moves`: `"group"` for all dialects but GnuCOBOL, which has `"alphanumeric"`, as cobc 3.2 takes a level 66 so (NUM-788): there `is_group` is the first alone, and `is_plain_group` as today. A rule file which does not have the rule is refused only where it decides.
- **Who asks whether a level 66 is a group.** A level 66 of a group has "all of the attributes" of the group (`HRLHLHPDF40L`) and "is an alphanumeric group item" (Enterprise COBOL 6.4 Language Reference, PDF p. 257), so each caller of `is_plain_group` and `is_group_of` gives it the result of the group. One of several items was a group there before; for one of a single group each asks the rule first, `needs_plain_group`:

| Place | What it decides | Level 66 of a group |
| --- | --- | --- |
| `move_to`, `INTO` (`sent_by_into`), CHAIN USING | bytes or a conversion; asked by `needs_renames`, for one of several items too | NUM-786, 787, 796, CALLS-2043 |
| `move_bits` | the bytes, or the characters `0` and `1` | the bytes (NUM-793) |
| comparison with a national item, or a DBCS one of an unknown code page (`conditions.rs`) | bytes or a conversion | not equal, as the group (NUM-790) |
| comparison with an item of class DBCS (`check_micro_focus_dbcs`) | refused or not | compared (NUM-791) |
| `DBSPACE"MIXED"` (`texts`) | whether the page defines the comparison | defined (NUM-792) |
| comparison with a bit data item, `REPLACING BOOLEAN` (`bits.rs`) | UDT056 | refused (NUM-794, NUM-795) |
| `GIVING` of `STOP RUN`, `EXIT PROGRAM`, `GOBACK` (`item_in_system_area`) | which sizes fit; the bytes as COMP-5 | CALLS-2046, CALLS-2047; for the caller of 4 bytes no change (CALLS-2048) |
| class condition and `ZEROLENGTHFALSE` of a group of length 0 | | none: what is renamed has no variable size (`HRLHLHPDF40L`), and no level 66 has the length 0 |
| comparison with a number or characters | | the same by both values (NUM-789) |
- **`move_to` keeps what is for literals, figurative constants and functions, and the steps for GnuCOBOL.** For an item they change neither kind before step 6: `is_native_number` asks for a number, and a group has made the receiver text. The helpers which literals need too (steps 2, 5 and 6) become functions of `moved.rs` which both call; there is no second copy. `check_move` stays where it is, with its other callers.
- **Texts instead of errors.** The functions give a `String`; `move_to` puts it at the receiver as today, CHAIN at the statement.
- **`stops` and `DE-EDIT"1"` compare with bytes** which `charset::local` makes today while the program is lowered. In `moved.rs` they come from `is_ebcdic`, as LLVM is written outside that charset.
- **UAR021** is decided in step 7 with the policy given. `move_to` notes the acceptance as today.
- Statements which store by `move_checked` or `move_to` ask the same functions without a change of their own, those still to come too. A rule added to `of_items` reaches MOVE and CHAIN.

**The table of kinds.** MOVE asks one more thing: `check` finds pairs which its table forbids ("A is numeric, so it cannot be moved to P, which is alphabetic"), and an error of check stops the run. `move_to` does not ask it, and does not begin to. `of_chain` asks it first. The question and the words become one function of `cobaltite-semantics` (`moves.rs`), `refused(table, (text, kind), (text, kind)) -> Option<String>`, taken out of `Checker::move_item`, which calls it for its `Some(false)`; `in_table(program, item, has_part)` gives the kind as `Checker::operand` does (a part is alphanumeric; none for level 66, a boolean item and an object reference). A pair which not all compilers can move (`None`) is a remark in check and nothing here.

`of_chain`, in order: an object reference on one side only (`A is an object reference, which is set with SET, not moved`; `P is an object reference, which only SET, INVOKE and conditions can have`, the words of `move_one` and `target`), two of them move their bytes, the table, `cut_number`, then `of_items` to the packed number or the parameter, and `stops`. A pointer as the parameter gives the words of the table, or those of `check_move` where the table is silent.

#### What the IR has more

- `Program::parameter_places: Vec<Option<Described>>`, `Described { place: Place, traits: Traits }`. `Lowerer::parameter_places` fills both, in the program which has the parameter, so a parameter from another source file and one in WORKING-STORAGE after `CHAINING` are told as any other. Readers: `chain_parameter_size`, `chains::values`, and the test `micro_focus_chain.rs`.
- `End::Chain` gets `moves: Box<ChainMoves>`, `ChainMoves { senders: Vec<Traits>, rules: MoveRules }`. `counted` in `statements.rs` builds the end again and hands it on; `show.rs` does not print it. The other readers of `End::Chain` take `..`.
- Nothing in the meta of compiled programs, no new function of the runtime library: USING has a literal name, so LLVM knows the target while it writes. `VERSION` stays.

**The sender is described as one of MOVE.** `chain_using` still asks `argument_of`, whose refusals stay, and then takes the place of `sent_value` in place of its own: `argument_of` gives a group with OCCURS DEPENDING ON its longest length (`Length::Passed`), MOVE that of its occurrences (`Length::Sent`), which JUSTIFIED and an edited parameter show (CALLS-2013).

**A parameter with OCCURS DEPENDING ON** gets its longest length, wherever the number is. Is it in the group, the page says so; is it outside, "only that part of the table area that is specified by the value" is used (`HRLHLHPDF40F`), and the value comes with this CHAIN, as another parameter before or behind, or with the first values of the chained program. The group is filled from the left, so the occurrences which the number tells have the same bytes either way, and those behind it are unpredictable by the page: nothing has to wait for the number (CALLS-2044, CALLS-2045).

#### A parameter which a longer record redefines

**The MOVE goes to the parameter, not to the longer record over it, and the storage ends where what was passed ends.** `01 P PIC 9(3)`, `01 Q REDEFINES P PIC X(10)`, `USING P`: CHAIN USING 123 gives P 3 bytes, `123` (CALLS-2049). A use of Q beyond the storage stops the run as it does after a `CALL` with an argument of 3 bytes: `Q goes up to byte 10, but the program was called with something of 3 bytes` (CALLS-2050).

**How long the storage is**

| The MOVE to P | Storage | Examples |
| --- | --- | --- |
| copies characters from the left: the kind for the runtime is `Text`, as for PIC X and PIC A and with a group on either side, or it is DBCS to DBCS, not JUSTIFIED | the longer of P and the operand, but no more than the longest record | operand X(10) `abcdefghij`, P X(3), Q X(10): P `abc`, Q `abcdefghij`, as today (CALLS-2060); operand X(5): Q(1:5) is there, Q as a whole is not (CALLS-2061) |
| makes another value: a number, a numeric-edited, alphanumeric-edited or floating-point item, JUSTIFIED | P | operand 9(5) `00123`, P 9(3), Q 9(5): P `123`, Q stops (CALLS-2062) |

- Where characters are copied from the left, P has the same first bytes whether the MOVE fills P or a receiver as long as the operand, so one MOVE to the whole storage gives both. Behind P stand the characters which the MOVE makes of the operand, as far as the operand has bytes: of characters and groups what is there after a CALL, of a number its digits, so that SIGN SEPARATE leaves a blank at the end, and COMP ends the storage before its digits end (CALLS-2062).
- Where another value is made, nothing tells what would be behind P: neither the operand's bytes nor blanks.
- The length of the operand is that of the statement: a part `A(1:N)` and a group with OCCURS DEPENDING ON have the length of now.

**Ground.**

- "The chain operation moves the value from each data item referenced in the USING phrase ... to the data item referenced by the corresponding data-name in the USING phrase of the PROCEDURE DIVISION header" (`HRLHLHPDF806`, ED 2.1 en): the receiver is P, not what redefines it.
- "If this description defines a greater number of character positions than the corresponding data item in the activating element, unpredictable results can occur" (`HRLHLHDPF602`, the same words in `HRLHLHPDF902`; CHAIN has the general rules of CALL, `HRLHLHPDF806`). The corresponding data item is the operand. So a Q longer than the operand is what the page calls unpredictable, and a Q which is no longer than it is not.
- Ours: a Q no longer than the operand, where another value was made. The page does not call it unpredictable, and tells no contents either.
- Ours too: the stop is the one which `run`, compiled programs and Java have for every storage which is shorter than its description, after CALL and for the first program. There is no new registered point and no new words.

**What the storage of the longest record does today.** The storage has the size of `Program::parameter_sizes`, and the MOVE gets all of it as its receiver; the runtime writes a value over the whole receiver it is given.

- Of 19 kinds of parameter 7 show a wrong value in P or stop with error 163 (`PIC 9`, `S9`, `SIGN SEPARATE`, COMP-3, COMP, COMP-X: `000`, `000+`, X"0000"; and JUSTIFIED: blanks), 5 end in an internal error (COMP-1, COMP-2, external floating point, numeric-edited, alphanumeric-edited), 2 are right by chance (COMP-5, BINARY-LONG, whose lowest byte comes first), and 5 are right (characters and groups).
- **Q shows the value of the MOVE over the longer record**: `0000000123` in Q PIC 9(10), blanks behind characters. Programs which read the parameter through Q run today, whatever P is.
- A parameter in WORKING-STORAGE (`CHAINING`) is right, as its size is that of its own place.

**Change**

- `moved::Value` gets `size`, that of the parameter (`parameter_places[n].place.size`), and `most`, the longest record, where the first row of the table holds (`to` is `Kind::Text`, or `Kind::Dbcs` with the form `Left` on both sides) and that record is longer. `of_chain` fills both, for `run` and compiled programs. The storage has `size` bytes, or with `most` the length of the operand, not less than `size` and not more than `most`.
- `Machine::chain` takes the length of each value which was made for its slot.
- Compiled programs know the length of the operand only at run time: `chain_to` computes it, gives it to the moves and stores it in `@chainlens{id}`, which `cbl_chain` reads at once, so a second CHAIN to the program has its own length (CALLS-2061). That is so only for a target with a parameter under a longer record (`is_under_longer_record`): for all others `@chainlens` stays a constant and no code is added. `@chainarg` and `@chainnew` keep the size of the longest record, which is enough for each.
- `chain_parameter_size` and `parameter_sizes` stay as they are: they tell whether a size is known (`None`: CALLS-1859, CALLS-2064) and how much room there has to be, and `reach_behind` needs the longest record for a `CALL`. A group with OCCURS DEPENDING ON has its longest length in `parameter_places` (`Length::Returned`), so CALLS-2044 and CALLS-2045 stay.
- Beyond the storage the bytes are outside the range of the parameter: in `run` by `range`, in compiled programs by the length which `@main` passes. Each use asks it, also STRING, INITIALIZE and INSPECT (CALLS-2063), and nothing is written then.

**Every other place which gives a parameter its value** writes by the item, or writes nothing (tried, or read where it says so):

| Place | What it writes | By which size |
| --- | --- | --- |
| first program of a run, `[[parameters]]`: `make_parameters` of the interpreter and `fill_parameters` of compiled programs, Java | the value | the record of the parameter without what redefines it (`given::parameter_record`): `123`, and Q stops with the same words, in the three ways, Micro Focus and IBM (CALLS-2057) |
| the same, `parm` and `COMMAND-LINE-LINKAGE` | a length and the text | as long as the text; no item is asked (read) |
| the same, PCBs of IMS, `cics.commarea` | their own storage | the mask; the length of the COMMAREA (read) |
| `CALL` BY REFERENCE and BY CONTENT, `ENTRY` | nothing: the storage, or a copy, is that of the argument | the argument (CALLS-2058; `ENTRY` tried) |
| `CALL` BY VALUE | the argument, in the system area | the argument (tried) |
| `CALL` with an argument converted by the header (`converted_argument`) | the value | the formal parameter (read) |
| `INVOKE` BY REFERENCE and BY CONTENT | nothing, as `CALL` | the argument; P is right and Q stops in the same words (tried by the reviewer; no row of its own, as it is the storage of CALLS-2058) |
| a user function | a copy with the size of the parameter | the parameter; a longer record over it is refused: `the function F has Q, which is longer than the parameter P` (tried) |
| a parameter in WORKING-STORAGE or the FILE SECTION, by CALL or CHAIN | the bytes of the parameter | the item (CALLS-2055) |
| `CHAIN` in Java, to an entry point, to a program compiled apart | | refused; one run is one compilation |

**What stops or changes** (Micro Focus, `run` and compiled programs)

- **The rule: a program stops where it uses the longer record beyond what was passed to it**: beyond the operand where characters are copied, beyond the parameter where the MOVE makes another value. This holds for every kind of parameter and every use, a read, a change, or passing it on beyond the storage. A program which does not come to such a use runs.
- P itself has the value of the MOVE, for every kind.

| For example | Before | Now | Remedy, tried in run and compiled |
| --- | --- | --- | --- |
| P PIC 9(3), COMP-3, COMP-1, ZZ9 or JUSTIFIED with a longer Q; the program uses P | a wrong value, error 163 or an internal error | the value of the MOVE | |
| P PIC 9(3), Q PIC 9(10), CHAIN USING 123, `DISPLAY Q` | `0000000123` | the run stops at the `DISPLAY` | `MOVE P TO N`, an item PIC 9(10), and use N: `0000000123` (CALLS-2059). To let P redefine Q is none for a number: P is then `000` |
| P PIC X(3), Q PIC X(10), an operand PIC X(5), `DISPLAY Q` | `abcde` and blanks | the run stops at the `DISPLAY` | name the longer record in the header and let the shorter redefine it: `01 Q PIC X(10). 01 P REDEFINES Q PIC X(3).`, `USING Q` (CALLS-2054) |
| P PIC X(3), Q PIC X(10), an operand PIC X(10) | `abcdefghij` in Q | the same | |

Told in `docs/using/calls.md`, "Programs whose CHAIN USING stops or gives another value", in the two tables there, as the rule with these examples and the message, and `docs/using/other-results.md` in the row of CHAIN (en, zh, ja). A test runs the examples which stop and both remedies.

#### At the statement

`cobaltite_ir::chains::values(programs, caller, id, arguments, moves) -> Result<Vec<Value>, String>` has every refusal which the programs tell, in this order: the chaining program itself, a contained program, the number of operands, `RETURNING`, for each parameter its size and BY VALUE (as today), then `of_chain` for each operand. `Machine::chain` calls it when the target is found, `chain_to` of `emit.rs` when it writes the CHAIN; their own checks go. `cbl_chain_target` stays for a name in an item, which has no operands.

1. The target is looked up. `ON EXCEPTION` for a missing program is taken before anything looks at the operands (CALLS-2038).
2. `values`: a refusal ends the run here, whichever operand has it, before the value of any operand is read (CALLS-2040). It is not one for `ON EXCEPTION`.
3. For each operand in order: what is known and defined of it, as today; its `stops`; then its value, into a buffer of its own which has zeros. With `through` the value goes to the packed number, which has the name of the parameter in messages, and from there on. Error 163, digits which would be cut and COMP without a value (CALLS-1858) are found here.
4. **When all values are made**, they go to the storage of the new run unit. A sender can lie there: a chained program chains on with its parameters, or one which it called does, back to it (CALLS-2018, CALLS-2019).
5. Cancel and start, as in the next step of the list above.

- `TRUNC`/`NOTRUNC`, `SPZERO` of the block and `invalid_zoned` of the run count in the runtime as for any MOVE.
- COMP without a value counts in run only, as `Gen::all` refuses a compiled program with it.
- The overlap rules of MOVE (`byte_moves`, `fills_forward`, `moved_over`) never apply: a value is made in a buffer of its own.

| | Run | Compiled |
| --- | --- | --- |
| buffer (3) | a `Vec<u8>` for each operand; `chain_slots` is called after the last one | a global `@chainnew{id}.{n}` beside each `@chainarg{id}.{n}`, of its size; `@chaincut{id}.{n}`, digits / 2 + 1 bytes, for a parameter with `is_comp_5` |
| `stops` | `Machine::condition` | `Gen::condition`, `fail`, and a new label |
| move | `move_to` of the runtime with `Value::from`, `through`, `to` | `cbl_move_from` and `cbl_move_to` with these kinds |
| last step (4) | the bytes are copied and `defines` is called | for each: `cbl_move_from` and `cbl_move_to` with the kind `Text` on both sides, which copies the bytes and forgets old marks |

**UAR021.** The parameter is not known when the policy tells its warning. So an accepted level is told, once, for each source with a CHAIN USING PIC X(8) COMP-X or COMP-5 whole, where the point holds, also if the parameter is a number (CALLS-2026). The refusal is told only at the statement, for a parameter with characters.

#### What stops or changes

Only Micro Focus, `run` and compiled programs; Java refuses CHAIN. The guide has it with the remedy, `docs/using/calls.md`, "CHAIN".

| Programs | Before | Now | Remedy, tried in run and compiled |
| --- | --- | --- | --- |
| a number with decimals to PIC X, JUSTIFIED, alphanumeric-edited | its digits, `15 ` | stops (No/3c) | an item `-(4)9.99` between, which shows sign and point; for the digits alone an item PIC X which redefines the number |
| a number or numeric-edited item to PIC A | its characters | stops (No/3b) | an item PIC X between |
| PIC A or an alphanumeric-edited item to a number, an edited number or floating point | the number, if it has digits | stops (No/3a) | an item PIC X between |
| BINARY-CHAR to BINARY-DOUBLE to PIC X, an alphanumeric-edited item or a group (a numeric-edited one runs) | digits | stops (`HRLHLHPDFA02`, BINARY-CHAR) | to characters an item between which has all digits of the type: PIC S9(3) for BINARY-CHAR, S9(5) for BINARY-SHORT, S9(10) for BINARY-LONG, S9(19) for BINARY-DOUBLE, and with UNSIGNED 9(3), 9(5), 9(10), 9(20); the parameter at least as long. They are one or two digits more than before, and the largest values, which stopped before, go through; to a group the operand as an item of a group, which has the bytes |
| PIC X(8) COMP-X or COMP-5 to characters, from Visual COBOL 4.0 on | 18 digits | stops with UAR021 | an item PIC 9(20) between, which has every value; PIC 9(18) shows the 18 digits of before and loses the first two of a larger one; or `UAR021=unguaranteed` |
| an object reference to PIC X | runs | stops | none: there is no value |
| a DBCS item to a longer PIC X; a number to a DBCS item | runs | stops (No/4e; the pages on padding conflict) | a parameter of the same length; PIC X as the parameter |
| `RM`: characters to COMP, COMP-3, COMP-5 | the number | stops, as MOVE does | `FUNCTION NUMVAL` to an item |
| `DE-EDIT"1"`: an edited item with other characters than digits to a number | the number | stops with UDI033 | `FUNCTION NUMVAL` to an item, with its sign and decimals |
| `HOST-NUMMOVE`, also by `DIALECT"OS390"` and the like: a DISPLAY number with other characters | the characters, or error 163 | stops with the words of MOVE | give the item a value, or ask `IS NUMERIC` first |
| a number to a group; a group, or a level 66 of several items or of a group, to a number or an edited item | digits, a lost sign, or error 163 | the bytes | the item of the group as the operand, if the number was meant |
| COMP-1, COMP-2 or an external floating-point item to a group, a group to the latter | an internal error, or "not yet" | the bytes | |
| a group with OCCURS DEPENDING ON to a JUSTIFIED or edited parameter | with the space of all occurrences | only those there are | |
| `RM`: characters to PIC 9 DISPLAY | `0012` | `  12` | |
| `TRUNC"ACU"`: too many digits to COMP-5 | kept | cut to the picture | |
| a chained program which chains on with its parameters in another order, or whose called program chains back to it | one value twice | each its own | |

**MOVE changes too, for a level 66 of several items or of a group**, in run, compiled programs and Java, in every dialect but GnuCOBOL (NUM-786 to NUM-789): moved to a number or an edited item it gave the number, or stopped with error 163, and gives its bytes now; a number moved to it gave its digits and gives its bytes. The dialects beside Micro Focus and IBM say the same of a level 66 with THRU (X3.23-1985, FIPS 21-2 PDF p. 271; RM/COBOL 12 Language Reference, PDF p. 151; Fujitsu b1wd-3304-05enz0, PDF p. 204; Hitachi 3021-3-605-60, PDF p. 90, by COBOL2002): a case each for ISO 1985, RM/COBOL and Hitachi, and for Fujitsu, which is not executed, in the lowering. No test of the repository has such a MOVE. `docs/using/move.md` tells it, with the item below the level 66 as the remedy, and `docs/using/other-results.md`.

#### Docs and tests of the values

- `docs/using/calls.md`, "CHAIN" (en, zh, ja): the sentence on `USING` gets the group rule and names `HOST-NUMMOVE`, `RM`, `TRUNC"ACU"`, `DE-EDIT"1"` and `SIGNDISCARD` of the chaining program; the table above as "Programs which stop or show another result", with the messages and the remedies; an example with `BINARY-LONG` to `PIC X(12)` which stops, and its remedy over `PIC S9(10)` which runs, with the item for each of the four types and for UNSIGNED as in the table, in `guide_chains.rs`; and that `check --for run,compile` tells the certain ones, with the ID.
- `docs/using/other-results.md`: a row for CHAIN USING beside those of `WRITE ... FROM` and `READ ... INTO`. `docs/dialects/compatibility/option-effects.md`: CHAIN USING at `HOST-NUMMOVE` and `TRUNC"ACU"`. `docs/unspecified-behaviour.md`, UAR021: `CHAIN USING` beside `MOVE`. `docs/using/json.md`: the ID, and in "What run, compile and java refuse" that `check.calls.chain` is told only with `--for`, without `refused_by`.
- The rows CALLS-2010 to CALLS-2045 are cases of `chain_values_cases.txt` (`call_cases.rs::chain_values_cases`), several for a row: `calls-2010-packed` is one of CALLS-2010; CALLS-2026 is run with `UAR021` at `unguaranteed` too. CALLS-2080 to CALLS-2091 are tests of `check_for.rs`, whose `chain_runs_and_compiles_but_not_java` stays as it is.
- MOVE itself: the tests of `cobaltite-interp`, `arithmetic_cases`, `strings_cases`, `directive_cases` and `three_ways` show that no other MOVE changes; NUM-786 to NUM-789 are cases of `level_66_cases.txt` (`call_cases.rs::level_66_cases`), one for each dialect.

### What check tells of a CHAIN

**`check --json --for run` or `compile` tells an error at each CHAIN by a literal which is certain, by the files given, to end a run that gets there.** "Certain" means: for the files which this check was given, as they are the programs of the run. The commands do not refuse the program for it: a run starts, and one which does not get to the CHAIN ends as it should (CALLS-2083).

- **One function**: `chains::certain(programs) -> Vec<(usize, Position, String)>` goes through every `End::Chain` with a literal name, asks `findings`, and only where that gives exactly one finding:
  - a program: the refusal of `chains::values`, the function which the run asks, so check has no list of its own;
  - an entry point: `chain_entry`, which `chain_finding` of `emit.rs` gives too. Within one source the lowering tells it before, and there is then no program to look at, so nothing is told twice.
- **Several programs or several entry points of the name are the warning which `CALL` has**, `run.program.shared-name`, exit code 0: two files can each bring their own copy, and a run be given one of them (CALLS-2091). `shared_names` of `conventions.rs` goes through `End::Chain` with a literal too, with `By::Chain`, and has its text and reason. `is_by_as` stays false for a CHAIN, so that `refused_calls` refuses no program for it which runs today.
- **Nothing is told** of a program which was not given (as for CALL), a name in an item, a name whose two readings with CASE do not find the same (CALLS-2085), and what depends on the value: error 163, digits which would be cut, `HOST-NUMMOVE`, `DE-EDIT"1"` with a picture that can be all digits, COMP without a value. A MOVE tells nothing of these either.
- **A CHAIN which `chains::refused` gives is left out**: CICS, EXTERNAL, SQL, the name of a file. The commands refuse it before the run and tell that (CALLS-2086).
- **The diagnostic**: severity `error`, kind `problem`, ID `check.calls.chain` (`ids::CALLS_CHAIN`, "a CHAIN whose program or parameters the statement cannot have, which ends a run that gets there"), behind `CALLS_LITERAL`. The text is that of the run with `; a run which gets to this CHAIN ends there` behind it. The position is that of the statement in its file. No `refused_by`, and `for.run.refused`, `for.compile.refused` and `complete` stay as they are: `not-executable` as an error is what cannot be executed (`docs/using/json.md`). It is `check.calls.passing` for CHAIN: a certain mistake of a statement.
- **Where**: `refusals.rs`, beside `shared_names`, once for run and compile together, whichever is asked. `add` gives the number of failures in place of `is_refused`: one if a command refuses, and one for each of these, so the exit code is 1. `Told::warn` puts them in; they are not among `Told::wrong`, so no refusal of Java is withheld for them.
- **Without `--for`**, and with `--for java` alone, nothing is told: check does not lower a program then, and Java refuses each CHAIN itself (CALLS-2088). `lint`, the language server and the graph do not have it.
- An exact duplicate (one CHAIN lowered in two blocks) is told once: program, position and text.
- **Exit code**: 1 where a CHAIN of the files given is certain to end the run, also one which is not reached (CALLS-2083); 0 with the warning alone.

### Readers of `End::Chain`

| Place | What it does with `End::Chain` |
| --- | --- |
| `crates/cobaltite-ir/src/ebcdic.rs`, the arm of ends without conversion | in that arm: no literal data in the end |
| `crates/cobaltite-ir/src/checks.rs` (`of_end`, `uses_of_end`) | like `End::Call` without returning: `call_uses` (arguments read), `told(program)`, each argument place `Known`; the phrase block is checked as a block |
| `crates/cobaltite-ir/src/hostfd.rs` (returning arm, argument arm) | returning: none; arguments are read places (UFI039 reach) |
| `crates/cobaltite-ir/src/looked_at.rs` | program item and arguments as used places |
| `crates/cobaltite-ir/src/undefined.rs` (`uses`, `call_uses`, `called`, `is_value`, `call_forgotten_before`, traversal of `reaches`) | arguments read (defined check as MOVE sender); `called()` returns None (no callee changes the chaining program); `is_value`, `is_call`, `call_forgotten` are false; traversal pushes only `otherwise` (no `then`; None ends control like Stop) |
| `crates/cobaltite-ir/src/debugging.rs` | argument places at the statement for USE FOR DEBUGGING |
| `crates/cobaltite-ir/src/show.rs` | prints `chain <program> using <arguments>` and `or go to <otherwise>` |
| `crates/cobaltite-ir/src/statements.rs` (`counted`) and lowering (`self.cases = Cases::yes("exception")`) | the `Cases::Two(y, _)` arm gives the `otherwise` block the `exception` coverage edge; CHAIN without a phrase has no case |
| `crates/cobaltite-ir/src/conventions.rs` (`shared_names`, `open_letters`, `refused_calls`) | S3: no static refusal or warning for CHAIN names in this slice (arms match only `End::Call`); at run time `find_program`/letters still end the run for several programs or a disagreeing name |
| `crates/cobaltite-ir/src/programs.rs` (`findings` caller, routine warnings) | no static call edge for Chain; literal routine refusal comes from `refused_routines`, not the pre-run warning |
| `crates/cobaltite-ir/src/library.rs` | byte-file status following and `byte_file_call` are about CALLs that return (no Chain); `refused_routines` gains the CHAIN literal branch |
| `crates/cobaltite-ir/src/calls.rs` | scans of `End::Leave` GIVING / CALLs: Chain is not one |
| `crates/cobaltite-interp/src/lib.rs` (`next`) | `End::Chain` arm calls `Machine::chain`; the end-of-block checks run before it as for any end |
| `crates/cobaltite-interp/src/library.rs`, `mq.rs`, `opentp1.rs`, `unknown.rs` | `let End::Call … else` patterns and the OpenTP1 ends list: Chain is treated as an end of the run like `Stop` (`opentp1::after_tpreturn` adds Chain only as not allowed after TPRETURN, as any statement; `unknown.rs` has no arm of its own, `ir::unknown::end_places` goes through `checks::of_end`) |
| `crates/cobaltite-llvm/src/emit.rs` | `End::Chain` → `chain_program` (steps 5-10); `%main` branch of `End::Leave` and `Condition::Called` work because the new main is called with `i1 true` |
| `crates/cobaltite-llvm/src/emit/undefined.rs`, `emit/mq.rs`, `emit/library.rs` | `check_used`/`knows` for the arguments; no MQ action; `library_refused` picks up CHAIN literal routines through `refused_routines`; `cbl_chain`/emit refuse nothing else |
| `crates/cobaltite-llvm/src/lib.rs` (`compile`, `refused`) | both go through `Gen::all`, which adds `chains::refused` errors (so `check --for compile` and compile share them) |
| `crates/cobaltite-java/src/lib.rs` and the matches in `areas.rs`, `assigned.rs`, `calls.rs`, `data.rs`, `executed.rs`, `filled.rs`, `letters.rs`, `library.rs`, `looks.rs`, `missing.rs`, `nest.rs`, `pointers.rs`, `procedures.rs`, `reach.rs`, `repeated.rs`, `sharing.rs`, `sql.rs`, `statements.rs`, `undefined.rs`, `unit.rs`, `unknown.rs` | `chains_unsupported` refuses before any analysis; the compiling arms treat `End::Chain` as terminal, not returning, name not a call, arguments read where reads are recorded; `statements.rs` returns the Java refusal at the place as defense |
| `apps/cobaltite-cli/src/refusals.rs` (`check --json --for run,compile,java`) | `chains::certain` ([What check tells of a CHAIN](#what-check-tells-of-a-chain)); lowering errors (including `chains::refused` at end of lower), `cobaltite_interp::refused` for run and `cobaltite_llvm::refused` for compile give no `run.program.not-executable` for a CHAIN program; for java the one `not-executable` error is `not supported in Java: CHAIN is not executed yet` |
| `apps/cobaltite-cli/src/coverage_java.rs`, `flow_trace.rs`; `crates/cobaltite-terminal/src/lib.rs`, `unix.rs`; `apps/cobaltite-gui/src-tauri/src/run.rs` | matches on `End`: Chain as an end without return (flow trace: arguments read, control ends or goes to `otherwise`; no edge) |
| semantics, lint, graph, analyze | unchanged in S1 (S3) |

### Refusals

| When | Words (place of the builder) | Place | Page |
| --- | --- | --- | --- |
| dialect whose `chain` rule is `refused` | `not supported: chain …` (lowering fallback) | lowering | HRLHLHPDF806 is MF |
| CHAIN of itself, literal in the source | `CHAIN of {name}: the program which CHAIN passes control to can be any program except itself (HRLHLHPDF806)` | lowering | HRLHLHPDF806 |
| CHAIN of a contained program, literal | `CHAIN of {name}: the program which CHAIN passes control to must not be a program in another (HRLHLHPDF806)` | lowering | HRLHLHPDF806 |
| the two above by item (the id found is this program or `parent.is_some()`) | same texts | at the statement before side effects | HRLHLHPDF806 |
| target name is an ENTRY point | `CHAIN of {name}: {name} is an entry point of {program}, and the name of a chained program is that of its PROGRAM-ID paragraph (HRLHLHPDF806)` (`{program}` is the program which has that entry; CALLS-1869) | lowering for a literal of the source, at the statement for an item or other source | HRLHLHPDF806 |
| target name is several ENTRY points | `there are several entry points {name}` (`cobaltite_runtime::programs::several_entries`) | lowering for a literal of the source, at the statement for an item or other source | HRLHLHPDF806 |
| target name in an item with TRUNCCALLNAME, a program of the source longer than `most` | `not supported: CHAIN of a name in {N} with TRUNCCALLNAME"{most}", as it is not known whether the names of programs in the same source are cut as well, and {program} is in the same source` | lowering | HRCDRHCDIR99 |
| target name in an item with TRUNCCALLNAME and a reference modification which can be longer than `most` | `not supported: CHAIN of a name in {N} with reference modification with TRUNCCALLNAME"{most}"` | lowering | HRCDRHCDIR99 |
| target name in an item which can have the word of a PROGRAM-ID cut by IDENTIFIERLEN (30, 31, 62 or 128 characters; CALLS-1867) | `not supported: CHAIN of a name in {N}, which can have {written}, the word of PROGRAM-ID which IDENTIFIERLEN"{most}" cuts to {cut} (GUID-E0DE015B), while this name is not cut (HRCDRHCDIR99): the system then looks for a file with that name (HRLHLHPDF902), which is not known here` (`CutName::refused`) | lowering | GUID-E0DE015B, HRCDRHCDIR99, HRLHLHPDF902 |
| target name is a routine of the library | `not supported: CHAIN "{name}", a routine of {what}, which Cobaltite {does not have / executes only for a CALL of its name}. {It is not known whether the system of the program has it, so ON EXCEPTION is not taken. / ON EXCEPTION is not taken.} A given program of that name takes its place.` (`libraries::chain_refused`; `{what}` carries the book and page of the routine, e.g. `(prcblr, Object COBOL 4.1)` for X"91"); for an EBCDIC item whose byte is a routine number the same text followed by ` In an item with EBCDIC data the byte is also the letter {letter}.` (`refused_in_ebcdic`) | before the run for a literal (`refused_routines` in `interp::refused` and `Gen::all`), at the statement for an item (`lacks_routine`) or the EBCDIC letter (`number_for_letter` with `"CHAIN"`) | HRLHLHPDF806, and the routine's book and page in `{what}` (HRCLRHCALL5R (ED 7.0 en) for PC_PRINT_FILE; chapter prcblr of Object COBOL 4.1 for X"91") |
| USING form other than identifiers BY REFERENCE | `not supported: CHAIN USING {BY CONTENT / BY VALUE / a literal / OMITTED / ADDRESS OF / {name}, a pointer item} is not yet executed: CHAIN USING takes identifiers BY REFERENCE here` (pointer: `…, a pointer item, is not yet executed: HRLHLHPDF806 forbids a pointer operand which represents an address derived from a COBOL item`) | lowering | ours (S2); HRLHLHPDF806 for pointer |
| name in an item with USING | `not supported: CHAIN of a name in an item with USING is not yet executed` | lowering | ours (S2) |
| operand count differs from header parameters (0 or fewer, more) | `not supported: CHAIN to {name} has {A} operands after USING, but its header has {P} parameters: a different number is not yet executed` | at the statement before side effects | ours (S2) |
| target parameter with OCCURS UNBOUNDED or no layout | `not supported: CHAIN cannot give a value to parameter {name} of {program}, whose kind and fixed length are not known (HRLHLHPDF620S007, HRLHLHPDF40F)` | at the statement before side effects | HRLHLHPDF620S007, HRLHLHPDF40F |
| target header has RETURNING | `{name} gives back {R} with RETURNING, so it has to be called by another program` | at the statement before side effects, literal or item, also across sources | HRLHLHPDF602 |
| target header has plain GIVING (MF) | `PROCEDURE DIVISION GIVING A`: `not supported: procedure division giving a.`; `PROCEDURE DIVISION USING X GIVING A`: `not supported: giving a` (header lowering unsupported, today's messages, CALLS-1860) | lowering of the target program, at the header | HRLHLHPDF601 |
| target parameter BY VALUE with a CHAIN USING identifier | `{operand} is passed BY REFERENCE or BY CONTENT, but {target} has the parameter {name} BY VALUE` (`cobaltite_ir::passed`) | at the statement before side effects | HRLHLHPDF804 |
| what MOVE refuses for the item and the parameter | the words of MOVE (`moved.rs`, `check_move`, the table of kinds) | at the statement, after the rows above and before a value is read; told by `check --for` | HRLHLHPDFA02; [The values of CHAIN USING](#the-values-of-chain-using) |
| what MOVE stops at for the value: error 163, `HOST-NUMMOVE`, `DE-EDIT"1"`, digits which would be cut | the words of MOVE | at the statement, operand by operand, before anything is cancelled | HRLHLHPDFA02, HRCDRHCDIR8U (VC 11.0 ja) |
| any program of the run is for CICS | `not supported: CHAIN in a program for CICS is not yet executed: no page tells what CHAIN does under CICS` | end of lowering (source), before start (run), `Gen::all` (compiled) | D2 (evidence in S4) |
| run has an EXTERNAL record or file | `not supported: CHAIN in a run with EXTERNAL data or files is not yet executed: HRLHLHPDF805 and HRLHLHPDF806 do not tell whether EXTERNAL data is kept and EXTERNAL files stay open` | same | HRLHLHPDF805, HRLHLHPDF806 |
| run has EXEC SQL | `not supported: CHAIN in a run with EXEC SQL is not yet executed: no page tells what CHAIN does with an open connection or transaction` | same | D2 |
| the description of the input has `[opentp1]`, and any program of the run has a CHAIN | `not supported: CHAIN in a run with [opentp1] is not yet executed: no page tells what CHAIN does with the open RPC, transaction and files of the OpenTP1 process` (`chains::refused_with_opentp1`) | before start, after the refused CALLs of OpenTP1: `start` (run), `prepare_opentp1_refused` with `Meta::opentp1_chain` (compiled); the description is not known when a program is lowered or compiled | ours: no page (OTP-126) |
| `cobaltite test` run | `not supported: CHAIN in a test run of cobaltite test is not yet executed: no page tells what the MFUnit runner does with CHAIN` | at the statement (D3 flag) | D3 |
| chaining program inside another | `not supported: CHAIN in a program inside another is not yet executed: no page tells what a contained program does by CHAIN` | lowering | D9 |
| Java, any CHAIN (after lowering) | `not supported in Java: CHAIN is not executed yet` | `chains_unsupported` in `translate_lowered`, before `rules::unsupported` and `refused_routines` | D7, line in `three_ways/not_yet.tsv` |
| missing target without phrase | `CHAIN: there is no program {name}` | at the statement | HRLHLHPDF806 |
| missing target with phrase | none: the phrase runs, then execution continues after `END-CHAIN` | at the statement | HRLHLHPDF806 |
| missing target with ON EXCEPTION/ON OVERFLOW and the target refused for another reason? | ON EXCEPTION/OVERFLOW is taken only for a program which is not there; every other refusal of this table ends the run even when the phrase is written (CALLS-1826 has the phrase and the run stops with the self message) | | HRLHLHPDF806 |

The messages of the CHAIN rules are the builders of `cobaltite_runtime::statements`; the library message is `cobaltite_rules::libraries::chain_refused`; the Java refusal is the Java crate's; run and compiled raise each of them with the same words and position.

### Valid programs which look like refused ones

| Looks like | But | Rows |
| --- | --- | --- |
| CHAIN refused including USING | `CHAIN "S"` without USING to a program without parameters; `CHAIN "S" USING X` BY REFERENCE (words optional); `ON EXCEPTION`/`ON OVERFLOW` with a missing program | CALLS-1793, 1794, 1799 |
| target with USING refused by count | equal numbers (one, two, groups) | CALLS-1794, 1797, 1798 |
| EXTERNAL refused | run without EXTERNAL; a program with CHAIN and EXTERNAL in another source is refused too (run-wide, stated) | CALLS-1793, 1842, 1850 |
| CICS refused | run with no program for CICS | CALLS-1793, 1845, 1851 |
| nested target refused | target separate; contained program of a called program cancelled and called again starts anew | CALLS-1808, 146 |
| routine refused | a program of the run of that name takes its place | LIB-052, CALLS-1793 |
| self CHAIN refused | CHAIN back to the former chaining program by the chained program; CALL of the former main by the chained program | CALLS-1803, 1796, 1801 |
| item target accepted | chain by a name in an item without USING; literal target in another source; ENTRY name by item | CALLS-1830, 1848, 1846 |
| CHAINING header other dialects | `chain` rule refused; header `unsupported` as before | no row: unchanged (`Cobol.kg` 4224 dialects) |
| CALL PROGRAM refused | CALL "S" (DG, NOCANCEL as today) | CALLS-1020, 1023, 1050 to 1052 |
| using program run alone | CHAINING run alone is USING run alone: status 3, `A is used, but the program was called without it` | CALLS-1810, 721 |
| CHAIN parsed under GC/ACU | rule `refused`: same lowering refusal as today | line 159 of `crates/cobaltite-semantics/tests/understood/gnucobol.txt` |
| FUNCTION-ID of the same name | not a program: missing program (ON EXCEPTION/fatal); UCA079 is not used | none: no row; S4 evidence |

### Known limits

- S2 (refused above): USING literals, OMITTED, ADDRESS OF, BY CONTENT, BY VALUE, pointer operand rule, positional/extra/missing count, target in an item with USING (no meta parameter kinds; meta has `returning`, `parameter_sizes` and `letters.by`, VERSION 56).
- S3: open letters of a CHAIN (`run.program.letters`), `refused_calls` for names shared only by AS, semantic call edges, dataflow, graph, lint. A CHAIN by the name of a program which was not given is told by no check, as a CALL.
- An object does not live on in the new run unit: a reference to it is given, and a use of it stops with "P does not refer to an object" (CALLS-2027).
- USAGE BIT: a boolean item as the operand and as the parameter is refused, though a MOVE runs: `argument_of` and `parameter_sizes` do not have them.
- Runtime letter settling and `find_program` work for CHAIN literals.
- S1j: Java parity (refuses CHAIN). `three_ways/not_yet.tsv` line `java	CHAIN is not executed yet	CHAIN is not executed in Java yet` (no count).
- D2/D3/D9 evidence records and open points are S4; the `mf-chain` section of the Micro Focus evidence file is left for S4 (the guide, compatibility and design pages that tell the user the state are in S1).
- Cross-source CICS or EXEC SQL with CHAIN in a program without a description of the input: `run` stops before the run with the existing message `EXEC CICS/SQL is only executed with a description of the input`, not the CHAIN message; with a description, `refused` gives the CHAIN message. Cross-source target RETURNING is checked at the statement (literal and item: run `returned_by_header`, compiled `meta.programs[id].returning`). Compiled programs with COMP without a value are refused by `Gen::all`; the D1 move therefore applies that directive in run only.
- CHAIN does not name functions of the user (no UCA079); a FUNCTION-ID of the name is a missing program (ON EXCEPTION/fatal).

### Docs and tests of this slice

- `docs/using/calls.md` (en) and zh/ja: a new section `CHAIN` after "The word PROGRAM after CALL": what it does; D1 and the contradiction (HRLHLHPDF806 moves the value over HRLHLHPDF804 BY REFERENCE); cancel-all (files closed, CBL_ALLOC_MEM freed, data at first values, contained programs); EXIT PROGRAM no effect; CHAIN again except itself; ON EXCEPTION/ON OVERFLOW and fatal missing; CHAINING equals USING; the refusals and "not yet" list with the exact messages; Java refuses CHAIN not yet; the tested example (M chains S using X(5) to P X(3); EXIT PROGRAM no effect; out `M ABC after`; quoted refusals self, USING BY CONTENT, item with USING, EXTERNAL, Java). The new test `guide_chains.rs` beside `guide_assign.rs` (`the_example_of_the_page`) extracts the block from all three pages, runs run and compiled, compares the output, and runs a program for each quoted refusal (run and compile, or the compiled program for RETURNING, and `java` for the Java refusal) against the quoted message in all three pages. Also correct the table row of "The word PROGRAM after CALL" in all three pages (en line 635, zh/ja line 647): `With DG it is CHAIN, which is not executed` becomes `With DG it is CHAIN: CALL PROGRAM is still refused in every dialect, and CHAIN itself executes in run and compiled programs for Micro Focus (see CHAIN); Java does not execute CHAIN yet`.
- `docs/dialects/compatibility/README.md` (en line 1010, zh/ja line 804): replace "Not yet: `CHAIN` with `CHAINING`" with the state of the slice: CHAIN and CHAINING execute in run and compiled programs (USING identifiers BY REFERENCE); Java and the S2 forms not yet.
- Design pages: `design/program-structure.md` (line 90), `design/mf-names-of-programs.md` (line 11), `design/mf-library-memory.md` (line 335), `design/calls.md` (Parts, Refusals, Known limits).
- `apps/cobaltite-cli/tests/three_ways/not_yet.tsv`: the `java` line above.
- `three_ways` case texts: `apps/cobaltite-cli/tests/call_cases.txt` cases calls-145, calls-146, calls-147 change `compiled wrong java wrong` to `compiled yes java no` and gain `--- not yet (java) not supported in Java: CHAIN is not executed yet` (and the new CALLS rows have the same line); `structure_cases.txt` STR-189 becomes `status 0 run yes compiled yes java no`, its `--- not yet not supported: CHAIN "S" USING A` is removed and `--- not yet (java) not supported in Java: CHAIN is not executed yet` added, expected out `ABC`; `library_cases.txt` LIB-052 gains `ON EXCEPTION DISPLAY "EX" END-CHAIN` in its program, `out` empty, `told` the `chain_refused` text (stops before the phrase), java section the Java CHAIN message; the section of `library_routines_java.rs::library_cases_in_java` stays the java refusal run. `apps/cobaltite-cli/tests/three_ways/results.tsv` changes by the batch; the commit has `Changed-results:` lines for `call_cases.txt::calls-145`, `calls-146`, `calls-147`, `structure_cases.txt::STR-189` and `library_cases.txt::lib-052` (Micro Focus): the CHAIN statement is executed (docs/using/calls.md, "CHAIN").
- New tests: `apps/cobaltite-cli/tests/call_cases.rs::call_cases` covers rows 1793..1810, 1825..1869 except 1840 (including 1858 compiled no with not_yet line for COMP without a value, java no; 1860-1863); `apps/cobaltite-cli/tests/unit_test.rs::test_suites_which_are_refused` is extended to run its CHAIN suite in interpreted and `--compiled` (both stop with the D3 message), row 1840; `apps/cobaltite-cli/tests/check_for.rs` (a test function extended): a CHAIN/CHAINING program has no `run.program.not-executable` for run and compile, and for java one error `not supported in Java: CHAIN is not executed yet`; `crates/cobaltite-interp/tests/coverage.rs` (extended): the ON EXCEPTION phrase of CHAIN has the `exception` probe and the no-phrase CHAIN none; `crates/cobaltite-interp/tests/micro_focus_chain.rs`: D1 moves (truncation, padding, numeric), EXIT PROGRAM no effect, `chain_parameter_size`/parameter_places for a WORKING-STORAGE parameter and `None` for OCCURS UNBOUNDED, cancel-all resets a called program, CHAINING refused for GnuCOBOL. The new-run-unit buffer and `owned_by` are internal storage and are not asserted directly: what a user sees of them is CALLS-1794..1798, 146, 1807 and 1808; `crates/cobaltite-rules/tests/`: `libraries::chain_refused` and the new `chain` dialect key (MF micro-focus; common/GC/ACU refused; header CHAINING refused for those dialects as before).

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
