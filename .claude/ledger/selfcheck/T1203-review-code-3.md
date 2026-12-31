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
