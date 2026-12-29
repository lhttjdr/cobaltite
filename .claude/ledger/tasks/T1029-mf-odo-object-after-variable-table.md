---
id: T1029
title: Micro Focus: a count item behind a variable table is accepted without a word
short: MF：计数项位于变长表之后
state: running
priority: medium
size: S
estimate_h: 2
owner: runtime-engineer
worktree: ../koopa-rs-t1029-odo
branch: t1029-count-item
depends: [T0989]
claims: [crates/cobaltite-semantics]
progress: 70
batch: 295
---

## Brief

HRLHLHPDF40F general rule 3 forbids an object of DEPENDING ON behind a variable table; only JSON statements refuse it inside the group (JOD-066). Decision of the PM: programs which run today go on running; check and strict mode report it with the page. Rows first.

## Log

- 2026-12-29 10:53 Code, tests, rows and docs written; never compiled (no machine). Only rustfmt read the files and the check of rows and pages ran (0 findings). Patch: ~/.cobaltite/patches/batch295/t1029.patch; it applies on top of T0987.
- Rows: TLK-015 to 024 and 026 in design/cases/tables-and-linkage.tsv; `yes` and ok are what is expected, not seen. TLK-025 (JSON) stays in rules-to-code.tsv, no-test.

## Time

- 2026-12-29 10:49 → 10:53 runtime-engineer

## Result

State: code written, nothing built or tested, not committed.

Commands: `cargo check --locked --workspace --tests`; `-p cobaltite-semantics`; `-p cobaltite-interp`; `-p cobaltite-cli --test check_for --test guide_directives --test json --test lint`; `-p cobaltite-rules --test design_cases --test manual_pages --test docs_contents`; commit; `tools/dev/precheck.sh 5559e3ed1`.

Affected (docs/using/directives.md, "A count item after a variable-length table", example in guide_directives.rs):
- With ODOSLIDE or ODOOSVS a program with such a count item is refused; the build of 00:53 ran one with elementary uses of the table. Remedy: the count item before the first variable table, or in a record of its own.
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
