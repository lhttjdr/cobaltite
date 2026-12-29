---
id: T1029
title: Micro Focus: a count item behind a variable table is accepted without a word
short: MF：计数项位于变长表之后
state: merged
priority: medium
size: S
estimate_h: 2
owner: runtime-engineer
worktree: ../koopa-rs-t1029-odo
branch: t1029-count-item
depends: [T0989]
claims: [crates/cobaltite-semantics]
progress: 100
batch: 296
---

## Brief

HRLHLHPDF40F general rule 3 forbids an object of DEPENDING ON behind a variable table; only JSON statements refuse it inside the group (JOD-066). Decision of the PM: programs which run today go on running; check and strict mode report it with the page. Rows first.

## Log

- 2026-12-29 10:53 Code, tests, rows and docs written; never compiled (no machine). Only rustfmt read the files and the check of rows and pages ran (0 findings). Patch: ~/.cobaltite/patches/batch295/t1029.patch; it applies on top of T0987.
- Rows: TLK-015 to 024 and 026 in design/cases/tables-and-linkage.tsv; `yes` and ok are what is expected, not seen. TLK-025 (JSON) stays in rules-to-code.tsv, no-test.
- 2026-12-29 11:10 Return 1 worked in, still never compiled: test and row TLK-027 for the own table with ODOSLIDE and ODOOSVS; the guide tells the old result and the other text, tested in guide_directives.rs. Patch new.
- 2026-12-29 11:14 Compiles on top of T0987 with 0 warnings; no test ran. Review 2: PASS.

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).

## Time

- 2026-12-29 10:49 → 10:53 runtime-engineer
- 2026-12-29 11:04 → 11:08 runtime-engineer

## Result

State: code written, nothing built or tested, not committed.

Commands: `cargo check --locked --workspace --tests`; `-p cobaltite-semantics`; `-p cobaltite-interp`; `-p cobaltite-cli --test check_for --test guide_directives --test json --test lint`; `-p cobaltite-rules --test design_cases --test manual_pages --test docs_contents`; commit; `tools/dev/precheck.sh 5559e3ed1`.

Affected (docs/using/directives.md, "A count item after a variable-length table", example in guide_directives.rs):
- With ODOSLIDE or ODOOSVS a program with such a count item is refused; before, one ran if no statement used the group or the item's own table, and the count item was shown as a space. Remedy: the count item before the first variable table, or in a record of its own.
- Without ODOSLIDE: only a warning of check (`check.layout.count-item`); exit code and run as before.

## Notes for others


### Research, 2026-12-29

Rows: `design/cases/rules-to-code.tsv`, page `design/rules-to-code.md` (branch t0997-mf-research, 3bf273d43). A row moves with its id into the table of its area, with its case program, when it is coded. TLK-015 to 026, not NUM: the table for OCCURS is TLK; evidence `#mf-count-item-place`. There is a second rule: the count item must not stand between its own table and the end of the record. run goes on with NOODOSLIDE, check warns.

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

## Review 2 (PASS)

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
