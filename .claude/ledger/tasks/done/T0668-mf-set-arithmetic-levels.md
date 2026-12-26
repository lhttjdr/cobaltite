---
id: T0668
title: Micro Focus - $SET ARITHMETIC refused at every level whose manual forbids it
state: merged
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.15
depends: [T0660]
started: 2026-12-26 19:14
updated: 2026-12-26 20:03
actual_min: 0
progress: 100
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0721-printer-unix
branch: t0721-printer-unix
commits: [3a48bace3]
---

## Brief

cyadir of Server Express 4.0 SP2 says "$SET 不可" for ARITHMETIC too, but the code refuses it in $SET only at levels 16 and 17. Check cyadir of each level and handle it as T0660 does for INTLEVEL (see its Result). Test per level, naming the page; docs in three languages.

## Time

- 2026-12-26 19:31 → 2026-12-26 20:03 runtime-engineer (counted in T0744)

- 2026-12-26 19:14 → 2026-12-26 19:29 runtime-engineer (counted in T0744)

## Log

- 2026-12-26 16:57 pm: raised to high by the user (Micro Focus strict mode and differences between versions).

- 2026-12-26 12:06 pm: created from T0660 (Open).
- 2026-12-26 19:29 runtime-engineer: still missing in ad5b73d12 (`arithmetic_not_in_set`, levels 16 and 17 only). Written, nothing compiled or run. blocked: needs EC2, with T0744.

- 2026-12-26 20:03 runtime-engineer: findings of the review done and committed with the rest, 3a48bace3, on the tip of batch282 (d8876ecd1). Green on EC2: check without warnings; rules 226 and 1 failed in a new test (golden full), its lib then 88 of 88 after a correction of that test only; semantics and lint 271; interp 308 (8 files); java 124 (3 files); cli 52 (compile, unspecified, lint). New tests seen by name as passed. progress 90: tests done, re-review open.

- 2026-12-27 02:55 pm: merged with batch 283, main d97682a06.

## Result

In the patch of T0744 (same worktree); its Result has the EC2 commands.

- Pages: "$SET: No" in the System Reference of 1994 and in cyadir of Object COBOL 4.1 and Server Express 1.0 to 5.1; HRCDRHCDIR1A has "不可" in 2.2 and 2.2 Update 1, "初期" in 2.1 and from 2.2 Update 2 on. Levels 13 to 15 have no page here: inferred from 12 and 16.
- Done as for INTLEVEL: up to 2.2 Update 1, 2.1 excepted, a value which changes something is refused in $SET; one which changes nothing, as "MF", is taken with the warning PRT003. Outside the source all are taken.
- Behaviour changes: `$SET ARITHMETIC"OSVS"` and the like at levels up to 15 ran before and are refused now. `$SET ARITHMETIC"MF"` at 2.2 and 2.2 Update 1 was refused and is now taken with the warning.
- 2.3 and later, 2.3J too, do not change.
- lint.md PRT003 is reworded here in three languages; T0669 item 2 names the same line.

## Review

2026-12-26 19:35 reviewer: RETURN. The behaviour is right; its evidence is not. By reading only; nothing compiled or run.

1. "Levels 13 to 15 have no page here" is wrong. No registered point is needed: pages here settle 14 and 15, and 13 lies between 12 and 14, all "No".
   - Level 14: reference/micro-focus/reuze-developer-6.0d/t0424/rhcdir1a.htm, "$SET: No". Its table of words goes up to 14 (dialect-versions.md, line 403).
   - Level 15, 6.0 with service pack 1 (dialect-versions.md, line 222): HRCDRHCDIR1A in reference/micro-focus/studio-enterprise-edition-6.0-sp1-unix/SEUX60SP1.chm, "$SET: No". The page is whole though the CHM is cut; read with `hh.exe -decompile`. The book itself names no level above 12 (evidence/micro-focus.md, "intrinsic functions of levels 13 to 15").
   - Without them the inference would not have held: level 16 has both answers, 2.1 "初期" and 2.2 "不可", so "what 12 and 16 both have" settles nothing.
   - To correct: the comment of `arithmetic_not_in_set` and the constant ARITHMETIC_NOT_IN_SET, whose message names no page for 13 to 15 (options.rs, about 669 to 680); the comment of the test `micro_focus_arithmetic_not_in_set_cyadir_hrcdrhcdir1a` ("of which no page is here"); the row "Levels 13 to 15" of the table in options.md; the ARITHMETIC item of evidence/micro-focus.md; PRT003 in lint.md and lib.rs. Docs in three languages. Store the extracted page beside the CHM, with its line in sources.tsv.
2. Levels tested: 13 and 15 in options.rs, 14 in micro_focus_defaults.rs, which reaches the refusal by a program. Enough.

Right as it is: "No" in cyadir of the versions read (Object COBOL 4.1, Developer Suite 4.1.40, Server Express 2.0, 2.0.11 SP1, 2.2 SP1), 不可 in 2.2 and 2.2 Update 1, 初期 in 2.1 and 2.2 Update 2 to 4.0, 最初の行 from 5.0. A value which changes nothing is taken with PRT003, as T0660 did for INTLEVEL. No task ids were added to the docs; those in the changed lines were there.

After the review (3a48bace3): levels 14 (rhcdir1a of REUZE Developer 6.0d) and 15 (HRCDRHCDIR1A of Studio Enterprise Edition 6.0 SP1) are cited in the message, comments, PRT003 and docs; only 13 is inferred, from 12 and 14. HRCDRHCDIR1A.html was extracted with hh.exe into reference/micro-focus/studio-enterprise-edition-6.0-sp1-unix of the main checkout, with its row in sources.tsv; SHA256SUMS (2 lines) and reference/README.md are in the commit. This replaces the line on levels 13 to 15 above.

2026-12-26 20:04 reviewer, re-review of 3a48bace3 (findings and their fixes only, by reading): PASS. The message, comments, PRT003 and docs cite levels 14 and 15; only 13 is inferred, and says so. Level 15 is now reached by a program too. The stored page and sources.tsv match SHA256SUMS.
