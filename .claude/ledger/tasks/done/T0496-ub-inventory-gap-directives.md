---
id: T0496
title: "UB inventory gap: 'no page tells' directive refusals still plain Refused (PERFORMTYPE MVS, DBCS, OOCTRL -F/+G, DBSPACE after MIXED, PREXML, SYMBSTART, NUMPROC, SIGNFIXUP)"
owner: runtime-engineer
priority: medium
size: M
estimate_h: 2
actual_min: 28
progress: 100
state: merged
worktree: ../koopa-rs-t0496-ub-inventory-gap
branch: t0496-ub-inventory-gap
depends: T0361
commits: [240a6c7ec, 22c452f19]
updated: 2026-12-25 13:02
claims: crates/cobaltite-rules/src/options.rs (those refusals), unspecified/directives.toml, inventory, docs unspecified-behaviour en/zh/ja
---

## Brief

From the T0361 review (tasks/T0361-ub-arith-display.md): refusals that say no page tells remain plain Refused and are not in the inventory: PERFORMTYPE"MVS" (options.rs:4525), plain DBCS (:4699), OOCTRL -F/+G (:4917-4918), DBSPACE after MIXED (:1888), PREXML options (:2081), SYMBSTART, NUMPROC, SIGNFIXUP. For each: re-check the manuals (record searches), then either implement what a page settles, or register a point (literal decide, tests at default and non-default level), or make it a not-yet refusal if it is a Cobaltite limit. Docs en/zh/ja.

## Time
- 2026-12-25 12:27 → 12:50 runtime-engineer (23 min)
- 2026-12-25 12:56 → 13:01 runtime-engineer (5 min, review fixes)

## Log

- 2026-12-25 pm: created from the T0361 review.
- 2026-12-25 12:30 runtime-engineer: re-read every page in full (reference/ only; each page states its parameter, so the silence is in the text): PERFORM-TYPE MVS only on DIALECT MVS pages (HRCDRHCDIR53 of ED 2.1-11.0/VC 2.3U2-11.0, cyadir OC 4.1/SE 1.0-2.2SP1, REUZE 6.0d rhcdir53, MFE lrpdfb: no MVS; all 27 hits are dirb8); DBCS alone (HRCDRHCDIR2I all versions, cyadir: 1,2,3 only); OOCTRL -F/+G (HRCDRHCDIR4U, lrooxt, cyadir SE 2.0); DBSPACE after MIXED (HRCDRHCDIR2J); PREXML options (WARN, O only in examples BKDIDIXMLEIDBC/ES007; SE 4.0 SP2 dixml*, lhxmls16); NUMPROC (GUID-BF6AE898, 11.0 only); SIGN-FIXUP (HRCDRHCDIR98). All manual-silent -> points. SYMBSTART: page defines integer as "the number to use" (HRCDRHCDIR6W, cyadir OC 4.1) -> settled, implemented (u8; >255 a Cobaltite limit). AUTOCLOSE: BKUIUIWNSYS004 read, reworded (next window statement reinitializes, background screen redisplayed).
- 2026-12-25 12:40 runtime-engineer: coded UDI061-068 (directives.toml, literal decide on one line in options.rs; take_dbcs now Result<(),String>; preprocessor and object_controls take the policy); UNC014 inventory row = UDI062, retired in national.toml; SYMBSTART any 0..=255; tests: interp micro_focus_defaults new test (8 codes x 5 levels, helper refused_at_every_level shared with the T0361 test), micro_focus perform_types/SYMBSTART, rules unit tests, mf_directives; docs en/zh/ja (unspecified-behaviour table+notes+inventory counts, options.md, option-effects.md, oo-micro-focus.md, screens.md, evidence/micro-focus.md), inventory tsv +8 rows (doc count 527 was already stale at 529; now 537).
- 2026-12-25 12:48 runtime-engineer: EC2: workspace check 0 warnings; rules lib 79/79, unspecified 20/20, manual_pages 3/3, mf_directives 4/4; java unspecified 2/2 (Unspecified.java regenerated, +24 lines); interp micro_focus 182/182, micro_focus_defaults 7/7. Commit 240a6c7ec. progress 100 (basis: 8 of 8 items handled, AUTOCLOSE note done, tests green).
- 2026-12-25 12:50 runtime-engineer: check reporting these refusals as Sure errors: intended. cobaltite-semantics lib.rs (T0476) makes a refusal naming a registered code Sure because run refuses the program for it; docs/unspecified-behaviour.md already says check gives an error of kind unspecified with exit 1 (pinned by apps/cobaltite-cli/tests/unspecified.rs for UDI031); the new bullet repeats it for UDI061-068.
- 2026-12-25 13:01 runtime-engineer: review fixes. (1) NUMPROC page fetched for VC and ED 5.0-10.0 (amc, curl) and VC 12.0 en (99GnnfNtS7J6WGS6sbxJ5w): same text as 11.0, silent on which part; 3.0/4.0 have no page. UDI067 kept, search record corrected (directives.toml, evidence en/zh/ja), reference README row + 13 SHA256SUMS lines, Unspecified.java regenerated. (2) inventory breakdown: 47 by area tasks (UNC020 by T0431, UCA017 by T0476 were uncounted), 487 unknown, UNC 20, UCA 17; sums to 537. (3) SYMBSTART"" now refused as not a number (unit test). EC2: check 0 warnings; rules lib 79/79, unspecified 20/20, manual_pages 3/3, mf_directives 4/4; interp micro_focus_defaults 7/7; java unspecified 2/2. Commit 22c452f19.

## Result

- Points UDI061 PERFORM-TYPE"MVS", UDI062 DBCS alone, UDI063 OOCTRL(-F), UDI064 OOCTRL(+G), UDI065 DBSPACE-setting directive after DBSPACE"MIXED", UDI066 PREXML options, UDI067 NUMPROC, UDI068 SIGN-FIXUP: refused at every level, tested at the place (interp more_directives_no_page_tells_..., rules unit tests).
- SYMBSTART: settled by its page; any number 0..=255 taken (SYMBSTART"2": 67 is A), >255 refused as a Cobaltite limit, no number refused.
- AUTOCLOSE refusal reworded per BKUIUIWNSYS004 (code, test, screens.md en/zh/ja).
- check Sure: intended (see log 12:50).
- Not done (outside claims): ALPHASTART has the same wording as SYMBSTART and still refuses other numbers; IR comment crates/cobaltite-ir/src/environment.rs:232 still says otherwise the first is 1 (code is general); both for a follow-up.

## Notes for others
- 2026-12-25 12:13 pm: note from T0361 re-review: reword the AUTOCLOSE refusal (options.rs:2088): per BKUIUIWNSYS004 the screen is shown again when the window system starts again at the next window statement, not at EXIT PROGRAM. Also: check now reports these refusals as Sure errors; confirm that is intended.
- 2026-12-25 12:27 pm: dispatched (deps merged in batch 256, main f0f88393e).
- 2026-12-25 12:51 pm: 240a6c7ec verified; review dispatched. ALPHASTART + IR comment -> T0507.
- 2026-12-25 12:56 pm: review must-fix (NUMPROC 5.0-10.0 pages unread; inventory breakdown 535 vs 537). Sent back.
- 2026-12-25 13:02 pm: 22c452f19 verified; re-review sent.
- 2026-12-25 13:03 pm: review passed; ready-to-merge.
- 2026-12-25 13:15 pm: merged in batch 258 (main fef5e85fd).
