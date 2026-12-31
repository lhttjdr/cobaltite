# Tables, OCCURS DEPENDING ON, SEARCH, SORT and MERGE

## Purpose and limits

Subscripts and indexes, tables of variable length, SET of indexes, SEARCH and SEARCH ALL, and SORT and MERGE of files and tables with their procedures and collating sequences, for Micro Focus. What the statements read and write in the data flow is in [dataflow.md](dataflow.md).

Cases: [cases/tables-sort.tsv](cases/tables-sort.tsv). The programs are in `apps/cobaltite-cli/tests/table_cases.txt`: the case `table-012` there is the row TABLE-012. What is a known defect in one of the ways has `wrong` for it, and the test fails when it is right. The column `check` is `check --for run`, which tells what `run` refuses; `no` is a run which stops before it shows anything (TABLE-136, 232, 234).

## Parts

| File | What it has | Used by |
| --- | --- | --- |
| `crates/cobaltite-ir/src/operands.rs` | Subscripts of a place | run, compiled, Java |
| `crates/cobaltite-ir/src/length.rs` | The length of a group with OCCURS DEPENDING ON for each use; `initialized`: what INITIALIZE changes | run, compiled, Java |
| `crates/cobaltite-rules/rules/*-run.toml` | `initialize-depending`: how many occurrences INITIALIZE sets; for Micro Focus by release (`since`). `occurs-count`: which counts are allowed | run, compiled, Java |
| `crates/cobaltite-ir/src/lower.rs` | The length of a group with OCCURS DEPENDING ON, and the places of what is behind the table | run, compiled, Java |
| `crates/cobaltite-ir/src/searching.rs` | SEARCH and SEARCH ALL as loops of simpler operations | run, compiled |
| `crates/cobaltite-ir/src/sorting.rs` | The keys and phrases of SORT and MERGE, RELEASE, RETURN | run, compiled, Java |
| `crates/cobaltite-runtime/src/sorting.rs` | The order of records (`order`, `in_order`), the records of a SORT which is under way (`Work`) | run, compiled |
| `crates/cobaltite-interp/src/sorting.rs` | The steps of SORT and MERGE | run |
| `crates/cobaltite-semantics/src/table_elements.rs` | Makes `E(I * J)`, which the grammar takes for a function, the element it is | all |
| `crates/cobaltite-semantics/src/sort_places.rs` | Where SORT and MERGE of files cannot be, and a file twice in MERGE | check and all which run |
| `crates/cobaltite-java/src/searching.rs`, `sorting.rs`, `CobolSort.java` | The same in Java | Java |
| `crates/cobaltite-java/src/procedures.rs` | `flow_of`: whether the statements before the first paragraph can go elsewhere, out of any phrase of a statement | Java |

## Data and states

- An index has the occurrence number. SET between tables with elements of other sizes keeps that number.
- The count of OCCURS DEPENDING ON is read when a statement begins. For a group with the count outside it, sender and receiver have the length by the count; with the count inside it, the receiver has the greatest length (HRLHLHPDF40F). A group with an item behind the table always has all occurrences, unless ODOSLIDE is set.
- The records of a SORT are in memory, each with its length. Records with equal keys stay in the order in which they came.

## Steps

1. SORT of files: the records of USING are read, or the INPUT PROCEDURE gives them with RELEASE. They are put in order. GIVING writes them, or the OUTPUT PROCEDURE takes them with RETURN.
2. SORT-RETURN 16, set in a procedure, ends the SORT at the next RELEASE or RETURN; the statement behind SORT follows.
   - An error in a file of USING or GIVING performs its USE procedure, by file or by mode (TABLE-125, 235 to 237, 369 to 371). For Micro Focus the SORT goes on after it (TABLE-372), and 16 in SORT-RETURN ends it at the next RELEASE or RETURN, its own included (TABLE-240, 374; FILES-860 to 867).
   - With RECORD VARYING DEPENDING ON in the SD, RELEASE takes the length of the record from the item, and RETURN sets it (TABLE-148, 363 to 367). USING and GIVING do not use the item (TABLE-146).
3. SORT of a table orders the occurrences up to the count, by the KEY phrase or else by that of OCCURS. A table in others is named without subscripts, and the first index of each around it tells the occurrence (TABLE-099, 391, 392).
4. SEARCH begins at the index. An index above the number of occurrences ends it at once, with AT END. SEARCH ALL does not look at the index.

## Decisions

- **`x0(2)::x1(2)` (MINrWe_o30Xc_kMAiR6GUg) stands wherever a data name may.** The grammar takes it by `identifier`, as in EXIT PROGRAM RETURNING (TABLE-572). The statements which have only `qualifiedDataName` take `qualifiedByColons` before it, which is an `identifier` node: ACCEPT FROM, ADD CORRESPONDING, ALLOCATE RETURNING, DIVIDE, FREE, INSPECT TALLYING, MULTIPLY and READ INTO (TABLE-560 to 571). Not the KEY of READ, DELETE and SORT, which names a key and has no subscripts.
- **The subscript of a sender is evaluated once, that of a receiver just before each store** (HRLHLHPDFA02), so `MOVE E(I) TO I E(I)` uses two values of `I`.
- **A subscript, reference modifier or number of another kind where the page asks for a table name or an integer item is refused before the run**, as SEARCH, SET.

- **A subscript can be an arithmetic expression, whose steps keep their decimals and whose result is cut to an integer** (HRLHLHCLANU045F002; TABLE-013, 014, 186, 385, 386, 389). cobc 3.2 gives the same, but takes no item with decimals (TABLE-387). A negative step is "unpredictable" by the page, and is computed as any other.
- **SORT and MERGE of files are refused in the declaratives and in an INPUT or OUTPUT PROCEDURE, and MERGE with a file twice** (HRLHLHPDFC04, HRLHLHPDFA01; TABLE-233, 241 to 243, 376 to 379, 381, 382). The Language References of IBM and RM/COBOL and X3.23-1985 have the same rules; for GnuCOBOL nothing is refused.
  - Known before the run is what is written in the range of the procedure. What it performs is looked at when that SORT begins: another work file of the same program is in use then (`nested_text`; TABLE-375). A SORT in a program which it calls is not looked at.
  - A procedure which a GO TO or GOBACK left has not come to its end, so the SORT of another file stops the run then too (TABLE-394 to 396), and runs where the GOBACK is after the SORT (TABLE-397).
- **A key of COMP-1 or COMP-2 sorts and merges by its value** (HRLHLHPDFC04, HRLHLHPDFA01: "the records are sorted in numeric order of key values"; TABLE-101, 390, 393). A comparison of such items is the point UAR001, a key is not.
- **A closed file has the mode of SORT afterwards where closed files have a mode** (GnuCOBOL, measured; TABLE-413).
- **A SORT of Micro Focus goes on after the USE procedure for a file which could not be opened or closed** (HRLHLHPDFC04; TABLE-372): 16 in SORT-RETURN is the way to end it. A MERGE does not (UFI043), also with 16 (TABLE-373, FILES-870), which its page has for the output procedure only (HRLHLHPDFA01). [files.md](files.md) has the other errors.
- **For IBM and ISO the run ends after a USE procedure without 16 in SORT-RETURN** (TABLE-451, 453): their manuals have the procedure, and not how the SORT goes on then.
- **OCCURS DEPENDING ON in another one needs ODOSLIDE** (GUID-C0AA0079-7BA3-4751-8DDB-5B2578DA5EB6; TABLE-260, and 403 for one occurrence).

- **Under NOODOSLIDE, the default, every group with the table counts as having the maximum number of occurrences where something follows the table in its record** (TABLE-047, and 339 with a count below the least one): an item behind the group too (TABLE-398, 399), and the next occurrence of a table around it (TABLE-400). An item which only redefines the group is not behind it (TABLE-401). In a record which ends with the table the length follows the count (TABLE-035, 036, 038 to 041, 050 to 052). With ODOSLIDE it always does (TABLE-402).
  - So is the length which `WRITE` gives a record of `RECORD VARYING` without `DEPENDING ON`: all of its room where an item follows the table (FILES-873), up to the count with ODOSLIDE (FILES-874) and where the record ends with the table (FILES-115). HRLHLHPDF40I takes it from the number of occurrences, and HRLHLHPDF40F says which number that is.
  - HRLHLHPDF40F says of NOODOSLIDE that all groups with the table have the maximum, "and therefore the position of the data items following the table is not changed". The sentence is the exception to the syntax rule on items behind the table, and gives their fixed place as its purpose. The general rules on the length of a sender and a receiver have no such exception.
  - Read for every group, these general rules would hold only with ODOSLIDE. Programs of Micro Focus which run with the default rely on them: the class library of Personal COBOL 1.1, and the example of `UNSTRING` of a command line in the user guide of COBOL for UNIX.
  - The places are in [micro-focus.md](../docs/evidence/micro-focus.md#mf-noodoslide-initialize).
- **INITIALIZE of a group with OCCURS DEPENDING ON sets the maximum number of occurrences, and is refused under ODOSLIDE** (HRLHLHPDF90B from 7.0 on; TABLE-043, 054, 224, 226, 228). The rule `run.initialize-depending` has it from the release 7.0 on. With ODOSLIDE an occurrence of the table is refused too, as its description has DEPENDING.
- **From Net Express 4.0 and Server Express 4.0 SP1 to 6.0 the occurrences up to the count are set, and with ODOSLIDE it is refused as URR059** (TABLE-225, 227, 253). A syntax rule of HRLHLHPDF90B forbids DEPENDING at or below the item; a general rule of the same page has the number of occurrences, and is followed. With ODOSLIDE the changes of 7.0 say that the results were unexpected, without telling them.
- **Before these releases it is refused** (TABLE-252): lrpdf9 forbids DEPENDING and tells no number.
- **IBM has no INITIALIZE of a group with such a table, and X3.23-1985 none of an item with DEPENDING.** For IBM an occurrence of the table is allowed. The pages are in [the search](../docs/evidence/README.md#ibm-initialize-depending); the tests are `initialize_of_a_variable_group_as_the_guide_tells_hrlhlhpdf90b_lrpdf9` and the interpreter's.
- **OCCURS UNBOUNDED is laid out with the most occurrences which fit into 999,999,998 bytes** (`Occurs::unbounded` and `MOST_UNBOUNDED` in `cobaltite-semantics`; TABLE-190, 191, 454 to 515). Places and lengths are counted back from there by `Cut`, as for each table with DEPENDING ON, and the run compares them with the storage of the argument or the address. Nothing is allocated by that length: whoever would, asks `is_unbounded_group` or `greatest_length` first.
  - The group is only for the LINKAGE SECTION. The pages forbid it BY CONTENT, after RETURNING, in ALLOCATE and JSON PARSE, and as an argument of functions but LENGTH (HRLHLHPDF40F, GUID-EE81BF4C, GUID-B0078DBA; Enterprise COBOL 6.5 Language Reference, pp. 209, 321, 330, 394). BYTE-LENGTH takes it for IBM (p. 547).
  - `cobaltite-ir/src/length.rs` is the one place which decides the length of such a group: each statement says with `Length` what the item is for (sent, received, returned, passed), and gets the place with that length. In Java `length_now` of `cobaltite-java/src/texts.rs` writes how long such a place is.
  - A receiver with its count inside it has the actual length for IBM (p. 210). HRLHLHPDF40F gives it the maximum length, which there is not, so for Micro Focus it is the point URR069: refused by default, and with `unguaranteed` the actual length (`types.unbounded-receiver`; TABLE-460, 484, 505). So has the area which EXEC CICS or EXEC DLI fills (`unbounded_received`; TABLE-509, 510). cobc 3.2 writes as far as the sender goes, over what is behind the storage, and is not followed (TABLE-491).
  - Under NOODOSLIDE what follows the table has no place, as that is counted with the maximum number (TABLE-478, 479).
  - SSRANGE changes nothing: "subscripted or indexed references to tables subordinate to an unbounded group are not checked" (HRCDRHCDIR6Q). What is beyond the storage ends the run all the same.
  - Not yet: such a table in another one, INITIALIZE and XML PARSE of the group (TABLE-476, 480, 481).
  - Java has such a record as a `Cobol.Area` without storage of its own, which is that of the argument (`shareUnbounded`; the parameter counts as one whose address is used, in `sharing.rs`) or of the pointer. `Cobol.reachUnbounded` compares each place with the end of it, before the statement or where a condition is evaluated, so that AND leaves out what the interpreter leaves out. A place to which control need not get is found by `Cobol.Area` where it is used, without its name. Refused there: two such tables in a record, SORT of the table, methods and INVOKE (TABLE-511).
  - Java reads and changes only the bytes in use of such a group, and of each group with DEPENDING ON at an address (`area_in_use`; TABLE-503, 508), and an area ends where the piece of storage does which the parameter got (`Area.characters`; TABLE-512). A record at an address is passed with the piece which that address is in (`piece_code`; TABLE-506, 507). The piece of an EXTERNAL record is the whole record, with all occurrences and whatever view the program has (`Addresses.give`, `piece_of`), so that other parameters and addresses end where they do with the interpreter (TABLE-513 to 515).
  - Whoever asks `Occurs::max` gets nothing for UNBOUNDED: `most_occurrences` tells those of the layout, as for the index of 2 bytes of OLDINDEX (TABLE-493, 494).
- **What a table has above a lowered count is not promised** (HRLHLHPDF40F). Cobaltite leaves it as it was. The rows which show it set the bytes after the count was lowered, or show only the occurrences up to it.
- **A count outside the two numbers of OCCURS stops the run where the length of the group or the whole table is needed**, and the message has the two numbers (TABLE-045, 266 to 328). HRLHLHPDF40F only says which counts are allowed, the same in every edition, so nothing depends on the release.
  - The rule `run.occurs-count` has the least count. Micro Focus also takes 0 for `1 TO`, as the example of JSON PARSE sets it; IBM, X3.23-1985 and RM/COBOL take the first number of OCCURS; GnuCOBOL is measured and does not look at it.
  - A count from 0 to below the least one is the point URR060 for Micro Focus, IBM and X3.23-1985, whose pages do not say that the run ends: refused by default, and used as it is with `unguaranteed` (TABLE-312 to 324). For RM/COBOL, which names the error 102, it is none (`in-range-or-ends`, TABLE-328). A count below 0 or above the second number ends the run at every level (TABLE-325, 326), as does `ALL` with no occurrence (TABLE-327).
  - The point is decided where the count is checked, while the program runs: `below_first_count` in `cobaltite-runtime/src/number.rs`, and in Java `Cobol.within` with the constant `POINT_OF_COUNT_BELOW_FIRST` of the program. `Cut.is_point` and `Table.is_point` say whether it is one.
  - What needs only the storage and not the length has no check: CALL BY REFERENCE, for IBM only with nothing behind the group, and ADDRESS OF (`Length::Passed` and `Length::Start` in `cobaltite-ir/src/length.rs`; TABLE-329 to 337, 350 to 352). Storage which another program gives can be shorter than all occurrences, so there the group counts with none (TABLE-335).
  - A receiver with its count inside it has the greatest length, whatever the count was: `Length::Received` serves MOVE, the INTO phrases, and the record of WRITE, REWRITE and RELEASE with FROM, which is a MOVE to the record (TABLE-340 to 349, 353 to 355, 359 to 361). GnuCOBOL with the standards ibm and mvs or with ODOSLIDE uses the number of before there too (TABLE-356 to 358, 362).
  - Micro Focus has no exception for a group which an item of the record follows: with ODOSLIDE too the receiver has the greatest length (HRLHLHPDF40F, HRCDRHCDIR18). Only IBM uses the length of now there (Enterprise COBOL 6.4 Language Reference, p. 206). What was behind the group is overwritten then, unless the new count is the greatest (TABLE-582 to 584, 623, 629). That the sentence of IBM is for MOVE too, and not only for CALL BY REFERENCE, is our reading (TABLE-648).
  - A group which MOVE CORRESPONDING fills, or SET of a condition-name to TRUE or FALSE, is a receiver as any other (TABLE-580, 581, 649, 650). cobc 3.2 does the same with both, by the standard as for the written MOVE (TABLE-592, 651, 652).
  - In a group with two tables, the number of one in the group and that of the other elsewhere, a receiver has all occurrences of the first and those by the number of the other (`filled` in `length.rs`; TABLE-628, 631, 632). The pages speak of a group with one table, so this is our reading.
  - The item of INSPECT counts as a sending one for its length, also with REPLACING and CONVERTING (Kp29mOgq4tk4dBri1FfUww; TABLE-598). RETURNING and GIVING take the greatest length, also with an item behind the table (HRLHLHPDF620S007; TABLE-585).
  - EXEC CICS without a length takes that of `LENGTH OF`, by the count (TABLE-594 to 596). EXEC DLI LOG and KEYS do too, and KEYFEEDBACK with the number outside the group; with the number in it that has the greatest length, but for IBM the length by the number of before if an item of the record follows the group (TABLE-586 to 589, 630, 638, 639). A longer key is cut to KEYFEEDBACK (SC18-7811-02, p. 38); KEYS shorter than the key is the point UDL004 (TABLE-640). `area_length` of `Executes` gives it.
  - For the count, BOUND, BOUNDOPT, SSRANGE and ODOSLIDE change nothing (TABLE-297 to 301): their pages tell only of subscripts, reference modification and what is behind the table.
  - `Operation::CheckOccurrences` has the check where the length does not: INITIALIZE of all occurrences, SEARCH and SEARCH ALL. SEARCH has none where the least count is not looked at, as cobc then finds what is in the table.
  - One occurrence is not checked against the count (TABLE-291, and 338 for IBM, whose p. 206 wants the count within the range there too: a known limit in the guide), and a receiver with its count inside it has the greatest length (TABLE-292).
  - JSON and XML statements check the length of their group in the same way. A table in it which is not at the end they check only against the greatest number (`cobaltite-description/src/markup.rs`).

- **A subscript of Micro Focus outside its own range is no error by itself** (HRCDRHCDIR1H, HRCDRHCDIR1I; TABLE-009, 055, 229, 414 to 427). `Subscript.within` in the IR has the bytes which the place may have then, and `statements::reached` in the runtime decides for run and compiled programs alike.
  - BOUND: the bytes of the outermost table, "only the composite subscript is checked". It matters only for a table in another one. In Java it holds for a record which is an area of bytes (`find_leaving` in `areas.rs`, `Area.reachInTable`; TABLE-009, 414 to 416, 538, 539, 546, 548, 549, 556). A table which is an array stays one: as an area, nearly every table of tables would be bytes in Java, as BOUND is the default. The run stops there (TABLE-449, 547).
  - NOBOUND and NOBOUNDOPT: the bytes of the record, or for a parameter or a record at an address all of the storage, whose end is checked anyway. What is outside of that no page tells: the run stops. Java has such a record as an area of bytes and looks at all subscripts of a place together (`reaches_record` in `crates/cobaltite-java/src/places.rs`, `Area.reach` in `Cobol.java`; TABLE-055, 421 to 425, 540 to 545, 552 to 554). Beside ALL it stops, not yet (TABLE-555). The subscripts of the item of RETURNING are held before the CALL or INVOKE (`held_subscripts` in run and compiled programs, `held_returning` in Java), and where they lead to is looked at there too, so that nothing is executed if the run stops (TABLE-551, 557, 559, 573, 574; under BOUND TABLE-558).
  - NOBOUND and BOUNDOPT, the default: `last_digits` takes the last digits of an item of USAGE DISPLAY without decimals, unsigned or with its sign in the last digit; the pages of 2.1 to 4.0 name USAGE DISPLAY, the later ones only the example. What is outside the table then stops the run, as "NOBOUNDOPT must be specified". Java computes the same digits (`whole_of_last_digits`, MDR-342).
  - CHECK and SSRANGE set BOUND, NOCHECK sets NOBOUND (HRCDRHCDIR8E, HRCDRHCDIR6Q), and so do the values of DIALECT for the mainframe, as ENTCOBOL (TABLE-441, 442). The last one written counts, at every release, as what is set immediately can be reset by a later directive (HRCDRHCDIR0X, HRCDRHCDIR6Q): SSRANGE after NOBOUND checks (MDR-132, 661), NOBOUND after SSRANGE does not (MDR-660, 662).
  - A literal is checked before the run, whatever the directives say (TABLE-439, 440): NOBOUND makes the rules of subscripts "not applicable at run time" (HRLHLHCLANU045F002).
  - With NOBOUND and NOBOUNDOPT the graph marks the statement `subscript`, and check and lint do not judge the items of that record (`leaves_its_table`). A subscript in a table of tables under BOUND is taken to be in its own range there.
  - Each subscript is checked by itself where the occurrences have no fixed length (`slides`) and for bit data items.
  - JSON and XML statements take the subscripts of their group as numbers from 0. One outside its own range keeps its sign (`outside`, `cbl_given_occurrence`), so that the place is judged as in every other statement (TABLE-618 to 622).
- **INITIALIZE with VALUE, REPLACING and DEFAULT takes the first one which is for the item** (HRLHLHPDF90B; TABLE-263 to 265, 428 to 436): its VALUE clause if the phrase names its category, then REPLACING, then ZERO or SPACE with DEFAULT or without the other two. FILLER adds the elementary items without a name.
- **SEQUENCE with an alphabet which IS EBCDIC** sorts by the EBCDIC codes of code page 37 (HRLHLHPDF205, HRLHLHACHA01; TABLE-104, 438).
- **DATA RECORD may name its record qualified by the file, LABEL RECORD not** (TABLE-196, 197).

## Refusals

- Before the run: INITIALIZE of an item with OCCURS DEPENDING ON where the version or dialect forbids it (`run.initialize-depending`) and under ODOSLIDE, a subscript at the table of SEARCH, a comparison of COMP-1 or COMP-2 (UAR001), the directive BS2000, arrays of managed COBOL (`OCCURS ANY`, more than one length; TABLE-217 to 221), a subscript computed in floating point or with an exponent which is no literal (TABLE-383, 384), or an expression as a subscript for IBM and RM (TABLE-388), RECORD VARYING DEPENDING ON in an SD for GnuCOBOL (TABLE-368).
- While it runs: a subscript outside the table, an open file after USING, a record of MERGE which is out of order, RELEASE with a length which the records cannot have (TABLE-365, 366), a count outside the limits of OCCURS.

## Known limits

INITIALIZE with VALUE, DEFAULT or FILLER is refused for a group with pointers, object references or bit data items (TABLE-437) and for the dialects other than Micro Focus: not yet.

An alphabet which IS EBCDIC is refused outside SORT and MERGE, where HIGH-VALUE and LOW-VALUE would depend on it: not yet.

Java ends the run at a subscript which leaves its own range, but not the outermost table, where the table is a Java array (TABLE-449, 547), and beside ALL (TABLE-555): not yet.

INITIALIZE of an item behind a table of variable length is refused under ODOSLIDE for every version, although no page of 7.0 and later forbids it: not yet.

Rows with the state `defect` are known wrong results, valid code which is refused, or code which a page forbids and which is executed.
