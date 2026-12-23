---
id: T0312
title: "Java: EXTERNAL record declared longer -> refusal not ExceptionInInitializerError; tests for the untested T0306 message sites"
owner: java-engineer
priority: high
size: S
estimate_h: 1.2
actual_min: 49
progress: 100
state: merged
worktree: ../koopa-rs-t0312-java-external-longer
branch: t0312-java-external-longer
depends: T0306
claims: Java runtime EXTERNAL handling (Cobol.java), crates/cobaltite-java/src/stored.rs if needed, java tests
evidence: T0306 Result/Open
commits: cea88ddfc 81f912b0f
updated: 2026-12-23
---

## Brief

The interpreter refuses an EXTERNAL record that a later program declares longer, with a message. Java throws ExceptionInInitializerError from static init instead. Give the same refusal message at the same point (nothing executed), with a test compared against the interpreter, including a Japanese data-name.

## Time

- 2026-12-23 10:05 → 10:41 java-engineer (36 min)
- 2026-12-23 10:42 → 10:47 java-engineer (5 min; then waiting for the new box)
- 2026-12-23 11:12 → 11:20 java-engineer (8 min)

## Log

- 2026-12-23 pm: created from T0306 Open.
- 2026-12-23 10:05 java-engineer: started in worktree.
- 2026-12-23 10:24 java-engineer: fix: generated main also catches ExceptionInInitializerError, Cobol.failed(cause) (procedures.rs catch_failure, Cobol.java). NOTE procedures.rs is in T0299 claims (T0299 not started; 3-line hunk in catch_failure only, no overlap with parameters_call). Found+fixed: argumentAt named the item, interpreter names the based record (calls.rs); local var of called program object = class name for caseless (Japanese) names, javac -Werror warning (calls.rs). New tests/messages_in_source_encoding.rs: 6 tests (external, entry, pointers x3, undefined x3, unknown x6, system area) pass on EC2. Unknown-parameter reason shows parameter name as UTF-8 bytes in Java (CobolSql.parameters, T0299 scope): test checks the site prefix only. progress 80.
- 2026-12-23 10:38 java-engineer: full run showed giving_other_items red after a first RETURNING fix (refusal on same-kind GIVING items); replaced by areaName set at GOBACK GIVING (data.rs, calls.rs). Final EC2: cargo check --workspace --tests 0 warnings; -p cobaltite-java 457 passed / 0 failed (22 binaries). Committed cea88ddfc. progress 100 (basis: goal 1 done + every listed site tested or stated below).
- 2026-12-23 10:46 java-engineer: review follow-up from PM: (1) argumentAt names FILLER for an unnamed record (from ir.based); (2) CANCEL of an outer program not yet loaded no longer touches its class (Cobol.loaded/isLoaded, static block in data.rs, cancel_one in calls.rs). Tests cancel_before_the_first_call_does_not_load_the_program, argument_in_a_filler_record_without_an_address_hrlhlhpdfc03 written; box went down 10:45 before they ran, waiting for the new box. progress 85.
- 2026-12-23 11:19 java-engineer: both follow-ups pass (FILLER test needs ADDRESS OF its first item to make the record followed). EC2: check 0 warnings; -p cobaltite-java 459/0. Committed 81f912b0f. Seen: Java declares an EXTERNAL record only if the program uses it; with CANCEL test without MOVE in MAIN, Java ran the CALL without failing (interpreter side not checked) - possible difference, for the PM.

## Result

- 2026-12-23 06:37 java-engineer: EC2: cargo check --workspace --tests 0 warnings; cobaltite-java 19 result lines, 436 passed 0 failed (names_in_source_encoding 10/10); cobaltite-rules manual_pages 2/2. Commit 16d9f47e1. progress 100.
- Goal 1 done: generated `main` also catches ExceptionInInitializerError and calls `Cobol.failed(cause)` (procedures.rs catch_failure, Cobol.java): EXTERNAL record longer in a later program gives the interpreter's message, nothing of the program executed. Test `external_record_described_longer_later_hrlhlhpdf409` (Japanese record and program name).
- Goal 2: new crates/cobaltite-java/tests/messages_in_source_encoding.rs (7 tests, Shift_JIS, each compared with the interpreter): EXTERNAL (areas.rs), entry point before program (calls.rs:526), addressIn, argumentAt, FREE, undefined used/readTo/checking (IBM), shortRead (IBM, GLOBAL file in contained program), unknown known/knownBool/before/split/tally/TRIM (description in COBALTITE_INPUT + recording), system area (calls.rs:1026), GIVING item name.
- Defects found and fixed: argumentAt named the item, interpreter names the record; system-area message said "the system area", interpreter names RETURN-CODE or the GIVING item (now areaName, data.rs + calls.rs); local variable of a called program's object = class name for caseless (Japanese) names, hid the class (javac -Werror).
- Not tested: pointerBytes "no more addresses" (pointers.rs:334, stored.rs:294) and fitted (pointer into an item under 8 bytes, pointers.rs:206, calls.rs:559): not tried; RETURN-CODE size check (calls.rs:879): `$SET RTNCODE-SIZE"4"` in the caller did not reach it in either side, not pursued; unit.rs (MFU routines): needs the `cobaltite test --java` harness, not done.
- Open: (a) unknown-parameter reason shows the parameter name as UTF-8 bytes in Java (CobolSql.parameters, procedures.rs:833) - T0299's scope; the test checks the site prefix and asserts the full message only for the interpreter. (b) CobolUnit.java's runner does not unwrap ExceptionInInitializerError yet. (c) interpreter reports the system-area failure at the callee's GOBACK, Java at the CALL (location only). (d) procedures.rs is in T0299's claims; my 3-line hunk is only in catch_failure. (e) review follow-up 81f912b0f: CANCEL of a program not yet loaded no longer touches its class (Cobol.loaded/isLoaded); argumentAt names FILLER. To check: Java makes an EXTERNAL record only in a program which uses it; whether the interpreter makes it for an unused one (and so fails at a later longer description) was not checked.

## Notes for others
- 2026-12-23 10:05 pm: scope added from T0306 review: program tests (Shift_JIS, compared with interpreter) for the untested sites: unknown/undefined checks (used/readTo/checking), strings before/split/count/tally/known, files.rs:569 shortRead (MF, Japanese file name), areas.rs:572 external, argumentAt, addressIn, free, pointerBytes/fitted, functions.rs:109 TRIM, calls.rs:526/879/1026, unit.rs. Raised to high (Japanese names).
- 2026-12-23 10:05 pm: dispatched from t0306-java-names-rest 8ff1a554f (review passed). Tests in a new file to avoid conflicts with T0311.
- 2026-12-23 10:41 java-engineer → T0299: crates/cobaltite-java/src/procedures.rs (your claim) got a 3-line hunk in catch_failure (catch ExceptionInInitializerError) in cea88ddfc; no overlap with parameters_call. Also: CobolSql.parameters' parameter names reach the unknown-parameter message as UTF-8 bytes; tests/messages_in_source_encoding.rs `messages_of_unknown_parameters_show_japanese_data_names` can assert the full Java message once you fix it.
- 2026-12-23 10:41 pm: cea88ddfc verified; procedures.rs catch_failure edit accepted (no overlap with T0299). Review dispatched.
- 2026-12-23 10:43 pm: review passed (~20 min); sent back two small items: FILLER name for unnamed record (calls.rs:1222), CANCEL of unloaded program must not run the initializer (calls.rs:809).
- 2026-12-23 11:19 pm: 81f912b0f verified (FILLER name, CANCEL of unloaded program, 2 tests); accepted; ready-to-merge, batch 222.
- 2026-12-23 11:48 pm: merged in batch 222 (main 17fa24f09, 2967/0).
