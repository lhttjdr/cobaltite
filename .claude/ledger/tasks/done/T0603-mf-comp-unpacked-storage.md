---
id: T0603
title: "COMP"UNPACKED" storage (RM bytes 00h-09h, sign 0Ch/0Dh)"
owner: runtime-engineer
priority: high
size: M
estimate_h: 3
actual_min: 44
progress: 100
state: merged
worktree: ../koopa-rs-t0603-mf-comp-unpacked-storage
branch: t0603-mf-comp-unpacked-storage
depends: T0594 T0597
updated: 2026-12-26 02:19
started: 2026-12-26 01:07
finished: 2026-12-26 02:19
commits: [116da56f2, 7525fff2d, 78ffc9a50, 81994242a]
claims: crates/cobaltite-rules options.rs (COMP texts ~4449/7136/7236), micro_focus_defaults.rs, interp numeric storage for COMP under UNPACKED
---

## Brief

Implement COMP"UNPACKED": one byte per digit 00h-09h, trailing sign byte 0Dh minus / 0Ch plus for signed items, none for unsigned (ldo1742952238637, BKCGCGRMDF, RM/COBOL UG 12 App. C pp. 461-462). Example: -731.24 S9(3)V99 -> 07 03 01 02 04 0D. Reword UDI016 to cover only reading an invalid sign or digit byte, and test that refusal at the default and a non-default level. Evidence: tasks/T0597-mf-comp-unpacked-printer.md (Result) and docs/evidence/micro-focus.md#mf-comp-unpacked-assign-printer (branch t0597-mf-comp-unpacked, 07d1ef498). Tests name the page IDs; docs en/zh/ja; compatibility table; Java same or refused before running.

## Time
- 2026-12-26 01:07 → 01:18 runtime-engineer (11 min)
- 2026-12-26 01:42 → 01:55 runtime-engineer (13 min)
- 2026-12-26 01:55 → 01:59 runtime-engineer (4 min)
- 2026-12-26 02:01 → 02:16 runtime-engineer (15 min)
- 2026-12-26 02:18 → 02:19 runtime-engineer (1 min)

## Log

- 2026-12-26 pm: created from T0597's Result.
- 2026-12-26 01:18 runtime-engineer: read code. Storage exists (Comp::Decimal / Usage::Decimal / Repr::Decimal, RM COMP and COMP2"DECIMAL"). Plan: Comp::Unpacked -> Usage::Unpacked -> Repr::Decimal + Signs::Unpacked (per item, as DIALECT"RM" also sets COMP2"DECIMAL"); invalid digit/sign byte -> Fault::Unpacked -> UDI016 decided with the run policy (thread-local, interp and native); Java refuses programs with COMP"UNPACKED" before running (as COMP_OVERFLOW). Version gate before 2.3U2 already exists (value_missing_at_level). progress 10% (plan of 9 steps).
- 2026-12-26 01:46 runtime-engineer: continued the working tree. Found and fixed: native arithmetic, sort keys, STRING POINTER, XML/JSON and SQL reads replaced UDI016 by the generic 'not a valid number' text (new statements::why_not_read); COMP"UNPACKED" from the DIALECT"RM" list of 2.3U1 is refused (COMP has no parameter there). Tests added at these places and a second compiled program (sort). Docs and evidence rows en/zh/ja corrected. cargo check --workspace --tests: 0 warnings. Tests of the touched crates running on EC2. Touched beyond the claims (needed by the plan): runtime, semantics, ir, native, java, description, graph. progress 80% (left: test results, manual_pages rerun, commit).
- 2026-12-26 01:55 runtime-engineer: tests green, committed 116da56f2. progress 100% (all points of the brief).
- 2026-12-26 01:59 runtime-engineer: open point closed, committed 7525fff2d (on 116da56f2): UDI016 tested in run and compiled programs for XML, JSON, SUPPRESS WHEN ZERO, screen place, SQL host variable (answers path) and MFUFMSG length, each at the default and at unguaranteed; the compiled read of XML-CODE cannot meet it, now an internal error with a comment. Tests: cli compile 20/20, unit_test 8/8 (nothing skipped), rules and native 195/195; check --workspace --tests 0 warnings.
- 2026-12-26 02:16 runtime-engineer: review fixes committed 78ffc9a50 (on 7525fff2d). UDT049 registered and tested at its place at five policies; DISPLAY on the screen of UNPACKED items refused with HRLHLHPDF80D; REDEFINES test; NUMERIC cites RM LR p. 219 (read); evidence, options.md, README Java row, inventory (569 rows, UDT 44), totals (345 points) in en/zh/ja; Unspecified.java regenerated. EC2: rules, ir, interp, java unspecified+micro_focus, cli compile+unspecified: 1572 passed, 0 failed, 6 ignored, 72 result lines; cargo check --workspace --tests 0 warnings.
- 2026-12-26 02:19 runtime-engineer: docs fix 81994242a (on 78ffc9a50): release notes PDFs read, conclusion in evidence/README.md; screens.md names the UNPACKED exception (en/zh/ja). EC2: manual_pages 3/3, docs_contents 3/3.

## Result

- Commit 116da56f2: storage from 2.3U2 on; UDI016 only for reading an invalid digit or sign byte; Java refuses before running; native as run.
- Tests on EC2: rules, runtime, semantics, interp, ir, description, graph, native, java, and cli compile/unspecified/rules/graph: 2651 passed, 0 failed, 8 ignored, 120 of 120 result lines. Compile test rerun with --nocapture: no Skipped. manual_pages 3/3 and unspecified after the last docs edit. cargo check --workspace --tests: 0 warnings.
- Not run: the full suite, golden, NIST, a live Oracle database (sql.rs number() keeps the fault text; no test reads an UNPACKED item there).
- DISPLAY of a signed UNPACKED item is refused as UDT049 at every level; on the screen signed and unsigned ones are refused (HRLHLHPDF80D, format 3), 78ffc9a50. DIALECT"RM" stays refused by ASSIGN-PRINTER"", DEFAULTCALLS"1024", FILETYPE"21".

## Notes for others
- 2026-12-26 00:47 pm: note: T0597 review scopes the COMP"UNPACKED" bytes to 2.3U2 on (UNPACKED parameter from 2.3U2; ED 2.2 names RM/COBOL 2.0 with plus 0Bh); "" spelling from ED 2.3U1, VC from 2.3U2.
- 2026-12-26 01:06 pm: dispatched from origin/main a480da89b.
- 2026-12-26 01:41 pm: agent interrupted when its session ended; changes uncommitted in the worktree. Re-dispatched: continue from the working tree. Box is stopped: do not start it.
- 2026-12-26 01:55 pm: 116da56f2 verified; review dispatched. Author asked for tests of the UDI016 places listed under Open (SQL host variable; compiled XML/JSON, screens, MFUFMSG length).
- 2026-12-26 01:59 pm: 7525fff2d verified (tests of the open places); reviewer asked to include it.

## Review

- 2026-12-26 02:01 rules-reviewer: 116da56f2 + 7525fff2d MUST-FIX (2; no wrong stored value found).
  1. crates/cobaltite-ir/src/statements.rs:1175 (can_show): the refusal of DISPLAY of a signed COMP"UNPACKED" item has no point code, ignores --unspecified, tested only at the default. Site is UDT019, an unregistered "refused" row (docs/unspecified-inventory.tsv:270). Register it (UDT019 or new code), test at default and a non-default level.
  2. docs/evidence/micro-focus.md#mf-comp-unpacked-assign-printer (en/zh/ja) and the search record do not mention DISPLAY or NUMERIC. DISPLAY: HRLHLHPDF80D format 1 "converted to USAGE DISPLAY with separate sign", not where the sign goes. NUMERIC: HRLHLHPDF60H "valid operational sign"; RM/COBOL 12 Language Reference p. 219 (D minus; C, B or F plus depending on configured sign) + UG pp. 318, 462 (0Ch): false for 0Bh is right; cite p. 219 in the test.
  Non-blocking: DISPLAY U AT 0101 (format 3, HRLHLHPDF80D requires USAGE DISPLAY) refuses valid items as "control character 0" (USC039) and shows blanks for spaces without UDI016; no REDEFINES test; compatibility/README.md:885 names only COMP-2; mixed policies change "was asked" text.
- 2026-12-26 02:01 pm: sent back to the author.
- 2026-12-26 02:16 pm: 78ffc9a50 verified; re-review dispatched.
- 2026-12-26 02:18 rules-reviewer: 78ffc9a50 PASS. One doc line before the merge (no re-review): docs/evidence/README.md:1450 + zh/ja "(not opened)": the three Visual COBOL 11.0 release notes PDFs equal reference/micro-focus/visual-cobol-11.0-en/*-release-notes.pdf and do not name UNPACKED or DISPLAY of a signed COMP item; nearest is DISPSIGN (VC for Eclipse p. 9, ED p. 10; ED p. 25 and HRCDRHCDIRA0: mainframe dialects only), so it does not apply to the MF default. Doubts: DISPLAY U(1:3) AT 0101 skips the new check (-> T0596 note); screens.md:70 could name the exception.
- 2026-12-26 02:19 pm: 81994242a (docs only) checked; ready-to-merge.
- 2026-12-26 02:40 pm: merged in batch 277 (main c89bf5c76).
