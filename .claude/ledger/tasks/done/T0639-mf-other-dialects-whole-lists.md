---
id: T0639
title: "Micro Focus: OSVS, DOSVS, VSC2x, COBOL37x, ENTCOBOL, MVS, OS390, BS2000, ISO2002 do not reset FLAGSTD, PROGID-COMMENT (six: COMS85), which their lists name"
owner: runtime-engineer
priority: high
size: S
estimate_h: 0.5
actual_min: 0
progress: 100
updated: 2026-12-26 20:43
state: merged
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0721-printer-unix
branch: t0755-assign-names
depends: T0636
claims: crates/cobaltite-grammars/src/dialects.rs (DIALECT_WORDS), crates/cobaltite-parser/tests/dialects.rs, docs dialects/compatibility/options.md
---

## Brief

Left by T0636 (tasks/T0636-*.md, table and Open). Set each DIALECT from its own list by level, as done there for MF and ANS85, and compare the whole list of each with its pages in the versions held. Also: ANS85 of 12.0 not read; the MFCOMMENT/SOURCEFORMAT readers use the 11.0 list at level 11 (Server Express 2.x) too. Medium: only an earlier setting before DIALECT shows it, mostly in flagging.

## Time

- 2026-12-26 20:04 → 2026-12-26 20:23 runtime-engineer (counted in T0755)

## Notes for others
- 2026-12-26 04:04 pm: created from T0636.
- 2026-12-26 04:07 pm: from the review of T0636: DIALECT"ANS85" FLAG"x" FLAGAS"S" reports by both FLAG and FLAGSTD, HRCDRHCDIR3E says to use only one: settle it here.
- 2026-12-26 16:57 pm: raised to high by the user (Micro Focus strict mode and differences between versions).

## Log

- 2026-12-26 20:23 runtime-engineer: code, tests and docs written, patch made; blocked: needs EC2.

- 2026-12-27 02:55 pm: merged with batch 283, main d97682a06.

## Result

Uncommitted on 3a48bace3; patch C:/Users/lhttjdr/.cobaltite/patches/T0755.patch (T0755 and T0639 together, 21 files). Nothing compiled or tested; only the syntax was read by rustfmt. EC2 commands and new tests: Result of T0755.

- Each DIALECT sets the whole list of its version. The grammars take it from the data lists of crates/cobaltite-rules/src/options.rs (`micro_focus_dialect_at`); DIALECT_WORDS is gone. New list for level 11: `CYADIR_DIALECTS`.
- MFCOMMENT, SOURCEFORMAT and the character readers use the list of the version, level 11 too.
- FLAG with FLAGSTD is refused with FLAGAS"S" or "E" (HRCDRHCDIR3E). This refuses programs accepted before; DIALECT"ANS85" FLAG"x" FLAGAS"S" needs NOFLAGSTD.
- 12.0 read, ANS85 too (edh1742953110263): the same word directives as 11.0. ENTCOBOL and OSVS list a few directives more (DISPLAY-PICU"ANSI", EXITPROGRAM"ANSI", NORMFILEERRORS, …); not added to the data, without effect while both dialects are refused.
- 2026-12-26 20:24 pm: written, not compiled; review of the patch started; tests in the next round (batch 283).

### Review

2026-12-26 reviewer: RETURN (small), patch T0755.patch on 3a48bace3, by reading only; nothing compiled.

1. crates/cobaltite-rules/src/options.rs, about 1545 to 1567: the refusal of FLAG with FLAGSTD is decided after each directive, not on what holds at the end. `FLAG"OSVS" FLAGAS"S" FLAGSTD"H" NOFLAG` and `DIALECT"ANS85" FLAG"ANS85" FLAGAS"S" NOFLAGSTD` end with one of the two, yet are refused, with the advice to give what is given; so is a pair in cobol.dir which `$SET NOFLAGSTD` ends. Decide it once the directives before the program are read, and test a later NO form in one line and from cobol.dir with $SET.

The page (HRCDRHCDIR3E; cyadir of 2.2 SP1): "FLAG and FLAGSTD provide similar functionality and thus only one can be used". It names neither an error nor a reset, so a refusal is right; that the pair is forbidden is stated, so a plain refusal is enough. DIALECT"ANS85" FLAG"x" without FLAGAS"S" or "E" is still accepted.

In order: the ten lists of CYADIR_DIALECTS agree with cyadir of 2.2 SP1 item by item (compared by script), but for the slips the comment names; the list of a DIALECT is applied in order, later directives win, an earlier FLAG or FLAGSTD ends by the list. No compile error seen.
Not checked: each list of 12.0 against its page, and each directive of every list against what run knows.
Before the merge: reference/SHA256SUMS lacks the 15 new pages of 12.0.
- 2026-12-26 20:30 pm: review RETURN, small; fixes sent, no box.

### After the review, 2026-12-26 20:43 runtime-engineer (time counted in T0762)

- FLAG with FLAGSTD is decided on what holds once all directives before the program are read (`Settings::flags_by_both`, asked by `OptionsSoFar::of_unit` of cobaltite-semantics), told once; FLAG can be anywhere (ANYWHERE in options.rs), so after each directive inside a program too.
- Tests: rules micro_focus_flags_as_errors (NOFLAGSTD, NOFLAG, NOFLAGAS after the pair on one line); semantics options flag_with_flagstd_after_all_directives_hrcdrhcdir3e (cobol.dir ended by $SET NOFLAGSTD or NOFLAG; the pair over cobol.dir and $SET; inside a program). In T0755.patch.
- 2026-12-26 20:43 pm: patch in review; tests in the next EC2 round (golden full for T0762, hashes.tsv regenerated).

2026-12-26 reviewer, second pass of T0755.patch, by reading: PASS. FLAG with FLAGSTD is judged after all directives before a program, and after each line in one; a later NO form, also over cobol.dir, is tested, and the pair is told once. The 15 pages of 12.0 have their SHA256SUMS lines in T0762.patch (sums checked): merge both patches together.
- 2026-12-26 20:50 pm: review PASS; waits for the EC2 round. Merge with T0762 together (SHA256SUMS).
- 2026-12-27 00:45 pm: box up; compile, test, commit.
- 2026-12-27 01:16 pm: committed, tests green; short re-review of what changed.

2026-12-27 reviewer, commits a312588a9 and cbabbc7de against the reviewed patches, by reading: PASS. The check inside a program is unreachable at every level: Settings::take refuses and takes back any directive in a program which changes the settings, but for ASSIGN-PRINTER, PRINT-EXT, SPZERO and DBSPACE, none of which touches FLAG, FLAGAS or FLAGSTD; the rule has no condition on the version, and flags_by_both answers only for Micro Focus. A pair made between two programs is still told at the next one.
- 2026-12-27 01:18 pm: re-review PASS.
