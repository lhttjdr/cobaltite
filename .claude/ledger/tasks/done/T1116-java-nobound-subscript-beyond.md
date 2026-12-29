---
id: T1116
title: Java: with NOBOUND NOBOUNDOPT a subscript beyond the table stops, run reaches the rest of the record
short: Java：NOBOUND 时下标越界处理与 run 不同
state: merged
priority: high
size: S
estimate_h: 1.5
owner: java-engineer
worktree: /home/demo/Workspaces/koopa-rs-join-java-294
branch: join-java-294
depends: [T0994]
claims: []
progress: 100
batch: 295
commits: [a96bbfacc, 4bcf58e94, cd27a71b9, 12c428305]
---

## Brief

Found by three_ways of batch 294 (graph_cases.rs::subscripts_outside_their_table#f5b9ca17, a line in differences.tsv). Java must do what run does, with rows.

## Cases

`design/cases/tables-sort.tsv` with `apps/cobaltite-cli/tests/table_cases.txt`, three ways: TABLE-055, 421, 423, 424, 425 (were `java wrong`); new TABLE-540 to 545 (an item of another group, two dimensions, an occurrence which is a group, before the table, an argument of CALL also BY CONTENT, a subscript of more digits than an int). The guide's program in `file_cases.rs`; the program of the brief with `COBALTITE_THREE_WAYS=subscripts_outside_their_table`.

## Log

- 2026-12-29 12:50 java-engineer: compiled and right at the first run in table_cases and graph_cases; three failures elsewhere were wrong expectations of T0994's rows.
- 2026-12-29 13:20 java-engineer: committed a96bbfacc on dc3210928 (T0994), main ee25a9b97.
- 2026-12-29 13:54 java-engineer: RETURNING reaches the item behind its table in run, compiled and Java, looked at before the CALL. Compiled was strict too where the program called has no RETURNING in its header, or with a part. Uncommitted on 4bcf58e94, not compiled: no machine. Rows TABLE-551 (ok), 557, 558, 559, 573, 574; TABLE-449, 547, 555 compare the message (`--- java stops`).
- 2026-12-29 14:12 java-engineer: 12c428305 on cd27a71b9 (merge of 61de52956). table_cases: 490 rows run once, only TABLE-550 red for its missing `--- not yet` line, then it and the 9 changed rows green; guide test; cobaltite-java 7 binaries, interp and compile green; precheck against 61de52956 ok. Two findings on JSON/XML in found.md, to decide.

## Time

- 2026-12-29 12:10 → 13:29 java-engineer (with T0994 and T0789)
- 2026-12-29 13:30 → 13:46 java-engineer (part 2: BOUND, tables in tables)

- 2026-12-29 13:38 java-engineer: part 2 and the points of the review, 31 rows and mdr-450 green.
- 2026-12-29 13:47 → 13:52 java-engineer (RETURNING, code and rows)
- 2026-12-29 13:55 → 14:12 java-engineer (merge, runs, precheck; with T1109)

## Result

### Part 2 (BOUND) and the review

4bcf58e94 on main 6a66b0e92 (merged in as e0fe14155). precheck: ok, all six steps. Of table_cases only 31 rows ran, as told.

- A record which is bytes in Java (`Cobol.Area`): the place alone is looked at, within the outermost table (`Area.reachInTable`, `find_leaving`). TABLE-009, 414 to 416, 538, 539 right; new 546, 548, 549, 556; 550 (Java refuses the CALL).
- Left, marked `java wrong` and in the guide: a table which is a Java array (TABLE-449, 547). As an area nearly every table of tables of Micro Focus would be bytes in Java, since BOUND is the default. Decision of the PM: accept that, or keep the arrays.
- Review 1: RETURNING strict as run (TABLE-551). 2: a record which is a table itself and an elementary parameter are done (552, 553); a subscript beside ALL is not (555, guide). 3: SET ADDRESS OF within and beyond (554, 556).
- Found: with NOBOUND and NOBOUNDOPT a compiled program reaches the item of RETURNING, as the page says, and run ends (`held_subscripts`, cobaltite-interp). TABLE-551 marks run and Java as defects.

### Part 1

a96bbfacc. A record with a subscript under NOBOUND and NOBOUNDOPT is a `Cobol.Area`; `Area.reach` looks at all subscripts of a place together, and a parameter with such a table is the storage of its argument. The line of f5b9ca17 is gone from differences.tsv.

- Tests: table_cases 1 (all cases), call_cases 2, graph_cases 8, file_cases 1 (the guide), design_cases 4, manual_pages 3, files_and_calls 30, gnucobol 40, three_ways 11 (1 ignored) with the 3 programs of the brief; check without warnings.
- Not run, as told: golden, whole three_ways, whole crates.
- precheck of a96bbfacc against ee25a9b97: ok, all six steps (it ran its default part of three_ways too).
- Affected: a Micro Focus program with NOBOUND and NOBOUNDOPT whose Java ended at a subscript beyond its table goes on now, and a receiver there changes what is behind: docs/using/table-bounds.md, "In translated Java", with its tested example.

## Notes for others

## Review 1 (RETURN)

Verdicts: **T1116 (a96bbfacc) RETURN**, 3 points. **T0994 (dc3210928) PASS**. **T0789 (5da091bc8) PASS**.
By reading: no new code was compiled or run. I ran only small trials with main's old binary. "By reading" marks have C lowered by 2, as `priority.md` says. Marks are C/M/R/G/U.

T1116: RETURN
The worktree has uncommitted work on top (TABLE-546 to 550). Everything below is about the commit.

1. **Java goes on and changes data where run ends (new with this commit).** `crates/cobaltite-java/src/calls.rs`, `give_returning`: `held_place(.., true)`.
   - Program: NOBOUND NOBOUNDOPT, `01 g. 03 e pic x occurs 3. 03 z pic x(3)`, `i` = 5, `CALL "S" RETURNING e(i)`, where S has `PROCEDURE DIVISION RETURNING l`.
   - Run looks at each subscript strictly: `held_subscripts`, `cobaltite-interp/src/lib.rs:2303`, calls `statements::occurrence`. The old binary ends with "a subscript of E is 5, and has to be from 1 to 3"; that function is not in this commit.
   - Java now passes `at` = 5 on and writes into `z` without a word. The two other RETURNING places in `calls.rs` pass `false`.
   - Fix: `false` here too, with a case in the three ways. By HRCDRHCDIR1I run and compiled should rather reach the item as well; that is a task of its own.
   - Marks: 8/1/6/0/6.
2. **The guide says something false: "`java` does the same with NOBOUND and NOBOUNDOPT"** (`docs/using/table-bounds.md:11` and the paragraph under "In translated Java"; zh and ja too).
   - `find_reaching` (`areas.rs:423`) leaves out every record which has OCCURS itself or is elementary. Its comment, "a record which is a table itself has nothing behind it", is wrong for a table inside it and for a parameter.
   - `01 r occurs 2. 05 c pic x occurs 3`, `c(1 5)`: by `numbered` in `lower.rs`, run gives `c(2 2)`; Java ends the run.
   - `LINKAGE 01 e pic x occurs 1`, `e(i)`: run reads the storage which is passed; Java ends the run.
   - A fixed subscript beside `ALL` in a function (`every_path`) is strict in Java too, while the IR keeps its reach.
   - Fix: do them, or name them in the guide as "not yet", with cases marked as defects of Java.
   - Marks: 2/2/6/1/6.
3. **A refusal without a test at its place:** `Area.checkPassed` (`Cobol.java`), the branch for a record with an address ("there are only n bytes from the address of its record on").
   - No case has NOBOUND NOBOUNDOPT with SET ADDRESS OF, neither within the storage nor beyond it.
   - Marks: 2/2/6/0/6.

What you asked:
- **Receiver behind the table:** right by reading. The record is one area, items behind the table are read from its bytes, and an unused longer description is included (TABLE-421, 540, 542).
- **OCCURS DEPENDING ON:** as run. The limit is the maximum and the end is that of the record. A program with ODOSLIDE whose items move is refused before the run. There is no NOBOUND case with it.
- **LINKAGE:** a group is right, also BY CONTENT and passed on: the end is that of the argument, as in run. The exception is point 2.
- **Other dialects:** unchanged. The reach exists only with composite subscripts, which is Micro Focus.
- **Literals outside the table:** still refused before the run.

Notes:
- No case for FD, EXTERNAL, GLOBAL from a nested program, or LOCAL-STORAGE.
- A parameter which is reached and also has its address used, given a literal or a copy, gets only its described size (`give`). Java then ends the run with a wrong byte count in the message. Marks: 2/1/2/0/6.

T0994: PASS
- **Numbers over 2147483647:** `occurrence`, `position` and `reachingOccurrence` look at the whole number before it becomes an `int`. With an offset (`i + n`) no wrapped value can be a valid subscript.
- **Reference modification:** `checkPart` and `checkPartOrNone` no longer overflow for start plus length.
- **Counts for ALL, JSON and XML:** they go through `long` or `BigDecimal` and end the run.
- **Tests:** TABLE-530 to 537, STF-310 and STF-311 are at these places.
- **The four corrections of the last round** are in the commit.

T0789: PASS
- **classCondition:** as on main. IBM:6.4 with a class named B-AND, B-OR, B-XOR or B-EXOR has its test. With the new grammar in the old binary, data items `B-NOT` and `B-AND` in EVALUATE and IF give the same answer as before for IBM, ISO 1985, Fujitsu, Hitachi, RM and GC.
- **Names before level 12:** `IF B-AND = 1`, `EVALUATE B-AND` and `WHEN B-NOT` are tested.
- **Counts:** UDT is 66 rows, 60 unknown, in all three languages and in the inventory.
- **`has_not`:** stops at functions, with a test.
- **Web search:** recorded, with what could not be read.
- **Packed bytes:** `Machine::characters` gives the 0 and 1 of a bit item for every function argument. No other caller can get a bit item, because `bits_place` is the only way to one. The character set is right too. Tested with items of 1, 4 and 8 positions.

Note, on main already and not from this task: Fujitsu, Hitachi, RM and GC do not parse `WHEN B-NOT` where B-NOT is a data item (old binary, "Incomplete parse"). Whether the word is reserved there I did not look up. Marks if it is not: 6/1/2/0/4.

Proposed line for `cases.md`: "A strict check becomes a reaching one: go through every caller of the helper and compare it with the same place in run (RETURNING, ALL, records which are tables themselves)."

## Review 2 (PASS)

**T1116, 4bcf58e94: PASS.** By reading only, nothing built or run; no point holds it up.

- **Point 1, RETURNING: answered.** `calls.rs`, `give_returning`, passes `false`, so Java ends the run as run does. TABLE-551 fails if Java writes behind the table again.
- **Point 2, forms left out: answered.** A record which is a table itself and an elementary parameter are done (TABLE-552, 553). A subscript beside `ALL` still stops and is told in the guide (TABLE-555).
- **Point 3, SET ADDRESS OF: answered.** TABLE-554 (NOBOUND) and 556 (BOUND) go on within the storage and stop behind it, with the message compared.
- **`Area.reachInTable`: same rule as `statements::reached`.** The place must lie in the outermost table and the first subscript out of range is named. The end of an argument or address is checked too. Paths that do not use it now check each subscript themselves (`places.rs`, `path` and `every_path`), so no index goes unchecked.
- **Guide, arrays: true in en, zh and ja.** It says that a Java array still ends the run, how to see which form a record has, and what to write instead. TABLE-449 and 547 are the cases.
- **Guide, NOBOUND: the example is tested** in the three ways with both directives and with `NOBOUND` alone (`file_cases.rs`, `subscripts_outside_as_the_guide_tells_hrcdrhcdir1i`). If you mean `RETURNING` and `ALL`: the guide has only a sentence for each (`table-bounds.md`, list under "Who is affected"), no program; the tests are TABLE-551 and 555. I accept that, as Java stopped there before too.

Notes (marks C/M/R/G/U):
- `java wrong` in 449, 547 and 555 only says that the result is not right. The test would not notice if Java went on with a wrong value instead of stopping. Compare the message there: 2/2/6/1/6.
- `reachInTable` gets new arrays at each access to a table of tables in a byte record, and BOUND is the default. Not measured; look at it only if a loop is slow: 0/0/6/0/2.

## Review 3 (PASS)

By reading; I compiled and ran none of the new Cobaltite code.

**1. 12c428305 (T1116 part 3): PASS.**
- **Writes beyond the record:** none found. In all three, the place is checked before the CALL or INVOKE against the end of the record, the outermost table or the passed storage, and the held subscript is used afterwards. Compiled code does not repeat the check against the record or table after the call (`place_held`, `None`). That is safe: nothing the program called can change makes the place longer. Storage which is passed or addressed is still checked after the call.
- **Other dialects:** IBM and the others do not change. `holds_returning_subscripts` is only for the `SystemArea` rule, and `Subscript::within` only for `composite-subscripts`; both are Micro Focus. TABLE-551, 557 to 559, 573 and 574 cover CALL, INVOKE, subscript 0, a part and a parameter.

**2. 9594519c2 (T1109), CTL-283 to 285 and the guide row: PASS.** The expectations follow from HRLHLHPDF907 (ED 2.1 en) and Enterprise COBOL 6.4 LR p. 345: "an unnamed empty paragraph" after the last one. I measured all three with cobc 3.2, `-std=default` and `ibm`: `ab/abt`, `ab/bt`, `a/at`, as in the rows.
- Note, guide row (`docs/using/control-flow.md`, en, zh, ja): it names only a `PERFORM` of the last paragraph. A `PERFORM A THRU B` which ends there is the same case (CTL-283); add "or a `PERFORM THRU` which ends with it". C2 M1 R1 G0 U1.

**My mistake:** a failed `cd` put a trial file `a.cbl` into `koopa-rs-join-java-294`; I deleted it, and git status had shown nothing else. The same command ran `rm -rf ../o`, which there means `/home/demo/Workspaces/o`. It does not exist now, and I did not check whether it did before. Tell me if somebody had a folder of that name.
- 2026-12-29 15:58 pm: merged with batch 295 (c4fe90c5e), full test and rerun of what was red are green, pushed.
