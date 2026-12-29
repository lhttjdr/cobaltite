---
id: T0987
title: Micro Focus: with platform unix P64 is the default (pointers and RETURN-CODE of 8 bytes)
short: MF：UNIX 上按 64 位处理指针和 RETURN-CODE
state: merged
priority: high
size: S
estimate_h: 6
owner: runtime-engineer
worktree: ../koopa-rs-t0987-p64
branch: t0987-p64-unix
depends: [T0985, T0967, T0968]
claims: [rules of directives (P64, NOP64, RTNCODE-SIZE), layouts of POINTER and PROCEDURE-POINTER, RETURN-CODE]
progress: 100
batch: 296
---

## Brief

Evidence and rule proposal: tasks/T0985 and docs/evidence/micro-focus.md#mf-p64-default (branch t0985-p64, 9bb6cfde1). platform = unix: P64 unless COBMODE=32 (a setting of the description or NOP64); windows and Server Express: NOP64; no platform: refused only where the size of an address matters (LENGTH OF, a layout shown or passed, RETURN-CODE beyond 4 bytes), the message says to set platform. Run, compiled, Java; check. Guide: who is affected, old, new, what to do. Correct option-effects.md, README note 20, semantic-rules.md, status.md (en, zh, ja). Copy the 14 pages from ~/.cobaltite/patches/batch294/reference/visual-cobol-12.0-eclux-en to reference/ (SHA256SUMS, S3).

## Log

- 2026-12-29 10:53 Code, tests, rows and docs written; never compiled (no machine). Only rustfmt read the files and the check of rows and pages ran (0 findings). Patch: ~/.cobaltite/patches/batch295/t0987.patch.
- Rows: design/cases/mf-p64.tsv (25, MDR-507 to 532 without 521), page design/mf-p64.md. Their `run` = yes and state ok are what is expected, not seen.
- 2026-12-29 11:10 Return 1 worked in, still never compiled. Every sender to RETURN-CODE is compared or refused (a temporary of 31 digits for characters, edited items, functions, SET, PERFORM VARYING, STOP RUN with RM); groups to and from it refused; INITIALIZE of what redefines a pointer refused. Rows MDR-556 to 559. Existing tests which count 4 bytes changed to NOP64 or a rule file with 4: micro_focus.rs (interp, java), micro_focus_prototypes.rs, sql.rs, files_and_calls.rs, call_cases.rs, compile/hostfd-set-mf.cbl. Patch new; t1029.patch applies on it.
- 2026-12-29 11:14 The stack of T0987 and T1029 on ae628e5c8 (worktree ../koopa-rs-t0987-stack) compiles: `cargo check --locked --workspace --tests`, 0 warnings (dump.rs needed the two new settings). No test ran.
- 2026-12-29 11:22 Return 2 worked in after that check, so not compiled: RETURN-CODE BY CONTENT and BY VALUE refused (MDR-560); the guide names long characters and character functions with a remedy (through PIC S9(18) COMP-5, as S9(9) would cut before the comparison); compile programs return-code-untold-{,function-,set-}mf. Patch new.
- 2026-12-29 11:41 Line of review 3 done: NOP64 in `code` of java/tests/objects.rs, unused V removed from return-code-untold-set-mf.cbl; patch and stack refreshed, still never compiled. Existing tests searched by script for a pointer in a group, one redefining or redefined, and LENGTH OF one: every place which would now refuse already has NOP64, a rule with 4 bytes or a platform (mf_hostfd runs with platform unix; cics.rs and sql/cases.rs run them with the IBM dialect; statements which only set, compare or INITIALIZE pointers are not refused). To do after the run: MDR-556 names return-code-untold-mf, -function-mf, -set-mf and return_code_of_a_size_not_told_hrcdrhcdir5s, compiled and java `yes`. The common run includes `-p cobaltite-java --test objects`.
- 2026-12-29 14:27 Return of review 4 worked in: 11f3d870c on dee7a0a71 (branch t0880-tree-295). Guide (en, zh, ja) with both silent changes, old, new, remedy and tested examples; LITVAL-SIZE with its remedy; Java compares each round of PERFORM VARYING RETURN-CODE without a platform; rows MDR-570, 575, 576.
- Tests which dee7a0a71 itself had left red and which were not run then, corrected in 11f3d870c: flow_trace (known.tsv), three_ways (3 ids changed, 9 programs of java/tests/sql.rs lost), compile `call_convention_1024_refused_when_compiling`.
- Not run on it: NIST with its flow comparison (the same known.tsv), the whole crates, golden.

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).

## Time

- 2026-12-29 10:41 → 10:49 runtime-engineer
- 2026-12-29 10:54 → 11:10 runtime-engineer
- 2026-12-29 11:11 → 11:23 runtime-engineer

- 2026-12-29 13:50 → 2026-12-29 14:27 runtime-engineer (return 4; shared with T1123)

## Result

State: code written, nothing built or tested, not committed.

Commands: `cargo check --locked --workspace --tests`; `-p cobaltite-rules -p cobaltite-semantics -p cobaltite-ir -p cobaltite-interp -p cobaltite-java -p cobaltite-graph -p cobaltite-backend`; `-p cobaltite-cli --test guide_directives --test compile --test graph --test graph_cases --test check_for --test call_cases --test library_routines --test rules --test json`; `COBALTITE_GOLDEN=full … -p cobaltite-cli --test three_ways`; commit; `tools/dev/precheck.sh ae628e5c8`.

Affected (docs/using/directives.md, "The size of pointers and RETURN-CODE", example in guide_directives.rs):
- platform = "unix" without P64, level 16 on or none: pointers and RETURN-CODE have 8 bytes, groups with a pointer are longer, DISPLAY RETURN-CODE has 18 digits, LITVAL-SIZE is refused. 32-bit programs: NOP64.
- no platform: programs in which the size shows are refused, also a group moved to RETURN-CODE or RETURN-CODE to a group, characters of more than 31 or of a function moved to it, and INITIALIZE of what redefines a pointer.
- no platform: a RETURN-CODE beyond 4 bytes stops the run at its statement; it was cut to the low 4 bytes.
- no platform: DISPLAY RETURN-CODE, MOVE of it to characters and WRITE FROM it go on with a warning in check, run, compile and java; check warns once for each record with a pointer.
- docs/using/java-calls.md: its example with RETURN-CODE as an argument needs platform = "windows" or NOP64.

Expect to adjust: tests with platform unix which count 4 bytes, and Micro Focus groups with a pointer without a platform (MQ, prototypes, CICS, library, Java).

## Notes for others

- MDR-521 (`$IF P64 SET`) stays `defect` in rules-to-code.tsv: T1066 changes the same code.
- Without a platform DISPLAY RETURN-CODE keeps 9 digits (P64: 18) with a warning. A MOVE to characters differs in more than leading zeros: PIC X(9) gets 000000005 with 9 digits and 000000000 with 18. And a pointer passed to a parameter which is no POINTER is not found: Known limits of design/mf-p64.md, no row.
- The compiled and Java columns say `read`.
- The SQLCA of HiRDB (semantics resolve.rs) and the pointer size of graph/src/mq.rs take 4 bytes without a platform.

### Research, 2026-12-29

Rows: `design/cases/rules-to-code.tsv`, page `design/rules-to-code.md` (branch t0997-mf-research, ec11c7afc). A row moves with its id into the table of its area, with its case program, when it is coded. MDR-507 to 532; evidence `#mf-p64-default`. The brief is right; the 14 pages of 12.0 are already in reference/. MIF-034 (`P64 SET`, refused) becomes MDR-521.

## Review 1 (RETURN)

T0987 and T1029, by reading. Neither has been compiled, so build and test counts are still needed. I ran small programs only with the old build of 00:53. T0987 was being edited while I read (address_size.rs at 10:56): this is about the tree of about 10:58, and what is added later is unread.

**T0987: RETURN** (/home/demo/Workspaces/koopa-rs-t0987-p64)
1. Wrong result without a word: no platform, characters moved to RETURN-CODE.
   - crates/cobaltite-ir/src/statements.rs, `check_untold_return_code`: only integer literals and numeric items are checked, the rest falls to `_ => {}`.
   - Program: `01 X PIC X(10) VALUE "5000000000".` `MOVE X TO RETURN-CODE`, also `MOVE "5000000000" TO RETURN-CODE`. The old build cuts both without a platform and keeps both with P64 on UNIX. By reading, the new code still cuts them without a message.
   - The guide says that a RETURN-CODE beyond 4 bytes is refused. Page HRCDRHCDIR5S (S9(18) COMP).
   - By reading only: a literal with decimals (5000000000.5) and numeric-edited items take the same way.
2. No tests for the code just added: the warning `check.layout.return-code` (DISPLAY; MOVE to PIC X; WRITE FROM) in check, run, compile and java, and the refusal of MOVE RETURN-CODE to a group (address_size.rs, `moved`). No test file names either.

Old and new are told in en, zh and ja for platform unix (remedy NOP64) and for no platform. The refusal and both outputs have a tested example, only with `run`.

Do the three ways agree on sizes? By reading, yes: a caller of 4 bytes gets the low 4 of 8 in run, compiled and Java. No new test shows it, and the rows say `read`. `three_ways` runs Micro Focus programs with platform unix, so its full run compares the 8-byte sizes. NOP64 only where a program sets it; Windows and no platform are not compared there. Please run it with COBALTITE_GOLDEN=full for this batch.

Notes:
- design/mf-p64.md "Known limits" still says that DISPLAY RETURN-CODE only shows 9 digits; now it warns. The task file's Affected and Notes lack the warning and the group refusal.
- Not refused without a platform: INITIALIZE of an item which redefines a pointer, and a LINKAGE group with a pointer laid over a PIC X item, whose later items are then read. Add them to the limits or refuse them.
- `check` warns for each record with a pointer without a platform; the guide does not say so.
- HiRDB SQLCA and graph/src/mq.rs take 4 bytes without a platform; only the ledger says so.

**T1029: RETURN, small** (/home/demo/Workspaces/koopa-rs-t1029-odo)
1. A refusal without a test: ODOSLIDE with the count item behind its **own** table (text "must not be between the start of …", count_items.rs `problem`). `with_odoslide_refused_…` has only the two-table program. With `$SET ODOSLIDE`, `05 T1 PIC X OCCURS 1 TO 3 DEPENDING ON C. 05 C PIC 9 VALUE 3.` and only `DISPLAY 'DONE'`, the old build ran; now it is refused. Page HRLHLHPDF40F, data-name-1.
2. The guide (en, zh, ja) gives the new result and the remedy for ODOSLIDE, but not the old one: such a program ran if no statement used the group or the item's own table. In the old build the two-table program ran and `DISPLAY T1(2) C` showed C as blank, not 3. "With the same text" is also wrong for the own-table case, which has the other text.

The rule itself is supported by the page (general rule 3; "fixed location" with ODOSLIDE). Without ODOSLIDE run is unchanged and check only warns; IBM and GnuCOBOL are unchanged. The refusal is in the shared lowering, so all three ways refuse alike.

Notes:
- TLK-023 (two tables, one count before both) and TLK-022 are tested without ODOSLIDE only at `valid_places_…`; the guide test covers one valid order with it.
- A TYPEDEF copy is told only where it is written; its use is still refused by the older check in lower.rs `count_of`.
- TLK-025 (JSON of such a group) stays `no-test`.

## Review 2 (RETURN)

Verdicts: T1069 RETURN (3 points), T0987 round 2 RETURN (2 small points), T1029 round 2 PASS, T1039 round 3 (1c0b92299) PASS. All by reading; I did not compile or run any of the four. Each still needs its compile and test counts. "Old binary" below is `target/debug/cobaltite` of the main checkout. No project file changed.

**T1069: RETURN** (/home/demo/Workspaces/koopa-rs-t1069-occurs-unbounded; Java and guide entry not counted)
1. **Wrong result without a word: OLDINDEX.** crates/cobaltite-ir/src/lower.rs:1466 refuses an index of 2 bytes only when `occurs.max` is over 65535. For UNBOUNDED `max` is `None`, so nothing is refused.
   - Failing program: `$SET OLDINDEX`, `E PIC X OCCURS 1 TO UNBOUNDED DEPENDING ON N INDEXED BY I`, N = 70000, `SET I TO N`, `DISPLAY E(I)`.
   - `I` should become 4464, and another occurrence is shown. The old binary cuts the index this way with a fixed table of 60000.
   - HRCDRHCDIR4P: at most 65535 occurrences by index. RM sets OLDINDEX too. Refuse it or check at run time, with a row.
2. **Three refusals without a test at their place** (no row, no test found):
   - `CALL ... RETURNING` of such a group, crates/cobaltite-ir/src/calls.rs:734.
   - `USE FOR DEBUGGING ON` such a group, crates/cobaltite-ir/src/debugging.rs:202.
   - "has another such table in it", crates/cobaltite-semantics/src/layout.rs:131. TABLE-480 has only the table inside another one.
3. **MF receiver with the count in it (TABLE-460) is refused before the search is finished.** docs/evidence/README.md says "Not searched yet: the web". Finish the search, then decide whether it becomes a registered unspecified point.

Notes:
- Storage that ends early is compared in run and compiled, for a parameter (TABLE-470, 471) and for an address. The address message has a general interpreter test (pointers.rs:93), but no row has it with UNBOUNDED. Add one with SET ADDRESS OF and one with storage from ALLOCATE that is too short.
- Versions agree with the pages: MF from 3.0; IBM not in 4.2. The 5.1.1 manual has the word; I did not read its rules.
- IBM INITIALIZE refused: supported by p. 360 (6.5).
- `options_dump/hashes.tsv` is still to be regenerated, by the author's log.

**T0987, round 2: RETURN, small** (t0987.patch). Both points of round 1 are answered: every sender to RETURN-CODE is compared or refused, and the warning and the group refusal are tested. ACCEPT, STRING, UNSTRING and INSPECT of RETURN-CODE and its comparison with characters were refused already (old binary).
1. **`CALL ... USING BY CONTENT RETURN-CODE` without a platform is neither refused nor told.** crates/cobaltite-ir/src/calls.rs:970 refuses only BY REFERENCE; the next branch copies 4 bytes. Missed before.
   - With `S9(9) COMP` in the called program and big-endian rules, it gets 7 where P64 gives the high bytes, 0 (your MDR-531 for BY REFERENCE). On little-endian both give the same.
   - With `S9(18)` the run stops at the parameter's end, without naming P64. Refuse it as BY REFERENCE, with a test.
2. **The guide omits programs which now stop:** `MOVE` to RETURN-CODE of characters which can be more than 31 (`PIC X(80)`) or of a character function (`FUNCTION TRIM(X)`). Only design/mf-p64.md and MDR-557 say so. Add them to docs/using/directives.md:551 (en, zh, ja) with the remedy.

Note: `cut_comp_5` is applied before the temporary for functions; run the function case in compiled too. MDR-556 has only an interpreter test, and Java has four of its senders.

**T1029, round 2: PASS** (t1029.patch, on top of T0987). TLK-027 tests the count item behind its own table with ODOSLIDE and ODOOSVS, used and unused. The guide tells the old result and the other text in en, zh and ja.

**T1039, round 3: PASS** (1c0b92299)
- `no_longer_open` / `noLongerOpen` is the only place which removes an open cursor. I searched both languages: 4 callers each, the same ones (settled CLOSE, CLOSE, failed OPEN, error of a row fetched ahead).
- A statement prepared again meanwhile is not released (`stale`).
- The returned case is tested with COMMIT and ROLLBACK, MODE=ORACLE and ANSI, each also without the option, and with PREPARE before the CLOSE. PST-360 and PST-361 cover the database.
- PST-332 to 361 are in an ignored test which needs Oracle: the count must come from a run with the database.
- Note: the row in docs/using/input/databases.md:469 (en, zh, ja) names tests up to PST347; add PST360 and PST361.

Proposed line for cases.md: "A limit asked from the greatest number of occurrences: what does it do where there is none (UNBOUNDED)?"

## Review 3 (PASS)

T0987, second round (t0987.patch): **RETURN**, for one existing test that will be red. Both points of review 2 are answered correctly.

By reading only: nothing was compiled and none of its tests ran. I ran small programs with the old main binary. The patch applies on ae628e5c8, and t1029.patch applies on top. The result is the same as the files in `koopa-rs-t0987-stack`.

**Holds up**
1. `crates/cobaltite-java/tests/objects.rs:2185`, the program `code`, which the patch does not touch.
   - It has `$set ooctrl(-w)` and `move 3 to return-code invoke C "two" using return-code return-code`, with `Dialect::MicroFocus` and no platform.
   - INVOKE passes its arguments through `argument_of` (`ir/src/objects.rs:1301`), which now refuses with "RETURN-CODE as an argument BY REFERENCE". So `interpreted_by` panics at `unwrap`; the test expects `+0000000005` and then "gets RETURN-CODE BY REFERENCE twice, and Java copies it".
   - The refusal itself is right. Fix: add `NOP64` to the `$set` of that program, as was done in `micro_focus.rs`.
   - Missed before: BY REFERENCE was already refused in round 1.
   - I found no other existing test that passes RETURN-CODE as an argument without a platform or `NOP64`. `call_cases` now has `address = 4`; the ones in `files_and_calls.rs` and `micro_focus.rs` are set. I did not search in the same way for tests with a pointer in a group.

**Points of review 2, checked**
- **BY CONTENT and BY VALUE:** both are refused before anything runs, in the shared lowering, so for run, compiled and Java alike. Both are tested at their place (`micro_focus_p64.rs:103-104`, MDR-560). `RETURN-CODE(1:4)` gives no way round it: the old binary already refuses it.
- **Guide:** en, zh and ja name characters which can be more than 31 (`PIC X(80)`) and character functions (`FUNCTION TRIM(X)`), with the remedy through `PIC S9(18) COMP-5`. The remedy has a test for a value that fits and one that does not. The old binary also runs its first step, `MOVE FUNCTION TRIM(...)` to `PIC S9(18) COMP-5`.
- **MDR-556 and the function case in compiled:** the numeric function goes to the 31-digit temporary, then through `move_to`, which compares it. `return-code-untold-{,function-,set-}mf` cover characters, a function and SET in run and compiled. Their expected lines agree with the messages in the code, and the harness accepts the new warning.
- **Compile errors:** none found in what was added after the check of 11:14 (`argument_of`, `value_argument`, the new tests). That check does not cover these lines, so it has to be repeated.

**Notes**
- MDR-556 still has `read` for compiled and Java and names only the interpreter test. Name the three compile programs and `return_code_of_a_size_not_told_hrcdrhcdir5s` (Java) there once they have run.
- `return-code-untold-set-mf.cbl` declares `V`, which it does not use.
- MDR-556 to 560 are not used in batch294, main or the other `koopa-rs-t*` worktrees.

With the `NOP64` in `objects.rs` I have no objection left. That one line needs no third review, only the compile and test counts, which must include `-p cobaltite-java --test objects`.

Proposed line for `cases.md`: "A new refusal in a shared function (`argument_of`): search the existing tests of every statement which uses it (INVOKE beside CALL), not only those of the statement of the task."

## Review 4 (RETURN)

dee7a0a71:
- **T0880, T1059, T1031, T1029: PASS.**
- **T0987: RETURN, docs only.** The guide leaves out programs with `platform = "unix"` which now silently get another result.

I read the code and tried a few programs with main's older binary. I did not compile or run the new commit. The task file says golden, three_ways, NIST and whole crates were not run.

**1. Points of the last return: all five answered**
- **DEPENDING ON (DFL-768, 769):** a write of the group ends earlier writes only up to the least number of occurrences. With the count item in the group it ends all. Both follow HRLHLHPDF40F.
- **MOVE nested in ON SIZE ERROR, AT END or WHEN (DFL-770, 771):** only the statement of the use itself is looked at. By reading, `ADD T(1) TO T(2)` keeps its read of T(1), but it has no row.
- **CEE… with OMITTED (DFL-772, 773):** the earlier value stays possible. The PDF of the 6.4 Programming Guide has the sentence ("not altered if the service is…").
- **EXEC SQL for IBM (DFL-774 to 776) and an unknown where the register is not named (DFL-775, 777):** both are in the code and in the English graph docs.
- **MDR-570 to 574:** the double ids are gone.

**2. Changed expectations: each rests on its page, not on our output**
- **DFL-082, 360, 361 and `literal_dynamic_sql`:** p. 509, "After execution of SQL statements, the content of the RETURN-CODE special register might not be valid". I found that sentence in the PDF.
- **DFL-637, 764 (`update`):** HRLHLHDPF602 (ED 2.1 en) says the storage of the returning item "is allocated in the activating source unit". DFL-076 has the same for INVOKE.
- **Tests in graph.rs:**
  - `mq_calls`: the code cites the MQ reference, p. 201. I did not open that page.
  - `json_after_a_variable_table`: "at the start of the operation", HRLHLHPDF40F.
  - `tables_and_columns_left_out` only filters `return-code` out; DFL-774 to 777 cover it.
- **The two REACHES:** both were false. In data.cbl elements 1 and 2 are different bytes. In kills.cbl `MOVE … TO BUF` writes all 8 bytes in between.

**3. T0987 and T1029: what the guide tells**

Without `platform`, docs/using/directives.md:733-736 tells who, the message and the remedy. T1029 is told too, and a guide test runs its remedies.

**Point 1 (holds up): `platform = "unix"` without `P64`.** Line 733 names only longer groups, 18 digits in `DISPLAY` and `LITVAL-SIZE`. Two silent changes are missing in en, zh and ja:
- **`CALL "S" USING RETURN-CODE` with a parameter `PIC S9(9) COMP`:** the called program now gets 0 for a small value. With 4 bytes it got the value. The author's own row MDR-531 says so ("the high 4 bytes, 0 for a small value").
  - The result is right by HRCDRHCDIR5S.
  - To do: describe the parameter as `PIC S9(18) COMP`, or set `NOP64` or `RTNCODE-SIZE"4"`.
- **`MOVE RETURN-CODE TO` a `PIC X(9)`:** gives `000000000` where it gave `000000012`. I tried value 12 on the older binary, with and without `$SET P64`. Line 735 tells this only for programs without `platform`, and there is no warning with one.
  - To do: move it to a numeric item first.
- **Correction:** add both to "Who gets another result" with old, new and remedy, each with a tested example.
- **Marks:** C 4 (the guide leaves out a silent change), M 0, R 6 (special MF form), G 0, U 6 = 30. The score is low, but the rule on `Affected` sends such a report back. It is a few lines.

**Point 2 (does not hold up): `cobaltite java` refuses every PERFORM VARYING RETURN-CODE without a platform** (java/src/statements.rs:2095).
- Yes, this is valid code refused. `PERFORM B VARYING RETURN-CODE FROM 1 BY 1 UNTIL RETURN-CODE > 3` was translated before to a plain, right loop. `run` still executes it and stops only beyond 4 bytes.
- It is refused at translation, with a clear message and a test, and the guide names it. It says "set the platform" only for the MOVE before it, so put the remedy behind this sentence too.
- **Better later:** compare in each round, as `run` does.
- **Marks:** C 6, M 0, R 6, G 0, U 6 = 36.

**Point 3 (note): MDR-570 claims too much.** It lists PERFORM VARYING with `yes` for Java, which refuses it. It also has `yes` for compiled, but the three compile programs named cover characters, a function and SET. Give PERFORM VARYING a row of its own.
- **Marks:** C 0, M 0, R 6, G 0, U 6 = 18.

**Point 4 (note): `LITVAL-SIZE` "is refused" has no remedy of its own in line 733.** Say: take it out, or `NOP64` for 32-bit programs.
- **Marks:** C 0, M 0, R 6, G 0, U 6 = 18.

**Proposed line for cases.md:** "A default that changes with the platform: list what changes silently for those who have set the platform (arguments by reference, moves to shorter items), not only what is refused for those who have not."

No older defects for found.md. I changed no project file.

## Review 5 (PASS)

**11f3d870c (T0987): PASS.** By reading; I compiled and ran nothing. The author names no test counts; his log says NIST with its flow comparison, the whole crates and golden have not run on it.

1. **First review: all four points answered.** The guide (en, zh, ja) has both silent changes with old value, new value and remedy, and `guide_directives.rs` runs each. `LITVAL-SIZE` has its remedy. PERFORM VARYING has its own row (MDR-575), and MDR-570 no longer claims it.
2. **Java's PERFORM VARYING RETURN-CODE: same as run.** FROM and each step are cut at the point, compared with 4 bytes and stopped with run's text (`statements.rs:2094-2165`). `limit` is off there, so the sum is not taken as an `int` too early. Tests cover both ends (2147483647 BY 1, -2147483648 BY -1), AFTER, TEST AFTER and decimals in FROM. There is no test for decimals in BY; by reading it is right.
3. **Corrected expectations: none was only made green.**
   - `call_convention_1024`: NOP64 gives the 4 bytes which the message names (HRCDRHCDIR5S). Without a platform the size is not told.
   - `known.tsv`: lines only go or get narrower, and the test compares with the run, so a defect still there would fail. `a_lost_read_of_a_count` now takes the read out itself and expects the finding, which is stricter.
   - `three_ways`: three new ids with the causes unchanged. The nine programs of `sql.rs` come back by a platform setting in the test; their expected results are untouched.

**Before the push:** NIST uses the same `known.tsv`. The removed line `depending-on read SEARCH working-storage|linkage` was for all programs (`*`), so a NIST program could still need it. Read that comparison in the full test.
