# T1203 code, review round 3 (post-run, 794f0fb42): RETURN

Read: 794f0fb42 against 118f80ca7, all changed branches, 49 rows, guide en/zh/ja, selfcheck lines, tests.log and precheck.log. No code was executed by me; the branch's own logs and precheck were read.

## Return

1. `claim`, untrue sentence (design/calls.md:306): "Without a check of the item of the `CALL` before it, Java runs S first where that item has no address (CALLS-1537), also for a separate program: not yet." On this tree Java stops before S for CALLS-1537 in contained and separate programs (T1215 f92c9ee73 in main; `check_returned_is_there` in crates/cobaltite-java/src/pointers.rs, called at calls.rs:2192; row CALLS-1537 java `yes`, `ok`; contained_cases calls-1537 java yes passes). The page and the row contradict each other. Rewrite the bullet as what holds now (Java checks the item before the program runs; T1215).
2. `claim`, untrue sentence in the guide en/zh/ja (docs/using/other-results.md:1357, zh:1359, ja:1359): "A parameter has to be described in the `LINKAGE SECTION` of the program whose header names it." False for Micro Focus, where a header parameter may be a level 01 or 77 of the WORKING-STORAGE or FILE SECTION (copied parameter, HRLHLHDPF602; compatibility README bullet, and a program with `01 P PIC 9(3)` in S's WORKING-STORAGE runs and shows `001`). Say "described in the program whose header names it (for Micro Focus also a level 01 or 77 of its WORKING-STORAGE or FILE SECTION, which gets a copy)" or narrow it to a GLOBAL item of a program around.
3. `control`/row, untrue case row (design/cases/calls.tsv:1303, CALLS-1551): the situation claims "MF, IBM, GC, RM: USING R, and MF, IBM, GC, RM: RETURNING R"; graph.rs::a_parameter_which_is_no_item_of_the_program_called runs MF and IBM USING, MF, IBM and GC RETURNING, and RM GIVING. RM USING and RM RETURNING are not run (design/README: the situation has only what the named tests run). Add the cases or reword the row to the three forms actually run.
4. `reader`/selfcheck lines not true on 794f0fb42 (a line that is not true returns):
   - `crates/cobaltite-semantics/src/calls.rs:1186` (reader, P13): 1186 is inside `number_kind`; `headers (p, id)` is at 1199 with the `program == id` condition at 1205.
   - `crates/cobaltite-semantics/src/calls.rs:1190` (control line "program == id in headers"): 1190 is a blank line.
   - "question run: tests.log run 1 and run 2 all green": run 1 of tests.log has `parameters_which_are_items_of_another_program ... FAILED` (19 passed, 1 failed); only run 2 and precheck are green.

## Binding for the commit (does not hold the run)

- design/calls.md:273: the Cases line omits CALLS-1551 ("CALLS-1500 to 1516 and 1548 to 1550"); 1551 is in the table and cited at line 289.
- docs/using/other-results.md:1392 (zh:1394, ja:1394): "runs in every dialect with rules for a run" — RM has run rules and stops at URR042 for the CALL of "INNER"; name MF, IBM, GnuCOBOL and ISO:1985 (what the test tries) or say "the dialects which have rules for it".
- design/calls.md:303: "Shown with the call convention 1024 on both" sits in the CALLS-1546 prototype bullet, but CALLS-1546 has no 1024; the 1024 contained RETURNING case is in crates/cobaltite-interp/tests/micro_focus_conventions.rs (and has no prototype). Say which test and which thing.
- design/calls.md:291: "`parameter` is a new value, so `FORMAT` rose (27; 28 after the later changes to the summary)" is history; design/README asks conclusions only. State the format now (28) and the rows that carry `parameter`.
- tasks/T1203-*.md has no `## Affected` section (the ledger Result says the docs, not who/old/new), and Result has no Affected line; handoffs.md asks for it.
- selfcheck `control`: the new conditions in crates/cobaltite-ir/src/calls.rs (`header_definition`'s `t.program != self.id`, `returned_by_header`'s `ByValue::AsDescribed && parent && !is_method`) have no control line; the line "program == id in headers" covers main's code, not this task's conditions.
- design/calls.md:300-306: the note "Shown with the call convention 1024 on both" and the Java bullet should be checked against the merged main (T1215, T1187).

## What holds

Code by reading: `header_definition` and `returned_by_header` refuse/allow as designed before output; `parameters_of_others` walks references and gives the phrase word; the graph `parameter` for an item argument with a null parameter; RM GIVING, IBM/GC/MF RETURNING, CHAINING, ENTRY; docs en/zh/ja and compatibility; rows CALLS-1500..1550 match the tests that ran; precheck 794f0fb42 vs 118f80ca7 ok, contained_cases 96 programs green, no Changed-results.

## Resubmission 87e451c37: RETURN (two new selfcheck control lines not true)

Read: the diff 794f0fb42..87e451c37 (5 files) and the new lines of selfcheck/T1203-code.tsv and the task file. All earlier findings hold fixed: design/calls.md (Cases names 1551, format 28, 1024 in micro_focus_conventions.rs, Java check_returned_is_there at calls.rs:2192; verified), guide en/zh/ja (parameter described in the program, MF WORKING-STORAGE/FILE SECTION 01/77 copy, dialects MF/IBM/GnuCOBOL/ISO 1985), row CALLS-1551 (MF, IBM USING; MF, IBM, GC RETURNING; RM GIVING), selfcheck line numbers 1199/1205 and the run log statement, task ## Affected, docs-round3.log green (design_cases 5, docs_contents 3, manual_pages 3). No code or test changed.

1. `control` (selfcheck line "returned_by_header ByValue::AsDescribed && parent && !is_method"): dropping the `ByValue::AsDescribed` conjunct leaves `parent && !is_method`, so IBM contained RETURNING is STILL refused with the same message (CALLS-1542 stays green) and Micro Focus contained RETURNING is refused too (CALLS-1520, 1523..1539 red). The line says the opposite: "without AsDescribed IBM's contained RETURNING runs (contained_cases calls-1542 red)", and calls CALLS-1520 "just outside and passes". The control for `ByValue::AsDescribed` is CALLS-1520 red; the control for `parent` is CALLS-1542 red. (The `!is_method` clause holds: methods have parent Some and objects.rs uses Dialect::Ibm.)
2. `control` (selfcheck line "header_definition t.program != self.id"): "without it an item of the container resolves to the container's item number and is not refused" is not true: without the arm `_ => self.definition(name)` reaches `Some(Outcome::Resolved(_)) => elsewhere(name)`, which refuses with "not supported: R, which belongs to another program" (no remedy), so calls-1500 is red on the message, not on a run. Say that.

After these two lines the patch can pass.

## Second resubmission (selfcheck only, 87e451c37 + 794f0fb42): PASS

The two control lines (T1203-code.tsv:26, :27) now say what the code does: header_definition without the arm goes to definition() -> elsewhere() (refused, "not supported: R, which belongs to another program", no remedy; CALLS-1500 fails on the message); returned_by_header without AsDescribed refuses Micro Focus (CALLS-1520, 1523..1539 red) and without parent lets IBM run (CALLS-1542 red), !is_method holds (methods have parent Some; objects.rs is Dialect::Ibm). Tree unchanged (87e451c37 on 794f0fb42, clean).

## a6aacdd44 (corrections of the unit return): RETURN, one point (row CALLS-1517)

Tests and the other narrowed rows (1506, 1509, 1510, 1513, 1516, 1526, 1530, 1545, 1549) say the same, by reading; unit-fix.log is green.

1. claim + refusal, design/cases/calls.tsv CALLS-1517.
   - Too wide: "S moves a part of R to another part of it under the name of the item" is not URR061 in both directions. MOVE A(1:3) TO R(2:3) is refused as "a MOVE from A to an item which starts within it, without BYTE-MODE-MOVE", also with URR061=unguaranteed. MOVE A(2:3) TO R(1:3) is URR061.
   - Reachable, so it needs its test: contained_cases, default (status 1) and URR061=unguaranteed (234456 with the warning), and the row names the test (state refused, not no-test).
   - Probed with the main binary (12-30) and DEFAULTCALLS"1024", the form in which main runs a contained RETURNING; R and A PIC 9(6), A GLOBAL VALUE 123456. By reading, the branch gives the MF RETURNING item the same Area::Parameter under the default convention (ir/lower.rs, (Section::Linkage, None)).
