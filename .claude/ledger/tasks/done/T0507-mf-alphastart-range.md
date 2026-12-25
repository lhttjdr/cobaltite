---
id: T0507
title: "MF ALPHASTART: accept every number the page allows (now only 0 and 1)"
owner: runtime-engineer
priority: high
size: S
estimate_h: 1
actual_min: 15
progress: 100
state: merged
started: 2026-12-25 14:46
finished: 2026-12-25 15:01
updated: 2026-12-25 15:01
commits: [190eb4993]
worktree: ../koopa-rs-t0507-alphastart-range
branch: t0507-alphastart-range
depends: T0463, T0496
claims: crates/cobaltite-rules options.rs ALPHASTART, crates/cobaltite-ir/src/environment.rs (comment at :232), tests, docs
---

## Brief

Valid MF code refused: ALPHASTART has the same wording as SYMBSTART ("the number to use"), which T0496 implemented for 0-255 (HRCDRHCDIR6W; tasks/T0496-ub-inventory-gap-directives.md Result), but ALPHASTART still refuses numbers other than 0 and 1. Implement it per its page (find its page ID in the same directive book, SE 4.0 SP2 and OC 4.1 too), refuse beyond a Cobaltite limit as not-yet; fix the stale comment at crates/cobaltite-ir/src/environment.rs:232. Tests naming the page; Java the same; docs en/zh/ja.

## Time
- 2026-12-25 14:46 → 15:01 runtime-engineer (15 min)

## Log

- 2026-12-25 pm: created from T0496 Result.
- 2026-12-25 14:58 runtime-engineer: read HRCDRHCDIR15 (VC 11.0 ja; HP MPE/iX 5.0 system-reference-2-31 "integer: The number to be used"), HRLHLHPDF205 (ED 2.1 en: ALPHABET numbers "sensitive to ALPHASTART"; CLASS numbers 1..max with no such rule), HRLHLHACHA01. Plan: ALPHASTART any 0..=255 as SYMBSTART; CLASS numbers from 1 whatever ALPHASTART (the code applied ALPHASTART to CLASS too: defect); Java test. progress 10 (reading done). (Time of this line estimated, not taken with date.)
- 2026-12-25 15:01 runtime-engineer: coded options.rs (ALPHASTART digits -> u8, >255 ALPHASTART_ABOVE_255, non-number "as its value is a number (HRCDRHCDIR15)"), environment.rs (characters_of_alphabet/range_of_characters take `first`: ALPHABET alphabet_start, CLASS 1; comments at 165 and 232 fixed), tests rules/interp/java, docs en/zh/ja (options.md table+notes, option-effects.md, evidence/micro-focus.md). EC2 round 1: check 0 warnings; rules lib micro_focus 30/30, mf_directives 4/4, manual_pages 3/3, interp micro_focus 187/187 (4 ignored), java programs 34/34, java micro_focus 75/76 (new test used '@', which the harness replaces with a folder). Round 2 after rewrite (67 -> C/B/A): check 0 warnings, java alphabet 1/1, manual_pages 3/3. Commit 190eb4993. progress 100 (brief steps done, tests green).

## Result

- Commit 190eb4993 on t0507-alphastart-range.
- ALPHASTART"n": any 0..=255 taken, numbers of an ALPHABET clause count from n (HRCDRHCDIR15 "the number to be used"; cyadir OC 4.1, SE 4.0 SP2; HP MPE/iX 5.0 system-reference-2-31). >255 refused as a Cobaltite limit; non-number refused. HRLHLHPDF205 summary "can begin with 0 or with 1" read as naming the two values, not refusing others (same reading T0496 gave SYMBSTART) — stated in code comment and evidence.
- Defect fixed beyond the brief (same file): CLASS clause numbers were counted from ALPHASTART; HRLHLHPDF205 ties only ALPHABET numbers to the directive, so CLASS now counts from 1.
- Stale comment environment.rs (SYMBSTART) fixed.
- Tests: rules micro_focus_rest_of_the_list + mf_directives rows (incl. cobol.dir test now uses ALPHASTART"256"); interp directives_of_older_compilers (0/1/2/3, below n, 256 at the place, CLASS); java alphabet_numbers_from_alphastart_hrcdrhcdir15 (0/1/2, Java = run).
- Docs en/zh/ja: dialects/compatibility/options.md (table row + notes), option-effects.md, evidence/micro-focus.md. compatibility/README.md: no cell changes (MF directive columns stay as they are).
- Not run: full interp/java suites, golden (no grammar change).

## Notes for others
- 2026-12-25 14:46 pm: dispatched (main dc4fe1c8c, user approved box round 14:47).
- 2026-12-25 15:02 pm: 190eb4993 verified; review dispatched (CLASS change and >255 limit to check).
- 2026-12-25 15:04 pm: review PASS (aa8da0d8731b49d41). Doubts: SE 4.0 SP2 cyadir cited but not in reference/ (download with README/SHA256SUMS row at next touch); top n+255 natural reading. ready-to-merge (batch 262).
- 2026-12-25 15:10 pm: batch 262 merge started.
- 2026-12-25 15:27 merge: batch 262 green, merged in main 7052c33a7 (pushed); fm4 260 binaries 3533/0, check 0 warnings x3, golden 3/3, NIST Java 384/387/386, compiled 392/403/403, oracle 108, mq 21.
- 2026-12-25 15:27 pm: merged in batch 262 (main 7052c33a7), closed.
