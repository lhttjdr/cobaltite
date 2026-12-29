---
id: T0987
title: Micro Focus: with platform unix P64 is the default (pointers and RETURN-CODE of 8 bytes)
short: MF：UNIX 上按 64 位处理指针和 RETURN-CODE
state: running
priority: high
size: S
estimate_h: 6
owner: runtime-engineer
worktree: ../koopa-rs-t0987-p64
branch: t0987-p64-unix
depends: [T0985, T0967, T0968]
claims: [rules of directives (P64, NOP64, RTNCODE-SIZE), layouts of POINTER and PROCEDURE-POINTER, RETURN-CODE]
progress: 80
batch: 295
---

## Brief

Evidence and rule proposal: tasks/T0985 and docs/evidence/micro-focus.md#mf-p64-default (branch t0985-p64, 9bb6cfde1). platform = unix: P64 unless COBMODE=32 (a setting of the description or NOP64); windows and Server Express: NOP64; no platform: refused only where the size of an address matters (LENGTH OF, a layout shown or passed, RETURN-CODE beyond 4 bytes), the message says to set platform. Run, compiled, Java; check. Guide: who is affected, old, new, what to do. Correct option-effects.md, README note 20, semantic-rules.md, status.md (en, zh, ja). Copy the 14 pages from ~/.cobaltite/patches/batch294/reference/visual-cobol-12.0-eclux-en to reference/ (SHA256SUMS, S3).

## Log

- 2026-12-29 10:53 Code, tests, rows and docs written; never compiled (no machine). Only rustfmt read the files and the check of rows and pages ran (0 findings). Patch: ~/.cobaltite/patches/batch295/t0987.patch.
- Rows: design/cases/mf-p64.tsv (25, MDR-507 to 532 without 521), page design/mf-p64.md. Their `run` = yes and state ok are what is expected, not seen.
- 2026-12-29 11:10 Return 1 worked in, still never compiled. Every sender to RETURN-CODE is compared or refused (a temporary of 31 digits for characters, edited items, functions, SET, PERFORM VARYING, STOP RUN with RM); groups to and from it refused; INITIALIZE of what redefines a pointer refused. Rows MDR-556 to 559. Existing tests which count 4 bytes changed to NOP64 or a rule file with 4: micro_focus.rs (interp, java), micro_focus_prototypes.rs, sql.rs, files_and_calls.rs, call_cases.rs, compile/hostfd-set-mf.cbl. Patch new; t1029.patch applies on it.
- 2026-12-29 11:14 The stack of T0987 and T1029 on ae628e5c8 (worktree ../koopa-rs-t0987-stack) compiles: `cargo check --locked --workspace --tests`, 0 warnings (dump.rs needed the two new settings). No test ran.
- 2026-12-29 11:22 Return 2 worked in after that check, so not compiled: RETURN-CODE BY CONTENT and BY VALUE refused (MDR-560); the guide names long characters and character functions with a remedy (through PIC S9(18) COMP-5, as S9(9) would cut before the comparison); compile programs return-code-untold-{,function-,set-}mf. Patch new.

## Time

- 2026-12-29 10:41 → 10:49 runtime-engineer
- 2026-12-29 10:54 → 11:10 runtime-engineer
- 2026-12-29 11:11 → 11:23 runtime-engineer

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
