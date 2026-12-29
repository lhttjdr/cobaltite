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
progress: 70
batch: 295
---

## Brief

Evidence and rule proposal: tasks/T0985 and docs/evidence/micro-focus.md#mf-p64-default (branch t0985-p64, 9bb6cfde1). platform = unix: P64 unless COBMODE=32 (a setting of the description or NOP64); windows and Server Express: NOP64; no platform: refused only where the size of an address matters (LENGTH OF, a layout shown or passed, RETURN-CODE beyond 4 bytes), the message says to set platform. Run, compiled, Java; check. Guide: who is affected, old, new, what to do. Correct option-effects.md, README note 20, semantic-rules.md, status.md (en, zh, ja). Copy the 14 pages from ~/.cobaltite/patches/batch294/reference/visual-cobol-12.0-eclux-en to reference/ (SHA256SUMS, S3).

## Log

- 2026-12-29 10:53 Code, tests, rows and docs written; never compiled (no machine). Only rustfmt read the files and the check of rows and pages ran (0 findings). Patch: ~/.cobaltite/patches/batch295/t0987.patch.
- Rows: design/cases/mf-p64.tsv (25, MDR-507 to 532 without 521), page design/mf-p64.md. Their `run` = yes and state ok are what is expected, not seen.

## Time

- 2026-12-29 10:41 → 10:49 runtime-engineer
- 2026-12-29 10:54 → (open) runtime-engineer

## Result

State: code written, nothing built or tested, not committed.

Commands: `cargo check --locked --workspace --tests`; `-p cobaltite-rules -p cobaltite-semantics -p cobaltite-ir -p cobaltite-interp -p cobaltite-java -p cobaltite-graph -p cobaltite-backend`; `-p cobaltite-cli --test guide_directives --test compile --test graph --test graph_cases --test check_for --test call_cases --test library_routines --test rules`; commit; `tools/dev/precheck.sh ae628e5c8`.

Affected (docs/using/directives.md, "The size of pointers and RETURN-CODE", example in guide_directives.rs):
- platform = "unix" without P64, level 16 on or none: pointers and RETURN-CODE have 8 bytes, groups with a pointer are longer, DISPLAY RETURN-CODE has 18 digits, LITVAL-SIZE is refused. 32-bit programs: NOP64.
- no platform: programs in which the size shows are refused.

Expect to adjust: tests with platform unix which count 4 bytes, and Micro Focus groups with a pointer without a platform (MQ, prototypes, CICS, library, Java).

## Notes for others

- MDR-521 (`$IF P64 SET`) stays `defect` in rules-to-code.tsv: T1066 changes the same code.
- Without a platform DISPLAY RETURN-CODE keeps 9 digits (P64: 18), and a pointer passed to a parameter which is no POINTER is not found: Known limits of design/mf-p64.md, no row.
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
