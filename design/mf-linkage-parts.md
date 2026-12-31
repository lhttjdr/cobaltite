# A part behind the end of a LINKAGE item (Micro Focus)

What `L(1:N)` gives when `L` is an item of the LINKAGE SECTION which is shorter than the part: the bytes behind it, to the end of the storage which it is in. Cases: [cases/mf-linkage-parts.tsv](cases/mf-linkage-parts.tsv). For users: [SSRANGE](../docs/using/directives.md#ssrange).

## Purpose and limits

- Micro Focus only, and only items of LINKAGE: parameters, the item of RETURNING, and items which got an address.
- WORKING-STORAGE, LOCAL-STORAGE, FILE SECTION, parameters of sections and results of functions stop at the end of the item.

## Parts

| Part | What it does |
| --- | --- |
| `part_checks` in `MF.toml`, `Settings::checks_part_ends`, `lets_parts_leave_linkage` | what SSRANGE says: `positive` (`"1"`, `NOSSRANGE`), `inside` (`"2"`), `inside-or-empty` (`"3"`); without a value `positive` before 3.0 and `inside` from 3.0 on |
| `crates/cobaltite-semantics/src/parts.rs`, `types.rs` | which parts can leave their item; literals are the warning `DAT014` instead of the error `check.reference.range` |
| `can_leave_item` of a part in cobaltite-ir | the same for the back ends |
| `reference_part` in `crates/cobaltite-runtime/src/statements.rs` | start and length have to be positive; the end can be behind the item |
| `range_at` of the interpreter, `cbl_beyond_parameter` and `cbl_beyond_address` in compiled code | compare the end with that of the storage |
| `Cobol.behind` in `Cobol.java`, `areas.rs`, `sharing.rs` of cobaltite-java | a parameter which such a part is of is a `Cobol.Area` with the end of its storage |
| `Program::gives_away` and `Program::can_leave` in cobaltite-semantics | the storage which a program gives away, with what gets it; whether a part or a receiver of the program can go beyond it. For check, lint and graph |
| `Linker` in `crates/cobaltite-semantics/src/calls.rs`, `links` in `crates/cobaltite-graph/src/calls.rs` | join `can_leave` of all sources: the words of the remarks, and `linkage-memory` |

## Data and states

- The storage of an item: for a parameter that of the argument, to the end of the level 01 it is in; for `BY CONTENT`, `BY VALUE` and literals the copy; for an address the piece of storage behind it, a block of `CBL_ALLOC_MEM` or a level 01.
- An argument carries the end of that storage, not only its own.

## Steps

1. Start and length have to be positive; with `SSRANGE"3"` the length can be 0.
2. With `SSRANGE"2"` or `"3"` the part has to be inside the item.
3. Else the end of the part is compared with the end of the storage, before anything is read or written.

## Decisions

- **Inside the storage it runs.** The page calls a part over the item undefined, but does not check it (HRLHLHCLANU045F005, HRCDRHCDIR6Q), and the examples of the vendor use it (HRLHLHEXAM04).
- **The end is that of the level 01.** No page tells what stands behind it.
- **A part without a length ends with the item.**
- **Operands which share storage** (URR061) are looked for with the bytes which the part has, not with those of its item: one which can go beyond counts as open to its end (`shared::bytes`, `Place::extent`, `extent` in `sharing.rs`).
- **The item of RETURNING of the header** is the item after `RETURNING` of the CALL or INVOKE, as the reference is equated to the location used in the caller (HRLHLHPDF307, HRLHLHDPF602). So a part of it can go to the end of the storage which that is in (LKP-085, 186 to 198).
- **After `RETURNING`** the part is looked for in the storage before the CALL does anything, as the subscripts are.
- **A literal is a warning, not an error**, for a LINKAGE item. With `SSRANGE"2"` and `"3"` it stays an error.

- **A group with an `OCCURS DEPENDING ON`**: the part counts from its start and is not cut to the occurrences which there are, whose number is still checked.
- **`SSRANGE` of the source which has the part counts**, not that of the caller (LKP-031, LKP-108).
- **Java, where the storage ends** (`piece_behind`): the record in the program which has it, also one around it; else what the parameter or the pointer has. There is no other answer: a storage which is not known is an internal error.
- **Parameters of sections** (`p section (reference h as td)`) are no items of LINKAGE: a part of one stops at its end (LKP-106, LKP-107). Passed whole to a program, one is a LINKAGE item there, and a part of that goes on to the end of the storage (LKP-110, LKP-111). For this, in Java the parameter of the section knows that end (`sections_pass_behind`), and so does the parameter of the program which is passed to the section (`find_behind`).

## Check, lint and graph

A part can use storage that its program has no name for. Which storage that is, is not followed from program to program: what may be reached is told as not known. Each row of the table points to one of these rules.

1. **The statement with a part that can go beyond its item of LINKAGE has `linkage-memory`** in the graph. The storage, its length, the numbers, the kind of statement and whether the run will stop there do not count, as only the run knows which bytes are used. Tests: DFL-794, DFL-795.
2. **A part which has to stay in its item tells nothing**: an item outside LINKAGE, a parameter of a section, a part without a length, another dialect, and `SSRANGE"2"` or `"3"` in the source which has the part. Literals which go beyond are refused by check there. Tests: DFL-798, DFL-808, DFL-809.
3. **Literals are known before the run.** A part within the item tells nothing. A group with an `OCCURS DEPENDING ON` counts with all occurrences which it can have, as each of these bytes has a name, and an unbounded one has no end (LKP-199, TABLE-504, TABLE-508). In a national group characters count, of two bytes each. One beyond it is told as in rule 1. Check says `DAT014` too, but only for an item whose length is fixed. Tests: DFL-797 and `crates/cobaltite-semantics/tests/types.rs`.
4. **Storage which is given away may be reached**, if the sources can leave an item (below). Then each other item of the same storage is told:
   - check and lint: each remark `DAT001`, `DAT002` and `DAT003` on it stays and gets the words below;
   - graph: `linkage-memory` at the statement which gives the storage away, and at each other item of it.
5. **A copy is not given away**: `BY CONTENT`, `BY VALUE`, literals, a parameter of a section which is no `BY REFERENCE`. Tests: DFL-796, DFL-803, LKP-117.

### What gives storage away

| Statement | What gets it, in the words |
| --- | --- |
| `CALL`: an argument by reference, the item after `RETURNING`; `COMMAREA` of LINK and XCTL | the names of the program, as `T`; without a known name `the called program` |
| `PERFORM` of a section: an argument whose parameter is `BY REFERENCE` | the name of the section |
| `INVOKE`, `OB::M(A)`: an argument by reference, the item after `RETURNING` | `the method "go"`; without a literal name `the invoked method` |
| `INVOKE A AS C "m"`: A | `the method "m"`; without a literal name `the invoked method` (LKP-165, LKP-166) |
| A reference to a user function, `F(A N)`: an argument which is an item, as it is passed by reference (HRLHLHDPF602) | the name of the function (LKP-160, DFL-835) |
| `ADDRESS OF` an item, in any statement which keeps the address or passes it on, also as an argument | the words are `the address of A` |

- A `CALL` of a library routine gives away what the table of the routines says ([below](#library-routines)).
- `ADDRESS OF L` which gets an address gives nothing away: before `TO` in SET, after `RETURNING` or `GIVING`, and in a command of CICS which sets it, as `GETMAIN SET(ADDRESS OF L)` (LKP-157, LKP-177).
- `ADDRESS OF A` which is only compared gives nothing away: in a condition of IF, PERFORM, EVALUATE or SEARCH (HRLHLHPDF60E), as a subject or an object of EVALUATE too. Nor does `FREEMAIN DATAPOINTER(ADDRESS OF L)` of CICS, which ends the address (LKP-167, LKP-168).
- An address in a condition which is an argument, as in `IF F(ADDRESS OF QA) = 1`, is passed on, so it is given away (LKP-178, LKP-179).
- With `INVOKE A AS C` the method has A as its instance data (18.2.2 of opfwin, Server Express 2.0), and C says how many bytes that is, not A.
- `INVOKE G AS OBJECT "m"` invokes the method on the object which G refers to; G is not given away, whatever its usage (LKP-165, LKP-166). `INVOKE O AS C` with an object reference is refused by the run; nothing is told of O.
- `ADDRESS OF L` as an argument of a library routine: the [table](#library-routines) says whether the routine gives L an address or ends the one it has, as argument 1 of `CBL_ALLOC_MEM` and of `CBL_FREE_MEM`. Then nothing is given away (LKP-162). Of a routine which the table does not have it is not known, so the address of L is given away.
- An expression or a literal as an argument of a user function is a copy, and gives nothing away (LKP-161). Whether the parameter is `BY VALUE` is not looked at, so an item counts as given away there too.
- A `CALL` is no `ADDRESS OF` for its other arguments: `USING ADDRESS OF A` is told as the address of A, `USING A` as what T gets.
- A name of a method without quotes, `OB::M(A)`, is told as `the invoked method`.
- Only a program of Micro Focus gives storage away in this sense (DFL-809, LKP-136).
- Statements of all programs of the source count, also those of a contained program with a GLOBAL item (LKP-130).

### Library routines

**An argument by reference of a library routine is given away, unless it is proved that the routine stays in the item.** What a routine does with each argument is in one table in the code, `Executed::parameters` of `crates/cobaltite-rules/src/libraries.rs`; those of Pro*COBOL and of the unit tests are in its second list, `answered`. Check, lint and the graph ask it and have no list of their own. A routine or an argument which it does not have is **not known**, never "no". Those of SQLLIB count only in a program with Pro\*COBOL, as the run takes the name for that of a program else (LKP-201, LKP-202).

| Asked in this order | Then |
| --- | --- |
| 1. The table does not have the routine or the argument | given away: the CALL is one of a program that is not among the sources (LKP-147, LKP-150 to LKP-154) |
| 2. `gives_address(argument)`: its address is given out, as by `SQLADR` | given away, as with `ADDRESS OF` (LKP-145) |
| 3. `reaches_behind(argument)`: the run uses as many bytes as a number tells, also behind the item, as `CBL_TOUPPER` and `CBL_AND` | given away, unless that number is known before the run and not more than the item (LKP-137 to LKP-144) |
| 4. Neither, which the table says only if the run takes the bytes of the item, or refuses an item or a length which does not fit, as `CBL_READ_FILE` does | not given away (LKP-146) |

The table does not have these yet, though they are executed, so each of their arguments is given away:

- the calls of the MQI: the buffer, also with a `BufferLength` within the item (LKP-150, LKP-153), and the structures, whose size is in their version (LKP-151);
- DL/I, whose segment tells the size of the I/O area (LKP-152);
- the programs of OpenTP1 (LKP-154).

The run takes the areas of these up to the end of their record, so they can use bytes behind a shorter item without an argument for the length.

- A length is known before the run if it is a literal, a level 78, or `LENGTH OF` an item whose size does not vary. It is compared with each argument that it counts for: with `CBL_AND` one of the two can be given away, and the other not.
- If the size of the argument is not known, as with `OCCURS DEPENDING ON` or a part with an item in it, it is given away.
- The words name the routine as the receiver: `QD is given a value, but it is never used, unless it is reached through QA, which CBL_TOUPPER gets`.
- A program of the user with the name of a routine is called instead of it, and is looked at as any program (LKP-148).
- A `CALL` that does not fit the page of the routine is refused by the run. It counts as one of a program that is not among the sources.

### Which items are told

- **The other items of the same storage**: all records which redefine each other, are of one FD, or of the files in one `SAME RECORD AREA` (HRLHLHPDF20A), and the items in them (DFL-810, DFL-811, DFL-819). It does not count whether they stand before or behind the item: an address can be moved, and nothing is followed.
- **Not an item which shares a byte with the one given away**, as its groups and what is in it: the statement is a use of these already. Between two that redefine each other the bytes decide, of all occurrences where a table is in it (DFL-810, LKP-158). Where the bytes are not known, the item is told.
- An element of a table counts as all occurrences of its item, so the other items of the table are told, and the table is not (DFL-556).
- So a whole level 01 without a `REDEFINES` tells nothing, nor does a parameter which a program or section passes on whole. The statement of the caller which gave away the storage around it is told, in its own program.

### When the sources can leave an item

One of these anywhere in the sources of the analysis is enough. It is one answer for all of them:

- a part which can go beyond an item of LINKAGE (rules 1 and 3), whatever that item is: a parameter, one that got an address, one of a method;
- a `CALL`, LINK or XCTL of a program of Micro Focus whose program is not among the sources, or whose name is not known, but for a library routine which the table has. So the MQI, DL/I and OpenTP1 count here (LKP-155);
- a `CALL` of a library routine which gives storage away by its [table](#library-routines), as no source needs a part there (LKP-144);
- an `INVOKE`, or `OB::M(...)` in a statement: which method it gets is not looked up, so it counts as one that is not among the sources (LKP-180, LKP-181). `CUSTOM-ATTRIBUTE IS X(...)` in a data entry is no reason;
- a reference to a user function: the analysis does not look up yet which function it gets, so it counts in the same way (LKP-163).

The sources are the files of the command for check and lint, and the project for the graph.

- A name which several of the sources have is among them, though it is not known which one is called (LKP-156).
- A program contained in another one is among them only for a `CALL` that can name it (HRLHLHCLANU008):
  - one in the program which contains it directly;
  - if it is `COMMON`, also one in each program contained directly or indirectly there, but not in itself or in what it contains, unless it is recursive (LKP-173, LKP-174);
  - if it is recursive, also one in itself, without `COMMON` too.
- For each other `CALL` of that name, as one in another file, a contained program is not among the sources (LKP-171, LKP-172). LINK and XCTL never find one, also not from the program which contains it (LKP-175, LKP-176).
- A function in `EXEC SQL`, as `NVL`, is one of the database: it is no user function, gives nothing away and is no reason (LKP-169, LKP-170).
- `START` and `RETURN TRANSID` pass a copy, and do not count (LKP-159).

If there is none, every remark is as it is without this rule, and the graph tells nothing (LKP-132, DFL-798).

### The words

They come behind the text of the remark, which stays as it is:

| Given away | Words |
| --- | --- |
| A to T | `D is given a value, but it is never used, unless it is reached through A, which T gets` |
| A to T, and D is `DAT002` | `D is used before it is given a value, unless it is reached through A, which T gets` |
| A to T, and D is `DAT003` | `D is used, but never given a value, unless it is reached through A, which T gets` |
| A to T and to U | `..., unless it is reached through A, which T or U gets` |
| A to T, B to U | `..., unless it is reached through A, which T gets, or B, which U gets` |
| `ADDRESS OF A` | `..., unless it is reached through the address of A` |
| more than two of these | the first two in the order of the source, then `, or in another way` |

- One item with one receiver is told once, however many statements there are. Two receivers of one item are one entry; from the third on, `T, U or others`.
- Code, place and severity of the remark do not change, so a suppression still holds.
- `DAT010` tells that no statement names the item. That is right whatever is reached, and it stays without the words (LKP-122).

### Incremental analysis

- The entry of a source has its own `can_leave`, and the statements and items which rule 4 would tell in it. Both depend on that source alone.
- After the units are read, `links` joins `can_leave` of all of them. A `CALL` to a program which is not in the project is only found there.
- Where the joined answer is another one than in the last run, each unit with such statements or items gets or loses `linkage-memory`, also one which is reused and not parsed again. So a part added to one source changes the marks in the others, and so does a source which is added or removed (DFL-812).
- `Linker` joins the same for check and lint in each run; nothing of it is kept.

### Where it is in the code

- **When the storage is looked for:** after the programs which the items name are known for all programs of the source (`names_in_items`), as a contained program can give away a GLOBAL item of the one around it. In `uses::analyze` the names and the remarks are in one loop now, so the outer program would be judged too early.
- **Arguments of PERFORM:** the marks of `registers.rs` are in the model of the graph only. Check and lint need the same rule, `by_reference` there, without that model.
- **What shares a byte:** `overlap` of `uses.rs` says yes for all items of two groups that redefine each other, so the graph cannot use it for this alone. Check and lint keep it: a use of A silences the remarks on all that redefine its group, and no words are needed there (LKP-129). `storage_root` (`first_there`) gives one root for the records of all files in one `SAME RECORD AREA`, so DFL-819 needs only the bytes. `SAME AREA` without `RECORD` joins nothing.
- **The remark is certain, only its words wait** for `Linker`. So it is `pending`, but a further use of the item is not looked for, as with a remark that is told at once. `remarks_by_walks`, the second way of the tests, does the same.
- **What goes:** `arguments_before`, `if_none_behind`, `behind` of `Effect`, `Done` and `Does`, and in the graph `behind`, `storages`, `beyond` and the loop of `linkage_memory`. `beyond_linkage` stays, for rule 1. So do `Links::linkage_memory` and its use in `analyze.rs`, which turns the marks of reused units on and off.
- **The interface of a program** has the items of a storage once, and for each item given away only those which share a byte with it: a list of all others at each CALL would make the manifest large.
- **User functions:** `is_argument` of `uses.rs` finds their arguments, also in `F(A)`, which looks like an item of a table. It goes up through names only, so an item in an expression is none (LKP-161). It says yes for a section used as a function too. That is no user function: its arguments are copies (`BY REFERENCE` is refused there), so it gives nothing away and is no reason (LKP-164).
- **EXEC SQL:** its tree has nodes `functionName` too, so what looks for nodes by their name does not go into it (LKP-169).
- **INVOKE ... AS:** none of the phrases stands before A in `INVOKE A AS C`, so `is_passed` of `uses.rs` asks for AS behind it (`is_sent_to`). An object reference there is only read, so nothing is told of it (`is_object_sent`). Any other A is then a use as an argument by reference: the graph has `USES` with `update` (LKP-165, 166, 200). The word AS is found whatever line number or comment line is before it (LKP-182 to 184).
- **The desktop application** translates the remarks by their text (`backend` of `i18n/zh.ts` and `ja.ts`), so the words need a pattern there (LKP-185).
- **Contained programs:** `Linker::find` has the rule for check and lint. The graph joins the names of all programs of the project, so the summary of a program needs which program contains it, whether it is `COMMON` and whether it is recursive; and the graph asks whether the statement is one of CICS, which finds no contained program (LKP-174, LKP-176).
- **Library routines:** one function (`stays_in` of `given.rs`) asks the table for each CALL, and `Call::stays_in` keeps the answer. Whether a `CALL` fits the page is known by `misused`, which is made for a name in a literal only, so with the name in an item the arguments are given away (LKP-203). For the second list `fits_answered` asks besides for the number of the arguments, and for the routines of the unit tests how they are passed (LKP-204). `ADDRESS OF L` as an argument gives nothing away where `address` is `Given` or `Ended`; with `No`, `GivenOut` or no entry it is given away.
- **Programs of the tests:** the answer is one for a project, and the folder `graph/cases/mf` has programs that leave their items. So its older cases with a CALL can get `linkage-memory`, and their lines are compared with this page. DFL-798 needs a folder without any reason. Each new folder is also named in `FOLDERS` of `graph_cases.rs`.

### What the rule does not tell

- Which item is reached, and by which program. `unless` stands also where it is not reached.
- An item of LINKAGE that is longer than the one whose address it has reaches the neighbours without any part. The words come only if the sources can leave an item for another reason: not yet.

## Refusals

- Over the end of the storage: at run time, where the part is used, by the messages for a parameter or an address which is too short.
- `SSRANGE"3"` before 3.0, and `SSRANGE"2"` there as `UDI073`.

## Known limits

- Java, a called program which is translated without its callers: a copy as long as the item, so the part stops there (LKP-093).
- `BY CONTENT L(1:N)`: the copy has the size of the item where only the run knows the length, so the part has to end within it. Java refuses such a CALL before the run where the parameter is longer than the item (LKP-098).
- Java, `L(1:N)` as an argument with less behind it than the parameter has: stops at the CALL, not at the use (LKP-100). An item as an argument which is shorter than the parameter is refused before the run (LKP-191).
- Java, an argument of a section whose length depends on an item (`OCCURS DEPENDING ON`): refused (LKP-112, LKP-113).
- Java refuses a CALL with `OMITTED` before the run (LKP-087).
- `EXEC CICS` is not in Java, so `DFHCOMMAREA(1:EIBCALEN)` runs with `run` (LKP-088). A part is no host variable of Pro\*COBOL (LKP-079).
- Arguments of national characters (LKP-024) are refused before this counts.
- Java refuses `ENTRY` with `USING` (LKP-083). A called program with a record of LINKAGE that gets an address runs in Java as in `run`, and names the record when it has no address (LKP-001, LKP-205; [calls.md](calls.md#a-record-of-linkage-which-gets-an-address-in-java)).
