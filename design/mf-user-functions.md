# User functions of Micro Focus

What a function defined by `FUNCTION-ID` does, and a reference to it, where both are in one source. Slices 1, 1b to 1d, the split conditions of `IF`, `PERFORM UNTIL`, `SEARCH WHEN` and `EVALUATE` without points are built; the gate refuses the forms of the others. Cases: [cases/mf-user-functions.tsv](cases/mf-user-functions.tsv). Sources: [search record](../docs/evidence/micro-focus.md#mf-user-functions).

A reference that is executed is called an **activation**, as in the manual.

## Purpose and limits

- The function stands in front of the units that refer to it; no external repository is needed then (HRLHLHPDF206).
- From Net Express 3.1 and Server Express 2.0 on. The main rows run at Visual COBOL 2.3 U2 and 12.0, whose pages have the same rules; `run` has no storage rules for Net Express 3.1 and Server Express 2.0, so these two are checked only. Other dialects have rules of their own, which are not here.
- Run and compiled programs do the same. Java refuses such a source.

It is built in slices. Each can be coded and tested alone, in this order; the last one needs the page `evaluate-when.md`, which is about when a statement finds its operands.

| Slice | What | Rows |
| --- | --- | --- |
| 1 Core | Definition, names, arguments by reference and by content, result, state, end. One reference in a statement, also in `IF` with one simple condition | 97 rows: MUF-001 to 008, 010 to 013, 015, 020 to 022, 024 to 038, 040 to 042, 048, 049, 053, 058, 059, 061 to 066, 069, 070, 072 to 074, 076, 084, 085, 088 to 090, 093 to 096, 113, 129, 130, 140, 147 to 149, 241, 251, 271, 274, 277 to 285, 290, 294, 296 to 299, 301 to 311 |
| 1b Call | `CALL` in a function: [slice 1b](#slice-1b-call-in-a-function) | 44 rows: MUF-078, 103, 104, 330 to 369, and with [One storage, one answer](shared-storage.md#one-storage-one-answer) 658 |
| 1c Numbers | A number of any binary or packed `USAGE` as parameter and result: [slice 1c](#slice-1c-numbers-of-every-usage) | 18 rows: MUF-134, 370 to 384, 400, 401; the cases NUM-720 to 724, 726 to 729 and 731 |
| 1d Groups | A group as result: [slice 1d](#slice-1d-a-group-as-result) | 19 rows: MUF-068, 139, 237, 238, 385 to 399 |
| 2 Order | A reference beside another one, inside another one, or beside an operand that the function can reach; `EXTERNAL`, files and `RETURN-CODE` in a function | 41 rows: MUF-075, 077, 079, 081, 082, 112, 114, 131 to 133, 143, 226 to 233, 236, 239, 240, 245 to 247, 252 to 260, 264, 275, 276, 289, 291, 292, 300 |
| 2a Beside | Functions which only compute beside operands, receivers and each other, one which does more among them, and the links of `STICKY-LINKAGE"2"`: [slice 2a](#functions-beside-operands-and-each-other-slice-2a) | 12 rows: MUF-446 to 455, 656, 657; it narrows 277 to 279 |
| 2b Parameters | A part of a parameter or of the returning item, a longer redefinition and an unchecked table on a parameter, and two parameters or a parameter and the returning item with one storage: [slice 2b](#parameters-which-go-beyond-themselves-and-one-storage-slice-2b) | 19 rows: MUF-290, 291, 292, 294, 295, 299, 300, 302, 353, 466 to 475 |
| 3a Places and groups | An argument by reference from every section, `EXTERNAL`, `GLOBAL` and of a unit around; a group as parameter and as argument: [slice 3a](#where-an-argument-lies-and-groups-slice-3a) | 16 rows: MUF-044 to 047, 052, 243, 436 to 445; it narrows 281 and 393 |
| 3 Forms | `BY VALUE`, groups, more kinds of arguments and results, the other statements, lint, graph | 68 rows: MUF-009, 014, 016 to 019, 023, 039, 043 to 047, 050 to 052, 054 to 057, 060, 067, 086, 087, 091, 092, 097 to 100, 105 to 107, 115 to 118, 120 to 128, 135 to 138, 141, 142, 144 to 146, 242 to 244, 261 to 263, 265 to 268, 286, 288, 295 |
| 4 Conditions | `AND`, `OR`, `NOT`, abbreviated conditions, `EVALUATE`, `PERFORM UNTIL`, `SEARCH WHEN`, coverage of conditions. Built without points: one branch per simple condition with the activation in its block; `EVALUATE` subject once, a left out subject each time, WHEN conditions and ALSO objects at their WHEN ([what is used again](#used-again-or-left-out)) | 38 rows: MUF-071, 080, 083, 108 to 111, 119, 234, 235, 248 to 250, 269, 270, 287, 293, 410 to 430; built: 071, 080, 108 to 111, 119 (`SEARCH`), 234, 235, 249, 250, 269, 270; refused as not yet: 083, 287, 293 and 420 at the point where the pages differ, 414 and 417 to 419 in part, before the run, 119 (`SEARCH ALL`), 248 (coverage), 251 (a subscript and a reference modification inside a condition) |
| 5 Receivers | A function in the subscript, position or length of a receiver, and the sender beside it | 5 rows: MUF-223 to 225, 272, 273 |

**One gate refuses what a slice leaves out,** in `user_functions.rs`. It is a list of what is **taken**; what is not on it is refused before the run as not yet, with the name of the function, of the form, and the remedy. Two forms do not come to it, as the grammar does not have them and the parser refuses them in its own words: a program contained in a function (MUF-021), and an empty bracket behind `FUNCTION name` (MUF-281). The guide names their causes. So a form that nobody thought of is refused too, and a slice never runs one whose rows are still to come. Each slice adds to the list and takes the forms from the gate rows.

### What slice 1 takes

| Where | Taken |
| --- | --- |
| `FUNCTION-ID` | The name alone; `END FUNCTION` with the same name |
| `REPOSITORY` | `FUNCTION name`, once, of a function in front. An entry for an intrinsic function whose name no function of the source has stays as it is |
| Header | `USING` with at most 62 parameters by reference, each an item of level 01 or 77 in `LINKAGE`; `RETURNING` with one |
| Data of the function | `WORKING-STORAGE` and `LINKAGE`, without `EXTERNAL`, `GLOBAL`, pointers and files; not with the call convention 1024 of `DEFAULTCALLS` (MUF-311) |
| Statements of the function | `ADD`, `ALTER`, `COMPUTE`, `CONTINUE`, `DISPLAY` on the console, `DIVIDE`, `EVALUATE`, `EXIT`, `GO TO`, `GOBACK`, `IF`, `INITIALIZE`, `INSPECT`, `MOVE`, `MULTIPLY`, `PERFORM`, `SEARCH`, `SET` of an index or a condition, `STOP RUN` without a value, `STRING`, `SUBTRACT`, `UNSTRING`; no special register, no `DECLARATIVES` |
| Parts of its `LINKAGE` items | Those which cannot end behind the item: without a length, or with numbers that stay within it. `P (1:N)` is not taken in slice 1 (MUF-290), unless the function has `SSRANGE"2"` or `"3"` (MUF-297); taken from slice 2b on, which reaches the level 01 of the argument ([slice 2b](#parameters-which-go-beyond-themselves-and-one-storage-slice-2b)) |
| Its other `LINKAGE` items | One which redefines a parameter and is not longer (MUF-296, 299). A table there has a subscript which is a number, or is checked: not `NOBOUND` with `NOBOUNDOPT` (MUF-299); taken from slice 2b on |
| Parameters | Elementary: a number without editing in `DISPLAY`, `COMP`, `COMP-3` or `COMP-5`, or `PIC X`; without `SIGN`, `BLANK WHEN ZERO`, `JUSTIFIED`. Slice 1 takes no two of them, nor one and the returning item, with the same storage by `REDEFINES` (MUF-294); slice 2b takes them, with the point UCA067 at the reference |
| Arguments | As many as parameters, or fewer: an item of `WORKING-STORAGE` of the same unit, also with a subscript; a literal, a figurative constant, a constant of level 78, an arithmetic expression, an intrinsic function |
| Result | A number in `DISPLAY` without `SIGN` and editing, or `PIC X`; a reference modifier behind the arguments for `PIC X`. A number is an expression where it stands, as that of an intrinsic function: only a numeric or numeric-edited item gets it by `MOVE`, and it is neither compared with characters nor in a class condition (MUF-304 to 307) |
| Statement with the reference | `ADD`, `COMPUTE`, `DISPLAY`, `DIVIDE`, `MOVE`, `MULTIPLY`, `SUBTRACT`, without `ON SIZE ERROR`; any condition of `IF`; `PERFORM UNTIL` and `PERFORM VARYING ... UNTIL`; a `WHEN` of `SEARCH` (not `SEARCH ALL`); the subject, a `WHEN` condition and a selection object of `EVALUATE` ([Conditions (slice 4)](#conditions-slice-4)) |
| Place in it | A sent operand, or a part of an arithmetic expression; in a condition, a simple condition of it; in `EVALUATE`, its subject, a condition object, or a selection object; not in a subscript, a reference modifier or an argument |
| Neighbours | Any for a function which only computes. Of those which do more, one in each simple condition or selection object, or one in a statement of another kind, and nothing beside it that the function can reach, as below ([slice 2a](#functions-beside-operands-and-each-other-slice-2a)) |
| Unit with the reference | Outside `DECLARATIVES`, in a program without `SORT` and `MERGE`; `run` and `compile` without coverage; not in `cobaltite test` |

**What the function can reach** is asked of the storage: `can_share` of the operand with each argument by reference, not whether the operand is an argument. So an item that redefines the argument, a group around it and `T (J)` beside `T (I)` are reached. An operand in `LINKAGE` always counts as reached. The function has no `CALL` (its reach: [slice 1b](#what-a-function-which-can-call-reaches)), no `EXTERNAL` item and no address in slice 1, and nothing which can go beyond a parameter until slice 2b, so nothing else is.

- **A part such as `P (1:N)` goes on in the storage behind the parameter,** to the end of the level 01 of the argument (HRLHLHEXAM04, [mf-linkage-parts.md](mf-linkage-parts.md)). So a neighbour of the argument can change, which a comparison with the argument alone does not see. Slice 1 refuses a function with such a part (MUF-290, 302). From slice 2b on the function reaches the whole level 01 of each argument by reference whose parameter it can leave, or which it passes to a called program ([slice 2b](#parameters-which-go-beyond-themselves-and-one-storage-slice-2b); MUF-291, 292).
- **An item which redefines the parameter and is longer, and a table without a check of its subscripts, go on there too** (MUF-299, 300). `can_leave_item` tells neither, so one place in semantics decides all three: `use_leaves` with `Program::leaves_parameters` ([slice 2b](#parameters-which-go-beyond-themselves-and-one-storage-slice-2b)). With `NOBOUND` and `NOBOUNDOPT` a subscript in the statement with the reference can reach what its table does not show, so slice 1 takes only numbers as subscripts there; slice 2b takes them inside the function and reaches the level 01.
- **What stands beside the reference** is refused before the run, with the words of MUF-278 and 279, when it is the level 01 of such an argument or the argument of a part which goes beyond the parameter (slice 2b).
- These entries of the gate are asked when the units are lowered, as they need places; that is before the run too.
- **`SSRANGE"2"` in the function is the way out for a part in slice 1,** and the message names it: the end of the part is checked then (HRCDRHCDIR6Q). It checks every part in the function. Before 3.0 the value is refused (`UDI073`), so there the message names a table on the parameter, `01 V REDEFINES P. 05 C PIC X OCCURS n.` with `C (I)`, whose subscript is checked (MUF-302, 303). `SSRANGE"2"` does not help for a longer item or a table; there the message names a shorter description, and `BOUND`. Slice 2b takes all three forms; with `SSRANGE"2"` a part is still checked at the run (MUF-297), and MUF-302 no longer tells of a table.
- **An error of the source is told before the gate:** two descriptions that differ, such as `PIC X(4)` for `PIC X(4) JUSTIFIED` (MUF-041), have the message of the page.
- **A sent operand** that is reached by a function which does more than compute is refused (MUF-278), also one in a subscript or a reference modifier. The modifier behind the arguments of the function itself is refused here as not yet: its time is told, so from slice 2 on it is no point (MUF-246). The arguments of the function itself are none: their places are fixed when they are evaluated (MUF-048, 053).
- **A receiver** beside such a function is refused if it is an operand too and is reached (`ADD F (X) TO X`), or if what tells where it is, or how long, is reached (`MOVE F (I) TO T (I)`, `COMPUTE T (I) = F (I)`): MUF-279. One that is only stored into is taken: `COMPUTE X = F (X)` stores after the function came back (MUF-130).

### Slice 1b: `CALL` in a function

The statement `CALL` is taken in a function, in each form which it has in a program. Nothing else of the gate opens: `CANCEL`, `RETURN-CODE` as an operand, pointers, `ADDRESS OF` and `ENTRY` stay refused by their names (MUF-274, 353), and an argument `P (1:N)` by MUF-290.

**The gate.** `callStatement` goes into `TAKEN_IN_FUNCTION`, and in the test `every_statement_is_decided` from the refused statements to the taken ones. `check_programs` asks for the name of a function behind `CALL` in functions too (UCA079, MUF-352).

**What stays as it is.** `End::Call` works in a unit of the kind `Function` as in a program: neither the lowering of `CALL` nor the two ways of running ask for the unit there. A program which is called has the storage of what is passed `BY REFERENCE`: an item of the function, a parameter, a part of it with numbers, or the returning item.

#### What a function which can call reaches

A program which is called can change more of the unit with the reference than the argument (each tried with programs, run and compiled). So `is_reached` (`reach.rs`) has a second question, which is asked only if the function **can call**. Then an operand, and what tells where a receiver is, is reached also by the four rules below.

**One scope for all of them: the family of a unit is the outermost unit around it with all units contained in that.** A `GLOBAL` item, and what redefines it, is one storage for the whole family, so each question about what was given, or who can be called again, is asked of the family and never of the unit alone. The operand is reached if it

1. is `EXTERNAL`, the record of an `EXTERNAL` file included, and the index of an `EXTERNAL` table with `EXTINDEX`, a directive up to level 12; else such an index is one of the unit (MUF-340, 341);
2. is in the level 01 of an argument by reference, before or behind it, **and the function passes that parameter on**: the program called can describe it longer (MUF-342). If it passes only items of its own, or a copy, nobody gets the address, so in `QTY * PRICE (ITEM)` with both in one record nothing is reached (MUF-362);
3. is in a level 01 which a unit of the family gives away: a program called earlier can have kept the address (MUF-343). A register and the index of a table are given away in the same ways as an item (MUF-361, 366 to 369). An argument of a function counts only if that function passes the parameter on; so the argument of this same reference is never a reason by itself;
4. is not in `LOCAL-STORAGE`, and the outermost unit of the family can be called again before it came back, with `RECURSIVE` or a `LOCAL-STORAGE SECTION`: the program called can call it again, which changes items, indexes and registers of the family (MUF-356, 360). A contained unit is never called from outside: its name is not found there, and its address is refused.

**An operand is each thing which has a place, not only an item.** For a function which cannot call, `check_beside` asks `is_item`, which passes by an index and every register. If the function can call it asks for the place of each identifier: an item, an index, and `RETURN-CODE`, `SORT-RETURN`, `LINAGE-COUNTER`, `JSON-CODE`, `JSON-STATUS`, `XML-CODE` and the other registers of XML, the counters of reports, and those of CICS and SQL. A register needs no list: what the lowering gives as `Operand::Item` for a name which is no item is one. A constant, a literal and a condition-name have no place.

| What | How it is answered |
| --- | --- |
| **Can call** | `Activation::can_call`, a new field, set at the end of `user_functions::check`, by the number of the unit in ascending order: the function has a `callStatement` of its own, whatever its name is, or a reference to a function which can call. A function stands in front of the units which refer to it, so each answer is there when it is asked; a reference to itself is refused before |
| **Passes a parameter on** | `passes_on` (`given.rs`): `gives_away` of the function has an item with the storage of the parameter. The reference gives its argument away then, so 2 is asked with 3 |
| 1 | `Area::External` of a place of `place_uses` |
| 2, 3 | **One storage** is `(unit, first_there (record_of (item)))`: a record with all which redefine it, and all records of a file |
| 3 | `Program::gives_away` (`given.rs`), the one answer which check, lint and graph have for "storage which is given away": arguments by reference of `CALL`, `INVOKE`, `PERFORM` of a section and functions, the item behind `RETURNING` and `GIVING`, `COMMAREA`, `ADDRESS OF`. An entry with `kept_by`, a routine of the library which is proved to stay in the item, does not count, unless a program of the source has the name of the routine. It has items only. `others_given` (`given.rs`) has what has storage and is no item: the index of a table by its number; by their names the special registers, the counters of `LINAGE` and of reports, `SUM` counters, and the fields of the EIB, the DIB and the SQLCA. A file, a condition-name, a constant, a procedure and a mnemonic-name have no storage of their own. It lists the same ways, each once: an argument by reference of `CALL` and `DO CALL`, the `COMMAREA` of `LINK` and `XCTL`, what is behind the `RETURNING` or `GIVING`, an argument of `PERFORM` of a section, of `INVOKE` and of a method, and `ADDRESS OF`, which is refused for a register |
| 4 | `is_recursive` of the outermost lowerer (`outwards`), and the section of the item; a register and an index are never in `LOCAL-STORAGE`, but for the index of a table there |

- The set of 3 is made once for a family, when a unit of it has a reference to a function which can call.
- It is asked of the source with the reference alone. So it is known while that is lowered, and holds for programs of other sources too: these can keep only an address which this source gave them.
- A function which only computes reaches nothing ([slice 2a](#functions-beside-operands-and-each-other-slice-2a)). Beside every other one an operand in `LINKAGE` counts as reached, as in slice 1. A function which cannot call has the reach of slice 1, for registers and indexes too (MUF-344, 359), but for the next point and for an argument which can be any storage ([slice 3a](#what-an-argument-reaches-which-can-be-any-storage), MUF-439).
- **`STICKY-LINKAGE"2"` in the function, and fewer arguments than parameters:** a parameter which is left out is still the argument of a reference before (HRCDRHCDIR6S), whether the function can call or not. Which item that is, and who gave it, is not asked: such a reference is the only one in its unit, and stands beside no item if its function does more than compute ([rule 3 of slice 2a](#functions-beside-operands-and-each-other-slice-2a), MUF-344, 358, 431, 432, 453, 454).
- It refuses more than what changes in the end, always before the run and with the words of MUF-278 and 279: `can change the operand E beside it`, `can change the receiver E, which is an operand too`, `can change E, which tells where the receiver T (E) is`, each with the remedy `MOVE its result to an item in a statement before, and use the item`. The comparison of slice 2 opens it. A receiver which is only stored into runs (MUF-345).

An argument by reference of a function is given away from now on: the program which has it can be called again and get it as a parameter. A statement there which overlaps the two is the point URR061, as with a `CALL` in the place of the function (MUF-357). Whatever leaves out the arguments of functions because "a function cannot call" loses that reason.

#### `RETURN-CODE` of the function after a `CALL`

A `CALL` without `RETURNING` gives its code to the register of the function, not to that of the unit with the reference. Which of the two that unit has afterwards no page tells (MUF-079). **The question is asked where the unit looks at its register, and not before:** a program which never looks runs.

1. Each activation has a mark "a `CALL` gave the register a code", clear when it begins.
2. **It is set where a code is put there:**

| Who gives it | `run` | Compiled |
| --- | --- | --- |
| A program which comes back | `leave`, the two arms of `None` (with the system area, and without), if the unit which gets it is a function | `call_found_to`, the same two arms: a call of `cbl_code_given` |
| A routine of the library with `sets_return_code` | `place_of_status`, the arm of `RETURN-CODE` | `cbl_library_call`, where `is_code` and `sets_return_code` hold |
| A program which the description of the input answers | `call_described`, where it puts the code | `described.rs`, the same place |
| Another function which this one refers to, and which has the mark at its end | `leave` | `cbl_code_of_function`, below |

   In `run` the mark is a field of `Frame`; for compiled programs `Ctx` has one for each unit, as a function has one activation at a time.
3. **At the end of an activation with the mark** its register is compared with that of the unit with the reference, by the numbers. Is one of the two a status which is not told (UCA051, UCA053), it counts as another number. The same number: nothing. **Another number: the register of the unit gets the mark "not told"** (`Marks::mark_untold`, in the place of a mark which it had), and the run goes on. Neither register is changed. `run` does it in `leave`, compiled programs in `cbl_code_of_function` behind the call.
4. **Each look at the register then stops the run,** at every level of the policy, as "not yet": an operand of a statement or condition, also in a comparison with 0; an argument of a `CALL`; the item behind `GIVING` of the `CALL` which called this unit; and the exit status at the end of the run, by `STOP RUN` too. `not supported yet: RETURN-CODE is used after the function F, which has the RETURN-CODE 4 of a program which it called, while M has 0; give the CALL in F the phrase GIVING with an item, which takes the number`. For a status which is not told the words are `one which is not told` in the place of the number.
5. **A value which is put there takes the mark away,** by `MOVE`, a `CALL` or a routine (MUF-365). `GOBACK` hands number and mark to the register of the unit which called, where the next look counts, and `CALL … GIVING RETURN-CODE` is a look, as with any item. That holds without a function too: a status which a routine did not tell stops a compiled program there, as `run` (MLB-080); for that `Marks::pass` takes `Untold` along, as it does a point.

- `follow_statuses` (`library.rs`) says that the register is watched if a routine for byte-stream files is called, or if a function of the run has an `End::Call`. The looks and the exit status then ask the marks.
- The mark of the activation, and not the number alone: the register keeps its number from one activation to the next, so one which calls nothing would count with that of the one before (MUF-348). And not a copy of the number at the start: a `CALL` can give the same number again.
- `STOP RUN` in the function, or in a program which it called, ends the run with the register of the unit which stops, as in a called program (MUF-338).

#### Reached again

A function which is referred to before it came back is refused at the second activation, whatever the way was: a `CALL` by a literal, by an item, by a pointer in another program, a contained program, or another function. Nothing of the second activation is executed. One rule, in the run alone (MUF-103, 104): a program which could go there on a path that is not taken runs (MUF-351).

- The words name the function and the unit with the second reference: `not supported yet: the function F is activated again by S before it came back; write it as a loop`.
- `run`: `is_called_again` asks for `Unit::Function` first, whatever `is_recursive` says, with the name of the current unit. Compiled: in the place of `cbl_called_again` stands `cbl_activates (ctx, id, text)` for a function, which refuses with `text` if the function is active, and clears the mark of `RETURN-CODE`. Both names are known when the reference is compiled.
- A function which names itself stays refused before the run (MUF-084).
- A `CALL` in the function of a program which is active, such as the first one, has the words of a program: `M is called again before it came back, but it is not RECURSIVE`.

#### The returning item as an argument

- With a value it is passed as any item, and what the program puts there is the result (MUF-331). `CALL "S" RETURNING R` or `GIVING R` gives it a value (MUF-333).
- **Before it has a value a `CALL` which passes it is a look at it,** `BY REFERENCE` too: UCA081 at the `CALL` (MUF-332). A program which only sets the item is stopped as well, as the marks do not go through its `LINKAGE`. So the check is not left out there: the marks are forgotten before the `CALL`, and a program which does not set the item would give a result without a word.
- The text of UCA081 tells the way out, in one place, `no_value_text`: `… is used, but nothing has given it a value in this activation; MOVE a value to it first, also in front of a CALL which passes it`.

#### What the analyses have

- `check --for run,compile` has nothing to tell of a `CALL` in a function: the refusals of the reach are told there, as before the run; those of `RETURN-CODE` and of a second activation only the run knows (MUF-354).
- The graph has `CALLS` and `PASSES` from the statement in the function already, and the statement with the reference keeps `user-function` in `unknown`, as the way through the function is not followed (MUF-354). Nothing is changed there.
- Java refuses the source at `FUNCTION-ID` (MUF-089).

### Slice 1c: numbers of every usage

A number of any binary or packed `USAGE` is a parameter and a result: `COMP`, `COMP-3`, `COMP-5`, `COMP-X`, `COMP-6`, `COMP` with `COMP"UNPACKED"`, and `BINARY-CHAR`, `BINARY-SHORT`, `BINARY-LONG` and `BINARY-DOUBLE`, signed or not. `COMP-1`, `COMP-2`, an index and pointers stay refused by their names (MUF-380).

**One answer to "is this item a number".** The `PICTURE` alone does not tell it: `BINARY-LONG` has none, and `PIC X(2) COMP-X` is a number with an alphanumeric one (HRLHLHPDF40Q). `Program::is_number` in `cobaltite-semantics` answers it, for the analysis and for the lowering (`kind_with_any_characters`), so that a pair, a class or a parameter is a number exactly where the item is computed as one:

- `COMP-1` and `COMP-2`, without a `PICTURE` too: yes. A group, an index, a pointer, an object reference: no.
- With a `PICTURE`: numeric or external floating-point: yes; alphanumeric with `COMP-5` or `COMP-X`: yes for Micro Focus (`run.comp-5 = "wraps"`), no for the others. cobc 3.2 has a number too, but for GnuCOBOL such an item is characters everywhere in Cobaltite, not yet a number, and its pair is left out (NUM-731).
- Without one: a usage of `as_native` (`BINARY-LONG` and the like), or a binary or packed one: yes.

| Who asks | Place | What follows |
| --- | --- | --- |
| What the gate takes | `kind_refused` (user_functions.rs) | behind the checks for pointers, indexes, objects, national, edited, alphabetic and boolean items: taken is a number which is not `COMP-1` or `COMP-2`, for results too, and `PIC X` in `DISPLAY`. All else is refused with its usage. So `PIC X(2) COMP-X` is a number here, and no text |
| The class of a result | `result`, same file | `DISPLAY` and `(1:2)` of a `BINARY-LONG` result are refused as those of `PIC 9` |
| The kind of a parameter | `argument`, same file, three uses | text for `BINARY-LONG` or `PIC X(2) COMP-X` is refused, and an expression is taken. The remedy names `(X + 0)` only if the argument is a number too (MUF-377) |
| The class of an argument of `CALL` | `class_of` (prototypes.rs) | asks it, behind its rule for `BLANK WHEN ZERO` |
| `ADD` and `SUBTRACT CORRESPONDING` | `correspond` (uses.rs) | a pair of `BINARY-LONG` items, or of `PIC X(2) COMP-X`, takes part. `run`, compiled programs, Java, `uses` and the graph all take their pairs from there (NUM-720 to 724, MUF-400) |

The lowering and the ways of running ask `Kind::Number` for results and copies already. Nothing changes there; a result of `BINARY-LONG` is an expression like one of `PIC 9`, so `MOVE` to characters, a comparison with text and a class condition are refused with the words of MUF-304 to 306.

The cases of `CORRESPONDING` go into `apps/cobaltite-cli/tests/arithmetic_cases.txt`, with which the table [move-arithmetic.tsv](cases/move-arithmetic.tsv) is compared. Run, compiled and Java have the same result, but for the two which Java refuses: NUM-724 (RM/COBOL, whose signs in digits are not `SIGN"ASCII"`) and NUM-727 (`ON SIZE ERROR` into a binary item, which Java does not translate):

| Case | Program | Expected | Source |
| --- | --- | --- | --- |
| NUM-720 | `ADD CORRESPONDING G1 TO G2`, then `SUBTRACT CORRESPONDING G1 FROM G2`; each group has A `BINARY-LONG` and B `PIC 9(4)`, 1 in G1 and 5 in G2; the same with `BINARY-CHAR UNSIGNED` and `BINARY-DOUBLE` | A 6 and B 6, then 5 and 5 | HRLHLHPDF60U and HRLHLHPDF40Q (ED 2.1 en), `imk1742953048351` (VC 12.0 en): "both of the data items are elementary numeric data items" |
| NUM-721 | the same `ADD` with A `PIC X(2) COMP-X`, and `PIC X(2) COMP-5`; A `PIC 9(4)` in G1 and `PIC X(2) COMP-X` in G2; A `PIC X(2)` without a usage in G1 | A 6 and B 6 in the first three; in the last A is no pair and stays 5 | the same; "an integer item" |
| NUM-722 | GnuCOBOL: NUM-720 with each of these usages, and `PIC X(2)` without a usage beside `PIC 9(4)`, which is no pair | A 6 and B 6, then 5 and 5 | measured with cobc 3.2, `-std=default` and `mf`, also NUM-721 |
| NUM-723, 724 | IBM and RM/COBOL: NUM-720 with `BINARY-LONG` | the same | ours: no Language Reference of the two has the usage (searched: Enterprise COBOL 3.1 to 6.4, where it is a reserved word only, and RM/COBOL 7.5 to 12), but Cobaltite takes it there, as a number |
| NUM-731 | GnuCOBOL: the `ADD` with A `PIC X(2) COMP-5` | A 6 and B 6; Cobaltite leaves the pair out and has A 5: a defect | measured with cobc 3.2, `-std=default` and `mf`. `PIC X(2) COMP-X` is refused at its description |
| NUM-728, 729 | GnuCOBOL: the way out, `PIC 9(4) COMP-5` for `PIC X(2) COMP-5`; the digits for each length up to 8 | A 6 and B 6, and the length of the record stays | measured with cobc 3.2; [layout](../docs/dialects/gnucobol-layout.md) |
| NUM-726, 727 | Micro Focus: the `ADD` with A `BINARY-CHAR` of 100 in both; the same with `ON SIZE ERROR` | the run ends as at the `ADD` of the two items; the phrase is executed, A stays, B is 6 (NUM-727 is refused in Java: `not supported in Java: …`) | HRLHLHPDF60U, HRLHLHPDF60TU903 (ED 2.1 en) |

- **IBM and RM/COBOL** refuse `PIC X(n)` with `COMP-5` or `COMP-X` at the description, so it is in no pair.
- **Fujitsu, Hitachi and ISO**: programs of Fujitsu and of the ISO standards after 1985 are not executed, as their rules are not known; those of Hitachi are, by the rules which have values. `uses` and the graph have the pairs of `BINARY-LONG` and the like there too, and leave out `PIC X(n)` with `COMP-5`. No page of these was looked up for it.
- **`INITIALIZE ... REPLACING` and `TO VALUE`** (`initialize.rs`) ask the same question for the category `NUMERIC`: `PIC X(2) COMP-X` and `BINARY-LONG` are numbers there too, as `run` has them. `INITIALIZE` without a phrase surely sets `BINARY-LONG` and the like in every dialect, so `uses`, the graph and lint know it as a write (MUF-401).
- **Not asked:** what is only about the picture as it is written (`build.rs`, `number_clauses.rs`), and the form of a number (`types.rs`, `calls.rs`, `data.rs` of Java, which has `PIC X(n)` by the same rule).

**Whether two descriptions are the same** (`is_same`, prototypes.rs) compares the text of the usage. `BINARY-LONG SIGNED` is `BINARY-LONG`, so two usages of `as_native` are the same if the first word and the sign are (MUF-376). `UNSIGNED` differs.

**`BINARY-LONG` and `PIC S9(9) COMP-5` are not the same description** (MUF-377). HRLHLHPDF40Q calls them equivalent in storage; HRLHLHPDF620S004 wants the same `PICTURE` and `USAGE`, and only one of them has a `PICTURE`. The message has both descriptions, and its remedy `(X + 0)` runs.

- A copy is filled as by `COMPUTE`: a value which its bytes do not hold ends the run as that `COMPUTE` does (MUF-383).
- A result without a value is UCA081 before anything reads its digits, for `COMP-3` too; `unguaranteed` gives zero in the form of its usage (MUF-379).
- The directives which change the bytes (`IBMCOMP`, `COMP"UNPACKED"`, `TRUNC`, `COMP-5`) hold for the whole source: they are refused behind its first line. So function and program never differ in them (MUF-382).
- The remedy of the gate for a result reads `describe the returning item as a number, as PIC X or as a group`.

### Slice 1d: a group as result

**What is taken.** A returning item of level 01 which is a group, whatever its elementary items are. Refused by name, before the run (MUF-393):

| In the group | `gives back R, which is …` |
| --- | --- |
| a level 88 on any of its items | `… which has a level 88` |
| `GROUP-USAGE NATIONAL` | `a national group` |
| `GROUP-USAGE BIT`, or an item with `USAGE BIT` | `a group with BIT` |
| `OCCURS UNBOUNDED` | `a group with OCCURS UNBOUNDED` |
| a pointer or an object reference | by the gate for the data of the function: `has the pointer PT` |

`clause_refused` is not asked for a group: `SIGN` there is for the items in it. That another record redefines it stays refused. A group as a parameter: [slice 3a](#where-an-argument-lies-and-groups-slice-3a).

**The hidden item** has the kind of characters and the greatest length, also with `OCCURS DEPENDING ON` (HRLHLHPDF620S007): `size` of the place of the record, which is that length already.

**It has to say that it is a group.** A `MOVE` from a group moves its bytes as they are, one from `PIC X` converts: `"0012"` moved to `PIC S9(7) COMP-3` gives other bytes. The lowering asks the item of a place for that, and a hidden place has none. So:

1. `Activated` becomes a structure with the place, the modifier and `is_group`, which `activate` takes from the returning item.
2. One function, `result_is_group(place) -> Option<bool>`, gives it for a place which is the whole hidden item of a reference of this statement (no item, `Area::Own`, the same address, no part), and `None` for every other place.
3. **Both questions about groups ask it first:** `is_group` inside `move_to` (statements.rs), and `is_plain_group` (national.rs). `is_plain_group` says yes for every other hidden item.

Every place which asks `is_plain_group`, for a `PIC X` result and for a group result:

| Place | Question | `PIC X` result | Group result |
| --- | --- | --- | --- |
| `check_micro_focus_dbcs`, national.rs | may it be compared with an item of class DBCS or NCHAR | refused, as a `PIC X` item (MUF-395) | runs |
| `texts`, conditions.rs | `DBSPACE"MIXED"`: is it an alphanumeric data item | runs: see below (MUF-398) | runs, as a group item |
| `compared_as_is`, conditions.rs, for national and DBCS operands | are the bytes compared as they are | not reached: Micro Focus takes the first line | the same |
| `move_to`, statements.rs, a wide receiver | are the bytes moved as they are | the same bytes both ways: the DBCS rule comes before it (MUF-395) | the same |
| `move_to`, two questions about the receiver | | a result is no receiver | the same |
| `unless_empty` and `zero_length_false`, conditions.rs | a group which can have the length 0 | the hidden item has a fixed length: no change (`IF F (X) = SPACES` with `ZEROLENGTHFALSE`, MUF-398) | no change |
| `item_in_system_area`, statements.rs, two places | the item behind `GIVING` of `GOBACK` | a function there is refused (MUF-283) | the same |
| `is_group_of`, bits.rs | with an item only | no change | bit groups are refused |

- **`DBSPACE"MIXED"`:** the page has its rules for "a data item" which is alphanumeric (HRCDRHCDIR2J), and what a function gives is "a temporary data item" described as its returning item (`vka1742953022502`, HRLHLHCLANU045F004). So `is_alphanumeric` in `texts` says yes for each hidden result of a function of the user, `result_is_group(p).is_some()`, `PIC X` or group. `IF F (X) = SPACES` with the result X"8140" stays true.
- With `(1:2)` a result is an elementary alphanumeric item, as every part.
- **One form is refused** (MUF-395): a `PIC X` result compared with an item of class DBCS, or of class NCHAR with `NCHAR"2"`. "Each operand must be either a group item or of class DBCS" (HRLHLHDBCS0ZU902; `2s8S~et3iHn1YyA5TkIE8Q` of Visual COBOL 12.0), and the same comparison of a `PIC X` item is refused. It gets those words. The way out: `MOVE` the result to a group, and compare that. In Visual COBOL 2.3 Update 2 the page was not found; Enterprise Developer 2.1 has it. With `NCHAR"2"` that is the `PIC X` result alone: a group result is compared as any group, so a group of another length than the item of class NCHAR is refused (HRLHLHEDBC0T), and a `MOVE` of the alphanumeric result to that item stops at a character of one byte other than a space, which has no double-byte character in the table of HRLHLHEDBC0Y (MUF-395).

**Bytes without a value.** The marks are those of single bytes, so a group is known where the function set it (MUF-237, 238). A `MOVE` of the whole group looks at all its bytes. So these stop with UCA081, by default:

| Bytes | Way out in the function |
| --- | --- |
| Elements which an `OCCURS DEPENDING ON` leaves out: the greatest length counts (MUF-139, 390) | `INITIALIZE R` before the count and the elements are set |
| `FILLER` (MUF-391) | `INITIALIZE R WITH FILLER`, or `MOVE SPACES TO R`, before the items are set. Not `INITIALIZE R`: it leaves `FILLER` as it was (HRLHLHPDF90B) |
| The bytes in front of a `SYNCHRONIZED` item with `IBMCOMP` (MUF-391; without it `SYNCHRONIZED` is documentary, HRLHLHPDF40N) | `MOVE LOW-VALUES TO R` before the items are set |

A `CALL` in the function which passes the group is a look at all its bytes too, and has the same ways out (MUF-399). A program which only fills the group is called behind one of them.

- **`INITIALIZE` in a compiled program** (`Operation::Fill`; `fills`, llvm `undefined.rs`) does what it does in `run`: the marks go in the pieces which it fills, and nowhere else. So a `FILLER` without a value stays marked (MUF-391).
- `unguaranteed` fills the group with spaces, as MUF-237 has it.

The analyses have nothing new: no gate message from `check`, the graph as in slice 1 (MUF-397). Java refuses the source.

### Which row refuses what

Each row of a later slice is refused in slice 1 by one row of the gate, or is about an analysis:

| Row | It refuses | Rows of later slices |
| --- | --- | --- |
| MUF-084 | a function which refers to itself | 091 |
| MUF-251 | a reference in a subscript or a reference modification inside a condition, and any reference in a condition outside the forms of the built slice | 283 (in a condition); 119 (`SEARCH ALL`, its own words); 248 (coverage) |
| MUF-119 | a reference in the `WHEN` condition of `SEARCH ALL`, as the number of its tests is not told | 119 (`SEARCH ALL`) |
| MUF-271 | a function where a receiver is, up to slice 5 | 223 to 225, 272, 273 |
| MUF-274 | statements and data of the function | 075, 077, 079, 112, 114, 143, 233, 236, 258, 276 |
| MUF-277 | a second reference which does more than compute, and a reference in the argument of another | 082, 226 to 231, 239, 247, 252 to 257, 261, 275, 289 |
| MUF-278 | an operand which is reached, by a function which does more than compute | 081, 232, 245, 246, 259 |
| MUF-279 | a receiver which is reached, by a function which does more than compute | 131 to 133, 260 |
| MUF-280 | definition and name | 009, 014, 016 to 019, 060, 086, 087, 244, 265, 266 |
| MUF-281 | parameters and arguments | 023, 039, 043, 050, 051, 054 to 057, 092, 105 to 107, 242, 262, 263 |
| MUF-440 | an argument which is no item, or is declared in the procedure division | none |
| MUF-445 | a group as parameter with `OCCURS DEPENDING ON`, `NATIONAL`, `BIT`, `OCCURS UNBOUNDED` or a pointer | none |
| MUF-282 | results | 067, 125, 135 to 138 |
| MUF-283 | the statement and the place in it | 115 to 118, 120 to 124, 126 to 128, 240, 264, 267, 268, 288 |
| MUF-284 | the unit with the reference | 100, 141, 142 |
| MUF-290 | a part of a parameter which can go beyond it; taken from slice 2b on, where a neighbour in the level 01 is refused as MUF-278 and 279 | 291, 292, 466, 468, 469, 470 |
| MUF-294 | two parameters with one storage; taken from slice 2b on, with the point UCA067 at the reference | 295, 474, 475 |
| MUF-299 | a longer item, and a table without a check, on a parameter; taken from slice 2b on, where a neighbour in the level 01 is refused as MUF-278 | 300, 466, 472 |
| MUF-285 | nothing: until slice 3 the graph says `user-function` in `unknown` | 097 to 099, 144 to 146, 286 |

MUF-108 and 109 have no function; they run already and need only their test. Rows 083, 287 and 293 are not refused by the gate: the lowering stops them at the run, where the pages differ ([Conditions (slice 4)](#conditions-slice-4)).

## Parts

| File | Now | With this design |
| --- | --- | --- |
| `crates/cobaltite-grammars/kg/Cobol.kg` | parses the definition, `REPOSITORY` and the forms of a reference, but for a program contained in a function and `FUNCTION name ()` | unchanged |
| `user_functions.rs` in `cobaltite-semantics` | for the forms of slice 1, and the gate | the one place which says what is a reference to a function of the user, and how each argument is passed; the gate takes conditions (`IF`, `UNTIL`, `SEARCH` not `ALL`, `EVALUATE`), refuses `SEARCH ALL` in its `WHEN`, `one_in_each_unit`, and `computes_only` ([Conditions (slice 4)](#conditions-slice-4)) |
| `crates/cobaltite-semantics/src/build.rs` | makes a name of `REPOSITORY` an "intrinsic function" if there is one of that name, also without `INTRINSIC` | keeps which of the two the entry says |
| `crates/cobaltite-semantics/src/uses.rs`, `types.rs`, `calls.rs` | `is_argument` and `is_own_function` ask `user_functions.rs` whether the unit knows the name | ask `user_functions.rs`; an activation is a call in the summaries |
| `crates/cobaltite-semantics/src/prototypes.rs`, `prototypes/called_as.rs` | compare the descriptions of arguments and parameters for prototypes | the same comparison for functions |
| `crates/cobaltite-ir/src/lower.rs`, `functions.rs` | lower the unit and the reference of slice 1 | lower the unit; a reference reads the hidden item of its result; `Lowerer` holds the `prepared` activations of the statement being lowered |
| `activations.rs` in `cobaltite-ir` | for one activation in a statement | prepares the activations of a statement at its start and emits each one in its block (`prepare_activations`, `emit_activation`); `check_beside` takes its scope; `activate(s)` is both for the statements whose references stand at the start |
| `crates/cobaltite-ir/src/conditions.rs` | lowers a condition to one `Condition` | `condition_plan(node, subject, opened)` returns `One(Condition)` without a reference, or `Split(Shape)` with one `Leaf` per simple condition; `Reader` builds the `Shape` beside the `Condition`; the subject context is that of `condition_about_in` for `EVALUATE` condition subjects and value-subject partial expressions |
| `crates/cobaltite-ir/src/statements.rs` | `IF`, `UNTIL`, `EVALUATE` lower one branch per `IF`/`WHEN` | `if_statement` branches on the plan through `branch_plan` (same `undefined_on_failure` handling as `branch`); `test` (`PERFORM` `until` and `varying`) takes a `Plan` and keeps the `tested`/`debug_loop` path for `Split`; `evaluate` has the path without points (no copy of a value subject, a condition subject in a flag, a branch per `WHEN` and per object classified by its subject, refusals at the run) |
| `crates/cobaltite-ir/src/searching.rs` | `SEARCH WHEN` lowers one branch per `WHEN` | `WHEN` conditions through `condition_plan`; `AT END` statements unchanged; `SEARCH ALL` is refused by the gate |
| `reach.rs` in `cobaltite-ir`, `given.rs` in `cobaltite-semantics` | for slices 1 and 1b: what the function reaches beside the reference, from what the family of the unit gives away | the same; an operand which is reached is compared |
| `beside.rs` in `cobaltite-runtime` | not there yet | for run and compiled programs: what the activations of one statement did, and whether their order can be seen |
| `crates/cobaltite-interp/src/lib.rs`, `crates/cobaltite-llvm/src/emit.rs` | enter and leave a called program and a function, by the end `Activate` of a block | the same |
| `crates/cobaltite-graph/src/calls.rs` | edges for `CALL` | the same edges with `via` = `function` |

### Functions this design uses

| What it answers | State | When it does not know |
| --- | --- | --- |
| Which reference is to a function of the user, and how each argument is passed | new, `user_functions.rs` | refused by the gate |
| Whether argument and parameter have one description | exists: `has_same_definition`, `crates/cobaltite-semantics/src/prototypes.rs`, line 1150. New: a call of it for functions; `compare`, line 626, starts from a `CALL`. **New, slice 3:** whether `DECIMAL-POINT IS COMMA` and the currency sign are the same in both units, which it does not ask (MUF-043); slice 1 takes no edited picture | what the layout does not know is an error today, and stays one |
| What a program does with a parameter: reads, writes, takes its first value | exists: `effect`, `crates/cobaltite-semantics/src/uses.rs`, line 1702, with `Effect` in `calls.rs`, line 190. It is for parameters only | `is_guess`: reads and writes |
| **What a unit keeps:** which of its own kept items, and which `EXTERNAL` items, it may write, and which it may use before it sets them | new: `effect` asked for these items, from the start of the unit | writes and uses |
| Whether two places can be one storage | exists: `can_share`, `crates/cobaltite-ir/src/held.rs`, line 26, private to that file and opened for this. Not `shares`, line 176, which takes two parameters for two items | they can |
| Whether a program can keep the address of an item | exists: `Program::gives_away`, `crates/cobaltite-semantics/src/given.rs`: what the source gives away. Not `keeps_addresses` of the IR, which needs all programs of the run, lowered | it can |
| Whether two items are in one storage | exists: `first_there`, `crates/cobaltite-semantics/src/uses.rs`, of the record | |
| **Whether a function can reach an operand of the caller** | `is_reached`, `reach.rs`, from the two before: the operand can share storage with an argument by reference, or with its level 01 where `can_leave_parameter` says so or the function can call; is in `LINKAGE` or where a pointer says; or, if the function can call or an argument can be any storage, is `EXTERNAL`, in storage which is given away or of a unit which can be called again, registers and indexes too ([slice 1b](#what-a-function-which-can-call-reaches)) | it can: refused in slice 1b, its bytes are compared from slice 2 on |
| Holding a subscript, position or length in a hidden item | exists: `hold`, `held.rs`, line 210, private to that file | |
| Whether a part can end behind its item | exists: `can_leave_item`, `crates/cobaltite-ir/src/operands.rs`, line 370 | it can |
| **Whether a function can go beyond a parameter** | new: `Program::leaves_parameters` and `leaves_returning` in `user_functions.rs`, filled in `check` from `parts::use_leaves` (a part beyond the parameter, a longer item in its storage, an unchecked table there; also through a reference to a function which leaves the parameter given to it). The ONE place all ask: `computes_only` in `user_functions.rs`, `goes_beyond_linkage` in `parts.rs` (D4), and IR `can_leave_parameter` in `activations.rs` read `callee.program.leaves_parameters` ([slice 2b](#parameters-which-go-beyond-themselves-and-one-storage-slice-2b)) | it can: the widened reach refuses what stands beside the reference |
| Whether two parameters, or a parameter and the returning item, have two storages | exists: `taken`, `crates/cobaltite-ir/src/taking.rs`, with the point `UCA067`; slice 2b has `Takes::returning` and `Ask::second = None` for the returning item, and asks it for functions before the run in `refused_calls` and at the activation | asked at the activation; the returning item is always a second storage |
| **Holding the bytes of an operand and comparing them** | new operation, `Operation::Same` | |
| Marks of bytes without a value | exists: `Marks::mark_point`, `crates/cobaltite-runtime/src/undefined.rs`, line 72; `watched`, `crates/cobaltite-ir/src/undefined.rs`, line 864. New: the returning item and the hidden item of its result are watched | |
| Entering a unit, placing its returning item, seeing a second activation | exists: `enter_program_at`, `place_returning` and `is_called_again`, `crates/cobaltite-interp/src/lib.rs`, lines 1333, 1308 and 938; `call_found_to`, `crates/cobaltite-llvm/src/emit.rs`, line 4183 | |
| Performing a section used as a function before its statement | exists: `section_functions`, `crates/cobaltite-ir/src/sections.rs`, line 281, the model for `activations.rs` | |
| **Whether a condition has a reference below it**, and the `Shape` of its `AND`, `OR`, `NOT` | new: `condition_plan` in `conditions.rs`, from the `prepared` activations of the statement; `Reader` builds `Shape` beside `Condition` | no |
| **Whether a function only computes its result** | new: `computes_only` in `user_functions.rs`, walked over the statements, targets, names and references of the function | a function not proved to be so counts as doing something (`Operation::Fail` where the pages differ) |
| **The unit of a reference** | new: `unit_of` in `user_functions.rs`, from the statement kind and the condition combinators | the whole statement |
| The block of a second `WHEN`, and the matched block of a `WHEN` | new in `evaluate`: `Operation::Fail` at the start of the block (existing operation) | `run` and compiled stop with its text |

## Data and states

- **A function** has its own data like a program. `WORKING-STORAGE` and files keep their last state in the run (HRLHLHCPRO01U955); the ranges of `PERFORM` and `ALTER` begin anew at each activation (`lyz1742953030681`).
- **The returning item** is a formal description. Its storage belongs to the unit which refers to the function, and is undefined until the function sets it.
- **An argument** arrives in one of three ways, chosen by the parameter and the argument:

| Parameter | Argument | Way |
| --- | --- | --- |
| `BY REFERENCE`, or nothing written | can receive a value | by reference: one storage |
| the same | literal, expression, function, constant | by content: a copy described as the parameter, filled by `COMPUTE` without `ROUNDED` or by `MOVE` |
| `BY VALUE` | numeric | by value: a copy. The parameter is at most 4 bytes for 32 bits and 8 bytes for 64 bits, and not `COMP-1` or `COMP-2`; Visual COBOL 2.3 U2 has only the limit of 8 bytes |

### In semantics

```rust
/// One reference to a function of the user, in the order in which the source has them.
pub struct Activation {
    /// The reference: `qualifiedDataName`, `functionWithoutKeyword` or `function`.
    pub node: Rc<Tree>,
    /// The innermost statement it stands in.
    pub statement: Rc<Tree>,
    pub function: ProgramId,
    /// Upper case.
    pub name: String,
    pub arguments: Vec<Argument>,
    /// `(2:3)` behind the arguments.
    pub modifier: Option<Rc<Tree>>,
    /// The function has a CALL, or refers to a function which has one.
    pub can_call: bool,
    /// The function only computes its result and does nothing else ([Conditions (slice 4)](#conditions-slice-4)).
    pub computes_only: bool,
}
pub struct Argument { pub node: Rc<Tree>, pub way: Way, pub parameter: ItemId }
/// `Reference`: one storage; `Content`: a copy described as the parameter.
pub enum Way { Reference, Content }
```

- `Program::activations` has them; nobody else looks for the name of a function in a tree. `computes_only` is set for each activation from the function it names, like `can_call`; a function is computed before the units that refer to it (it stands in front in the source).
- The parser gives one reference in four shapes, as it does not know the name: `ADDUP (X Y)` is a data name with subscripts, `ADDUP ("AB" X)` and `ADDUP (X * 2 Y)` a function without the word, `FUNCTION ADDUP (X Y)` a function, and `ADDUP` alone a data name. One function, `written`, gives name, arguments and reference modifier for all four. `ADDUP (2:3)` is the modifier (MUF-023).

### In the IR

```rust
/// A function of the user. Nothing which looks for a program finds it: the start of the run, CALL, CANCEL.
Unit::Function
/// Goes to `then` when the function comes back, with its result in `result`.
End::Activate { function: String, arguments: Vec<Argument>, result: Place, then: BlockId }
/// A condition to branch on: one Condition as today, or one Leaf per simple condition.
pub(crate) enum Plan { One(Condition), Split(Shape) }
pub(crate) enum Shape {
    Leaf { condition: Condition, nodes: Vec<Rc<Tree>>, subject: Option<Rc<Tree>>, at: Rc<Tree> },
    Not(Box<Shape>),
    And(Box<Shape>, Box<Shape>),
    Or(Box<Shape>, Box<Shape>),
}
```

- `function` is the name outside. It is made an index when the programs of a run are joined, so that a function of another source needs no other end.
- **An end of its own, not `End::Call`:** the code that looks at a `CALL` asks for libraries, MQ, CICS, call conventions, `ON EXCEPTION` and a name in an item. None of that is for a function, and an end which nobody expected would be taken by them without a word. With a new one each `match` without `_` needs an answer.
- `result` is a hidden item, one for each reference, described as the returning item. It has the kind of that item, so a sign, a scale or an edited picture is read from it by the rules of the returning item. The kind of a group is that of `PIC X`; whether it is one the lowering keeps beside it ([slice 1d](#slice-1d-a-group-as-result)).
- A `Shape` leaf carries its lowered simple `Condition`, `nodes` (the items of that simple condition, to find its activation and the position of the branch), and `subject`: the source node of the subject which an abbreviated relation leaves out, `None` for every other leaf. Its activations are those prepared under `subject` and `nodes`. No `Condition` variant is added: the IR matches of `cobaltite-interp`, `cobaltite-llvm` and `cobaltite-java` are unchanged.

## Steps

### Before the run, in semantics

1. **The name.** `REPOSITORY` of the unit or of one around it, or the function itself. With `INTRINSIC` there, or without an entry, it is the intrinsic function. `DIALECT"ENTCOBOL"` takes the word `FUNCTION` in place of the entry.
2. **The header:** `RETURNING` is there, at most 62 parameters, `BY VALUE` within its size.
3. **The place** of each reference, as the gate takes it or refuses it, and the unit it belongs to (`one_in_each_unit`).
4. **The arguments:** their number, their way, their descriptions against the parameters.
5. **The result:** its class where it stands, a reference modifier, an integer where one is wanted.
6. **`computes_only`** for each function, in source order, and on each activation from its function.
7. **A function which names itself.** A ring through a `CALL` is seen in the run only.

### Lowering a statement

`activations.rs` puts the activations of a statement in front of its operations, as `sections.rs` does for a section used as a function. Since `IF`, `UNTIL`, `SEARCH WHEN` and `EVALUATE` emit an activation at the simple condition, object or subject where it is reached, a statement's activations are **prepared** at its start and **emitted** in their blocks ([Preparing and emitting an activation](#preparing-and-emitting-an-activation)):

1. Innermost first, and those of one level in the order of the source. What stands in a nested statement belongs to that one: a function behind `ON SIZE ERROR` is activated only there (MUF-240).
2. For one activation, each argument from left to right:
   - by reference: its place. A subscript, position or length that a later argument can change is held in a hidden item (MUF-226);
   - by content: a hidden item described as the parameter, filled by the operation of a `COMPUTE` or `MOVE`. A size error is that of the `COMPUTE`;
   - by value: a copy, as for `CALL`;
   - surplus: evaluated, not passed.
3. The block ends with `End::Activate`; the statement goes on in the next block. For `IF`, `UNTIL`, `SEARCH WHEN` and `EVALUATE` this block is the one of the simple condition, object or subject reached ([Conditions (slice 4)](#conditions-slice-4)).
4. The statement is lowered as if the hidden item stood in the place of the reference.

A program without a reference to a function keeps its blocks and operations as they are. A statement of another kind than those four emits its activations at its start, as before.

### At an activation, in run and in compiled programs

1. The parameters are placed as for a `CALL`: by reference on the storage of the argument, one that is missing as "not given".
2. The bytes of `result` are marked as undefined, and the returning item of the function is placed on them.
3. The function is entered as a called program: its first activation puts the `VALUE`s, later ones find its last state. The register `RETURN-CODE` of the caller is not touched.
4. It runs to `EXIT FUNCTION`, `GOBACK` or its end, and goes to `then`. `STOP RUN` ends the run.
5. A run-time error names the line in the function, as in a called program.

**Bytes which are not known** (`Unknown` of [unknown-contents.md](unknown-contents.md), as those of new memory) keep their marks in the storage of the argument. An argument by reference is no look at them. `MOVE P TO W` in the function moves them on into its `WORKING-STORAGE`, and only the look at such a byte there is refused (MUF-298). `can_arise` asks all units of the run, functions too, so a compiled function has the checks. The marks of `Marks` are not carried by a function, as by no program which goes back to its caller (`not_first`): there the `MOVE` is the look.

## Order of evaluation

| What | When | Rows |
| --- | --- | --- |
| Arguments of one function | from left to right, at the beginning of the activation (`vka1742953022502`) | 048, 049, 082, 226 to 228, 275 |
| A function sent by `MOVE` | once, before the first receiver; subscripts of the receivers after it (HRLHLHPDFA02) | 070, 132, 133 |
| A sender beside a function in the subscript of a receiver | before that function: "MOVE a(b) TO temp", then the receivers (`ipv1742952255825`); for arithmetic the "initial evaluation" (`uuc1742953047803`) | 225, 272, 273 |
| A function in the subscript of a receiver of `MOVE`, `ADD`, `SUBTRACT`, `MULTIPLY`, `DIVIDE`, `COMPUTE` | at the turn of that receiver, after those before it are stored (`ipv1742952255825`, `uuc1742953047803`) | 223, 224 |
| A receiver which is an operand too, `ADD F (X) TO X` | its value at its turn, after the function: "the current value of identifier-2" (`aik1742952402134`) | 130, 131 |
| The subscript of a receiver of arithmetic, `COMPUTE T (I) = F (I)`, also behind `GIVING` and `REMAINDER` | at the turn of that receiver, after the function | 260 |
| The simple conditions of a condition | from left to right, as far as needed; one `End::Branch` per simple condition with a reference | 071, 080, 108, 109, 110, 111, 234, 235 |
| The subject which an abbreviated condition leaves out | again in each simple condition, in front of its object | 410, 411, 413, 414, 424 |
| `EVALUATE`: the subjects | the function once, before the first `WHEN`; the items beside it are read at each `WHEN`, and nothing can have changed them. A subject whose objects are all partial expressions: in each of their simple conditions | 083, 250, 270, 416, 421 |
| `EVALUATE`: a `WHEN` condition | when its `WHEN` is reached | 249 |
| `EVALUATE`: a value object of a `WHEN` | when the `WHEN` is reached and its earlier objects matched, left to right | 250, 269 |
| `EVALUATE`: a value object behind a matching `WHEN`, or a value object or subject behind an object which does not match | the pages differ; the run stops as not yet if the function does more than compute | 287, 293, 420 |
| The reference modifier behind the arguments, `F (I) (I:1)` | "immediately after evaluation of the function": with what the function left in I (HRLHLHCLANU045F005, `zov1742953022595`) | 246 |
| Any other operand beside a function which only computes; several of these in one unit | no order gives another result: in the order of the source | 446 to 452 |
| Any other operand beside a function which changes it | not told: a point | 081, 229, 231, 245, 255, 258, 259, 268, 288, 291, 300 |

No page tells the order of the operands of one expression; "from left to right" is said of its operations (`ifj1742953045882`). The point arises **only where the run really meets a difference**, never for a possibility. There are three ways to see one.

### An operand of the caller which a function changes

`X + change (X)`:

1. If the function cannot reach the operand, nothing is done; one which only computes reaches none. Until slice 2 is built an operand which is reached is refused.
2. Otherwise the caller holds the bytes of the operand in a hidden item before the activation. After it, `Operation::Same` compares them with the bytes at the place of the operand now. Equal: the statement goes on (MUF-232, 233). Different: the point, refused there.
3. **The place is found again after the activation**, with the subscript, position and length of then: in `T (I) + change (I)` the bytes of T(1) are compared with those of T(2). A place that cannot be found at one of the two moments counts as different, and gives the point, not the error of the subscript. If it cannot be found at both, the error of the operand is told (MUF-259). Only bytes are compared; no number is read from them.
4. An argument of a second function beside the first one is such an operand (`change (X) + change (X)`).
5. For a receiver whose place is found "once" before the statement (`STRING`, `INSPECT`), its subscript, position and length are compared, not its bytes (MUF-268). `UNSTRING` has two rules for its receivers (`bwn1767610611286`); Micro Focus is taken as "once", as [string-subscripts.md](string-subscripts.md) decides, so it is the same there, and with `OLDSTRSUB` the subscript is found after the function (MUF-288).

The caller holds all of it, in its own storage. An item is no such operand if it is only a receiver, or if a page gives its time: the rows of the table above.

### Two functions beside each other: what a unit keeps

`counter () - counter ()`: the second activation finds what the first one left. The caller cannot reach the `WORKING-STORAGE` of the function, so it compares no bytes there. `beside.rs` notes which units are entered instead:

1. Each unit has two sets, known when it is lowered: what it may write and what it may use before it sets it, of its own kept storage (one thing for each unit) and of the `EXTERNAL` records (one thing for each).
2. While a statement has functions beside each other, each unit that is entered, by an activation or a `CALL`, adds its sets to those of the activation it runs in. Where nothing is entered nothing is noted, so a function called by an item needs no guess.
3. A unit is refused with the point when it is entered in a later activation and uses what an earlier one may have written, or the reverse, before its first statement.

- An item that each activation sets before it uses it is in neither set, so `addup (1 2) + addup (3 4)` runs (MUF-230). An item with a `VALUE` which is only read is not written, and is no difference at the first activation either: no bytes are compared (MUF-256).
- **The limit of the simple rule:** a unit which uses a kept item on a path that is not taken, or passes one by reference to a program called by an item, is refused at its second activation too (MUF-257). A `MOVE` of each result to an item settles it.

### Two functions beside each other: what is outside

`f (1) + f (2)` where both show a line. `beside.rs` notes input and output **when it is done**, by its channel:

| Channel | Two activations differ if |
| --- | --- |
| The terminal: `DISPLAY`, and `ACCEPT` from the console. `ACCEPT ... FROM DATE`, `DAY` or `TIME` is none (MUF-289) | both use it |
| A file connector | both use it |
| Two connectors of one file | one of them writes |
| A library routine with an effect outside, `EXEC SQL` and `EXEC CICS` in a called program | both do one of these |

The point is refused before the second one does its input or output. A `DISPLAY` on a path which is not taken does nothing, so it is no reason (MUF-252); nor are two different files (MUF-253) or a `CALL` by an item (MUF-254).

The notes are kept on a stack, one level for each such statement which is under way, and cost a test for "none" elsewhere. Both ways of running call the same code.

### With `unguaranteed`

Nothing is compared or noted. An operand left of the function uses the held bytes, one right of it the new ones; the activations run from left to right. The warning is given when the program is lowered, so a compiled program needs none at run time. It is given where the point can arise, by the same question about reach, and for two functions if one of them, or a program they call by a literal, keeps something or does input or output; a `CALL` by an item counts as doing so. This can warn of what never happens, and changes no result.

### What is needed from `evaluate-when.md`

Slices 1 to 4 need nothing from it: an activation stands in front of the operations of its statement, or, for `IF`, `UNTIL`, `SEARCH WHEN` and `EVALUATE`, in the block of its simple condition, object or subject, before that block's `End::Branch`; the statements which `when.rs` asks (`MOVE`, `INITIALIZE` and the others with `Once`/`Late`) are not the ones whose condition carries an activation, and the gate refuses a function in a receiver. Slice 5 needs:

- **`operands` answers for the end of a block too.** It takes an `Operation`; `End::Activate` uses its arguments, and changes those by reference, `EXTERNAL` items and `result`.
- **A role for arguments, `Role::Given`.** An argument by reference is no `Sent` operand: in `MOVE addup (X change (X)) TO Z` the activation of `addup` gets X, which `change` has changed, and that is right (MUF-228). As `Sent` it would be `Once`, and the check of the finished list would report a gap.
- **`known` and that check go over the blocks of one statement.** Both take one list of operations, and an activation splits it. Java needs it for WHN-168.
- **`MOVE` holds its sender** and has one operation for each receiver as soon as a receiver has a function in its subscript (its step 4), as an activation has to stand between them.
- A hidden item of a result is no operand of the statement and is never held again.

## Functions beside operands and each other (slice 2a)

No page tells the order in which the operands and the functions of one expression are evaluated. None is needed where every order gives the same result, and that can be seen in the source. This slice takes these forms; slice 2 compares what is left.

**A function either only computes (`computes_only`, [`EVALUATE` without points](#evaluate-without-points)), or it does more.** What it does more is not asked. Three rules follow, each with its default:

| Rule | Default | Exception | Rows |
| --- | --- | --- | --- |
| **1. Operands and receivers** beside a function | runs | the function does more than compute, and can change it (`is_reached`): refused as before | 446 to 448, 278, 279 |
| **2. Several functions** in one unit | refused | at most one of all references of the unit does more than compute: runs | 449 to 452, 277 |
| **3. Links:** with `STICKY-LINKAGE"2"` a parameter which is left out is still the argument of a reference before | a reference which **reads a link** is the only one in its unit, and beside literals only | **items and receivers may stand beside it if its function only computes.** Every other reference is free, but two which **write** the same link are refused if a reference of the source reads it | 344, 358, 431, 432, 453, 454 |

An unchecked subscript is asked before all three: with `NOBOUND` and `NOBOUNDOPT` it can show any storage, the hidden result included, so an item with a computed subscript stays refused beside every function (MUF-299, 656). One place is not asked, as before: the left out subject beside a function which only computes, as `T (J) = 1 OR ADDUP (X Y)`, which runs.

**Why each default is right:**

- **Rule 1.** A function which only computes stores into its returning item alone. That is a hidden item of the unit with the reference, one for each reference, which has no name and whose address nobody gets. So it is no operand, no receiver and nothing which tells where a receiver is, whatever section these are in. An item of `LINKAGE`, or one whose address was set, can be the storage of an argument, but the argument is only read (MUF-448). There is no list of places, statements or kinds of items.
- **Rule 2.** The one function which does more is compared with everything else in the unit, and the arguments of the other functions are operands there: `ONE (Y) + SHOW (X)` runs, `ONE (X) + SHOW (X)` is refused with "can change the operand X". Two which only compute cannot see each other but for rule 3.
- **Rule 3.** A link is storage which no operand names. The item behind it can be of any unit of the source, so no list of owners is asked. Beside nothing but its own arguments and literals there is no order to see, and beside an item there is none if the function changes nothing (rule 1); the arguments are taken from left to right before the function begins. A reference which gives its arguments cannot see a link. But it leaves one: after `PUREF (X K) + PUREF (Y K2)` a later `PUREF (X)`, alone in its statement, gives 16 or 62 by the order, so the two are refused where such a reference exists.
- **A result is not lost while the other functions run.** Each reference has its own hidden item. Only the same statement could overwrite it, in a unit which was called again meanwhile, and there it activates the function which is under way a second time, which ends the run (MUF-103).

A model of the three rules executes each statement in every order, with programs which give items of their own and are called by the unit or by a function. It finds no accepted statement whose orders differ, and finds some as soon as one condition is left out.

### What changes in the code

**`user_functions.rs` (semantics)**

1. **`computes_only` is known before the units are asked.** `check` makes the map `computes_only` directly behind its loop over the units, from `found.activations`, before it moves the errors and refusals into the model. The functions are taken in the order of the source: a function stands in front of each unit which refers to it, so its answer is there, for a function which refers to another one too. `can_call` can stay where it is.
2. **`one_in_each_unit` leaves `references` and is called behind that map**, once for each unit in ascending order, with the map. It skips a reference whose function only computes. For each other reference it looks for the first one before it, in the same unit, which does more too; the rest of it (`is_told`, words, node) stays. Its refusals go into `found.refused` as now, so an error of the source still goes before them. `unit_of` stays.
3. **New: `links`**, the one place which knows what a reference does with links. It is asked behind `check`, when the units have their activations.

```rust
/// A parameter of a function with STICKY-LINKAGE"2": the function, and the record of the parameter.
pub type Link = (ProgramId, ItemId);
/// Why a reference can read a link.
pub enum Reads {
    /// This parameter is left out, by the reference or by one in its function.
    LeftOut(Link),
    /// Its function calls a program, itself or inside.
    Calls,
}
pub struct Links {
    /// `None` only where it is proven that no link is read.
    pub reads: Option<Reads>,
    /// The parameters which it gives, itself and in its function.
    pub writes: BTreeSet<Link>,
}
pub fn links(model: &Model, a: &Activation) -> Links
/// Each parameter which some reference of the source leaves out, in every unit, methods too.
pub fn links_read(model: &Model) -> BTreeSet<Link>
```

   - **The default is that a reference reads a link.** In a source where a function has `keeps_all_links`, it does not only if all of this holds: it gives an argument for each parameter; its function has no `CALL`, which is `can_call`, set for what stands inside as well; and the same is true of each reference in its function. `LeftOut` is told before `Calls`.
   - A parameter which is left out counts always, whether the function names it or not: no list of names which can stand for it, as a condition-name below it or a record which redefines it, has to be whole. Only a function without `keeps_all_links` leaves none behind.
   - A `CALL` counts always, whatever is called: a program can enter a method by `INVOKE`, or call the next one by an item. The other ways out of a function, `INVOKE`, `CHAIN` and the like, are refused in a function by the gate (`TAKEN_IN_FUNCTION`); one which is taken there later has to set `can_call`.
   - The writes are the parameters given by the reference and by those in its function. Those of a called program need no list, as such a reference is the only one in its unit.
   - A source in which no function has the directive has no links. No item is looked at, and no owner.

**`reach.rs`**

4. `Reached` gets `changes_nothing: bool`, from `a.computes_only`. **`is_reached` returns `false` first if it is set.** This one condition is rule 1, for operands, receivers, what tells where they are, the modifier behind a reference, and items in `LINKAGE`.
5. **What goes:** `kept_links`, `whole_item`, `Reached::kept`, the field `given`, and the places which `kept_links` adds in `reached_by`; `by_reference` is again the arguments of this reference and nothing else. In `activations.rs` the block behind "What another function still has from a reference before" in `check_beside_in` goes too. Rule 3 answers all of it.

**`activations.rs`**

6. `emit_activation` still walks `own` for every function, as `check_subscripts_beside` hangs in this walk, and `outside` for those which do more. Behind the two walks comes **`check_links_beside`**, for every function, with `own` and `outside` together. `a` is the reference which is emitted, `o` each other one prepared below these nodes (`prepared_under`):
   1. `a` reads a link and another reference stands beside it, or, if its function does more than compute, an item: refused at that node.
   2. An `o` reads a link: refused at `o`, with `a` as what stands beside it. Both are asked, as a subject of `EVALUATE` meets a function of a later `WHEN` only when that one is emitted.
   3. `a` and `o` write one link which is in `links_read`: refused as two functions.
   - **The item which stands beside `a`** is found by one walk over the same nodes as in `check_beside_in` (a nested statement is left out), only for a function which does more: an identifier which is no constant, so an item, a condition-name, an index, a register or a switch. A receiver which is only stored into is none, but its subscripts and its modifier are: `COMPUTE K = BUMP (X)` and `MOVE BUMP (X) TO T (2)` run, `TO T (J)` is refused. The arguments of `a` are not walked, a function in them included; the modifier behind `a` is.
7. **Order of the refusals of one reference:** subscript, operand or receiver, links. Two functions which do more are refused in semantics, before all of them.

**`conditions.rs`, `emit_leaf`**

8. It takes **all** references of the left out subject, then all of the leaf, in the order of the source, where it takes the first of each now. Else `ONE (X) + ONE (Y) = 1 OR 2` ends with the internal error of `all_emitted`.
9. Its test for two functions asks the first which does more on each side (`impure_under`, `pub(crate)` for this), not the first reference of each side: `ONE (X) + SHOW (X) = 1 OR ONE (Y) + SHOW (Y)` is refused.

**`statements.rs`, `EVALUATE`**

10. An object which one page leaves out and the other evaluates writes a link or does not. So `object_fail`, and the stop where an object does not match, ask "does more than compute, **or** writes a link which is in `links_read`" (a second function beside `impure_under`). That holds where every reference gives the same item too: the first one of a run leaves a link or none. The stop at the second `WHEN` and the test for two functions before the run ask as now: the same subject once more writes the same link.
11. Nothing else: `activate_at` emits all references of a node, and each subject or object is a unit.

The interpreter, `cobaltite-llvm`, the native library and Java are not touched: several `End::Activate` stand one behind the other already. **Interfaces:** new and `pub` in `cobaltite-semantics` are `Link`, `Links`, `links` and `links_read`; `Reached` and what else changes is private to `cobaltite-ir`.

### In which order things happen

The references of a unit are activated in the order of the source, each with its arguments from left to right, all in front of the operations of the statement. So the operands and subscripts are read after the last function, and a receiver is stored into after that. A statement with several receivers activates each reference once: `COMPUTE X Y = X + ONE (X)` stores one value into both, and in `ADD ONE (X) TO X Y` the second receiver gets the same addend, not one from the new X (MUF-447).

An error inside a function ends the run at that activation. In every order the run ends; **which message comes, and whether the line of a function which shows one is there, no page tells.** Ours is the order of the source: `SHOW (X) + OVER (0)` shows the line, and then ends with the division by zero (MUF-657).

### Refusals

| What | Words, all before the run and with "not supported yet: " in front | Rows |
| --- | --- | --- |
| Two references of one unit which do more than compute, or which write one link that a reference of the source reads | `the functions F and G in one statement; MOVE the result of the first to an item in a statement before, and use the item` | 277, 450 to 453 |
| A reference which reads a link and has another one beside it, or an item which its function could change | `the function VIA beside CHANGE (K), as the argument for Q of PUREF is left out there and is that of a reference before with STICKY-LINKAGE"2"; give the argument, or MOVE its result to an item in a statement before, and use the item`: the function of the reference; what stands beside it, as written; the parameter and the function which has it. For a function which only calls: `the function CALLER beside K, as it calls a program, which can use the argument of a reference before with STICKY-LINKAGE"2"; MOVE its result to an item in a statement before, and use the item` | 344, 358, 431, 432, 453, 454 |
| An operand or a receiver | as [Refusals](#refusals) has them | 278, 279, 448, 450, 451 |
| An unchecked subscript | `the function F beside T (I), whose subscript is not checked with NOBOUNDOPT; give BOUND` | 299, 656 |

At the run, as before: `the function PUREF in EVALUATE; MOVE its result to an item in a statement before, and use the item`, now also for a link (MUF-453).

**A second reference keeps the refusal of its place:** in an argument (`the function F in an argument of F`), in a subscript, in a receiver, in a statement with `ON SIZE ERROR`, in `SEARCH ALL`, with coverage and in Java.

### Programs which run today and stop

All have `STICKY-LINKAGE"2"` in the function and a reference which leaves out an argument, itself or inside, or whose function calls a program. All were tried with run and compiled, behind `PUREF (X K)` or `BUMP (X K)`, with X 12, Y 30, K 4, K2 50. No form without such a reference stops or gives another result, but for the last two lines, where a later statement has it.

| Form | Gave | Now | Way out, tried |
| --- | --- | --- | --- |
| `K + VIAB (X)`; `K + CALLER (X)` with `BUMP (W)` in the program called, or in a method which that enters by `INVOKE` | 106; 7, by the other order 105; 6 | refused before the run | `MOVE VIAB (X) TO J`, K + J: 106; 7 |
| `Y + BUMP (X)`; `Y + VIAB (X)`; `Y + CALLER (X)`, whatever is called, by a literal or by an item; `IF CALLER (X) = Y`; `ADD CALLER (X) TO Y`; `MOVE CALLER (X) TO T (J)` | 42; 130; 31; NO; 31; 1 | refused | `MOVE CALLER (X) TO J`, Y + J: 31 |
| `IF PUREF (X) = 1 OR PUREF (Y)`, `= 1 OR PUREF (Y K)`, `= 1 OR PUREF (Y K2)`, `= 1 OR CHANGE (Y)` | NO | refused | `PUREF (X K)` in each, or `MOVE PUREF (X) TO J`: NO |
| `IF VIA (X) = 1 OR CHANGE (K)`; `IF GIVER (X) = 1 OR PUREF (Y)`; `IF IDLE (X) = 1 OR CHANGE (Y)` | NO | refused | `MOVE` of the first to J, `IF J = 1 OR` the rest: NO |
| `IF PUREF (X) = 1 OR CALLER (Y)` with `PUREF (W W)` in the program called | NO | refused | `MOVE` of both, `IF J = 1 OR K2`: NO. With the first `MOVE` alone J, an item, is beside `CALLER (Y)`, which the next message says |
| `IF ONE (X) = 1 OR CALLER (Y)` | NO | refused | `MOVE CALLER (Y) TO J`, `IF ONE (X) = 1 OR J`: NO |
| `EVALUATE PUREF (X) WHEN CHANGE (Y)`, `WHEN PUREF (Y K2)`, each with a second `WHEN` | the second `WHEN` | refused | `PUREF (X K)`, or the `MOVE` |
| `IF PUREF (X K) = 1 OR PUREF (Y K)`, and `EVALUATE PUREF (X K) WHEN 1 ... WHEN PUREF (Y K2)`, with a later `PUREF (X)` in the source | a link by the order for the later one | refused as two functions | `MOVE` of the first to J |
| `EVALUATE 16 WHEN 16 ... WHEN PUREF (Y K2)`, `EVALUATE X ALSO 80 WHEN 1 ALSO PUREF (Y K2)`, with a later `PUREF (X)` | a link which one page writes and the other does not | stops at the run, as each function which does more there | `MOVE PUREF (Y K2) TO J` before |

**These go on running,** tried too: `Y + PUREF (X)`, `MOVE PUREF (X) TO T (J)`, `IF PUREF (X) = Y`, `= 1 OR Y`, `EVALUATE Y WHEN PUREF (X)`, `EVALUATE PUREF (X) WHEN Y`, `PUREF (X)` alone, `PUREF (X) * 2 + 1`, `COMPUTE K = PUREF (X)`, `MOVE PUREF (X) TO T (2)` and to several receivers, `IF PUREF (X) = 1 OR 16`, `= 1 OR PUREF (Y K2) = 80`, `= 1 OR CHANGE (K) = 7`, `= 16 AND Y = 30`, `EVALUATE PUREF (X) WHEN 1 ... WHEN 16`, `Y + IDLE (X)`, `CALLER (X) + 1`, `COMPUTE K = CALLER (X)`, `IF CALLER (X) = 1 OR 2`, `K + COND (X)`, and `Y + CALLER (X)` in a source without the directive.

### What is refused though no order differs

- **A function which does more, by the narrow proof:** one with a counter or a temporary in `WORKING-STORAGE`, `PERFORM VARYING`, or `STRING` into its result (MUF-230, 278).
- **A reference which reads a link, beside another reference, or beside an item if its function does more than compute:** also where the item beside it is of no reference at all, as in `Y + BUMP (X)`, where both references only read, as in `IF PUREF (X) = 1 OR PUREF (Y)`, where the function does not use the parameter, as in `IDLE (X) + ONE (Y)`, and where a called program refers to no function, as in `Y + CALLER (X)`. No list of what reads a link could be whole. The way out is one more argument, or the `MOVE`.
- **An item beside a function which changes another part of its storage,** as before.

The way out is always the `MOVE`.

### Who relies on this

- **Arguments from other sections, and groups as arguments** ([slice 3a](#where-an-argument-lies-and-groups-slice-3a)): for links there is nothing to add, as no rule asks where a kept item lies (MUF-431, 432 with an argument from `LINKAGE`, `EXTERNAL` and `GLOBAL`).
- **A part, a longer redefinition or an unchecked table on a parameter or on the returning item:** rule 1 rests on "stores into its returning item alone", and rule 2 on "reads only its arguments" as well. A function which can go beyond its returning item, as by `R (1:N)`, has to lose `computes_only`. One which can **read** beyond a parameter may stay beside operands, but not beside a function which does more: in `RDR (A) + CHANGE (B)`, B behind A in one record, RDR reads what CHANGE changes, though only A is named. It has to lose `computes_only` too, or its whole record has to count as its argument.
- **Recursion:** three sentences above end there. `computes_only` of a function which refers to itself is `false` now, as its own answer is not there yet: it has to be taken as true while it is found, else `N * F (N - 1)` stays refused. `links` then needs a set of the functions it has seen. And the hidden results and copies have to be of one activation, as a second activation no longer ends the run.
- **A function in the argument of another** takes the loop of `emit_leaf`. Rules 2 and 3 are not asked of a reference and one in its own argument: the page evaluates the inner one first, as in `PUREF (PUREF (X K))`.

## Parameters which go beyond themselves, and one storage (slice 2b)

Two slices, A then B; each can be coded and tested alone. **A** takes a part of a parameter or of the returning item, a longer redefinition and an unchecked table on a parameter, and reaches the level 01 of an argument accordingly; **B** takes two parameters, or a parameter and the returning item, which have one storage, with the point UCA067 at the reference. Dialect: Micro Focus only (functions of the user; tested at 2.3 U2 and 12.0). Java still refuses every source with a function (MUF-089).

### What is taken (both slices)

- In `user_functions.rs` `header_of`: the gate on a `LINKAGE` item in the storage of a parameter which is **longer** than the parameter (lines 985-999) goes. The gates on **two parameters with one storage** and on a **parameter with the storage of the returning item** (lines 976-984) go in slice B only; slice A keeps them.
- In `activations.rs`: `check_part_of_function` (line 503) and its call in `operands.rs` line 296 go; `check_table_of_function` (line 491) and its call in `lower.rs` line 3811 go. The gate for a reference which is taken (`check_subscripts_beside`, line 481) stays: with `NOBOUND` and `NOBOUNDOPT` `F (T (I))` and `F (X) + T (I)` remain refused as today (MUF-299).
- What remains refused by the other gates: `CANCEL`, `RETURN-CODE` as an operand, `ADDRESS OF` (MUF-353); a returning item which REDEFINES or is a parameter (MUF-301, a source error); an item which redefines the returning item (`gives back R, which V redefines`); an argument outside `WORKING-STORAGE` of the same unit (the gate of arguments outside WORKING-STORAGE), which keeps a function's parameter from being passed by reference to another function.
- **Taken:** a part `P (1:N)` of a parameter or of the returning item (also with numbers beyond the item); a redefinition of a parameter which is longer and used; a table in the storage of a parameter (or in the returning item's group) accessed with a subscript which is not a number, with `NOBOUND` and `NOBOUNDOPT`; `CALL "S" USING P (1:W)` in a function (D1, MUF-353); a part of a non-parameter redefinition of a parameter (D5); two parameters with one storage, and a parameter with the storage of the returning item (slice B).
- **`SSRANGE"2"`/`"3"` in the function** still checks every part at the run against its item (MUF-297, MUF-303 unchanged): `lets_parts_leave_linkage` false, so a part of the parameter itself beyond the item (`P (1:N)`) does not leave it and does not widen the argument. SSRANGE does not check a longer redefinition or a table: a part of a longer item leaves where the item occurrence goes beyond the parameter (`V (1:5)` of `V REDEFINES P PIC X(6)` over `P PIC X(4)`), while one within both `P` and `V` (`V (1:2)` of `V PIC X(4)` over `P PIC X(2)`) leaves nothing; a free table leaves through (c) (`has_free_subscripts` is false with `BOUND`, and true only with `NOBOUND` and `NOBOUNDOPT`, the condition of old `check_table_of_function`, `activations.rs` lines 475-478).

### ONE place: `use_leaves`, `leaves_parameters`, `leaves_returning`

Semantics answers once, in `user_functions.rs` `check` right after `unit.references()` and before `computes_only` (lines 367-376): a first pass over the functions in source order sets the leaves of each (the earlier functions are known for the pass-through), a second pass computes `computes_only`. The answers are two new fields of `Program` (next to `can_leave`, `lib.rs` line 377):

```rust
/// [MF] Parameters of the header (by `ItemId`) whose storage the function can leave.
pub leaves_parameters: BTreeSet<ItemId>,
/// [MF] The function can leave its returning item: a part beyond it, or a table in it whose subscript is not checked.
pub leaves_returning: bool,
```

The predicate for one use is in `parts.rs`:

```rust
/// [MF] The number a subscript or a bound is, when it is fixed: digits, a number in parentheses or
/// after `+` (as IR `position_in_item` gives `Expression::Number`, `operands.rs:425-435`), or the
/// name of a constant of `owner` whose value is an integer: a constant entry of level 78 or of
/// level 01 with CONSTANT (`01 K CONSTANT 1.`), both in `owner.constants` (`build.rs:1346,1547-1577`;
/// `constant_expressions::integer`, `constant_expressions.rs:367`, read as `named_item`, `:755`).
/// `None` for any other expression (a symbolic bound, as `beyond` `Some(false)`).
fn bound_number(owner: &Program, node: &Rc<Tree>) -> Option<u64>

/// Whether the use `node` of `item` in `owner` (a function) can touch bytes beyond `limit`'s storage (a
/// parameter, or the returning item, both level 01 of the same record):
/// (a) a reference modification: one-based start and length in bytes
///     `end = base + (start - 1) * width + length * width` (width 2 for national/DISPLAY-1, else 1),
///     where `base` is the start of the occurrence which the use can reach, counted for each table
///     around the item (`(k - 1) * stride` for a numeric subscript `k`, `(max - 1) * stride` for a
///     subscript which is not a number or is missing, `last` when there are more subscripts than
///     tables); without SSRANGE it leaves
///     when `end > lim`, and a symbolic bound leaves; with SSRANGE"2"/"3" it leaves only when also the
///     item occurrence `item_end > lim` (for a symbolic bound or without a length `item_end > lim`);
///     `(start:)` ends at `item_end`;
/// (b) the bytes of the item occurrence `item_end > lim` (no part);
/// (c) an item in a table whose subscript is not a number (as old `has_computed_subscript`), with
///     `by.settings.rules.composite_subscripts == Some(true) && !checks_bounds && !cuts_subscripts`.
pub(crate) fn use_leaves(by: &Program, owner: &Program, item: ItemId, node: &Rc<Tree>, limit: ItemId) -> bool
```

- **Bytes.** `lim = owner.items[limit].layout.map(|l| l.total())`; if `limit` or `item` has no `layout` the answer is `true`. `off = layout.offset` (the first occurrence's offset at the **greatest** counts: `Layout::offset` in `lib.rs:602-609`, "the offset is that for the maximum number of occurrences" when an OCCURS DEPENDING ON precedes it), `size = layout.size`, `width = 2` when the item is national or DISPLAY-1 (as `with_part` `is_wide`, `operands.rs:286`), else 1. `lowest_place` is **not** asked: it is the place at the least counts, not the greatest, and with an OCCURS DEPENDING ON before the item it is too far left (`D (3)` at 4 instead of 5, today-r3.log).
- **The tables around the item.** `tables` is the chain from `item` up through `parent` to its level 01 of which `items[t].occurs.is_some()` (item itself included when it has `occurs`), innermost first; each has `stride = t.layout.size` (bytes of one occurrence) and `max = t.layout.occurrences` (the maximum number of occurrences, `Layout::occurrences`). The subscripts written (outermost first) are paired with `tables` as `lowest_place` pairs them: the innermost table takes the last, the outermost table the first. `last = off + Σ (max - 1) * stride` (saturating; an overflow answers `true`) is the start of the last occurrence which can be selected, over all tables around the item, not the item's own `occurs` alone (`C` inside `G OCCURS 6`: `off 0 + 5 * 1 = 5`; `C` inside `H OCCURS 2` whose occurrence is 3 bytes and `G OCCURS 3`: `0 + 2 * 1 + 1 * 3 = 5`).
  - **Per table:** each table `t` contributes to `base`: `(k - 1) * stride` when its paired subscript is a number `k` (`bound_number` below) — a number 0, or greater than the table's `occurs.max` (when it has one), answers `true` (it cannot be relied on to stay in the table); `(max - 1) * stride` when its paired subscript is not a number, or there is no paired subscript (fewer subscripts than tables; the source refuses this in any case: `C needs 2 subscripts, not 1`, today-r3.log `nest1`). `base = off + Σ` over the tables (saturating; an overflow answers `true`), `item_end = base + size` (saturating). A numeric subscript keeps its bound even when another subscript is symbolic: `C (1 N)` in `01 P PIC X(3). 01 V REDEFINES P. 05 H OCCURS 2. 10 G OCCURS 3. 15 C PIC X.` (H size 3, G size 1) covers `H` by 1 and `G` by `(3-1)*1 = 2`, `base = 2`, `item_end = 3` not > `lim` 3: it cannot leave P (the former "any occurrence, base = last" gave 5 and refused a neighbour B wrongly; today-r4.log `mix_nested`, layout `lay_nest`). `C (1 2)` has base 1, end 2 ≤ 3 (no leave); `C (2 1)` base 3, end 4 > 3 (leaves).
  - **More subscripts than tables** (the source refuses them too: `C needs 2 subscripts, but has 3`, today-r4.log `extra_sub`): the extra subscripts belong to no table which is known, so any occurrence can be selected; `base = last`, `item_end = last + size` (saturating).
  - with no tables `base = off`, `item_end = off + size`. The offsets are the greatest at every count: a run with fewer occurrences puts the item at this offset or an earlier one (measured: `D (3)` at byte 5 of `P PIC X(6)` for both K 1 and K 2; `C (N)` with N 6 at byte 5 of `V REDEFINES P` with `G OCCURS 6`), so `end > lim` asks whether the use **can** leave. A symbolic subscript contributes `(max - 1) * stride` to its own table only, and a numeric subscript written beside it keeps its own bound.
  - numbers: `bound_number(owner, expr)` for a subscript or a bound: unwrap the single-child wrappers of IR `raw` (`arithmeticExpression`, `nested`, `expression`, `term`, `factor`, and `base` with a `pos` child — parenthesized and signed `+` numbers); a numeric atom is `types::integer` on its `integerLiteral`; an identifier is a constant of `owner` (`owner.constants.iter().rfind(|c| c.name == word)`; `owner.constants` holds every `constantEntry`, a level-78 item or a `01 K CONSTANT 1.` entry alike, `build.rs:1346,1547-1577`) whose `value` is a non-negative integer (`constant_expressions::integer`, `constant_expressions.rs:367`, as `named_item` reads it, `:755`); anything else (a minus, arithmetic, an item name, a function) is `None`, a symbolic bound. IR `can_leave_item` (`operands.rs:425-435`) and `named` (`operands.rs:1033`) read the same constants through `position_in_item`; `P (1:ONE)` with `78 ONE VALUE 1`, `P (1:(1))` and `P (1:+1)` on `P PIC X(3)` are `(1:1)` and run today (`0008zbc7`, today-r3.log), and `C (K)` with `01 K CONSTANT 1.` or `78 ONE VALUE 1` on `C PIC X OCCURS 3` is `C (1)` and runs today (`0003zbc2`, today.log `t7_const`, today-r4.log `t7_78`).
- (a) **A reference modification** (the `referenceModifier` of the enclosing `identifier_format2`, as `name_goes_beyond` finds it). With two bounds `[start, length]` written in order: when both are numbers, `end = base + (start - 1) * width + length * width` (saturating) — the one-based byte test of `parts.rs beyond` relative to `layout.offset` (for a part of the limit itself, `(start - 1) * width + length * width > limit.total()`). When `by.settings.lets_parts_leave_linkage()` (no `SSRANGE"2"`/`"3"` in the function) the part leaves when `end > lim`; when either bound is not a number the answer is `true` (it can end beyond, as `beyond` `Some(false)`). With `SSRANGE"2"`/`"3"` (`lets_parts_leave_linkage` false) the run checks the part against the item itself (HRCDRHCDIR6Q), so the part leaves only where the item occurrence itself goes beyond `lim`: both numbers `end > lim && item_end > lim` (`V (1:2)` of `V REDEFINES P PIC X(4)` over `P PIC X(2)`: end 2 not > 2, no leave; `V (1:5)` of `V PIC X(6)` over `P PIC X(4)`: 5 > 4 and 6 > 4, leaves); a symbolic bound `item_end > lim`; a part with only a start (`(start:)`, `modifier` gives no length, `operands.rs:413`) ends at the item occurrence (`end = base + size = item_end`) and leaves when `item_end > lim`, with or without SSRANGE.
- (b) **The bytes of the item occurrence:** no part leaves when `item_end > lim` (the item itself: a longer redefinition `V` beyond P leaves); with a part the part's test of (a) is the test, not the whole item (`V (1:2)` of a longer `V` with `SSRANGE"2"` is (a)'s test).
- (c) **An unchecked table:** the item is in a table (`tables` not empty), a subscript is not a number (or there are fewer numbers than tables), and `by.settings.rules.composite_subscripts == Some(true) && !by.settings.checks_bounds && !by.settings.cuts_subscripts` (`has_free_subscripts`, `activations.rs:475-478`, and old `has_computed_subscript`, `:78`). `BOUND`, a literal subscript or a constant of `owner` (`constantEntry`: a level-78 item or a `01 K CONSTANT 1.` entry, a number through `bound_number`) does not answer here; the item's bytes still make it leave through (a)/(b) when the table extends beyond `lim` (a longer redefinition of which it is part).

- `check` walks the references of `f` which stand in a statement (`node.ancestor("statement").is_some()`, outcome `Resolved(Target { program: f, definition: Item(item) })`) and finds the **owner** of the use: the first item in the chain from `record_of(item)` through `items[i].redefines` that is a parameter of `header(f).parameters` (`Parameter`) or the returning item (`Returning`), or none. It is not the head of the REDEFINES chain (HRLHLHDPF602 lets a USING name have a REDEFINES clause): `P REDEFINES A` with P the parameter and A not has P; `V REDEFINES P` with V not a parameter has P; `USING B C` where both redefine a non-parameter A has B for a use of B and C for a use of C; `USING A B` with `B REDEFINES A` has A for a use of A and B for a use of B; `USING P RETURNING R` with `P REDEFINES R` has P for a use of P and the returning item for a use of R. A `Parameter(owner)` adds `owner` to `leaves_parameters` when `use_leaves(f, f, item, &node, owner)`; `Returning` sets `leaves_returning`. A declaration without a use adds nothing (a longer `V` never referenced cannot change a neighbour). A part of `V REDEFINES P` is measured against `P` (`limit = P`): `V (1:3)` inside `P PIC X(4)` leaves nothing; `V (1:N)` and `V (1:5)` do.
- **Through a function which receives the parameter** (A2): for each activation `(id, a)` of `f` in `found.activations` (`id == f`), each argument with `way == Reference` whose item's owner in `f` is a parameter `P` of `f`, and whose callee `G = a.function` has `a.parameter` in `leaves_parameters` (in `leaves`, computed for functions before `f`, as `computes_only` is), adds `P`. In this slice no program reaches it: `user_functions.rs` `argument` (lines 1747-1755) refuses a parameter (in `LINKAGE`) as an argument by reference; that gate belongs to arguments outside WORKING-STORAGE. The only "program which it passes the parameter to" now is a `CALL`, already reached by slice 1b (`passes_on`, MUF-342; tried: a function `F` with `CALL "S" USING P` makes `COMPUTE Z = B + F (A)` refuse B with MUF-278).
- **`computes_only_function`** returns `false` first when `!p.leaves_parameters.is_empty() || p.leaves_returning` (slice 2a, "Who relies on this", line 615): a function which can go beyond a parameter or its returning item does more than compute. A function which refers to such a function loses `computes_only` through `refers_ok` as before. The returning item is told from a parameter by `leaves_returning` against `leaves_parameters`; the returning item is never a member of `leaves_parameters`.
- **D4, `Program::can_leave`** for check, lint and graph: in `parts.rs` `goes_beyond_linkage(&self, owner, u)` asks for a function (`is_function(self)`) only `std::ptr::eq(self, owner) && self.leaves_parameters.contains(&owner_of(self, u.item))` (the same owner rule) and neither `name_goes_beyond` nor the returning item; for a program which is not a function it is `name_goes_beyond` as today. Nothing in `given.rs` changes: `passes_on`, `is_kept_from`, `kept_in_family` and `of_functions` stay (`of_functions` returns `is_used`, whether a statement names a function of the user, and sets the caller's `can_leave` true for any reference to one). So the caller's `, unless it is reached through A, which F gets` (`calls.rs:3134,3177`) and the caller's and items' `linkage-memory` (`cobaltite-graph/src/calls.rs:71-88,397,884`) exist today for every reference to a user function, look-alikes included, and stay; D4 changes only F's own summary `can_leave` and F's own statement's `linkage-memory` (`beyond_linkage` and `given.rs:332` call `goes_beyond_linkage` with self = F, owner = F). New true: F with a longer redefinition, an unchecked table or a part leaving a parameter, also with `P REDEFINES A`; the ODO item `D (3) (1:2)` over `P PIC X(6)` and the table `C (N)` with `BOUND` inside a longer `V REDEFINES P` (`P PIC X(2)`, `G OCCURS 6`); `V (1:5)` with `SSRANGE"2"` over `P PIC X(4)`. False: a same-size redefinition, a literal subscript, `C (I)` with `BOUND` within P, a part inside the parameter (also `P (1:1)` of `PIC X(3)` and `P (1:ONE)`/`P (1:(1))`/`P (1:+1)` with `78 ONE VALUE 1`), a whole use of the returning item (`MOVE 1 TO R`), a declared and never used redefinition, a table on the returning item, and a part of the returning item (`R (1:5)`, `R (1:P)`); the look-alikes `D (3)` whole on `P PIC X(6)`, `C (N)` with `BOUND` on `P PIC X(6)`, and `V (1:2)` with `SSRANGE"2"` over `P PIC X(2)`. On main F's own `can_leave` and F's own statement's `linkage-memory` are true for `V (1:3)` of `V REDEFINES P PIC X(2)` over `P PIC X(4)` and for `R (1:5)`/`R (1:P)` beyond R (`name_goes_beyond`, tried p2/p3); with D4 they become false (check/graph output changes, no program stops).

### What a function which leaves a parameter reaches (slice A)

Per parameter, not all arguments: `F (X Z)` where only P can leave widens the place of X alone; a neighbour of Z is not refused (P2).

- **The widened place is the whole level 01 record** which holds the argument by reference. In `activations.rs` `prepare_activations` (lines 108-115), for each argument with `way == Reference` whose `argument.parameter` is in `callee.program.leaves_parameters`, `reached_by` keeps a second place: `record_place(place)` = the level 01 record of `place.item` in `self.owner(place)` (item `record_of(item)`, `area` of the argument's place, address and size from `owner.records`/`owner.extents`: `end - start`). `extents` already takes the maximum over a longer level 01 redefinition in `WORKING-STORAGE` (`lower.rs` lines 2080-2081), so its bytes are in the place. `can_share` overlaps every item of that record (a group around the argument, an item after a table, a REDEFINES over it, the second byte of a longer `01` redefinition), and nothing in another record (addresses outside `start..end`) or another program (an `Outer(up)` operand has another area and neither place is "anywhere").
- `Reached` (`reach.rs` lines 15-32) gets `leaves: Vec<Place>`. `is_reached` (line 41) asks `by_reference` and `leaves` with `can_share`. `changes_nothing` is false because `computes_only` is false.
- **Returning item:** an argument list has no place for it; `R (1:P)`, `R (1:5)` and a free-subscript table in the returning item's group add `leaves_returning` only, so they reach nothing beside the caller's item (only the hidden result temporary is behind R), and a function with one loses `computes_only`. A whole use of the returning item (`MOVE 1 TO R`) is inside R: `use_leaves` is false, `leaves_returning` stays false and `computes_only` stays true (with `UCA067=unguaranteed` the caller `COMPUTE Z = B + F (X N)` runs, warns, P is not written, Z = B + 1 and B unchanged; with the default policy the reference is refused as UCA067 because the two storages are known). `R (1:4)` of `R PIC X(4)` is inside R: `use_leaves` is false, `leaves_returning` stays false and `computes_only` stays true, so a function `RDF` with only that part runs beside `CHANGE` (`DISPLAY RDF (A) CHANGE (B)` gives `z   abcd`); a function `RDB` with `R (1:5)` leaves returning and beside `CHANGE` is refused before the run as MUF-277; alone `MOVE RDB (A) TO Z` starts and stops at the run. At the run a part beyond R stops at its end: `Area::Parameter(parameters.len())` ends at the result range which `activate` gives it (`interp/src/lib.rs` lines 1611, 1622; compiled `call_found_to`), and `range_at` (`interp/src/lib.rs` line 3109) stops with `beyond_parameter` beyond it (`R goes up to byte 5, but the program was called with something of 4 bytes`); with `SSRANGE"2"` the message is `R(1:5) is not within its 4 characters` (t4b). A part of a non-parameter redefinition of a parameter has `Area::Parameter(n)` at its address (`lower.rs` lines 1891-1914) and is compared with the parameter's size as above; when it exceeds the parameter it leaves the parameter and reaches like it.
- **`STICKY-LINKAGE"2"` (P4):** no kept-link list is added. On main, `reach.rs` has no `kept_links`; rule 3 of slice 2a (`links`, `check_links_beside`, `activations.rs` lines 378-408) refuses a reference which reads a link (leaves a parameter out, itself or inside) beside another reference or, when its function does more than compute, beside any item. Since a function which leaves a parameter does more, `COMPUTE Z = B2 + F (Y)` (later reference leaving Q out, B2 beside the earlier argument K of Q) is refused before the run with the link words of MUF-453; `MOVE F (Y) TO Z` alone runs and F writes through the kept link into K's level 01; `B2 + F (Y K)` (Q given) is refused as MUF-278 by the widened place. A function which only computes leaves no parameter, `B2 + F (Y)` runs, and B2 is not reached.
- **CALL arguments (D1, MUF-353):** once `check_part_of_function` is gone, `CALL "S" USING P (1:W)` in a function is taken and runs as with `SSRANGE"2"` (t13: `0001`). A part of a parameter in a function is also a leave of that parameter: `F` with `CALL "S" USING A (1:2)` and caller `01 G. 05 A PIC X. 05 B PIC 9.` writes A and B (`z9`, as `a1_call_end2`), and stops `Q goes up to byte 3, but the program was called with something of 2 bytes` where S writes 3 bytes (`a1_call_end3`).
- **Refused before the run:** an operand/group/redefinition which overlaps the widened place beside the reference: `the function F can change the operand B beside it` (MUF-278); a receiver which is an operand too or what tells where it is: `can change I, which tells where the receiver T (I) is` (MUF-279). Order of the refusal of one reference stays: subscript (`check_subscripts_beside`), operand or receiver, links; errors of the source go before the gate; nothing runs before them.

### Slice B: one storage (UCA067 for a reference to a function)

- Gates of `header_of` lines 976-984 go: `USING A B` with `B REDEFINES A`, `USING B C` both redefining `A`, and `USING P RETURNING R` with `P REDEFINES R` are taken. `USING P RETURNING P` and a returning item with REDEFINES stay source errors (MUF-301).
- **`taking.rs`**: `Takes` gets `pub returning: Option<ItemId>`, set by `takes_of` for a function only: `returning: self.is_function.then_some(self.returning).flatten().map(|r| self.redefined_record(r))` — `takes_of` (`lower.rs` line 930) runs before `unit` is computed (934-945), and reads `l.is_function` (set at 917) and `l.returning` (set at 872), which are there. `redefined_record` (taking.rs:270) is the first item with the storage of the returning item, as `storages` is for USING names (for LINKAGE the same as `first_with_storage`); the returning item cannot have REDEFINES (MUF-301), and a parameter which redefines it has `storages[i] == returning`. `taken` (line 122) is not `Ok(None)` when `takes.returning` shares storage with a USING storage (`shares` includes `takes.returning.is_some_and(|r| takes.storages.contains(&r))`). For each given USING parameter `i` (in order, `i < arguments.len()`) whose `storages[i] == returning`, `taken` pushes an `Ask` for `UCA067`: `first = i`, `second = None` (new `Ask::second: Option<usize>`; `None` is the returning item of a function reference), `is_known = true` always (the hidden result temporary in the caller's own area is always a second storage, known before the run), decision `registry().decide("UCA067", policy)`. **Order of the Asks:** the pair loop pushes all its Asks first, in its own order (`second` ascending, `first` ascending); the returning item's Asks come after them, in the order of the given USING parameters (`i` ascending). `known_doubt` (`taking.rs:199`) takes the first `Err`, so that order decides the message reported before the run. With `USING A B RETURNING R` whose `A`, `B` and `R` share one storage (`01 R PIC 9(4). 01 A REDEFINES R PIC X(4). 01 B REDEFINES A PIC X(4).`; today refused at three header gates, today-r4.log `abr`): `F (X Y)` pushes A–B, A–R, B–R and reports A–B (`X as argument 1 and Y as argument 2`); `F (X X)` skips A–B (`is_same_storage` is `Some(true)`, one storage) and reports A–R (`X as argument 1 and the result of F as the returning item`); `F (X)` (B left out) pushes and reports A–R only, with the same words. Under `UCA067=unguaranteed` each pushed Ask warns in this order (A–B, A–R, B–R); a compiled program refuses at emission at the first known Ask with the same `not supported when compiling: a reference to the function F ...` words whichever it is.
- **Words (D3):** CALL keeps its words byte for byte (`the CALL gives them two storages, X as argument 1 and Y as argument 2: no page tells which one counts (HRLHLHDPF602)`, tests and `three_ways/not_yet.tsv:142`). A reference to a function (`matches!(called.unit, Unit::Function)`) says: `not supported: A and B, which have the same storage, are both after USING of F, and the reference to F gives them two storages, X as argument {a} and Y as argument {b}: no page tells which one counts (HRLHLHDPF602)`; for a parameter and the returning item: `not supported: the parameter P and the returning item R, which have the same storage, are after USING and RETURNING of F, and the reference to F gives them two storages, X as argument {a} and the result of F as the returning item: no page tells which one counts (HRLHLHDPF602)`. `{a}` and `{b}` are the arguments' positions after USING, `first + 1` and `second + 1` (the returning pair has `{a}` = `i + 1` only), as the CALL template has them (`taking.rs:161-167`): `USING A B` with `F (X Y)` gives `X as argument 1 and Y as argument 2`; `USING N P RETURNING R` with `P REDEFINES R` and `F (Y X)` gives `X as argument 2 and the result of F as the returning item`; `USING N A B` with `B REDEFINES A` and `F (X Y Z)` gives `Y as argument 2 and Z as argument 3`. Registry `calls.toml` UCA067 `what` becomes `a CALL or a reference to a function which gives two storages to two parameters with the same storage, or to a parameter and the returning item, by REDEFINES or in one record area`; the same text in the Java copy `crates/cobaltite-java/src/Unspecified.java` lines 215-217; docs en/zh/ja named below.
- **Before the run:** `conventions.rs` `refused_calls` (line 288) walks `End::Activate` as it walks `End::Call`: finds the function with `programs::function_named(programs, i, function)`, calls `taken(p, &programs[id], None, arguments)` (no `returning_first`: an activation has no convention) and takes `known_doubt` and `not_told_for` as for a CALL; for the returning item `known_doubt` finds the first known `Ask` in push order (pairs before the returning item's Asks, see above) and refuses with its text. This serves `run` (`interp/lib.rs` line 240), compiled (`llvm/emit.rs` line 663), and `check --for run,compile` (`interp::refused`, `apps/cobaltite-cli/src/refusals.rs` line 330).
- **At the activation:** the interpreter's `entries.rs` `asks_for_storages` (line 88) and `llvm` `emit/entries.rs` `asks_for_storages` (line 36) treat `second == None` as two storages (`is_known` is true for the returning pair, so no address is compared); a decision `Err` refuses, `Ok(notice)` (`UCA067=unguaranteed`) gives the warning in `run`. In a compiled program `emit.rs` `activate` (4784-4795) sets `self.calls_literal = true` before `call_found_to` (the function id is fixed by `function_named` at compile time: a literal reference, as a CALL by a literal), and `call_found_to` passes `is_literal` and `is_function = matches!(callee.unit, Unit::Function)` to `asks_for_storages`; its `what` for a function says `a reference to the function {called} which gives one parameter two storages: ...` in place of `a CALL of {called} ...`. Under `UCA067=unguaranteed`: two storages known before the run (`F (X Y)`, `F (X)` with `P REDEFINES R`) are refused at emission, `not supported when compiling: a reference to the function F which gives one parameter two storages: UCA067 is accepted, which compiled programs do not follow yet, as they cannot give its warning`, and no program is written; addresses not known (`F (T (I) T (J))`) compile and compare at the run, running when equal and stopping at the activation with `not supported in a compiled program yet: a reference to the function F which gives one parameter two storages: ...` when different. Under the default policy (`UCA067=refuse`) `conventions.rs::refused_calls` refuses before codegen with `not supported: ...` as the run does (unchanged). `unguaranteed` in `run`: each name has its own storage (parameter gets its argument, returning item gets the hidden result; warning), as for CALL. `F (X X)` and `F (X)` with the second parameter left out have one storage and run.
- Java refuses the source at `FUNCTION-ID` as for every function; `repeated.rs` needs only the type of `Ask::second`.

### Places (an edit touches or checks each)

| File | Change |
| --- | --- |
| `crates/cobaltite-semantics/src/user_functions.rs` | `header_of` gates (976-999; A opens 985-999, B opens 976-984); leaves computed in `check` before `computes_only` (367-376); `computes_only_function` false when leaves; transitive leaves over `found.activations` |
| `crates/cobaltite-semantics/src/parts.rs` | new `use_leaves`, `bound_number`, `owner_of`; `goes_beyond_linkage` for a function asks only `leaves_parameters` through the owner rule, not `name_goes_beyond` nor the returning item (D4); `constant_expressions::integer` is `pub(crate)` for it |
| `crates/cobaltite-semantics/src/lib.rs` | `Program` fields `leaves_parameters`, `leaves_returning` (377, built in `build.rs` false/empty) |
| `crates/cobaltite-ir/src/operands.rs` | `with_part` no longer calls `check_part_of_function` (296) |
| `crates/cobaltite-ir/src/lower.rs` | `numbered` no longer calls `check_table_of_function` (3811); `takes_of` (930) fills `Takes::returning` from `l.is_function` (917) and `l.returning` (872), before `unit` is computed (934-945); `extents` is `pub(crate)` for `record_place` |
| `crates/cobaltite-ir/src/activations.rs` | `check_part_of_function`, `check_table_of_function` removed; `Reached` gets `leaves`, `record_place`, `reached_by` reads `callee.program.leaves_parameters` |
| `crates/cobaltite-ir/src/reach.rs` | `Reached::leaves`; `is_reached` asks it with `can_share` |
| `crates/cobaltite-ir/src/taking.rs` | `Takes::returning`; `Ask::second: Option<usize>`; `taken` returning pair pushed after the pair loop (i ascending) and function words; `known_doubt` unchanged (first `Err` in push order) |
| `crates/cobaltite-ir/src/conventions.rs` | `refused_calls` walks `End::Activate` (B) |
| `crates/cobaltite-interp/src/entries.rs` | `asks_for_storages` with `second: None` (B) |
| `crates/cobaltite-llvm/src/emit/entries.rs`, `emit.rs` | `asks_for_storages` with `second: None` and the wording `a reference to the function F ...` when `callee.unit` is `Unit::Function` (B); `activate` sets `calls_literal = true` (4784-4795) and `call_found_to` passes the unit and `is_literal` (4806, 4958) |
| `crates/cobaltite-rules/unspecified/calls.toml` | UCA067 `what` |
| `crates/cobaltite-java/src/Unspecified.java` | the three copies of UCA067 `what`; Java still refuses a function |
| `apps/cobaltite-cli/tests/three_ways/not_yet.tsv` | one line for a compiled program which refuses a function reference at the default policy: `compiled`, `, and the reference to `, refused by run too, before its first statement; the CALL lines stay |
| `apps/cobaltite-cli/tests/reads/not-lowered.tsv` | `mf/dfl835` removed: `P (1:N)` is taken (row 290) and the program lowers |

No other place reads a parameter's storage for functions: `uses.rs:760 is_passed_to_function`, `given.rs:214 kept_in_family`, `:297 passes_on`, `:304 is_kept_from`, `:423 of_functions` are unchanged (their only use for reach is `reach.rs:81 family_keeps`, under `can_call`, and pass-on via CALL stays as slice 1b). `interp`/`llvm` change only for the returning item's end (already by `Area::Parameter`) and for B's `End::Activate`.

### Refusals and what changes for programs

| What | Words (before the run, with `not supported yet: `) | Rows |
| --- | --- | --- |
| A neighbour in the level 01 of an argument whose parameter can leave, or a neighbour of a part beyond the parameter | `the function F can change the operand B beside it; MOVE its result to an item in a statement before, and use the item` (MUF-278); `the function F can change I, which tells where the receiver T (I) is; ...` (MUF-279) | 278, 279, 291, 292, 300, 466 |
| A later reference which leaves a parameter out, beside an item, when its function can leave a parameter | `the function F beside B2, as the argument for Q of F is left out there and is that of a reference before with STICKY-LINKAGE"2"; give the argument, or MOVE its result to an item in a statement before, and use the item` | 468 |
| A parameter (of a function) passed by reference to another function | `the function G with P as argument, which is not in WORKING-STORAGE but in LINKAGE; MOVE it to an item of WORKING-STORAGE, and give that` (unchanged gate of arguments outside WORKING-STORAGE) | 467 |
| Two parameters of a function, or a parameter and its returning item, given two storages | `not supported: ... the reference to F gives them two storages ... (HRLHLHDPF602)` with the point `UCA067` (slice B) | 294, 295, 474, 475 |

**No program that runs today stops.** The forms taken were refused at the gate before the run (MUF-290, 294, 299, 302, 353); MUF-297 (`SSRANGE"2"`) and MUF-303 (checked table) keep their output and end; MUF-296 (same-size redefinition), MUF-320, `P (1:1)` of `PIC X(3)`, `P (2:)` of `PIC X(3)`, `P (1:ONE)`/`P (1:(1))`/`P (1:+1)`/`P (ONE:1)`/`P ((1):1)`/`P (+1:1)` with `78 ONE VALUE 1` (`0008zbc7`), `R (1:4)`, `C (1)`, `C (K)` with `01 K CONSTANT 1.` (`0003zbc2`) and `C (ONE)` with `78 ONE VALUE 1` (`0003zbc2`), `T (1)`, `BOUND`, a whole `MOVE 1 TO R`, the ODO look-alike `D (3)` on `P PIC X(6)` (`00032bcdez2`) and `C (N)` with `BOUND` on `P PIC X(6)` (`0003abcdez2`) run as today: numbers when fixed resolve in `bound_number` as in IR `can_leave_item` for every constant entry (`owner.constants`), the occurrence base is the greatest counts and per table (a numeric subscript keeps its bound beside a symbolic one: nested `C (1 N)` over `P PIC X(3)` has base 2 and ends at 3, not > 3: no leave), and a last occurrence that ends at the limit cannot leave. `V (1:N)` symbolic of `V PIC X(4)` over `P PIC X(4)` with `SSRANGE"2"` ends at 4, the limit, and leaves nothing; nested `C (1 N)` under `BOUND` and those same-size forms start to run after slice A (they were refused at the gate before). A function which leaves a parameter but had no neighbour beside the reference starts to run. In `check`, `lint` and the graph, F's own summary `can_leave` and F's own statement's `linkage-memory` change (D4): true for a function with a longer redefinition, an unchecked table or a part leaving a parameter which was refused before; false for a part of `V (1:3)` within P and for a part beyond the returning item `R (1:5)`/`R (1:P)`, which are true today through `name_goes_beyond` (no program stops; the caller's `unless` words and the caller's `linkage-memory` on the items beside the argument exist today for every reference to a user function and stay, look-alikes included). MUF-302's old message is gone at 2.3 U2. Affected programs of 290, 291, 292, 294, 295, 299, 300, 302, 353 are named in the guide.

### Guide, compatibility and evidence

- `docs/using/functions.md` (and `docs/zh/using/functions.md`, `docs/ja/using/functions.md`), the same blocks in the three: "Parts of a parameter" (lines 124-207) rewritten — a part of a parameter or of the returning item is taken, the whole level 01 of the argument is reached, a neighbour there is refused with MUF-278/279 and its `MOVE` way out (tested example), `SSRANGE"2"` still stops at the end of the part (example kept), the pre-3.0 table is no longer a way out (example kept as a check of a table, not as a remedy); the table of five kinds of programs (line 271: `CALL` passes `P (1:N)`, `ADDRESS OF P` or `RETURN-CODE`) loses only "`CALL` passes `P (1:N)`" and keeps `ADDRESS OF P` and `RETURN-CODE` (`CANCEL` is not in that row; the refusal `has CANCEL` of MUF-353 stays as it is); the NOBOUND point (line 963) keeps the refusal of `T (I)` as argument or beside, drops "and in the function a table which redefines a parameter", and says a table there is taken and reaches the level 01; line 962 stays for arguments in LINKAGE; a new paragraph with a tested example and the message for UCA067 at a function reference, and the list of programs which change (none that ran stops).
- `docs/using/calls.md` (and zh, ja): line 26 table and "A parameter with two arguments" (lines 544-582) say "a `CALL`, or a reference to a function"; the example of UCA067 gets the function-reference message; the compiled/Java/`unguaranteed` behaviour as for CALL.
- `docs/unspecified-behaviour.md` (and zh, ja) lines 880-882: UCA067 "a `CALL` or a reference to a function which gives one parameter two storages, two parameters or a parameter and the returning item with one storage"; `docs/dialects/compatibility/execution.md` (line 236, zh/ja line 191) the same sentence.
- Evidence: the pages are HRLHLHEXAM04 (ED 2.1 en), HRLHLHCLANU045F005 (ED 2.1/7.0 en), HRLHLHDPF602 (ED 7.0 en), rxe1765796229471 (VC 12.0 en), HRCDRHCDIR1I (VC 11.0 ja), HRCDRHCDIR6Q (ED 11.0 ja / VC 2.3 U2 ja), recorded in `docs/evidence/micro-focus.md` (`#mf-user-functions`, `#mf-parameter-which-redefines`, `#mf-parameter-named-twice`, `#mf-refmod-beyond`) and `docs/evidence/README.md` (HRCDRHCDIR1I row); no new web search, no new refusal, no new registered point.

### Tests that will exist

- `apps/cobaltite-cli/tests/user_function_cases.rs::beyond_a_parameter` (rewritten): rows 290, 291, 292, 299, 300, 302, 466 to 472, including the ODO item `D (3) (1:2)` / `D (3)` and the table `C (N)` / nested `C (2 2)`, the mixed nested `C (1 N)` over `P PIC X(3)` (BOUND runs, NOBOUND+NOBOUNDOPT leaves; `C (1 N) (1:2)` leaves) with their look-alikes, the constants `C (K)` with `01 K CONSTANT 1.` and `C (ONE)` with `78 ONE VALUE 1` (both numbers, run 0003zbc2), the SSRANGE"2" parts `V (1:2)` (no leave), `V (1:5)` (leaves), symbolic `V (1:N)` over `P X(2)`/`V X(4)` and over `P X(4)`/`V X(6)` (leaves) and over `P X(4)`/`V X(4)` (no leave), and `V (2:)` without a length over `P X(4)`/`V X(6)` (leaves), the bound look-alikes `P (1:ONE)`, `P (1:(1))`, `P (1:+1)` (0008zbc7) and the exact stop messages of today-r3.log and today-r4.log; `::a_function_calls_a_program`: 353 (and 469); new `::two_parameters_with_one_storage`: 294, 295, 474, 475 — run and compiled with `UCA067=unguaranteed`: a known pair is refused at compile with `not supported when compiling: a reference to the function F which gives one parameter two storages: UCA067 is accepted, which compiled programs do not follow yet, as they cannot give its warning`, `F (T (I) T (J))` compiles and runs when the addresses are equal or stops at the activation with `not supported in a compiled program yet: a reference to the function F which gives one parameter two storages: ...` when they differ, and under the default policy compile refuses before codegen with `not supported: ...`; the words use the argument positions (`USING N P RETURNING R` with `F (Y X)` says `X as argument 2`, `USING N A B` with `F (X Y Z)` says `Y as argument 2 and Z as argument 3`); the Ask push order is tested: `USING A B RETURNING R` with one storage for A, B, R refuses `F (X Y)` with the A–B pair words, `F (X X)` and `F (X)` with the A–R returning words (argument 1), and under `unguaranteed` F (X Y) warns three times in the order A–B, A–R, B–R; the whole-use look-alike `MOVE 1 TO R` under `unguaranteed` warns and gives Z = B + 1 without writing P; new `::leaves_of_a_parameter`: 473 — F's own summary `can_leave` and F's own statement `linkage-memory` true for a longer redefinition, an unchecked table and a part on a parameter (also `P REDEFINES A`, the ODO item, the longer table `C (N)` and `V (1:5)` with `SSRANGE"2"`, the SSRANGE"2" symbolic `V (1:N)` leaver and `V (2:)` no-length leaver, `C (1 N) (1:2)` BOUND), false for the look-alikes (same-size redefinition, literal subscript, `C (I)` with `BOUND`, `C (K)` with `01 K CONSTANT 1.` and `C (ONE)` with `78 ONE VALUE 1`, the nested `C (1 N)` BOUND over `P PIC X(3)`, part inside the parameter including `P (1:ONE)`/`P (1:(1))`/`P (1:+1)`, the whole returning item `MOVE 1 TO R`, `D (3)` on `P PIC X(6)`, `C (N)` on `P PIC X(6)`, `V (1:2)` over `P PIC X(2)` with `SSRANGE"2"`, `V (1:N)` over `P PIC X(4)`/`V PIC X(4)` with `SSRANGE"2"`, declared and never used, returning item part); the caller's `unless` words and caller's `linkage-memory` exist today for every reference to a user function and are asserted for the look-alikes too (p1/p4/p2/p3). `rows_and_tests` keeps every row named in the file.
- `crates/cobaltite-semantics/tests/given_away.rs::function_leaves_a_parameter` (new): `Program::can_leave` (through `goes_beyond_linkage`) is true for F with a longer redefinition or a free-subscript table on a parameter, false for the same-size redefinition, the literal subscript, `BOUND`, the part inside the parameter, the unused redefinition and the returning item; `passes_on`/`is_kept_from`/`told` are unchanged (the caller's `unless` words are produced by `of_functions` for every look-alike and stay).
- `apps/cobaltite-cli/tests/user_function_cases.rs::graph_and_lint`, `::definitions_not_yet`, `::guide_on_functions` updated: rows moved; the guide's word list loses `has P (1:N), which can go beyond P`.
- Guide tests run the examples of `docs/using/functions.md` in the three languages; `docs/using/calls.md`'s example with the point UCA067 is run by `user_function_cases.rs::two_parameters_with_one_storage` (function) and stays in `call_cases.rs` (CALL, words unchanged).
## Where an argument lies, and groups (slice 3a)

Three questions about an argument by reference. The first two do not depend on each other: where the item lies, and whether it conforms to its parameter. The third is what can stand beside the reference then.

| Question | Default | Exception | Rows |
| --- | --- | --- | --- |
| **1. Place** | taken: every item with storage of the unit or of one around it, in `WORKING-STORAGE`, `LOCAL-STORAGE`, `LINKAGE` or the `FILE SECTION`, also `EXTERNAL`, `GLOBAL`, with an address set, and data of an object | an item of another section, or declared in the procedure division: refused by its name | 052, 436, 437, 440 |
| **2. Conformance** | two elementary items: one description (HRLHLHPDF620S004), as before | one of the two is a group: the rule of HRLHLHPDF620S002 | 044 to 046, 243, 441, 443, 445 |
| **3. What stands beside it** | runs unless `is_reached` | an argument which can be any storage reaches more: [below](#what-an-argument-reaches-which-can-be-any-storage) | 438, 439, 442 |

**Why every place is taken.** An argument is by reference if it "is an identifier that is permitted as a receiving operand" (`vka1742953022502`), and "the formal parameter occupies the same storage area as the argument" (HRLHLHDPF602). No page names or excludes a section. `End::Activate` passes a place as `End::Call` does, so neither `run` nor a compiled program changes.

- **A parameter of the unit which was not given** can be passed on. The run ends where the function uses it: `P is used, but the program was called without it` (MUF-436). So can the parameter of a function, and its returning item, which has to have a value first (UCA081).
- **An item of `LOCAL-STORAGE`** is that of the activation which refers to the function. A unit which is entered again meanwhile has its own (MUF-437).
- **A record of a file with `HOSTFD`** is refused as before (`hostfd.rs`, UFI039 to UFI041), and an argument with an unchecked subscript by `check_subscripts_beside` (MUF-440).

### Groups

**The rule:** "If either the formal parameter or the argument is a group item, the corresponding argument or formal parameter must be a group item or an elementary item of category alphanumeric, and the formal parameter must be described with the same number or a smaller number of character positions" (HRLHLHPDF620S002; `bfy1742953049783`). Whether two groups have the same items is not asked. `CALL ... AS` has this rule already; both ask one function.

**The length of an argument with `OCCURS DEPENDING ON` is its greatest one,** for functions and for `CALL ... AS`. No page of Micro Focus says it of this comparison; [the search record](../docs/evidence/README.md#mf-argument-depending-length) has the reading. All its bytes are passed, whatever the count is (MUF-243).

- With `ODOSLIDE` only the standard speaks. So there it conforms if its least length is enough, is an error if its greatest is too short, and is not yet between the two (MUF-443, 444).
- An element of a table counts with the length of one element (MUF-044).
- A parameter with `OCCURS DEPENDING ON` is refused, as `CALL ... AS` refuses it (MUF-445).
- A `CALL` with a call prototype (`IS EXTERNAL`) has another rule (HRLHLHDPF602), and stays as it is: the least length counts.

**By content** a literal, a figurative constant or an intrinsic function goes to the group as by `MOVE` (HRLHLHPDF620S005): cut or filled with spaces. An arithmetic expression is an error, as for `PIC X` (MUF-047).

### What an argument reaches which can be any storage

An argument in `LINKAGE`, or where a pointer says, can be the storage of an item which the statement names as well: MAIN gives K to a program, which calls the unit with it. Then `K + CHANGE (LA)` is 9 or 10 by the order (MUF-439). But not every item can be there: only what somebody gave away. So **beside such an argument an operand is reached if it**

1. can be any storage itself (as before, beside every argument);
2. is `EXTERNAL`;
3. is in storage which the family of the unit gives away: `family_keeps`, items, registers and indexes, as for [a function which can call](#what-a-function-which-can-call-reaches).

These are rules 1 and 3 of that section. A program which was called had the address of the item then, and an address comes into `LINKAGE` in no other way. Rules 2 and 4 there are about a program called by the function, and are asked only if it can call. Everything else runs: `Y + CHANGE (LA)`, with Y given to nobody, is the common form (MUF-438).

**Two names of one storage are the matter of the common answer, not of this rule.** This slice stands on [One storage, one answer](shared-storage.md#one-storage-one-answer), which comes first and closes two gaps for everybody who asks:

- **`SAME AREA` is one record area,** as in the run. Today a record of one file is given away, and the other file's record counts as another storage: `FX + CHC (X)`, CHC calling a program which kept the address of FR, gives 13 or 12 by the order (MUF-658, which needs only slice 1b). An argument in `LINKAGE` asks the same storage.
- **An `EXTERNAL` record which a contained unit describes again is the same area:** `E1 + CHANGE (F1)`, both in the record E, is 9 or 10 by the order. As an argument could not be `EXTERNAL` before, its row is of this slice (MUF-439; another part of the record, and another record: 438).

The registers of a program are its own: with `CALL "SUB" USING RETURN-CODE` the `RETURN-CODE` of SUB is another storage than its parameter, so `RETURN-CODE + CHIX (LA)` runs in SUB. In a program contained in the one which gives the register it is refused, as a register is known by its name in the family.

### What changes in the code (slice 3a)

**`crates/cobaltite-semantics/src/prototypes/called_as.rs`** (the module becomes `pub(crate)` in `prototypes.rs`)

1. New, the one answer to HRLHLHPDF620S002:

```rust
/// The bytes which an argument has at least, and at most if that is known.
pub(crate) struct Characters { pub least: Option<u64>, pub most: Option<u64> }
pub(crate) enum AsGroup {
    Conforms,
    /// One of the two is neither a group nor an elementary alphanumeric item.
    NoText,
    /// The argument has so many bytes at most, the parameter so many.
    Shorter(u64, u64),
    /// Not known before the run.
    Unknown,
}
/// `None` if the item is no text (`is_text`). `is_element`: it has a subscript.
pub(crate) fn characters_of(p: &Program, item: ItemId, is_element: bool) -> Option<Characters>
pub(crate) fn as_group(parameter: &DataItem, given: Option<Characters>) -> AsGroup
```

   - `characters_of`: `most` is `layout.size` of an element, else `greatest_length`, and `None` with `OCCURS UNBOUNDED`. `least` is `most`; with `mf_odoslide ()` of the program which has the item, or without a `most`, it is `least_length`.
   - `as_group`, in this order: no `given`, or the parameter is no text: `NoText`. The parameter without a layout: `Unknown`. `least` at least the length of the parameter: `Conforms`. `most` below it: `Shorter`. Else `Unknown`.
2. `argument_as` asks `as_group` where it compares the lengths of a group now. A whole item gives `characters_of`; a part or a literal gives what `given` has, `most` only if it is exact. The words stay: `NoText`, `Shorter` and `Unknown` have the three texts which are there.
   - **JUSTIFIED by content:** the test compares the least length of `given`, as now, and refuses each which is not that of the parameter. Longer: the words of now. Shorter, which is new, as only the greatest is enough: `the parameter is JUSTIFIED, and the length of the group varies`. If the least length is just that of the parameter it runs as today.
3. `compare`, for call prototypes, is not touched.

**`crates/cobaltite-semantics/src/user_functions.rs`**

4. `group_refused` is taken out of `result_refused`: national group, `BIT`, `OCCURS UNBOUNDED`. New `parameter_refused`: for a group of level 01 in `LINKAGE` `group_refused`, then `calls::varies`: `a group with OCCURS DEPENDING ON`; for everything else `kind_refused`. `header_of` and `arguments` ask it. `clause_refused` is not asked for a group, as for a result. A pointer or an object reference in a group is told by `data_of`.
5. `argument`: where `has_same_definition` is asked, a pair with a group goes to `as_group` instead. The check of `ANY LENGTH` stays in front.
6. `argument`, the end: the match on `place` goes. If the section of the record is one of the four, the way is `Way::Reference`. Else it is refused, with the name of the section: the first word of the nearest node above whose name ends in `Section`; for `Section::Block`, `declared in the procedure division`.
7. `argument`, the arm for what is no data item: `Definition::Other` (a report group, a screen item) gets words of its own with its `kind`, as `SET` of an item to it is no way out. An index and a condition-name keep theirs.

**`crates/cobaltite-ir`**

8. `held.rs`: the closure `is_anywhere` of `can_share` becomes `pub(crate) fn is_anywhere (p: &Place) -> bool`, and `is_reached` uses it for its own list.
9. `reach.rs`, `is_reached`, in this order:
   1. `changes_nothing`: no.
   2. `is_anywhere (p)`, or an argument by reference overlaps `p`: yes. **"Overlaps" is no longer `can_share`,** which says yes for each item beside an argument in `LINKAGE`: it is `overlap`, for which two descriptions of one `EXTERNAL` record are one area ([shared-storage.md](shared-storage.md#one-storage-one-answer)).
   3. The function cannot call, and no argument `is_anywhere`: no.
   4. `Area::External`, or `is_kept`: yes. `is_entered_again` and not in `LOCAL-STORAGE`: yes only if the function can call.
10. `Reached` gets `goes_outside ()`, the condition of step 3, and `check_beside_in` (`activations.rs`) asks it instead of `a.can_call` where it looks at an index or a register. A switch stays with `can_call`: it has no address.

It needs, and does not change, the common answer: items 1 to 4 of [One storage, one answer](shared-storage.md#one-storage-one-answer).

Not touched: how `run`, compiled programs and the native library execute, `given.rs`, `links`, `areas.rs`.

### In which order things happen (slice 3a)

Nothing new at the run. Before it: errors of the source (`ANY LENGTH`, then conformance) go before the gate, then the gate in semantics, then lowering: subscript, operand or receiver, links.

### Refusals of slice 3a

| What | Words | Rows |
| --- | --- | --- |
| No group and no text | error: `H is described as a group, and the parameter P of NUM4 as PIC 9(4): where one of the two is a group, the other has to be a group or an elementary alphanumeric item (HRLHLHPDF620S002); MOVE it to an item described as the parameter, and give that` | 046 |
| Too short | error: `H has 10 bytes, fewer than the 12 of the parameter G of TWELVE: where one of the two is a group, the parameter has as many character positions as the argument, or fewer (HRLHLHPDF620S002); MOVE it to an item described as the parameter, and give that` | 044, 045, 243, 443 |
| Length not known | `not supported yet: the function TEN with O as argument, as it is not known before the run whether it is at least as long as the parameter G (HRLHLHPDF620S002); MOVE it to an item described as the parameter, and give that` | 443 |
| A group as parameter | `not supported yet: the function F with G, which is a group with OCCURS DEPENDING ON; describe the parameter as a number, as PIC X or as a group in LINKAGE`; `a national group`, `a group with BIT`, `a group with OCCURS UNBOUNDED`; `has the pointer GP` | 445 |
| Another place | `not supported yet: the function F with BL as argument, which is declared in the procedure division; MOVE it to an item of WORKING-STORAGE, and give that`; `which is in the … SECTION` | 440 |
| No data item | `not supported yet: the function F with SC as argument, which is no data item but a report group; give an item of WORKING-STORAGE with its value`; `a screen item` | 440 |
| An operand or a receiver | as [Refusals](#refusals) has them | 439, 442 |

The remedy of `kind_refused` for every parameter gets the words "describe the parameter as a number, as PIC X or as a group in LINKAGE".

### Programs which run today and change

**None stops, and none gives another result.** An argument could only be in `WORKING-STORAGE` of its unit, where the new steps of `is_reached` answer as before.

What changes by the common answer, `SAME AREA` beside a function which calls a program among it, is told [there](shared-storage.md#programs-which-run-today-and-change).

Of the tests of today these expect what goes: six programs of MUF-281, one of MUF-393, and `USING C1 VSHORT` of `CALL ... AS`. `CALL ... AS` with an argument whose least length is too short was refused as not known; now it runs, or is an error if the greatest is too short too.

A model of random programs, with units contained in each other, called again, `EXTERNAL` records described twice, addresses set and items given away, executes each statement as it is and in both orders. It finds no accepted statement whose orders differ, and finds some without the condition on the argument, on what is given away, or on the record.

Which two names are one storage is not asked here but in [shared-storage.md](shared-storage.md#one-storage-one-answer), which has every way by which that can be, against everybody who asks.

### Who relies on slice 3a

- **An operand in `LINKAGE`** stays reached beside every function which does more than compute. The way of step 4 is open for it too: beside an argument which is given to nobody.
- **A part as an argument, `X (2:3)`,** comes to `as_group` with `is_exact` of its length, as in `argument_as`.
- **`ANY LENGTH`, edited items, `SIGN`:** in `parameter_refused` and in front of `as_group`; no question of place.
- **Two arguments with one storage** (`F (LA LB)`, both the same item of the caller): the overlap is the point URR061 inside the function, as with a `CALL`.

## Conditions (slice 4)

Built: the split conditions of `IF`, `PERFORM UNTIL`, `PERFORM VARYING ... UNTIL`, `SEARCH WHEN`, and `EVALUATE` without points. Not built: `SEARCH ALL` (119), coverage of conditions (248), a reference in a subscript or reference modification of a condition (251, 283), the points of `EVALUATE` (083, 287, 293: refused as not yet where they happen), receivers (slice 5, 271).

**A condition stops where its value is known.** The operands of `AND` and `OR` are evaluated from left to right, and the rest is not evaluated once the left side decides. One rule holds for functions, subscripts and reference modifiers.

- The pages: "in the order in which they occur. Therefore, put the conditions that are most likely to produce a false result before others" (`vir1742952952903`), and "until the final truth value is determined" (`pbj1742953047391`).
- The feature table of the vendor's Compatibility Guide has both rules: "evaluated left-to-right" and "evaluation ends when value found" (compatibility-guide-97, HP MPE/iX 5.0).
- `pbj1742953047391` also lists relation, class, condition-name, switch-status and sign, in this order. It is read as how the terms bind, not as when they are evaluated, as the two other pages name the order for conditions of any kind (MUF-235).
- An operand of an earlier simple condition is evaluated before the function: no point (MUF-234). Within one simple condition the point above holds: an operand which the function can reach is refused as in MUF-278 (`IF change (X) + X = 1`); an item of another simple condition is not (`IF change (X) = 7 AND X = 1` runs, and `IF X = 1 AND change (X) = 7` is true).

### Used again, or left out

**A value is used again only where the page evaluates it once, or where nobody can tell the difference; else the function is activated again.** Nothing is copied to be compared later but the result of a function, which is a hidden item described as its returning item, and the truth value of a condition: both are exact. An item or an expression is read again where it is compared, by the comparison which the statement has without a function, so no decimals, digits or lengths are lost.

| Place | What the page says | What is done | Rows |
| --- | --- | --- | --- |
| The subject which an abbreviated condition leaves out | each time: "as if the last preceding stated subject were inserted" (`fti1742953047321`), relations are taken "following the expansion", and functions get values "if and when the conditions containing them are evaluated" (`pbj1742953047391`) | each simple condition activates the function of its subject, written or left out | 410 to 414, 424 |
| The same behind a complete simple condition (class, sign, condition-name) | the insertion "terminates once a complete simple condition is encountered" (`fti1742953047321`) | that condition has no left out subject: nothing stands beside its function but its own operands | 415 |
| A subject of `EVALUATE`, compared with a value or a range | the pages differ: once (`HRLHLHPDF903`, general rule 1), or "derived separately for each WHEN clause" (`vir1742952952903`) | activated once at the start; the run stops where a second one would be needed, unless the function only computes | 083, 250, 270, 416 |
| The same where every object of it is a partial expression | each time: the object is the condition of the subject and the partial expression (`HRLHLHPDF903`, general rule 4) | as a left out subject: activated in each simple condition | 421 |
| A subject of `EVALUATE` which is a condition | as a value | its truth value is held in a flag; the stop is the same | 083, 249 |
| An item which a subject reads and an object's function can change | the pages differ, and in one relation no page tells the order | refused before the run, as `IF X = CHANGE (X)` (MUF-278) | 417, 418 |
| A value object, or a subject, which is left out as an object before it does not match, or as an earlier `WHEN` matches | the pages differ: each is evaluated (`HRLHLHPDF903`, general rule 1), or the `IF` ends before it | left out; the run stops there, unless the function only computes | 287, 293, 420 |
| A condition or a partial expression which is left out | left out: "if and when" (`pbj1742953047391`; general rule 4 makes the partial expression a condition) | left out, no stop | 080, 249, 269, 422 |
| Parentheses around these | they change the order of evaluation, not the insertion: `x (= a OR > b)` is `x = a OR x > b` (`fti1742953047321`) | as without them | 413, 422 |
| A pass of a loop, an element of `SEARCH` | the condition is evaluated for each test | nothing is kept from one test to the next | 071, 119, 411, 424 |

- **A function which only computes** (`computes_only`, below) gives the same result each time and does nothing else, so how often it is activated cannot be seen. It is used once or again, whichever is simpler, and never stops the run.
- **How this was tested before the code:** a model of both readings, with both orders within one relation, and of this rule: a million random conditions and `EVALUATE` statements, and none runs with a result which one reading does not give.

### The split condition

- **A condition without a reference stays one `Condition` and one `End::Branch`, exactly as today.** No cost and no change: MUF-108 and 109 hold, and a condition with a single simple condition and a reference is also one branch.
- **A condition with at least one reference is split at its `AND`, `OR` and `NOT` into one `End::Branch` for each simple condition**, with the activation in the block of its simple condition. One helper serves `IF`, `UNTIL` (plain and `VARYING`), `SEARCH WHEN`, an `EVALUATE` condition object and a condition subject.
- The `Condition` is still lowered by `Reader` as today, and `Reader` also builds a `Shape`: `And`, `Or`, `Not` as `Reader` builds them, and `Leaf` for a simple condition with its lowered `Condition`, its own source `nodes` and, in `subject`, the source node of the subject it leaves out.
  - **`subject` is set for a relation only** (an object read with `Item::Object`) whose subject is not written in it, also for the first one in parentheses (`SHOW (X) (= 1 OR > 4)`, `SHOW (X) = (1 OR 5)`): it does not depend on whether a relation came before. A class, sign or other complete condition and a condition-name have none, and their `nodes` are only their own (MUF-415).
  - The subject of an `EVALUATE` is given to `Reader` with its node where every object of it is a partial expression, else without: then its function has been activated already.
- Compiling a `Shape` to blocks with two targets (`yes`, `no`):
  - `Leaf` without activation: `End::Branch { condition, yes, no }` in the current block, at the leaf's first source node.
  - `Leaf` with activation: first each activation under `subject`, then each one under `nodes`, both in the current block, then `End::Branch { condition, yes, no }` in the block after the last `End::Activate`. A left out subject is so activated again in each leaf, with its arguments evaluated again, and its result goes to the same hidden item: the leaf before has used it.
  - A leaf with both, where neither function only computes, is refused with the words of MUF-277, the function of the subject first (`SHOW (X) = 1 OR SHOW (Y)` is `SHOW (X) = 1 OR SHOW (X) = SHOW (Y)`): no page tells their order. This is asked before what stands beside. Where one only computes, the order cannot be seen and both are emitted.
  - `And(a, b)`: a new block `mid`; compile `a` with `(mid, no)`; continue in `mid`; compile `b` with `(yes, no)`. `Or(a, b)`: a new block `mid`; compile `a` with `(yes, mid)`; continue in `mid`; compile `b` with `(yes, no)`. `Not(a)`: compile `a` with `(no, yes)`.
  - The caller sets `self.current` after the last branch (body, next WHEN, loop continuation). `if_statement`, `test` and `evaluate` still set `self.cases` before the branch as today; `branch_plan`/`condition_plan` set `self.cases = None` when the plan is `Split` (coverage refuses a function in `prepare_activations` before any branch, and `self.end` only consumes `cases` under coverage).
  - `branch_plan` (the split form of `branch`, used by `IF`) has the same body handling as `branch`: `let on_failure = self.undefined_on_failure.take()` is taken once before the two bodies and replaces `self.undefined` for the `yes` body only (the first body), and both bodies go through `self.body(start, body, after, s, context)`. `One` calls today's `branch` unchanged.
  - `test` (`PERFORM UNTIL` and each `UNTIL` of `VARYING`/`AFTER`, plain and `TEST AFTER`): `One` runs today's code byte for byte. `Split` with `tested.is_empty()` compiles the plan to `(yes, no)`; with `tested` non-empty (USE FOR DEBUGGING) it creates `is_done` and `is_not`, compiles the plan to `(is_done, is_not)`, then does what today does: `current = is_done`, `debug_loop(tested, node)`, `End::Jump(yes)`; `current = is_not`, `debug_loop(tested, node)`, `End::Jump(no, node, next)`. `current` ends at `next`.
  - `if_statement`: a condition error still lowers both bodies with `Condition::Always(true)` to find the other errors, as today; `Split` uses `branch_plan`.
  - **Order in `statement_in`:** `point_dereferences` → `section_functions` → prepare (or `activate` for a statement of another kind) → `lower_statement` → `debug_statement`, as today; a section used as a function is lowered before the activations of the statement are prepared, so an argument which is a section call has its hidden item.
- **No path has to be checked:** `A = 1 AND SHOW (X) = 1 OR 5` runs. With A 0 the last part activates `SHOW` by itself (MUF-411). `check_inherited` goes away with its message.
- **Every prepared activation stands in a block** of its statement, else lowering stops with an internal error.
- **Order checked against the tree:** `Reader` already puts `AND` before `OR`, and `NOT` on its operand (`conditions.rs` `flatten`, `Reader`); the `Shape` is built by the same `Reader`, so the split order is the flatten order (rows 110, 111 and 235 test it; `PERFORM UNTIL`, `VARYING ... UNTIL` with `TEST AFTER` and `SEARCH WHEN` also test `AND`/`OR`/`NOT`).

### Preparing and emitting an activation

`activations.rs` splits today's `activate` into two steps so that an activation of a condition can stand in its own block without evaluating anything for a branch not taken:

1. **Prepare the activations of a statement at its start** (`prepare_activations(s)`), before lowering its condition or operands, and with `self.activated` and `self.prepared` saved and restored around a nested statement as `statement_in` does today for `activated`:
   - The coverage refusal comes here, as today at the reference (`not supported yet: the function F with coverage; run it without coverage`; rows 248, 284).
   - For each activation of `s`: its by-reference arguments' places (and `check_subscripts_beside`), `reached_by`, the returning item's description and the hidden result `Place`, the UCA081 decision and its zero/spaces fill flag, the content-argument copy places and nodes, and the `Activated` entry which lets operand lowering substitute the hidden result.
   - No operation is added and nothing is evaluated at the run.
2. **Emit an activation in the block where it is reached** (`emit_activation(activation, own, outside, node)`):
   - `check_beside` walks two lists of nodes, with `receivers(s)` and `reached` from prepare, and refuses with the words of MUF-278 and 279:
     - **`own`**, for every function, as an unchecked subscript is asked for there too: what is written in the same simple condition, subject or object. A leaf: its `nodes`, and for the function of its left out subject the subject node. An `EVALUATE` subject or value object: its node. A statement of another kind: the whole statement, as today.
     - **`outside`**, only for a function which does not only compute: what the page inserts or reads again. A leaf: its left out subject for the function in its `nodes`, its `nodes` for the function of the subject, and what the `EVALUATE` gives (below). So `X = 1 OR CHANGE (X)` is refused, `X = 1 OR ADDUP (X Y)` and `X = 1 AND CHANGE (X) = 7` run.
     - A condition-name in either list stands for the item it belongs to, with its subscripts: `is_item` says no to it today, and `EVALUATE F-ON WHEN CHANGE (FL) = 7 ... WHEN TRUE` would run with the F-ON of before. For a function which can call, a switch-status condition counts as reached.
   - The content arguments are filled left to right (`fill_argument`), the UCA081 fill added if its point was accepted, and `End::Activate` ends the current block; lowering continues in its `then` block.
   - The same activation may be emitted at several code sites through the same prepared result: in each leaf which leaves its subject out, and in a condition object under a condition subject. Each emission fills the content copies, and the fill of UCA081, again.
- For a statement of another kind the two steps run together at its start (`activate(s)`), exactly as today. For `IF`, `PERFORM`, `SEARCH` and `EVALUATE`, `statement_in` only prepares; lowering emits each activation at its leaf, object or subject.
- **One reference per unit which does more than compute** (`one_in_each_unit`). The unit of a reference, from the inside out, is the first of these around it:
  1. the innermost `relationObject` (`WHEN = SHOW (X)` alone has no combinator around it, and two of them in one `EVALUATE` are two units, MUF-422);
  2. the simple condition under the nearest combinator (`condition`, `disjunction`, `conjunction`, `negation`, `parenthesizedCondition`, `abbreviatedDisjunction`, `abbreviatedConjunction`, `abbreviatedNegation`), for `IF`, `UNTIL`, `SEARCH WHEN`, and a condition subject or condition object of `EVALUATE`;
  3. the value subject or value object of `EVALUATE`; for every other statement the whole statement.
  - The written subject of a relation and its first object are one unit, though the second is in a `relationObject`: `SHOW (X) = SHOW (Y)` stays refused. The left out subject and a later object are asked in the leaf, as above.
  - Two references in one unit which do more than compute are refused with the words of MUF-277 (`not supported yet: the functions F and G in one statement; MOVE the result of the first to an item in a statement before, and use the item`); others beside them run (MUF-449 to 452), and in separate units all run (MUF-269). A reference inside another's argument or subscript keeps its place refusal (`in an argument of F`, `in a subscript`).

### The gate for conditions and `EVALUATE`

`user_functions.rs`, the single list of what is taken:

- `TAKEN_WITH_REFERENCE` gains `evaluateStatement`, `performStatement` and `searchStatement` (11 statements); its comment becomes "the statements which can have a reference, conditions and `EVALUATE` included; the gate and `receivers` use it". The `ifStatement` condition arm of `statement()` is deleted, and with it `is_simple`, which has no other caller.
- `ifStatement`: every condition form is taken; a reference in a subscript or a reference modification inside it is still refused by `around` (`in a subscript`, `in a reference modification`).
- `performStatement`: the `until` child (of a plain `PERFORM UNTIL` and of each `UNTIL` inside `varying`/`after`) is taken: in `statement()` the `varying` child keeps `never = Some("in PERFORM VARYING FROM")`, which covers its target identifier, its `from`/`by` and the `from`/`by` of `after`; in `inside()` the `until` child with `at.never == "in PERFORM VARYING FROM"` clears `never` to `None` for itself and its condition. `times` keeps `in PERFORM TIMES`; a reference in `FROM`/`BY`/the target keeps `in PERFORM VARYING FROM`. Tests on both sides: `PERFORM VARYING I FROM 1 BY f (X) UNTIL I > 2` refused, `PERFORM VARYING I FROM 1 BY 1 UNTIL f (X) = 2` runs, `PERFORM f (X) TIMES` refused.
- `searchStatement`: a local check in `user_functions.rs` whether a direct token child of the `searchStatement` is `ALL` (`statement.children().iter().filter_map(|c| c.token()).any(|t| t.text().eq_ignore_ascii_case(word))`, the same test `has_keyword` of `uses.rs` makes; `has_keyword` is private there and `uses.rs` is not a file of this slice) and child name `when` give `what = Some("in SEARCH ALL, as the number of its tests is not told")`; a non-`ALL` `when` is `None`; `atEnd` is `None` and its nested statements are walked with a fresh `At` as today. Words: `not supported yet: the function NAME in SEARCH ALL, as the number of its tests is not told; MOVE its result to an item in a statement before, and use the item`. Tests: `SEARCH WHEN` runs, `SEARCH ALL WHEN` refused, `SEARCH ALL AT END` with a function runs.
- `evaluateStatement`: its `subject`, `when` and `whenOther` are taken (no `never`); a reference in a subscript or a reference modification inside them is refused by `around`; the `EVALUATE` points are stopped at the run by `Operation::Fail` ([`EVALUATE` without points](#evaluate-without-points)).

### `EVALUATE` without points

The lowering takes the path below only when the statement has an activation of its own (`self.prepared` not empty when `evaluate` runs); with none it stays as today. A reference in a nested statement of a `WHEN` body belongs to that statement. Everything named "refused" here is refused before the run; "the run stops" is `Operation::Fail`, an existing operation, with `not supported yet: the function NAME in EVALUATE; MOVE its result to an item in a statement before, and use the item`.

**The words used below.**

- A **partial expression** is an object which begins with a relational operator, or is a sign or class condition without its operand, a class-name alone included (`HRLHLHPDF903`, syntax rule 7): `relationObject`, the `abbreviated...` nodes, and a name for which `class_name_of_when` answers. Parentheses around it are taken off first, however many: the grammar gives `(` object `)`, so an `object` in an `object` (`partial_object_node` looks for the node itself and never finds it). One function answers this, for the unit of a reference in semantics and for the lowering; the class-name is asked in the lowering only.
- A **value object** is any other object of a value subject but `ANY`: a value, `NOT` a value, a range. A range is one object: no page makes two conditions of it.
- A **condition object** is an object of `TRUE`, `FALSE` or a condition subject.
- A subject is **expanded** when it is a value and every object it is compared with is a partial expression. `ANY` is none. Every other value subject, and a condition subject, is **taken at the start**.

1. **Subjects, before the first `WHEN`,** in source order:
   - A value subject taken at the start: its activation is emitted now. Nothing is copied. Each `WHEN` compares the subject as `evaluate_plain` does, reading its items and computing its expression again, and reads the hidden item for the function. This is exact for a quotient (`X / 2` with X 5 matches `WHEN 2.5` and not `WHEN 2`), a power, more than 18 digits, an intrinsic function, a part, an item of variable length and a pointer (MUF-416); a comparison which is refused without a function, as with `COMP-2` (UAR001), is refused with the same words. It gives the value of before the first `WHEN`, as step 2 refuses each function which could change what is read. `hold_subject`, `held_subject` and `subject_not_held` go away for values, with their messages.
   - An expanded subject emits nothing now.
   - A condition subject is evaluated now into a hidden flag (1 or 0), by `condition_plan` with two targets which set it, as today. `TRUE` and `FALSE` evaluate nothing.
2. **Refused before the run,** where the pages differ or no page tells the order. "Its function" is one which does not only compute; in this order, for the whole statement, before anything is emitted:
   - **Two functions** which both do more than compute, with the words of MUF-277, the subject's first: a subject taken at the start and an object of the first `WHEN` at the same position or before it (`EVALUATE COUNT WHEN COUNT - 1`; `EVALUATE A ALSO SHOW (X) WHEN COUNT ALSO 5`: one page has the subject first, the other the object). An expanded subject counts as an object of its position here. An object at a later position than the subject runs: both pages have the subject first (MUF-419). The other `WHEN`s need no question: the run stops before them.
   - **A subject compared both ways:** its function, and the object of the first `WHEN` is a partial expression while another of its objects is not: the pages give different numbers from the first `WHEN` on. The words are those of the stop (MUF-421). Where the first object is a value it runs, and stops at the second `WHEN`.
   - **What a function can change,** with the words of MUF-278, as the `outside` of the activation:

     | Function in | `outside` |
     | --- | --- |
     | a subject taken at the start | the subjects at earlier positions, and the objects of the first `WHEN` at its own and earlier positions: one page compares them before the function, and they are read after it |
     | an object, or an expanded subject in its object, of a `WHEN` which is not the last | all subjects |
     | the same in the last `WHEN`, or the only one | the subjects at later positions; for a value object and a partial expression their own subject too, as they are one relation |

     So `EVALUATE X WHEN CHANGE (X)`, `EVALUATE ADDUP (X Y) WHEN CHANGE (X)`, `EVALUATE X / 2 WHEN CHANGE (X)` and `EVALUATE X = 5 WHEN CHANGE (X) = 7 ... WHEN TRUE` are refused, and `EVALUATE X ALSO TRUE WHEN 5 ALSO CHANGE (X) = 7` and `EVALUATE CHANGE (X) ALSO X WHEN 7 ALSO 3` run (MUF-417, 418). An object which reads what the function of an earlier object changed runs: both pages have them in the order of the source.
3. **Each `WHEN` is a branch of its own**, reached only when the earlier ones did not match. The blocks (`matched`, shared bodies of a `WHEN` without statements, `WHEN OTHER`, the error `the last WHEN has no statements` before any block) are as built. In a `WHEN` the objects are compared left to right, one branch or `Shape` for each; one which does not match goes to the next `WHEN` without evaluating later ones.
   - **Condition object:** subject `TRUE`: the plan of the object with `yes` = next object (or matched), `no` = next `WHEN`; `FALSE`: the two swapped; a condition subject: a branch on the flag, then the plan with the targets as they are when it is 1 and swapped when it is 0. **`WHEN ANY` is not swapped:** `selection_in` gives `Always(true)` for it before it looks at the subject. A partial expression under these subjects keeps the error `a value cannot be compared with a condition`.
   - **Partial expression:** with a relation, `condition_plan` with the subject, split at `AND`, `OR` and `NOT`; an expanded subject is given with its node, so each leaf activates it. A sign or class condition is one simple condition: the activation of an expanded subject is emitted in front of it, then one branch by `selection`.
   - **Value object:** its activation is emitted (`own` = the object node), then one branch by `selection`.
4. **The run stops,** each time naming the first function in source order which does not only compute, of those which the point is about:
   - **at the start of the second `WHEN`**, if a subject taken at the start has one (MUF-083). A condition subject counts also where its function was left out in this run (`A = 1 AND SHOW (X) = 5` with A 0): a known limit;
   - **where an object does not match**, before going to the next `WHEN`, if a value object at a later position of this `WHEN` has one, or, in the first `WHEN`, a subject taken at the start at a later position (MUF-420): one page has evaluated it, the other has not. The `no` target is then a block of its own with the stop. For a `Shape` it is the `no` of the whole object;
   - **at the matched block of a `WHEN`**, before its statements, if a value object of a later `WHEN` has one (MUF-287, 293). A condition or a partial expression there is none (MUF-249, 422).
   `run` and compiled programs print the text and end with a non-zero status; `check --for run,compile` does not refuse the source for it. What was shown before it stays: `EVALUATE A ALSO SHOW (X) WHEN 1 ALSO 5` with A 0 shows the line of `SHOW` and stops.
5. **`computes_only: bool`** of `Activation` is set in `semantics::user_functions::check` for each function like `can_call`, in source order. It is true when:
   - its procedure division has only `MOVE`, `ADD`, `SUBTRACT`, `MULTIPLY`, `DIVIDE`, `COMPUTE`, `INITIALIZE`, `IF`, `EVALUATE`, `CONTINUE`, `GOBACK`, `EXIT FUNCTION`, and `PERFORM` without `VARYING` (inline, or of a paragraph or section of the same function, including `TIMES`/`UNTIL`; all statements of the function are walked by `own`);
   - every target of `MOVE`, the arithmetic statements and `INITIALIZE` (the receiving identifiers before `REPLACING`) resolves to the `RETURNING` item or to an item below it (a function which fills a group `R` through its parts, MUF-423), and no other item is written (not a parameter, a `WORKING-STORAGE` item, `EXTERNAL`, a register, nor a `PERFORM VARYING` control item);
   - it uses no volatile intrinsic or date/time register (`CURRENT-DATE`, `FORMATTED-CURRENT-DATE`, `FORMATTED-DATETIME`, `FORMATTED-TIME`, `LOCALE-DATE`, `LOCALE-TIME`, `RANDOM`, `SECONDS-FROM-FORMATTED-TIME`, `SECONDS-PAST-MIDNIGHT`, `WHEN-COMPILED`, `UUID4`, `TIME`, `DATE`, `DAY`, `DAY-OF-WEEK`, `TIMER`);
   - every function it refers to is `computes_only`.
   `DISPLAY`, a file, `CALL`, `ACCEPT`, `SET`, `PERFORM VARYING`, `STRING`/`UNSTRING`/`INSPECT`, `STOP RUN`, writing a parameter or state, or setting `RETURN-CODE` make it false. **The proof is deliberate and narrow:** a function which stores into any item other than `RETURNING` (a `WORKING-STORAGE` temporary set before it is read in each activation, a parameter which is restored, a `PERFORM VARYING` control item) counts as doing something, so where the pages differ the run stops as not yet even if nothing could be observed; the way out is to `MOVE` the result to an item in the statement before. This is in [Known limits](#known-limits) and the guide. A function using `PERFORM` of a pure paragraph, or `INITIALIZE R` followed by `COMPUTE R = ...`, is accepted (tests of the valid look-alikes).
6. `SEARCH`: a `SEARCH` (not `ALL`) `WHEN` is lowered by `condition_plan` in each loop test, so a function in it is activated once for each `WHEN` tested (MUF-119). `SEARCH ALL` stays refused by the gate, in its `WHEN` condition only, with its own words (119). A reference in an `AT END` statement of either is a statement of its own and runs today and after; `SEARCH ALL` `AT END` with a function is a valid look-alike in the tests.

**What check, lint and the graph say.** `check --for run,compile` reports the gate refusals at their line and nothing for a form that runs; `check --for java` reports the refusal of Java at the line of `FUNCTION-ID` (`not supported yet: the user function NAME in Java`); `lint` adds no rule; the graph keeps `user-function` in `unknown` for each statement with a reference (MUF-285). Nothing that runs today stops or changes: every form of rows 071, 080, 110, 111, 119 (`SEARCH`), 234, 235, 249, 250, 269 and 270 was refused by the gate before the run, a condition without a reference is lowered as before, and a function in `SEARCH ALL` `AT END` already ran today and keeps running.

Coverage of conditions keeps one decision for the whole condition. What a branch of it has seen is told at its last branch, so that the decisions inside the function do not end it (MUF-248), not yet: `prepare_activations` refuses `with coverage` before a split.

## Decisions

- **Without `REPOSITORY` the name is refused, also behind the word `FUNCTION`** (HRLHLHCLANU013, HRLHLHCLANU045F004). `DIALECT"ENTCOBOL"` takes it with the word (`qve1742953075164`).
- **A function of the user goes before the intrinsic one of the same name** when `REPOSITORY` names it without `INTRINSIC` (HRLHLHEXAM05).
- **An argument by reference is described as the parameter,** or, if one of the two is a group, is characters and as long or longer (HRLHLHPDF620S002); else the source is refused before it runs (HRLHLHPDF620S004). The remedy is a copy described alike, or an expression for a numeric item.
- **Too many arguments are ignored; one that is missing is run-time error 203 at the look** (HRLHLHPDF620S001, HRLHLHCLANU045F004).
- **A numeric result stands where an intrinsic numeric function can stand:** in expressions and as the source of `MOVE`, not in `DISPLAY`.
- **The example of the chapter shows `000010`,** though the page prints `000.010`: `DISPLAY` of `PIC 999V999` has no point.
- **The directive `REPOSITORY"UPDATE ON"` is taken and writes no file** (HRCDRHCDIR5N). The vendor compiles its examples with it, and the function is found in the source without the file.
- **The first program of the source is started,** never a function in front of it.
- **The returning item before it has a value** uses the marks of [unknown-contents.md](unknown-contents.md), with a cause of its own. Each byte has its mark, so a group is known where the function set it (MUF-237, 238). With `unguaranteed` the lowerer fills the hidden item with zero or spaces before the activation.
- **`RETURN-CODE` counts where the program looks at it.** Slice 1b builds this for what a function calls ([above](#return-code-of-the-function-after-a-call)); slice 2 adds the function which sets the register itself, and makes it a point of the registry. It arises if the function sets the register, or what it calls does, and the register has another value than that of the caller when the function ends. Then that of the caller is marked, and each look at it is the point. The exit status at the end of the run is a look too, as it is for a library routine that leaves the register untold (MLB-051). A value given to the register removes the mark.
- **An integer operand takes a function whose result is described without decimals.** One with decimals is refused, whatever its value: "even though a particular reference ... might yield an integer value" (HRLHLHCLANU045F004).
- **A phrase whose page excludes a function is an error in the source; one whose page is silent is "not yet".** `CALL` excludes identifier-7 to identifier-10, and wants data items for identifier-4 and identifier-6 (HRLHLHPDF804).
- **A function given as an argument to itself is no recursion:** `addup (addup (1 2) 3)` has one activation after the other (MUF-247).
- **The condition is split only when it has a reference.** A condition without one stays one `Condition` and one `End::Branch`, so MUF-108 and 109 keep the existing evaluation and nothing that runs today changes.
- **An activation of a condition stands in the block of its simple condition, or of its object or subject.** Preparing at the start of the statement yields the places, checks and the hidden result without adding an operation; emitting at the leaf, object or subject adds the content copies and `End::Activate` there, so nothing of a branch not taken runs.
- **`EVALUATE` without points takes the reading of the series of `IF` for a `WHEN` condition and a value object, and activates the function of a subject once.** Where the other reading (`HRLHLHPDF903`) could give another result which can be seen, a function which does more than compute stops the run at the point where they part (`Operation::Fail` with the words of "not yet"), or the statement is refused before it, until the policy points of that behaviour exist (rows 083, 287, 293, 417 to 420). No registry point or policy setting is added here.
- **A subject is not copied.** Ruled out: a hidden item for each value subject. Its decimals had to be those of every object, which a quotient does not tell (`X / 2` was held as 2 for 2.5), and items of variable length, functions of characters and long numbers had to be refused. As a function which can change what a subject reads is refused beside it, reading again gives the same value.
- **A left out subject is activated again,** also where its function only computes: one rule, and no path to check.
- **`computes_only` is the static test for that.** It asks only what the source proves: statements and write targets, volatile names, and the functions it refers to. A function which writes only its `RETURNING` item (through `MOVE`, the arithmetic statements, `INITIALIZE`, or `PERFORM` of pure code) and uses nothing volatile cannot give another result or do anything seen, so both readings agree and it runs. The test is narrower than "does nothing seen": a function which writes any other item (a `WORKING-STORAGE` temporary set before read on each activation, a restored parameter, a `PERFORM VARYING` control item) counts as doing something and stops at the run where the pages differ ([Known limits](#known-limits)).
- **`content-of(x)` as an argument passes a copy by the existing `Way::Content`** (GUID-75E60AA5, GUID-1E7E2425; slice 1 of this work, below). The general format `FUNCTION CONTENT-OF(x)` is accepted as the intrinsic function in Micro Focus VC-9.0 to VC-12.0 and IBM 6.4 and later ([strings-functions.md](strings-functions.md#content-of-guid-75e60aa5-guid-1e7e2425)); the bare form of the two 9.0 examples is accepted only as an argument of a function of the user, in Micro Focus VC-9.0 to VC-12.0, and nowhere else (IBM 6.4 and GnuCOBOL refuse it; a name in `DISPLAY` stays `CONTENT-OF is not defined`).

## CONTENT-OF as an argument (GUID-75E60AA5, GUID-1E7E2425)

The two examples of Visual COBOL and Enterprise Developer 9.0 call a function of the user with an argument written bare: `compute result = mffcn(content-of(arg-1) arg-2)` (GUID-75E60AA5) and `compute result = docalc(content-of(arg-1) arg-2 arg-3)` (GUID-1E7E2425); the text says a temporary copy of the argument is given to a parameter BY REFERENCE. **PM decision (1): the bare form is accepted where the examples use it bare, `FUNCTION` also; the releases are the English books of 9.0, 10.0, 11.0 and 12.0 and the Japanese 9.0; IBM 6.4 has the intrinsic function too (SC27-8713-03 p. 537).**

- **Semantics (`user_functions.rs:1723`).** `argument()` runs only for Micro Focus: `has_functions` asks `rules.dialect().user_functions` (`user_functions.rs:176`), which is true only for MF (`dialects/MF.toml:75`, false in `common.toml:101`). In it, where the bare identifier is `CONTENT-OF` (`own == "CONTENT-OF"`):
  - the rules do not have the function (`rules.intrinsic("CONTENT-OF")` is `Some(false)`, as at MF VC 8.0 and earlier): a refusal with `not supported: FUNCTION CONTENT-OF, which {of} does not have, as a function of the user` (`of` as `Intrinsic::of`, e.g. `Micro Focus VC-8.0`; MUF-665);
  - Micro Focus VC-9.0 to VC-12.0 (the only releases where `rules.intrinsic` is `Some(true)` here): exactly one subscript of `content-of`, a `directSubscript` which holds an `identifier` or a literal, and no `referenceModifier` after `content-of`; else a refusal `not supported: FUNCTION CONTENT-OF takes one argument, an item or a literal (GUID-75E60AA5)` (MUF-667). Then `Some(Way::Content)`.
  - **IBM 6.4 and GnuCOBOL never reach this branch**, as they have no functions of the user here: a bare `content-of(x)` in such a program is read as a subscripted name and refused `CONTENT-OF is not defined` by name resolution (`check.names.undefined`; rows MUF-669 at IBM:6.4, MUF-670 in GnuCOBOL). This is the stated refusal for the bare form there; `FUNCTION CONTENT-OF(x)` works at IBM 6.4 (STF-524) and is refused in GnuCOBOL (STF-538). No new semantics branch is added for them.
- **IR (`activations.rs::fill_argument`, `functions.rs`).** `Way::Content` gets the copy of the parameter's description (`activations.rs:129-135`). For a bare `content-of(x)` argument node (`subscript` → `directSubscript` → `identifier` → `identifier_format2` named `CONTENT-OF` with one subscript), `fill_argument` unwraps it to `x`, calls the shared `content_of_class(x, self.value_of(x)?)` of `ir/functions.rs` — the same classifier as the general `FUNCTION` form, so an edited, bit, pointer, object, address, DBCS, national-edited, COMP-1/COMP-2, external floating-point or figurative argument gives the same refusal as there (MUF-666, and the messages of [strings-functions.md](strings-functions.md#content-of-guid-75e60aa5-guid-1e7e2425)) — and then fills the copy as an argument given directly is filled: numeric copy by COMPUTE without ROUNDED, other copies by MOVE (`fill_argument` :246-252). No `ContentOf` value and no second temporary is built. `FUNCTION CONTENT-OF(x)` in an argument is already `Way::Content` (`is_function`, `user_functions.rs:1713-1716`): `content_of` lowers its value and `fill_argument` fills the copy from it by the same COMPUTE/MOVE (MUF-660). Both use the one classifier and the one copy path.
- **No new copy code and no change in Java:** the copy is the `Way::Content` copy of the activation; Java refuses every source with a function of the user as today.
- **Rows MUF-659 to MUF-670** (`user_function_cases.rs::content_of` new test): MUF-659 the bare form with `F` changing P (X PIC 9(4) VALUE 5 → `00060005`), MUF-660 `F (FUNCTION CONTENT-OF (X))` → `00060005`, MUF-661 the exact example `docalc(content-of(arg-1) arg-2 arg-3)` (`changed` / `abcde`), MUF-662 the exact example `mffcn(content-of(arg-1) arg-2)` (`changed` / `abcde`), MUF-663 literal `F (CONTENT-OF (5))` (`0006`), MUF-664 X PIC X(3) into P PIC X(5) (`[xy   ][abc]`), MUF-665 at MF:VC-8.0 refused with the release message, MUF-666 edited X refused with the class message, MUF-667 `content-of(x 1)` refused, MUF-668 subscripted `T(2)` copied, MUF-669 the bare form at IBM:6.4 refused `CONTENT-OF is not defined`, MUF-670 the bare form in GnuCOBOL refused `CONTENT-OF is not defined`. MUF-281 loses its `CONTENT-OF (X)` refusal case (the row's situation and expected text drop "content-of (X)" and "with CONTENT-OF").
- **Guide:** `docs/using/functions.md` (en, zh, ja) gets the section "Passing a copy to a BY REFERENCE parameter: CONTENT-OF" with a block run by `user_function_cases.rs`.

## check, lint and the graph

| Finding | Kind | Who tells it |
| --- | --- | --- |
| A rule which a page states | a sure issue, `check.functions.…` | `check`, and with it run, compile and Java, at the same line |
| "Not yet", and a point which the source alone decides | a refusal | run, compile, Java, and `check --for` |
| What only the run can see: an item changed, the order of two functions, `EVALUATE`, `RETURN-CODE`, a result without a value, a function reached again through a `CALL` | none | the run |
| Another number of arguments than of parameters; a function never referenced | a lint rule each, with the next free codes of `CAL` | `check`, `lint` |

- **`check --for run,compile`** has nothing to say of a source which both execute; it reports the gate refusals (`in a subscript`, `in a reference modification`, `in SEARCH ALL, as the number of its tests is not told`, the unit refusal) on their line, and does not report an `EVALUATE` refusal which the run raises (`Operation::Fail`). **`--for java`** has the refusal of Java, at the line of `FUNCTION-ID` (MUF-147), for every source with a function, also where the gate now takes the form.
- **Data flow:** an argument by reference is read and written as the function does it, by the summaries of `CALL`. The result flows from the returning item to the statement.
- **The graph:** an edge `CALLS` with `via` = `function` from the statement to the function, and `PASSES` for the arguments and the returning item. `find callers` lists it with the calls. An operand whose time is a point has the reason `evaluation-order` in `unknown` (MUF-146). Each statement with a reference in `IF`, `PERFORM UNTIL`, `SEARCH WHEN` or `EVALUATE` has `user-function` in `unknown`, as the other statements do (`areas.rs`, unchanged); `lint` adds no rule.

## Refusals

**Nothing runs before a refusal which the source decides.** Semantics and lowering look at all units of the source before the first statement, and one refusal ends the command. Java writes no file before all units are accepted. A refusal which depends on the data (`UCA` points, a subscript, an item changed, and the `EVALUATE` `Operation::Fail` of rows 083, 287, 293 and 420) happens where the run reaches it; for the `EVALUATE` rows the subject and earlier `WHEN`s were evaluated, and the refusal is placed at the second `WHEN`, where an object does not match, or at the matched block, before the statements of the matching `WHEN`.

| Point | Rows | Where | With `unguaranteed` |
| --- | --- | --- | --- |
| `ENTCOBOL`: a function of the user has the name of an intrinsic one, without `REPOSITORY` | MUF-016 | before the run | the function of the user |
| `CALL` or `CANCEL` of the name of a function | MUF-032 | before the run; for an item at the statement | none |
| One name for a function and a program, or a function and a data item | MUF-033, 244 | before the run | none |
| `BY VALUE` with an argument described in another way | MUF-056 | before the run | as `COMPUTE` |
| The returning item before it has a value | MUF-072, 073, 237 | at the look | zero, spaces |
| `RETURN-CODE` after a reference | MUF-079, 112 | at the look | stays |
| An operand beside a function that changes it; the order of two functions | MUF-081, 229, 231, 245, 255, 258, 259, 268, 288, 291, 300 | after the activation; for two functions when the second unit is entered, or before its input or output | from left to right |
| Two parameters with one storage, and two arguments | MUF-295 | `UCA067`, as for `CALL`: before the run where the source shows it, else at the activation | each its own argument; `compile` refuses the level, as for `CALL` |
| A reference in the `WHEN` condition of `SEARCH ALL`, as the number of its tests is not told | MUF-119 | before the run, at the reference: `not supported yet: the function NAME in SEARCH ALL, as the number of its tests is not told; MOVE its result to an item in a statement before, and use the item` | the same |
| `EVALUATE`: how often a function in its subject or object is activated | MUF-083, 287, 293, 420, 421 | at the run, as not yet (no policy setting yet): `Operation::Fail` at the second `WHEN`, at the matched block of an earlier `WHEN`, or where an object does not match and something behind it is left out; before the run where a subject is compared with a partial expression first and with a value too. `not supported yet: the function NAME in EVALUATE; MOVE its result to an item in a statement before, and use the item`; only when `computes_only` is false | the same (refused at every level) |
| A subject of `EVALUATE`, or a left out subject, and a function beside it which can change it | MUF-278, 414, 417, 418 | before the run: `not supported yet: the function NAME can change the operand X beside it; MOVE its result to an item in a statement before, and use the item` | the same |
| Argument or parameter is a group, and the other is no group and no alphanumeric item, or the argument is shorter | MUF-044 to 046, 243, 443 | an error of the source, `check.functions.argument` | none: a page says it |
| Argument with `ODOSLIDE` whose length may be too short; a group as parameter which is not taken; an argument which is no item | MUF-440, 443, 445 | before the run, as not yet ([words](#refusals-of-slice-3a)) | the same |
| A reference which leaves out an argument with `STICKY-LINKAGE"2"`, itself or inside, beside another one, or beside an item if its function does more than compute | MUF-344, 358, 431, 432, 453, 454 | before the run: `not supported yet: ``the function VIA beside CHANGE (K), as the argument for Q of PUREF is left out there and is that of a reference before with STICKY-LINKAGE"2"; give the argument, or MOVE its result to an item in a statement before, and use the item` | the same |
| Two functions, both doing more than compute, in one unit, in the subject and an object, or in a left out subject and its object | MUF-277, 414, 419, 450 to 452 | before the run: `not supported yet: the functions F and G in one statement; MOVE the result of the first to an item in a statement before, and use the item` | the same |

- The rows "refused before the run" with a page are errors in the source by that page. All others say "as not yet", `SEARCH ALL` before the run and the `EVALUATE` rows (083, 287, 293, 420) at the run by `Operation::Fail` where the reading of the pages matters, until a policy point of the registry covers them; no policy point or setting is added here.
- **The words of a refusal** are in the rows, so that a syntax error cannot pass for it. Only MUF-021 and `FUNCTION seven ()` of MUF-281 are syntax errors, with the words of the parser.
- A compiled program follows the levels too: each accepted point has its warning when the program is compiled, and what it does then is in its operations (MUF-239).
- **Java** refuses the source as not yet, with the name of the function, also if nothing refers to it (MUF-089, 148).

## Known limits

- **Recursion.** A function that names itself is refused before the run; one that comes back through a `CALL`, by a literal or an item, is refused at the second activation (MUF-103, 104).
- **Beside a function which can call,** an operand in storage which was given away once is refused, also if no program kept its address or changes it. The remedy is a `MOVE` of the result.
- **`LOCAL-STORAGE`, a program contained in a function, `EXIT PROGRAM` in a function,** a function in a source of its own, prototypes, `AS` in `REPOSITORY`, `OPTIONAL` and `OMITTED`: each refused with its name, but the contained program: the grammar does not have it, so the message is "Incomplete parse" (MUF-021).
- **An argument which can be any storage, beside an operand in storage which was given away once or is `EXTERNAL`,** is refused also if the two are not one storage in this run, as is every operand in `LINKAGE` beside a function which does more than compute. The remedy is the `MOVE`.
- **A parameter which is a group with `OCCURS DEPENDING ON`,** and an argument with it under `ODOSLIDE` whose least length is shorter than the parameter: not yet. No page of Micro Focus tells which length counts there.
- **Statements whose page neither allows nor excludes a function:** `SET`, `RETURNING` of `GOBACK` and `STOP RUN`, `SEARCH ALL`. The remedy is a `MOVE` to an item.
- **A unit with kept items, twice in one statement:** refused by the simple rule above, also if the path which uses them is not taken.
- **Conditions:** `SEARCH ALL` with a reference in its `WHEN` is refused as not yet, as the number of its tests is not told; a reference in a subscript or a reference modification inside a condition is refused with the place refusal (`in a subscript`, `in a reference modification`); coverage of a condition with a reference is refused (`with coverage`); two references in one simple condition or object which both do more than compute are refused by the unit rule. `EVALUATE` points (083, 287, 293, 420) are refused at the run as not yet where the pages differ; a function which `computes_only` proves writes only its result does not stop the run.
- **`computes_only` is a narrow proof,** not a proof that nothing can be observed. A function is accepted if its procedure division has only `MOVE`, `ADD`, `SUBTRACT`, `MULTIPLY`, `DIVIDE`, `COMPUTE`, `INITIALIZE`, `IF`, `EVALUATE`, `CONTINUE`, `GOBACK`, `EXIT FUNCTION` and `PERFORM` without `VARYING`, every target of `MOVE`/arithmetic/`INITIALIZE` is only the `RETURNING` item or an item below it, no volatile name is used and every function it refers to is `computes_only`. Refused as doing something, though both page readings may agree: a function which stores into a `WORKING-STORAGE` temporary (also one set before every read), into a parameter and restores it, a `PERFORM VARYING` control item, a `SET` target, `STRING`/`UNSTRING`/`INSPECT` (even when the target is the returning item), a `DISPLAY`, or a `CALL`. Where such a function is in a subject with two or more `WHEN`s (when the second is reached) or in a value object behind a matching `WHEN`, the run stops with `not supported yet: the function NAME in EVALUATE; MOVE its result to an item in a statement before, and use the item`. The guide says the same and gives the `MOVE` way out.
- **Refused in `EVALUATE` though both pages give one result:** a function which shows a line but does not change its argument, beside a subject with that argument (`EVALUATE X WHEN SHOW (X)`), as in `IF X = SHOW (X)`; and a condition subject whose function was left out in this run, when the second `WHEN` is reached. A `MOVE` of the result settles both.
- **An error inside a function beside another one:** no page tells which of two comes first, so which message ends the run, and whether a line which the other function shows is there before, is ours: the order of the source (MUF-657).
- **An error inside a function which only computes** is not looked for: where it is left out or used once, its error is not met either.
- **An intrinsic function with a new value each time (`RANDOM`, `CURRENT-DATE`) as the subject of `EVALUATE`** is read as in a statement without a function of the user.
- **Not planned:** reading and writing the external repository, `ANY LENGTH`, object references and pointers, parameters in `WORKING-STORAGE`, EXEC SQL and EXEC CICS in a function. (`CONTENT-OF` as an argument of a function of the user is taken since slice 1 of this work, above.)

### What later parts build on

- **Recursion, `LOCAL-STORAGE` and Java.** What belongs to one activation is already apart from what all share: the hidden items (results, copies, held subscripts) belong to the unit which refers to the function, the marks to their bytes, the ranges of `PERFORM` to the activation. Several activations then need these, and `LOCAL-STORAGE`, once for each. Java needs `End::Activate` and the comparison of bytes; what it writes before a statement is as in `evaluate-when.md`.
- **Functions of other sources.** `End::Activate` has the name outside, and semantics takes a function from its header alone: a prototype fills the same `Activation`. `OMITTED` is one more way of an argument, whose parameter is "not given", as a missing one. The parser gives `OMITTED` as a data name in a subscript, which `written` has to know.

## Tests

- The rows for run and compiled programs compare output, exit status and the files written, in both ways.
- A refused program has no output and writes no file. A refusal that check tells is on the same line there.
- A row with "the same at VC 2.3 U2" runs at both releases.
- The rows of the gate (MUF-251, 271, 274, 277 to 284, 290, 294, 299, 302) have a program for each form, with the words of its refusal, and lose the form when its slice is built. One more test goes through all statements of the grammar and compares them with the list.
- **The rows of slice 4** (MUF-071, 080, 083, 108 to 111, 119, 234, 235, 249, 250, 269, 270, 287, 293, 410 to 430) are in `apps/cobaltite-cli/tests/user_function_cases.rs`, in the new tests `conditions_and_order` (`all_hold` cases for run and compiled, Java refused for every source, `check --for run,compile` refusing nothing for a program which runs) and `evaluate_without_points`:
  - **What each program does is in its row.** The rows name the statement, the values and the lines shown; the test has one program for each statement of the row, and no row says more. The functions: `SHOW` shows `ACTIVATED` and its argument and returns it; `CHANGE` sets its argument to 3 and returns 7; `COUNT` counts its activations in `WORKING-STORAGE` and returns the number; `G` shows `G-ACTIVATED` and returns 1; `ADDUP`, `SAME`, `PLUS1`, `PURE2` (`INITIALIZE` first), `PURE3` (`PERFORM` of a paragraph), `TXTF` and `GRP` only compute; `NARROW` stores into a temporary. New: `PAIR`, which fills its group `R` through `RA` and `RB`. The number of activations is seen by the lines of `SHOW`.
  - `conditions_and_order`: MUF-071, 080, 108 to 111, 119, 234, 235, 251, 277, 283, 410 to 415, 424, 426 to 430. `evaluate_without_points`: MUF-083, 249, 250, 269, 270, 287, 293, 416 to 423. `graph_and_lint`: MUF-285, 425. `unit_test_and_coverage`: MUF-248.
  - **Each refusal has its way out as a program beside it,** with the words of the message followed: rows 083, 111, 119, 277, 414, 417 to 421.
  - Programs of the tests which change with this page: the left out subject with one activation and with its refusal become MUF-410 and 411; `EVALUATE X WHEN CHANGE (X)` and `EVALUATE X + 1 WHEN CHANGE (X)` become refusals of MUF-417; the subjects "which cannot be held" run (MUF-416); MUF-293 has `A` as its subject, not `X`.
  - Table marks of the code: rows 410 to 430 get their test, `run yes`, `compiled yes`, `java no` (425: `graph yes`, the others `n/a`) and the state `ok`, or `refused` for 417, 418 and 420, in the same commit as the tests. `rows_and_tests` compares the rows with the names in the test file.
- **The rows of slice 2a** (MUF-446 to 455, 656, 657) are in `user_function_cases.rs`, in the tests `beside_each_other` and, for 453 and 454, `beside_a_link` (455 in `graph_and_lint`), with one program for each statement of a row, run and compiled:
  - The functions: `ADDUP` adds its two arguments; `ONE` adds 1; `OVER` divides 100 by its argument; `TXT` and `NTXT` give characters; `TWICE` adds `ONE (P + 0)` twice, in two statements, and `TWICE1` in one; `SHOW` shows `ACTIVATED` and its argument and gives it back; `CHANGE` sets its argument to 3 and gives 7; `FC` and `CTXT` add 1 to their argument; `TEMP` has a temporary in `WORKING-STORAGE`, `LOOP` a `PERFORM VARYING`. With `STICKY-LINKAGE"2"`: `PUREF (P Q)` adds the two, `BUMP (P Q)` adds 1 to Q; `VIA` and `VIAB` refer to them with one argument, `GIVER` to `PUREF` with two; `CALLER` calls `S`, which refers to one of them.
  - **Each refusal has its way out as a program beside it,** followed to the letter, and each has a look-alike which runs.
  - **MUF-277 to 279 keep every refusal.** Their programs in `places_not_yet` used `F`, which only computes. Each of them but those with a reference in an argument, a subscript or an intrinsic function (`F (F (1))`, `FUNCTION MAX (F (1) 3)`, `F (X + G (1))`, `F (T (G (1)))`, which stay) gets a function which adds 1 to its parameter: 1 of 277, 7 of 278 (3 with numbers, 3 with `DISPLAY`, 1 with `LINKAGE`) and 6 of 279 (5 and the one with `REDEFINES`). In `conditions_and_order` `IF ADDUP (1 2) + ADDUP (3 4) = 10` moves to MUF-451 and shows YES, and `IF SHOW (X) + SHOW (Y) = 42` takes its place. MUF-299 stays: its `F (X) + T (I)` is refused for the subscript.
  - **MUF-344, 358, 431 and 432** change as the rows say: the words of the kept item go, the two programs of 344 with the directive go to 358, and with the look-alikes of 431 and 432 which put another function beside `PUREF (X)` they are refused; `kept_refused` of the test takes the new words, and the word list of `guide_on_functions` too. Their `MOVE CHANGE (K) TO Z`, with Z beside `PUREF (X)`, still runs.
  - `three_ways/results.tsv`: the programs which were refused and run now are new results, told in the commit by `Changed-results`.
- **The guide with slice 2a** (en, zh, ja, the same code and text blocks, which `guide_on_functions` runs and counts; its list of words gets the new refusal):
  - A section "Operands and other functions beside a reference" in front of "What is not there yet" says: a function which only computes its result can stand beside any item and any number of others; one which does more can stand among them, but only one, and not beside what it can change. **It says which functions only compute, and names a counter, a temporary in `WORKING-STORAGE`, `PERFORM VARYING` and `STRING` as what makes one do more.**
  - First example, `ADDUP` with `X` 12 and `Y` 30: `COMPUTE Z = X + ADDUP (X Y)`, `COMPUTE Z = ADDUP (1 2) + ADDUP (3 4)`, `ADD ADDUP (X Y) TO X`, with `DISPLAY` of Z, Z and X: `00054`, `00010`, `0054`.
  - Second example, a function with a temporary: `NARROW`, `MOVE P TO W. COMPUTE R = W + 1.`, in `COMPUTE Z = X + NARROW (X)`: refused with `the function NARROW can change the operand X beside it`. Third, the same with `MOVE NARROW (X) TO N. COMPUTE Z = X + N`: `00025`.
  - A sentence on errors: which message comes, and whether the line of another function is there before it, no page tells.
  - Corrected: under conditions, "Two references in one simple condition or selection object" becomes two which both do more than compute, and "one in each simple condition or selection object" goes from "Where the reference stands"; "What stands beside it" has `X + ADDUP (X 1)`, which runs now, and gets `X + CHANGE (X)`.
  - The section on `STICKY-LINKAGE"2"` is written anew: a reference which leaves an argument out, itself or in a function which it uses, or whose function calls a program, is the only reference in its statement, simple condition, or subject and object of `EVALUATE`; literals may stand beside it, and items if its function only computes. Its example `K + NEXT-ONE (X)` gets the new message, and both ways out: `NEXT-ONE (X K)` with every argument beside another item, and the `MOVE`.
  - `other-results.md` (en, zh, ja): the row of `STICKY-LINKAGE"2"` gets the forms of [the table](#programs-which-run-today-and-stop), with what each gave, what it does now, and the two ways out.
  - The compatibility tables stay: they say "some of their forms" by a link.
- **The rows of slice 3a** are in `user_function_cases.rs`, run and compiled, one program for each form of a row: `places_of_arguments` (MUF-052, 436, 437, 440), `beside_an_argument_from_elsewhere` (438, 439, 442), `groups_as_arguments` (044 to 047, 243, 441, 443, 445). MUF-444 is in `crates/cobaltite-interp/tests/micro_focus_prototypes.rs`, and with one program that conforms and one that does not in `user_function_cases.rs`, for the compiled way.
  - **Each refusal of 439 whose two orders differ has both orders beside it,** made with `MOVE`: 00010 with the function first, 00009 with the operand first. The first is the way out.
  - MUF-431 and 432 get the argument of before from `LINKAGE` of a program called with it, as `EXTERNAL` item of another program, and as `GLOBAL` item from a contained one: refused as the rows say.
  - MUF-281 loses six programs (a group as parameter; `LINKAGE`, `FILE SECTION`, `EXTERNAL`, `GLOBAL`, a unit around), MUF-393 one. As programs of 052 three of them need a `MOVE` to the item first, as it has no value there.
  - In `micro_focus_prototypes.rs` `USING C1 VSHORT` leaves the list of what is not known: it runs. `C6(1:K)` stays there. The program of `VSHORT` with a call prototype stays as it is.
  - `check` tells an error on its line with `check.functions.argument`, and nothing for a program of 052, 044 and 243; `lint` has no remark on the argument there.
- **The guide with slice 3a** (en, zh, ja):
  - `functions.md`, a section "Where an argument can lie, and groups" in front of "A group as a result": an item of any section by reference; a group or `PIC X` for a group if it is at least as long; what is changed is changed in the caller. Its first example is `NEXT-NO` below. Then what can stand beside an argument in `LINKAGE`, with the second example, which is refused, and the third, which runs. Then: "With `OCCURS DEPENDING ON` the greatest length of the argument counts. No page of Micro Focus tells it of this comparison; it is what they tell of a returning item. With `ODOSLIDE` the least length has to be enough." `guide_on_functions` counts three more programs.
  - "What is not there yet": the bullet on an argument outside `WORKING-STORAGE` goes; "Parameters and results" says which groups are not taken as parameter, instead of "a group as parameter"; "What stands beside it" gets the link to the section. "The name has to stand in REPOSITORY": the sentence on an item described in another way is for two elementary items.
  - The table of a function which calls a program: its first line and the list below it stay true.
  - `calls.md`, "CALL ... AS which does not conform": one more point, that an argument with `OCCURS DEPENDING ON` counts with its greatest length, and with `ODOSLIDE` with its least.
  - `other-results.md` stays: no program which runs stops or gives another result by this slice. The compatibility tables stay, as with slice 2a.
  - The programs of the three examples, with what they show:

```cobol
IDENTIFICATION DIVISION.
FUNCTION-ID. NEXT-NO.
DATA DIVISION.
LINKAGE SECTION.
01 SERIES.
   05 KIND PIC X(2).
   05 LAST-NO PIC 9(4).
01 R PIC X(6).
PROCEDURE DIVISION USING SERIES RETURNING R.
    ADD 1 TO LAST-NO.
    MOVE SERIES TO R.
    GOBACK.
END FUNCTION NEXT-NO.
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 INVOICES PIC X(10) VALUE "IN0041 EUR".
PROCEDURE DIVISION.
    CALL "BOOK" USING INVOICES.
    DISPLAY INVOICES.
    STOP RUN.
END PROGRAM MAIN.
IDENTIFICATION DIVISION.
PROGRAM-ID. BOOK.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION NEXT-NO.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 ORDERS.
   05 O-KIND PIC X(2) VALUE "OR".
   05 O-LAST PIC 9(4) VALUE 7.
01 N PIC X(6).
LINKAGE SECTION.
01 L PIC X(10).
PROCEDURE DIVISION USING L.
    MOVE NEXT-NO (L) TO N.
    DISPLAY N.
    MOVE NEXT-NO (ORDERS) TO N.
    DISPLAY N.
    MOVE NEXT-NO ("QU0001") TO N.
    DISPLAY N.
    GOBACK.
END PROGRAM BOOK.
```

    It shows `IN0042`, `OR0008`, `QU0002`, `IN0042 EUR`. The second and third have the function `TAKE`, which adds 1 to its parameter P and gives it back, and a program `SUB USING L`, called with an item of 5, with `01 E PIC 9(4) EXTERNAL` set to 20 and `01 K PIC 9(4) VALUE 10`. Second: `COMPUTE Z = E + TAKE (L)`, refused with `the function TAKE can change the operand E beside it`. Third: `COMPUTE Z = K + TAKE (L)`, then `MOVE TAKE (L) TO N` and `COMPUTE Z = E + N`, each with `DISPLAY Z`: `0016`, `0027`.
- **The guide with slice 4** (en, zh, ja, `docs/using/functions.md`, `docs/zh/using/functions.md`, `docs/ja/using/functions.md`), with identical code and text blocks, which `guide_on_functions` runs (its program count becomes 17):
  - "What is not there yet" says that the refusals of the source are before the run, and that the `EVALUATE` cases of rows 083, 287 and 293 stop at the run where the pages differ, and that two are refused before the run: a subject compared both ways, a partial expression in the first `WHEN` and a value or `ANY` in another (MUF-421), and a subject and an object of the first `WHEN` which both do more than compute (MUF-419); its "Where the reference stands" bullet takes `IF` with any condition, `PERFORM UNTIL` and `PERFORM VARYING ... UNTIL`, `SEARCH WHEN`, and the subject, `WHEN` condition and selection object of `EVALUATE`, one reference per simple condition or selection object, and still refuses the other statements, a subscript, an argument of a function, `SEARCH ALL`, and a statement with `ON SIZE ERROR`, with the `MOVE` remedy. Add bullets: a reference in `SEARCH ALL`; two references in one simple condition or object; coverage; the receivers (`MOVE 1 TO T (next (I))`).
  - A new subsection "Conditions and `EVALUATE`" has two examples. First, a function `SHOW` which displays `ACTIVATED` and returns its argument and a program:
    `01 A PIC 9 VALUE 1. 01 X PIC 9(4) VALUE 5.` with
    `IF A = 0 AND SHOW (X) = 5 DISPLAY "NO" END-IF`,
    `IF A = 1 OR SHOW (X) = 5 DISPLAY "YES" END-IF`,
    `IF A = 1 AND SHOW (X) = 5 DISPLAY "YES" END-IF`,
    `EVALUATE TRUE WHEN A = 1 DISPLAY "ONE" WHEN SHOW (X) = 5 DISPLAY "NO" END-EVALUATE`,
    expected output `YES`, `ACTIVATED 0005`, `YES`, `ONE`; it shows that the first and second tests do not activate `SHOW`, the third does, and the second `WHEN` is not activated behind the matching first. Second, a function `ADDUP` of two numbers and a program with
    `EVALUATE ADDUP (X Y) WHEN 41 DISPLAY "NO" WHEN 42 DISPLAY "YES" END-EVALUATE`,
    `EVALUATE 42 WHEN 41 DISPLAY "NO" WHEN ADDUP (X Y) DISPLAY "YES" END-EVALUATE`,
    `COMPUTE Z = ADDUP (X Y). DISPLAY Z.`,
    expected output `YES`, `YES`, `00042`; it shows the subject once and an object at its `WHEN`. The prose says: `SEARCH ALL` with a function in its key is refused as not yet; a function behind a matching `WHEN`, or behind an object which does not match, which shows a line or changes something stops the run as not yet; an abbreviated condition activates the function of its left out subject again (`SHOW (X) = 1 OR 5` twice, with an example); a function which can change the subject of `EVALUATE` is refused before the run (`EVALUATE X WHEN CHANGE (X)`), with the `MOVE` as an example which shows its output; no word is left of subjects which cannot be held, nor of a left out subject behind a part which can be left out; a function which writes only its `RETURNING` item and uses no volatile names runs, while one which stores into another item (even a temporary of `WORKING-STORAGE` set before it reads it, or a `PERFORM VARYING` control item) is treated as doing something and stops as not yet, with `MOVE` of the result to an item in the statement before as the way out; the receivers are refused; the text names the messages and the `MOVE` remedy.
  - The sentence of the compatibility README in three languages (the functions of the user) says "What is not taken yet is refused before the run, or at the point where the pages of `EVALUATE` differ"; the link to `functions.md` stays.
- The user's side is the page [functions.md](../docs/using/functions.md), in three languages: the `REPOSITORY` paragraph, the points with their settings, and what is not there yet, each with a tested example. For a part it says: "A function with a part such as `P (1:N)`, which can go beyond its parameter, is not taken yet. From 3.0 on, give `$SET SSRANGE"2"` in front of the function: the run then ends at a part which goes beyond its item. Before 3.0, describe a table on the parameter, `01 V REDEFINES P. 05 C PIC X OCCURS n.`, and use `C (I)`." Its examples are MUF-297 and 303.
- **The guide with slices 1c and 1d** (en, zh, ja): "Parameters and results" of "What is not there yet" loses these forms: a parameter is a number but `COMP-1` and `COMP-2`, or `PIC X`; a result these or a group. A section "A group as result" has an example with `OCCURS DEPENDING ON` and `FILLER` (MUF-396), the two ways out above, and the comparison with a DBCS or NCHAR item. The sentence on an item which is described in another way than its parameter says "an expression, as `(X + 0)`, if both are numbers; else `MOVE` it to an item described as the parameter". `other-results.md` gets two rows: that comparison, and `ADD` and `SUBTRACT CORRESPONDING` with `BINARY-LONG` items or `PIC X(n) COMP-X` and `COMP-5`, whose pairs were left out (all dialects; the way out for the older result: other names for these items), with the program of NUM-720 in `numbers.md`.
- **The guide with slice 1b** (en, zh, ja): `CALL` leaves the list of "What is not there yet". A section "A function which calls a program" has the program of MUF-355 with its output; the programs which stop, each with its message and what to write: the item or register beside the reference (MUF-340 to 343, 356, 360), the look at `RETURN-CODE` behind the reference, the end of the run included (MUF-346, 347, with `GIVING`, whose item has the size of `RETURN-CODE`: `PIC S9(9) COMP-5`, and `PIC S9(18) COMP-5` where it has 8 bytes), the function reached again (MUF-103), and the returning item passed before it has a value (MUF-332: `MOVE` a value to it first). The quoted text of UCA081 is that of `no_value_text`. `guide_on_functions` counts the examples. The row of functions in the compatibility README stays, as it says "some of their forms" by a link.

## Interfaces touched

- `semantics.model` — `crates/cobaltite-semantics/src/user_functions.rs` (`argument()` branch for bare `CONTENT-OF` in Micro Focus 9.0 to 12.0, release refusal at 8.0; IBM 6.4 and GnuCOBOL never reach it (name resolution refuses the bare form as `CONTENT-OF is not defined`), `VOLATILE` already has `UUID4`); tests `apps/cobaltite-cli/tests/user_function_cases.rs::content_of` (MUF-659 to MUF-670), `parameters_and_results_not_yet` (MUF-281 without the content-of case).
- `ir.model` — `crates/cobaltite-ir/src/activations.rs` (`fill_argument` unwraps a bare `content-of`, calls `content_of_class` before the COMPUTE/MOVE fill), `crates/cobaltite-ir/src/functions.rs` (`content_of_class` shared with `content_of`); consumers run and compiled programs; tests `user_function_cases.rs::content_of`.
- `cases.tables` — rows MUF-659 to MUF-670 of `design/cases/mf-user-functions.tsv`; tests `test:cli:user_function_cases`, `test:rules:design_cases`.
