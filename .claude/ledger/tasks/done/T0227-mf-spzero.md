---
id: T0227
title: MF SPZERO (HRCDRHCDIR64): research which operations it covers and per-program setting, then implement or refuse
owner: manual-researcher
priority: 1
size: S
estimate_h: 0.3
actual_min: 17
progress: 100
started: 2026-12-22 21:56
finished: 2026-12-22 22:13
state: merged
worktree: ../koopa-rs-t0227-mf-spzero
branch: t0227-mf-spzero
depends: [T0217]
claims: [docs/evidence.md (search record)]
evidence: [VC 8.0 EN HRCDRHCDIR64; VC 3.0-11.0/ED 2.2-11.0 JA HRCDRHCDIR64; SE 2.0.11 SP1/2.2 SP1 cyadir (all spaces); SE 4.0 SP2 cyswit, cgrmsc; MF COBOL for UNIX (HP MPE/iX 5.0) user guide ch.15; DG/UX COBOL 4.0.5 changes.html; old KB 3871 (Rocket community 22024); OC 4.1 cyadir legend]
commits: []
updated: 2026-12-22 22:13
---

## Brief

Left over from T0217. The page does not list the operations it covers and it can be set per program ($SET 任意) while the invalid-zoned rule here is per run unit. Research first (other versions, older manuals), then a runtime task.

## Time
- 2026-12-22 21:56 → 22:13 manual-researcher (17 min)

## Log

- 2026-12-22 pm: created from T0217 Open.
- 2026-12-22 21:56 manual-researcher: started; worktree koopa-rs-t0227-mf-spzero from main fc03d8a0c.
- 2026-12-22 22:01 manual-researcher: local reference read (progress 40%, by sources: local done, web next): VC 11.0 HRCDRHCDIR64 (no operations, "$SET 任意", deprecated, use SIGN-FIXUP); SE 2.0.11 SP1 cyadir (EN) and SE 4.0 SP2/5.0/5.1 cyadir (JA): "If a numeric data item of USAGE DISPLAY consists of all space characters"; OC 4.1/OCDS 4.2/SE 1.0/2.0: "space characters in numeric data items"; Phase Generate (32-bit); MF COBOL for UNIX (HP MPE/iX 5.0) user guide 15: arithmetic on DISPLAY of spaces unpredictable "unless the SPZERO directive has been used"; COBOL 4.0.5 DG/UX changes.html: RM comparisons of uninitialized numeric with zero; SPZERO stops validating the high half-byte in comparisons.

- 2026-12-22 22:08 manual-researcher: web (progress 75%): VC 8.0/7.0 EN HRCDRHCDIR64 (docs-be), SE 5.0, NX 5.0, NX 5.0 WS3 (Wayback), Reuze 6.0, JA VC 3.0/6.0/10.0/ED 2.2/2.3/11.0: same "space characters in"; old KB 3871 (community 22024): "internally", IF/MOVE/calculations; STRING and DISPLAY show the spaces. 7 pages saved to reference/micro-focus/t0227 (worktree).
- 2026-12-22 22:13 manual-researcher: docs/evidence.md#mf-spzero (en/zh/ja), reference/README.md row, 7 SHA256SUMS lines, uncommitted in the worktree as the brief says. Result written; state review.

## Result

Uncommitted in worktree koopa-rs-t0227-mf-spzero (as briefed): docs/{,zh/,ja/}evidence.md `#mf-spzero`, reference/README.md row, reference/SHA256SUMS (7 lines), files in reference/micro-focus/t0227/ (gitignored, see Notes). No code, no tests run (none needed: evidence.md is not scanned by manual_pages).

What SPZERO does (for the runtime task):
1. Items: numeric USAGE DISPLAY only (title of every version, HRCDRHCDIR64). COMP-3/COMP/others not covered: HP MPE/iX user guide ch.15 "Any other usage: Results are unpredictable" -> keep the current invalid-data rule (error 163) for them under SPZERO.
2. Execute (spaces read as digit 0, bytes untouched), when a statement compiled under SPZERO takes the item's numeric value: arithmetic operands (UG ch.15; KB 3871 "calculations"), numeric comparisons incl. with ZERO (DG/UX changes.html; KB 3871 "IF statements"), MOVE to a numeric / numeric-edited receiver (KB 3871 "MOVEs"). All-spaces item = 0: every version agrees. A space among digits: each space as digit 0, per the later wording (VC 3.0-11.0, VC 8.0 EN, SE 5.0 EN, NX 5.0) which wins over SE 2.0.11 SP1-5.1 "consists of all space characters" (record the difference in docs).
3. Unchanged: DISPLAY and STRING show the spaces (KB 3871: "Perform a literal move ... to be able to STRING and DISPLAY the zeroes"); ACCEPT stores bytes as before; group moves copy bytes.
4. Refuse (no page): an item of spaces under SPZERO used (a) as sender of an elementary MOVE to an alphanumeric receiver, (b) in a comparison with an alphanumeric/figurative operand (IF n = SPACES / "00000"), (c) with a space in a SIGN SEPARATE position; reason "no manual says what SPZERO does here (HRCDRHCDIR64; KB 3871 lists IF, MOVE, calculations)".
5. Scope: "$SET: Any" (HRCDRHCDIR64; OC 4.1 cyadir legend: not limited to before the first line), Phase Both/Generate = compiled into the code of each statement. So SPZERO is a per-statement flag (source position of the $SET onward, until NOSPZERO), not per item or run unit. Mixed run unit: a NOSPZERO statement keeps run.invalid-zoned = error-163 for the same bytes, also on Linkage data passed from an SPZERO program. No page states mixed run units; this follows from Phase and $SET (say so in docs).
6. Other rules: RM does not set SPZERO (SE 4.0 SP2 cgrmsc; DG/UX changes "overridden"); NORM resets NOSPZERO; every DIALECT sets NOSPZERO (HRCDRHCDIRB0-BC, GUID-890698BF; already in options.rs). JVM COBOL rejects SPZERO with HOST-NUMMOVE/HOST-NUMCOMPARE, native allows (HRCDRHCDIR64 VC 8.0/11.0); NUMPROC"ACOS"+SPZERO is COBCH1266 (GUID-BF6AE898; NUMPROC already refused).

Tests to pin (each names the page): spzero_all_spaces_add_is_zero (HRCDRHCDIR64, UG ch.15); spzero_if_equal_zero_true (DG/UX changes.html); spzero_move_to_numeric_gives_zero and spzero_display_string_show_spaces (KB 3871); spzero_space_among_digits_is_zero_digit (VC 8.0 HRCDRHCDIR64); spzero_comp3_spaces_still_163 (UG ch.15); spzero_set_mid_program_from_that_statement and spzero_mixed_run_unit_callee_nospzero_163 (HRCDRHCDIR64 "$SET Any", OC 4.1 cyadir legend); refusals for 4(a)-(c); rm_does_not_set_spzero (cgrmsc); replace the current refusal test in micro_focus.rs:3067 and options.rs:4906.
Open: none for research. compatibility.md:1811 and 3555 need updating with the runtime change.

## Notes for others
- 2026-12-22 21:55 pm: dispatched (box down).
- 2026-12-22 22:13 manual-researcher: the 7 saved pages are in the worktree's reference/micro-focus/t0227/, which .gitignore excludes; copy them to the main checkout's reference/micro-focus/t0227/ before the worktree is removed (SHA256SUMS lines already added). I also edited reference/README.md, reference/SHA256SUMS and docs/{zh,ja}/evidence.md, which the brief asked for but claims do not list.
- 2026-12-22 22:14 pm: research done; 7 pages copied to the main checkout reference/micro-focus/t0227. Docs stay uncommitted in the worktree; T0232 implements in the same worktree and commits both.
- 2026-12-22 23:06 pm: merged in batch 203, main 227b88e88 pushed.
