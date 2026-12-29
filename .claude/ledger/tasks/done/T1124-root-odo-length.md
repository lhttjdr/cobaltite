---
id: T1124
title: Root 5: which length of a group with OCCURS DEPENDING ON counts is a required argument of one function, in ir and Java
short: 根源：变长表长度各处各选
state: merged
priority: high
size: S
estimate_h: 6
owner: runtime-engineer (a4fa61e1dd340653e)
worktree: /home/demo/Workspaces/koopa-rs-t1124-odo-length
branch: t1124-odo-length
depends: [T1122, T1069, T1105, T1106]
claims: [crates/cobaltite-ir/src/operands.rs, crates/cobaltite-ir/src/statements.rs, crates/cobaltite-ir/src/calls.rs, crates/cobaltite-ir/src/cics.rs, crates/cobaltite-ir/src/dli.rs, crates/cobaltite-interp/src/dli.rs, crates/cobaltite-native/src/dli.rs, crates/cobaltite-java/src, design/cases/tables-sort.tsv, design/tables-sort.md]
progress: 100
batch: 296
---

## Brief

Root and place: ~/.cobaltite/patches/roots.md, no. 5. Joins T1114, the DLI line of found.md, and T1000.

- Holds T1114 (its file has rows and pages).

- Holds T1000 (its file has rows and pages).

## Log
- 2026-12-29 13:52 stopped for the return of T1122. Only read so far, no code, no rows. Places in cobaltite-ir: operands.rs `place`, `target`/`received`, `passed_whole`, `initialized`, `changed`; cics.rs `cics_option`, `cics_target`; dli.rs `dli_area`; about 70 callers. Wrong by reading: DLI LOG FROM, KEYS, KEYFEEDBACK without a length take the maximum (cobaltite-description/src/dli/exec/command.rs:149, 227, 445). To check: calls.rs:809 (RETURNING takes the maximum by HRLHLHPDF620S007 but clears only `cut`, not `slides`, so not with ODOSLIDE and an item behind); CICS and DLI with an explicit LENGTH and a count outside the table stop; a receiver of MF with ODOSLIDE, count inside and an item behind: HRLHLHPDF40F says the maximum without the condition of IBM (`received` takes today's). Right by reading: CALL BY CONTENT (HRLHLHDPF602), INVOKE arguments, ADDRESS OF.
- 2026-12-29 14:10 step 1, not ended; no row written yet. By reading, wrong: EXEC DLI LOG FROM, KEYS and KEYFEEDBACK without a length take the maximum (description/src/dli/exec/command.rs:149, 227, 445; DL/I takes that of now); EXEC CICS and EXEC DLI with a LENGTH stop on a count outside the table, though the length does not need it. To settle: MF ODOSLIDE, count inside, an item behind: MOVE to the group takes the length of now, HRLHLHPDF40F says the maximum without IBM's exception (LR 6.4 p. 206), and the ODOSLIDE pages looked at say nothing of it; RETURNING (calls.rs:809, objects.rs:1277) clears `cut`, not `slides`; INSPECT of such a group. No test found yet for: UNSTRING DELIMITER IN, ACCEPT, XML/JSON GENERATE, RECEIVE/SEND, PERFORM section, INVOKE, DEBUG-CONTENTS, report SOURCE, lengths of EXEC CICS.
- 2026-12-29 14:15 step 1 done, uncommitted in the worktree: TABLE-580 to 617 (38 rows: 9 defect, 24 no-test, 5 unsettled) and design/tables-sort.md. By reading; design_cases not run (needs cargo). The columns and page editions were checked by a script.
  - Seen with the old binary of 2026-12-29 00:53: MOVE CORRESPONDING to a group with its count in it gives [4ABzzz] for [4ABCDE], MF and IBM (`corresponding` in ir/statements.rs uses `place_in`, never `received`); ODOSLIDE and an item behind, MOVE to the group gives `4AB   ZZ`.
  - Settled: (1) ODOSLIDE with an item behind the group: greatest length for MF; HRLHLHPDF40F and HRCDRHCDIR18 (ANS85) have no exception, only IBM p. 206 has. (2) RETURNING: HRLHLHPDF620S007, greatest; calls.rs:809 leaves `slides`; INVOKE uses the storage of the item, no defect found. (3) INSPECT: its page says "as if it were a sending data item" for the length: today's is right.
  - Open (no page): KEYFEEDBACK with the count inside; an explicit length with a count outside its limits (CICS, DL/I); a DL/I segment longer than the part by the count without SEGLENGTH. GnuCOBOL MOVE CORRESPONDING: to be measured with cobc.
  - Slices of step 2: A `place(node, Length)` in ir with Sent, Received, Whole, Initialized, bare `place` private, all callers moved, no change of results; B the wrong ones of ir: CORRESPONDING, `is_followed` for MF with ODOSLIDE, `slides` at RETURNING; C DL/I `area_size` in interp and native; D Java: one function for the length; E tests for the no-test rows, each way; F ODOOSVS of T1000 as one more source of the count (rows MDV).
- 2026-12-29 14:29 slices A and B are written, uncommitted, NOT compiled and NOT run (no machine). Patches: ~/.cobaltite/patches/T1124-A.patch (A alone, with the first rows) and T1124-AB.patch (all).
  - A: cobaltite-ir/src/length.rs, `Length` (Sent, Received, Changed, Returned, Passed, Start); every `place`, `any_place`, `place_in`, `changeable`, `record` takes one.
  - B: MOVE CORRESPONDING and SET condition-name TO TRUE/FALSE are receivers; MF with ODOSLIDE has the greatest length also with an item behind; RETURNING/GIVING takes it, the refusal `check_not_moved` is gone. TABLE-584 (WRITE FROM) is right without B: `received` of files.rs has it.
  - cobc 3.2 measured: CORRESPONDING and SET as the written MOVE; ibm, mvs and ODOSLIDE by the count of before. So GC changes too.
  - Rows 580 to 585, 592, 618 to 628; cases table-580 to 585, 592, 618 to 624; tests in file_cases.rs, sql/cases.rs, micro_focus_conventions.rs; occurs-count.md en, zh, ja. Review points 2, 3, 6, 11 done, also 4, 1 (inferred) and parts of 8 and 9. Left: 5, 7, rest of 8 and 9.
  - Not sure until run: Java `yes` of table-583 and 585; `check` and graph of all new cases.
  - To run: results_of_run on A alone (nothing may change), then table_cases (the ids), file_cases::groups_which_a_statement_fills…, sql tables, micro_focus_conventions, programs, design_cases, docs tests.
- 2026-12-29 14:41 A and B compiled on i-001a82d76178da5dc and committed: **3d5d3c27a**. cargo check --workspace --tests: no warning. The 15 new table cases (580 to 585, 592, 618 to 624, 629), 4 guide tests of file_cases, sql `tables` in interp 14 and java 15, micro_focus_conventions 31, programs 7, design_cases, docs_contents, manual_pages: passed. ACCEPT from ENVIRONMENT-VALUE is not yet in Java, so it has a case of its own (629).
  - **For tomorrow, A alone against results_of_run.** That test (12d8435fb, ef52c13c6) is on batch295 and not on this branch, so in a new worktree of batch295 with T1069 in it: `git merge --no-edit 9df142934 && git apply --3way ~/.cobaltite/patches/T1124-A.patch`, then `/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh any <that worktree> 'COBALTITE_RUN_RESULTS=1 cargo test --locked -p cobaltite-cli --test three_ways results_of_run -- --exact --nocapture'`. Nothing may change against the same run without the patch. The patch has only crates/, with the name `by_length` corrected; as such it was not compiled alone.
  - Slice C is written, uncommitted, not compiled: `area_length` in place of `area_size` (description, interp, native), KEYFEEDBACK as a receiver in ir/dli.rs; also a part by reference modification has its own length (TABLE-630, found by reading). Tests: dli.rs `groups_with_occurs_depending_on_without_their_length_p_205`, compile/dli-depending-ibm.cbl; guide in three languages. TABLE-586, 587, 588 and 630 stay `no-test` until these have run, then `yes`, `ok` and these two tests.
- 2026-12-29 14:45 **2fab1b63e**: table_cases was red for TABLE-462, 463, 479, 485 and 516, not by this task: cases of T1069 with `java no` and no `--- not yet` line met the comparison of T0928 in the merge fecba4e4a. batch295 (a94b5004a) has the same five without the line. Corrected here; table_cases whole: 542 cases passed.
  - precheck on 3d5d3c27a: all ok but that test; on 2fab1b63e with --no-tests: ok. The machine is not used by this task any more.
  - Slice C: in the worktree, uncommitted; copy in ~/.cobaltite/patches/T1124-C.patch (and stash e4cac7492). To run: cargo check, dli.rs of interp, compile.rs for dli-*, design_cases, docs_contents.
- 2026-12-29 14:58 C committed: **e19d01d91**, with the review points of B, and **9673592cd** (one guide bullet). Tests on i-001a82d76178da5dc: dli.rs 21, dli texts 9, compile of the 8 dli programs, sql 362, programs 94, table_cases (549 of 550 in the whole run; TABLE-633 and 636, split after it, passed on their own), the 4 guide tests, design_cases, docs_contents, manual_pages; precheck --no-tests against fecba4e4a: ok.
  - Review point 1: `filled` in length.rs, TABLE-628, 631, 632. Point 2 does not hold in this tree: STRING into a group is refused (HRLHLHPDFC07), so there is no lost overflow; the review saw the binary of 00:53. Point 3 corrected. ISO:1985 and RM: TABLE-634, 635; URR069: TABLE-633, 636, 637.
- 2026-12-29 14:58 slice D written, uncommitted, not compiled (copy: ~/.cobaltite/patches/T1124-D.patch). Which occurrences count is told by the place from ir already, so Java had no wrong length of its own; by reading, no result changes. `length_now` and `area_now` in texts.rs replace six copies (files, markup, sent, texts, undefined, unknown); `markup_length`, a second formula, is gone. To run: cargo check; java tests markup, files_and_calls, programs, unspecified, descriptions; table_cases; the JSON and XML cases of compile and three_ways.
- 2026-12-29 C2 (review 3), uncommitted, not compiled: `~/.cobaltite/patches/T1124-C2.patch`, applies on 9673592cd with and without D.
  - 1: a key longer than KEYFEEDBACK is cut, DIBKFBL keeps the full length (SC18-7811-02 pp. 8, 38). 2: with an item behind the group IBM has the count of before (p. 206, our reading as TABLE-618), Micro Focus the greatest: TABLE-638, 639, tests, guide. 3: no page tells it; UDL004, refused at every level (as UCI: nothing may be measured), record in docs/evidence/cics-mq.md; also for a short KEYLENGTH. 4: TABLE-628, 631 marked as our reading. 5: printed page 311.
  - Three IBM manuals added to reference/ibm and the backup (IMS 9 SC18-7811-02, IMS 13 SC19-3647-01, IMS/ESA 6 GC26-8739-05).
  - To run for C2: `cargo check --locked --workspace --tests`; `cargo test --locked --no-fail-fast -p cobaltite-interp --test dli`; `-p cobaltite-rules --test unspecified_cics --test unspecified --test design_cases --test docs_contents --test manual_pages`; the compile case dli-depending-ibm.
  - After green: TABLE-588, 638, 639 → ok with run/compiled yes (639 compiled: read) and tests `crates/cobaltite-interp/tests/dli.rs::groups_with_occurs_depending_on_without_their_length_p_205` (588, 638 also `apps/cobaltite-cli/tests/compile.rs::compiled_programs_do_what_run_does[dli-depending-ibm.cbl]`); TABLE-640 → refused, `crates/cobaltite-interp/tests/dli.rs::keys_shorter_than_the_concatenated_key_udl004_sc18_7811_02_p_40` and the same compile case.
- 2026-12-29 E, uncommitted, not compiled: `~/.cobaltite/patches/T1124-E.patch`, tests and rows only, on top of C2 (rows 641 to 647 follow 640). 26 cases in table_cases.txt (TABLE-593, 598 to 603, 606, 607, 610 to 614, 616, 617, 641 to 647), compile programs accept-depending-mf and -ibm (604, 605), a test each in cics.rs (594 to 596), communication.rs (608, 609) and debugging.rs (615).
  - Tried with the old binary (run only): as expected but for 614 (it stopped at a count of 9; the present tree should pass the storage), 645 (it does not know UNBOUNDED for IBM) and 608, 609 (not tried).
  - To run for E: `COBALTITE_CASES=<table-593,table-598,...>` with `-p cobaltite-cli --test table_cases`; `--test compile` (the two programs) and three_ways for them; `-p cobaltite-interp --test cics --test communication --test debugging`, names with `depending_on`; design_cases.
  - After green: rows → ok (616, 617 → refused) with run/compiled/java as the case shows, test `apps/cobaltite-cli/tests/table_cases.rs::table_cases` or the names above. A `no` in a way gets its `--- not yet` line.
- 2026-12-29 F (ODOOSVS): NOT written, only read and designed. Why not today: about 50 rows (MDV-011 to 114, 154 to 163, 174 to 176), and a new operation in every match of ir, interp, native and java, which needs a compiler at each step.
  - Counter: one hidden item per object (not per table), made before the statements are lowered, so that contained programs find it for a GLOBAL object (`seen_from`). `cut_of` in lower.rs puts it into `Cut.count`; `is_inside` still comes from the true object. SEARCH, FUNCTION with ALL and `depending_on` keep the true object (154, 175).
  - Unknown: a value of the counter which no object can have, set at the start and after CANCEL (161). The check at the use is `statements::occurrences` in the runtime (interp and native) and `Cobol.occurrences` in Java: UDI014 there, not before the run.
  - Changes: one place, `add()` in ir/statements.rs, by the places an operation sets (`undefined::forgotten` has part of them; Move, Compute, Divide, Read, Return, Fill, JSON/XML and the screen are missing there). The object or a group with it: counted. Anything else which overlaps it (REDEFINES, RENAMES, a part, another 01 of the FD): unknown. CALL and INVOKE BY REFERENCE, SQL, CICS, and any CALL for an EXTERNAL object: unknown, set before the call.
  - A counted change is not a plain MOVE to the counter: it is one only if the object is numeric then (011, 016, 103 to 105), and not after a SIZE ERROR (096) or at the end of a file (106). So a new operation "compute the length" with a condition, which leaves the flags of the last statement alone.
  - Receivers: the length of now, not the greatest (015, 107, 156; Migration Guide p. 139). In length.rs `received` returns `place` unchanged with ODOOSVS.
  - Refused before the run: 075, 090, 109, 176 from 6.0.
  - Conflict to settle first: MDV-022 and 079 to 084 in mf-directive-values.tsv still say UDI014; MDV-163 and the PM's decision say they count. The new rows are only in ~/.cobaltite/patches/batch294/mdv-odoosvs-native.tsv.
  - Left: E is written (was: tests for the no-test rows; review points 5, 7, rest of 8 and 9), F (ODOOSVS of T1000), results_of_run.
- 2026-12-29 16:01 main 71a5ff7b3 (batch 295) taken into 9673592cd with `git merge --no-commit`, D, C2 and E on top; nothing committed, nothing compiled. Patch against main: ~/.cobaltite/patches/batch296/t1124-on-71a5ff7b3.patch (applies on main and gives the tree of the worktree). The merge is open there; the work of before is also in the stash f51ab9351 (T1124-D-C2-E).
  - Settled: tables, cases, tests and guide are the union (TABLE-538, 539 as on main); statements.rs and lower.rs have both changes; floating_stores.rs, new on main, asks with Length::Sent; length.rs has its line in tests-for.tsv.
  - Tests for 12-30: ~/.cobaltite/patches/batch296/t1124-tests.txt, then results_of_run (COBALTITE_RUN_RESULTS=1): programs changed by B and C2 need `Changed-results:`.
- 2026-12-29 18:26 failures of the first full test of 296, worktree koopa-rs-t1124-296 on refs/join296/30, uncommitted: ~/.cobaltite/patches/batch296/t1124-on-join296-30.patch (tests and rows only).
  - TABLE-593, 607: Java refuses, not yet (INVOKE RETURNING of such a group; XML PARSE). JSON PARSE has its own case, TABLE-653, which Java runs. dli-depending-ibm: DIBKFBL is shown as 0003 (Enterprise COBOL 6.4 LR, DISPLAY), the .shows was wrong; UDL004 is meant. files_and_calls: Java tells the subscript as run does now.
  - Rows of C2 and E with a test that ran are ok or refused now.
  - refused_when_run (3 tests) is from refs/join296/26 (t0885): CobolSql.parameters marks all parameters as not given when there is no description; without that loop the three pass (tried, taken back).

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).

## Time
- 2026-12-29 18:18 → 2026-12-29 18:26 runtime-engineer (failures of the first full test of 296)
- 2026-12-29 15:58 → 2026-12-29 16:01 runtime-engineer (main with batch 295 taken in, no machine)
- 2026-12-29 14:58 → 15:14 runtime-engineer (C2 and E, code only; F designed)
- 2026-12-29 14:45 → 2026-12-29 14:58 runtime-engineer (C on the machine, then D)
- 2026-12-29 14:27 → 2026-12-29 14:45 runtime-engineer (A and B on the machine; C written)
- 2026-12-29 14:16 → 2026-12-29 14:29 runtime-engineer (step 2, A and B)
- 2026-12-29 14:11 → 2026-12-29 14:15 runtime-engineer (step 1)
- 2026-12-29 14:05 → 2026-12-29 14:10 runtime-engineer (T1122 between)
- 2026-12-29 13:50 → 2026-12-29 13:52 runtime-engineer

## Result

## Notes for others

## Review 1 (RETURN)

T1124 table review (TABLE-580 to 617): RETURN, small. No wrong expected result in the 9 defect rows; four rows need a condition, their bytes or their basis. By reading, plus trials with main's binary of 00:53; cobc not run.
1. 580, 582-585 are supported (HRLHLHPDF40F; HRLHLHPDF620S007 for 585). 586-588: no DL/I page tells the default length; it is inferred from the COBOL sending/outside rule (LR 6.4 p. 205). Say "inferred" in the rows. IMS p. 337 says only that KEYLENGTH and SEGLENGTH are optional. C4 M2 R2 G1 U3
2. 581, also 601, 603, 605: true only with nothing behind the group. LR p. 206: followed by a nonsubordinate item, "the actual length" is used. Add the condition and an IBM MOVE CORRESPONDING row with an item behind: a fix that always takes the greatest would overwrite it. That sentence stands right after the one on CALL BY REFERENCE; we apply it to MOVE too (trial: item behind kept), so say that this is our reading. C8 M4 R4 G2 U6
3. 582-585: give the exact bytes of the group AND of the item behind it, for a new count that is smaller, equal and larger. Running ODOSLIDE programs change here, so docs/using/occurs-count.md (3 languages) needs old, new and what to do. C8 M3 R3 G2 U7
4. Settled points: all three agree with the pages. HRCDRHCDIR18 is the ANS85 page, so cite it as "ANS85, the default". NOANS85 is refused (MDR-325), so no row is needed.
5. 606 is Micro Focus only. IBM XML/JSON GENERATE sets the greatest length today (trial), but p. 206 does not list them, the same argument by which 599 takes today's length. Add an IBM row: either the general receiving rule of p. 205 decides, or it is unsettled. C5 M2 R2 G1 U3
6. Missing, I found no row: EXEC SQL host variables that are or contain such a group, in and out (run and Java). C7 M3 R4 G3 U8
7. Missing: arguments of functions other than LENGTH. REVERSE goes by the count today (trial), no row pins it. C5 M2 R3 G2 U4
8. Missing: receiver with one count inside and one outside (operands.rs refuses it: needs a row and a test at its place); count in the outer group while only the subgroup is moved; IBM OCCURS UNBOUNDED, always the actual length (p. 206). C5 M3 R2 G2 U4
9. Missing: SORT/MERGE USING and GIVING with such records; MOVE CORRESPONDING with ODOSLIDE and an item behind, and with the group as sender. C6 M2 R3 G2 U5
10. Already covered, no new rows: WRITE/REWRITE/RELEASE FROM 340-344 and 353-362, READ/RETURN INTO 345-346, UNSTRING INTO 348, SORT of a table 319, JSON/XML FROM (JOD), CICS without LENGTH 594-596.
11. 592: measure with cobc 3.2 before slice B, since B changes the shared CORRESPONDING path and GC could change unnoticed. C5 M2 R2 G1 U2
Before the code: 2, 3, 6, 11. The others can go in with their slice.

## Review 2 (RETURN)

T1124 3d5d3c27a: **slice A PASS, slice B RETURN (small: two untold effects, one false sentence).** By reading. The new code was neither compiled nor run by me; "old" results are from main's 00:53 binary (sources in memory, no files written).
A: every item in cobaltite-ir now gets its length through length.rs, and I found no wrong use (INSPECT and CICS INTO as Sent follow their rows). Outside it is only the known DL/I `area_size` (interp/src/dli.rs:118, native/src/dli.rs:152; TABLE-586 to 588, slice C). "Nothing changes with A alone" is still unproved (results_of_run is planned).
B: the ODOSLIDE rule agrees with HRLHLHPDF40F and HRCDRHCDIR18: neither has an exception for an item behind. IBM keeping it (p. 206) is marked as our reading. The new cases are `yes` in all three ways, except Java in 584 and 629, which say not yet.
1. length.rs:88-91, programs which ran now stop. The group has two tables, one count inside and one outside: `05 n. 05 f occurs 1 to 2 depending on n2. 05 e occurs 1 to 5 depending on n.` Old: MF ODOSLIDE with an item behind ran MOVE, CORRESPONDING and SET (`[3xyABYfgZ]`); IBM ran CORRESPONDING with nothing behind (`[3xyAB   ]`). By the code all are now refused, "only some of the numbers…". That is valid code; neither the guide nor Changed-results tells it, and the only test (programs.rs:2371) is a MOVE with nothing behind. Either drop only the inside counts from `size` (what TABLE-628 expects), or tell it in 3 languages and test these ways. C5 M2 R2 G2 U5
2. MF ODOSLIDE, STRING INTO a group which an item follows (strings.rs:672, `changed`). Old: `string "3ABC" … into g` with count 2 gives OVERFLOW and `[3ABYdeZ]`. By the code there is now no overflow and the item behind is overwritten. This is right by the page, but the guide's list "every statement which fills it" omits STRING and the lost ON OVERFLOW, and there is no row or case (603 is IBM only). C5 M2 R3 G1 U5
3. occurs-count.md, last bullet of the new section, 3 languages: "`CALL` with `GIVING` or `RETURNING` such a group, also one with an item behind the table in it, was refused with `ODOSLIDE`" is false for a group with nothing behind it: old gives `[3xyz]`. C2 M1 R2 G1 U2
Notes: (a) ISO:1985 and RM change too (old `[5ABzzz]`, and Changed-results names them), but the guide's table has only MF, IBM and GC, and there is no case. C3 M1 R2 G1 U3. (b) CORRESPONDING and SET now also reach URR069 (OCCURS UNBOUNDED, count inside; length.rs:73); no case by these two ways, at the default or at `unguaranteed`. C3 M2 R1 G1 U3. (c) Otherwise en, zh and ja agree.

## Review 3 (RETURN)

T1124 slice C (3d5d3c27a..9673592cd): **RETURN**, for KEYFEEDBACK and one unregistered point. By reading; nothing run. PDF page first, printed page in brackets.
1. **KEYFEEDBACK must truncate, not stop; a page says so.** IMS 10 SC18-9698-01 p. 353 (327): "If you define an area that is not long enough to contain the entire concatenated key, the key is truncated"; p. 352 (326): DIBKFBL then has the full length. `command.rs:446` (cobaltite-description) ends the run instead. The stop is older than the slice, but the slice sends programs into it that ran before. Fix: copy `room` bytes and leave DIBKFBL as it is (already the full length). Change TABLE-588, both tests, the `.shows` file and the guide's KEYFEEDBACK row, "now stop" item and quoted message in en, zh and ja.
2. **Untold effect: KEYFEEDBACK of a group with its count inside and another item behind it in the record (IBM).** `Length::Received` keeps the length by the count of before there (`length.rs`, `is_kept`). Such a program took the greatest length and would now stop, or truncate after point 1. The guide says "the greatest length, the same", and design/tables-sort.md and TABLE-589 say greatest too. The tests only have KF as a whole 01. Settle the length, add a row and a test, and correct the texts.
3. **KEYS shorter than the key, status AJ: a stop on our own reading.** I found no IMS 10 page that gives AJ, or anything else, for a short KEYS area. Taking the length by the count is well founded (LR 6.4 p. 205; KEYLENGTH is optional for this COBOL), but the stop needs the evidence search and then a registered point, tested at the default and at another level. LOG by the count is fine, no point needed.
4. **Group with one count inside and one outside: no valid program newly refused**, and `filled` is right for nested tables by reading. But p. 205 says "the maximum length of the group item" (8 bytes in TABLE-628), and we use 7. TABLE-628 cites the page as if it settled that; mark it as our reading, as TABLE-618 does.
5. **Run and compiled: alike by reading**; both use the shared command code, and the new compile case covers LOG, KEYS and KEYFEEDBACK, but not the AJ stop or point 2.
6. **Guide: en, zh and ja say the same**, no history or task ids; wrong only where points 1 and 2 say. Small: TABLE-587 cites p. 337, which is the PDF page (printed 311), while its LR pages are printed ones.
