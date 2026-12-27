---
id: T0705
title: Micro Focus - COMS85 of a dialect is accepted, refused at the communication syntax
state: merged
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.7
actual_min: 8
progress: 100
depends: [T0689, T0690]
started: 2026-12-27 19:16
updated: 2026-12-27 20:43
claims: [crates/cobaltite-rules/src/options.rs]
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0704-mf-directives
branch: t0704-mf-directives
---

## Brief

Row b of the table in section 4 of tasks/T0692-mf-entcobol-four-directives.md (work, tests, page IDs; evidence in sections 1 to 3). option-effects.md line 133 is wrong there.

## Time

- 2026-12-27 19:16 → 19:24 runtime-engineer

## Log

- 2026-12-26 17:59 pm: created from the split of T0692.
- 2026-12-27 19:24 runtime-engineer: written, NOT COMPILED. T0705.patch goes from tree d6a13cbba to a149c63ed. COMS85 is taken from level 13 to 4.0, given directly too, not only by a dialect: MF.toml has the directive there. The program with the communication module is refused (COBCH1895).
- 2026-12-27 19:24 runtime-engineer: MF.toml has the versions of COMS85 already (has = false from VC-5.0); the arm asks it.
- 2026-12-27 19:24 runtime-engineer: two slips of the pages are read as the directives of the neighbouring versions: NONSYMBOL"NATIONAL" as NSYMBOL"NATIONAL", COPYCOMMENT"7" as COPYLISTCOMMENT"7".
- 2026-12-27 19:24 runtime-engineer: rows of hashes.tsv which change, and why: COMS85, and DIALECT"ANS85" (both taken at levels 13 to 19); DIALECT"SAA..." there if COMS85 was the first refused; the combinations after these. Not written by hand.
- 2026-12-27 19:45 runtime-engineer: no change of this task; T0705.patch renewed, as T0704 changed below it: from tree d8ca2723f to 77824c078.
- 2026-12-27 20:09 runtime-engineer: EC2, tree ab7047a42: options::dump differs in 196 options. All texts of both trees compared (13.5 million): direct changes only in COBFSTATCONV, HOSTNUMMOVE and HOSTNUMCOMPARE with "1" and "2", COMS85 and DIALECT"ANS85" (13 to 19 and 2.1 to 4.0 only), the mainframe DIALECTs, their lists, and the new field. Every other option differs only after DIALECT"ANS85", which is taken there now. No unexpected row.
- 2026-12-27 20:43 runtime-engineer: union of the lists on EC2 (tree ab7047a42): check 0 warnings; 14 library crates and 14 test targets of the CLI; 3 failures in all, all of them tests and corrected; those three and cobaltite-rules rerun green. Corrected: the compile case is dialect-ans85-2-3-u2-mf now (4.0 has no known storage rules). The patch has its rows of hashes.tsv; tree f263d9659.

- 2026-12-27 21:43 pm: merged with batch 289, main 3d3c97cf4.

## Result

COMS85 is taken up to 4.0, so DIALECT"ANS85" works in every version from level 12 on; a program with the communication module is refused. option-effects.md has a table of what still blocks the mainframe dialects by version. Tested on EC2.

Note: at 2.1 to 2.2 Update 1 STICKY-LINKAGE without a value also blocks the dialects VSC23, VSC24 and COBOL370 to 372.

## Review

2026-12-27 19:36 reviewer: **PASS**. By reading only; nothing compiled.

- Communication module from level 13 on: a CD is refused, and RECEIVE, SEND, ENABLE, DISABLE, PURGE and ACCEPT MESSAGE COUNT all go through `communication()` (cobaltite-ir, communication.rs), which refuses with the same words. run, compiled and Java share it. COMS85 opens no way round it: `has_communication` does not look at the directive. Only a rule file with `communication = "standard"` does, as the docs say.
- Tested with a CD at levels 13, 15, 2.1 to 4.0, from $SET and from outside, by COMS85 and by DIALECT"ANS85"; at 5.0, 6.0 and the latest too. The statements have no refusal test of their own at these levels, but need a CD to be valid.
- "Up to 4.0" changes nothing else: COMS85 has no other effect in the settings. From 5.0 on COMS85 by itself is still refused.
- The two slips agree with the pages (NONSYMBOL in B5 of 2.2 Update 2 and 2.3; COPYCOMMENT in BC of 2.3 Update 2, COPYLISTCOMMENT in BC of 3.0).
- Not registered, so no level to test. Docs in three languages, compatibility notes: right. No compile error found.
- For the test run: rows expected to change also include the lines with more than one option, `COMS85 NOCOMS85`, `DIALECT"ANS85" DIALECT"MF"`, `DIALECT"ANS85" DIALECT"ROCKET"` and `DIALECT"ANS85" TRUNCCALLNAME"10"`, at levels 13 to 19 only. Any change at 5.0 or later, or up to level 12, is a defect.
