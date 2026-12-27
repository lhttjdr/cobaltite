---
id: T0846
title: A statement stops for bytes which are not known only if one of its own items holds them (EXEC CICS, DLI, INVOKE, screens, MCS, XML, JSON)
state: merged
priority: high
owner: procobol-engineer
size: M
estimate_h: 0.8
actual_min: 33
progress: 100
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0686-given-tables
branch: t0752-java-block-tables
depends: []
claims: [interp/unknown.rs, ir/unknown.rs]
commits: [b6b7f1cdd]
---

## Brief

While any byte is marked as not known, the interpreter refuses every EXEC CICS, EXEC DLI, INVOKE, screen DISPLAY/ACCEPT, MCS, XML and JSON (crates/cobaltite-interp/src/unknown.rs:133, crates/cobaltite-ir/src/unknown.rs:115). So a Pro*COBOL program which names the SQLCA stops at its first screen or CICS statement after a successful CONNECT (SQLERRD(5) is marked), without looking at the field: valid code refused.
Wanted: such a statement stops only if an item which it reads holds marked bytes; what it writes clears the marks of those bytes. INVOKE carries the marks to the method as CALL does, or stops for its own arguments; run and Java the same. Where the items of a statement are not known (a screen through a copy, a whole COMMAREA), those which it can reach by its own operands count.
Tests, in run and Java: CONNECT, then a screen; CONNECT, then EXEC CICS SEND/RETURN; the copy `MOVE SQLCA TO SAVED`, then a screen; the same statements with the SQLCA itself as operand (COMMAREA(SQLCA)) stop. Found in the second review of T0841.

## Time

- 2026-12-27 15:43 → 15:58 procobol-engineer (shared with the rest of T0841)
- 2026-12-27 16:04 → 16:07 procobol-engineer
- 2026-12-27 16:11 → 17:12 procobol-engineer (box, shared T0824 T0840 T0841 T0846)

## Log

- 2026-12-27 15:42 pm: created from the second review of T0841.
- 2026-12-27 15:58 procobol-engineer: code, tests and docs written, not compiled or run. Together with T0841 in `patches/T0841.patch`, as its Java tests need the marks of T0841. Blocked, needs EC2.
- 2026-12-27 17:12 Committed with T0841 (b6b7f1cdd). Fixed on the box: Java did not see the unknown bytes of a binary number (JSON GENERATE with DEPENDING ON).

- 2026-12-27 17:37 pm: merged with batch 288, main 279f4e789.

## Result

Code first, not compiled or run, needs EC2: `patches/T0841.patch` (order from 0104b7374: T0824-3, T0841, T0840-3; the three together are the worktree).

- A screen, EXEC CICS, EXEC DLI, INVOKE, MCS, JSON, XML, the environment and the command line stop only where an item which they read holds marked bytes; what they write is known then. `ir::unknown::places` and `end_places` give what finds the storage; the storage is checked where it is read (interp cics.rs, dli.rs, screens.rs, markup.rs, communication.rs, outside.rs, objects.rs).
- LINK, XCTL and START of a program in the run: the COMMAREA carries the marks. INVOKE: its object, the name of the method and its arguments have to be known, in run and Java. JSON and XML the same in both. Java does not translate screens, CICS, DL/I and MCS.
- New stops, which main does not have:
  - ACCEPT ... FROM ENVIRONMENT with ON EXCEPTION (MF): a statement for the environment, messages, XML or JSON there which reads the item left undefined is refused, as others were already.
  - EXEC CICS: the CWA, or a LOAD with HOLD, with marked bytes when a next task is pending.
  - EXEC DLI XRST: the ID area is checked before it is read.
- Tests: screens_, exec_cics_, exec_dli_, xml_parse_and_sort_after_sqlerrd5_not_known_8_3_3_4_usq076 (interp sql.rs), json_and_xml_ and invoke_after_... (sql/cases.rs, also Java), send_with_a_parameter_which_is_not_known (communication.rs), one line in outside.rs; java sql.rs json_of_parameters_which_are_not_known changed to the new rule.
- Docs: input/sql.md, input/README.md "Parameters", three languages.
- To run: check --workspace --tests; cobaltite-ir; cobaltite-runtime; cobaltite-interp (all); cobaltite-description lib; cobaltite-native; cobaltite-java (all); cli --test input; and the list of T0841.
- Unsure until it runs: the exact output of the CICS, DL/I and screen tests (descriptions written by reading), and Java INVOKE in a first program with parameters.

### Review of T0846 (2026-12-27 16:03): RETURNED, small

By reading only, on 0104b7374 with T0824-3 and T0841; nothing was built or run.

1. **An old value is read in silence, confirmed by reading (new against main, which stopped there):**
   - EXEC DLI ISRT and REPL of a segment of variable length: `dli_from` (description dli/exec/command.rs, near 420) takes the length from the first two bytes of FROM (`segment_data`, dli/exec.rs:635) before `sent` checks them, and then checks only as many bytes as that length says. A parameter which is not known is filled with zeros (interp described.rs, `resize(.., 0)`): the length is 0, no byte is checked, and an empty segment is written. With another old value the message can be "FROM is shorter than the segment". Wanted: check the two bytes first. Test it.
   - `shallow_copy` (interp objects.rs:1316), "copy" of an object written in COBOL: `extend_from_within` copies the data of the object without their marks. Case: a method executes EXEC SQL and moves the SQLCA to its OBJECT-STORAGE; after "copy" the new object gives the old SQLERRD(5). `end_places` does not see the data of the object. Wanted: `taken` and `put`, as in `restarts_level`. Java refuses the copy of an object with a group.
2. **Stops which no test reaches** (rule: a test at each place): the ID area of XRST (command.rs:130; no test in the repo has XRST), what LOAD ... HOLD loaded (only the CWA is tested), COMMAREA of LINK to a program which the description gives (interp cics.rs:372), and the fields of SEND MAP by `map_fields` (cics/terminal.rs:48).
3. **The guide does not name the new stops.** sql.md and input/README.md say that only an item which a statement reads counts. The CWA, or a LOAD with HOLD, stops at the end of a task when a START is pending, also after GOBACK and also if the next task never looks at it. Say so in en, zh and ja, with the message, or carry the marks to the next task as LINK does. Also there: LINK and XCTL carry the marks of the COMMAREA, and INVOKE stops for an argument which the method would only fill.
4. Small: CRT STATUS of Micro Focus is read whole before it is written (description screens.rs, `self.bytes(status)`), so an ACCEPT ended by Enter stops at the end for an item it fills completely. The comment of `end_sent` (ir undefined.rs) still says that the areas of XRST are received. LINK with a LENGTH shorter than the item checks the whole item for a described program.

The three new stops against main:
- ACCEPT ... FROM ENVIRONMENT: right, the statement reads an item which HRLHLHPDF801 leaves undefined; tested.
- XRST ID area: right, the bytes are read; test missing (point 2).
- CWA and held LOAD: honest, as the copy for the next task has no marks, but it stops programs which do not read the field; acceptable with the guide (point 3).

In order, by reading:
- EXEC CICS: each read of an area goes through `sent` or `sent_bytes` (FROM, COMMAREA, RIDFLD, SYMBOLLIST, URL and so on), names and numbers through `command_uses`; LINK, XCTL and HANDLE ABEND PROGRAM keep the marks.
- Screens: every item, LINE, COLUMN, colour and TIMEOUT goes through a checked function. MCS, JSON and XML too, Java the same for JSON, XML and INVOKE.
- Marks are cleared only for the bytes written (`put_first`, READ INTO, RECEIVE); JSON PARSE clears an item only when it is put.
- `expect` for the files of a statement: GLOBAL files are in `program.files`, so it holds.
- No literal of `Ending`, `SqlArea` or `AreasUse` misses a field; the new trait functions have defaults, which native uses; nothing else uses `Unknown::first`, `anyUnknown` or `needsKnown`.
- The three languages say the same. The outputs which the new tests expect are not checked, only read.

### After the review (2026-12-27 16:07, procobol-engineer)

Points 1 to 4 written, not compiled or run, needs EC2; `patches/T0841.patch` saved again.

1. `dli_from` checks the two length bytes of a segment of variable length before it reads them; `shallow_copy` carries the marks (`taken`, `put`).
2. Tests in interp sql.rs: ISRT, REPL and XRST in exec_dli_after_...; LOAD with HOLD (also without HOLD, and without a next task), LINK to a described program and SEND MAP in exec_cics_after_...; new copy_of_an_object_after_sqlerrd5_not_known_8_3_3_4_usq076.
3. sql.md and input/README.md, three languages: marks with LINK and XCTL, INVOKE for an argument which is only filled, the CWA and LOAD with HOLD at the end of a task, with the messages and what to do.
4. CRT STATUS of Micro Focus is written without being read (`put_first` for a function key, whose last byte stays), tested for Enter; comment of `end_sent`; LINK to a described program checks as many bytes as LENGTH passes.

To run: as above; first interp --test sql, screens, dli, cics, objects, and description lib.
