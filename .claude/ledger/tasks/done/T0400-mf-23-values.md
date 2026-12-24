---
id: T0400
title: "MF 2.3: directive values by version (refuse values the 2.3 pages lack)"
owner: runtime-engineer
priority: high
size: M
estimate_h: 2.0
actual_min: 19
progress: 100
state: merged
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0400-mf-23-refuse-values
branch: t0400-mf-23-refuse-values
depends: T0399 (same file)
claims: crates/cobaltite-rules/src/options.rs and its tests
commits: e084f97c2 648a1af92 (t0400-mf-23-refuse-values)
---

## Brief

Area C: refuse at 2.3 the values the 2.3 pages do not have: NO-SOURCETABSTOP (U1), new SIGN values/modes (U1), COMP"opt" (U2), RECMODE"RMCOBOL" (U1), CHECKDIV ACOS/ISO2002 (4.0), DIALECT"ACU" (U1), NOPRINT-EXT (U1); each refusal tested at its place.
Source: T0395 Result (tasks/T0395-mf-directives-23-text.md, test names per area) and tools/mf-manuals/ja-23-directive-changes.tsv (branch t0395-mf-directives-23, merged in batch 240). Needs MF:2.3U1/2.3U2 from T0389. Tests name the page IDs; docs text in the new docs layout (en/zh/ja) and the compatibility rows.

## Time
- 2026-12-25 01:53 → 2026-12-25 02:08 runtime-engineer (15 min)
- 2026-12-25 02:11 → 2026-12-25 02:15 runtime-engineer (4 min, review fix)

## Log

- 2026-12-25 pm: created from T0395's proposed areas.
- 2026-12-25 01:59 runtime-engineer: started; value_missing_at_level in options.rs (7 values/forms by product), unit test + interp micro_focus_values.rs written.
- 2026-12-25 02:06 runtime-engineer: EC2 rules lib 75/75 (+ rules test binaries all ok, 22 result lines), interp micro_focus_values 7/7, micro_focus 167/167 (4 ignored), micro_focus_dbcs/defaults/probes/solaris, mf_run_time_directives ok, java micro_focus 62/62, backend 20/20, manual_pages 3/3; workspace check --tests 0 warnings. Fixes on the way: NO-SOURCETABSTOP not tested at MF:12 (no SOURCETABSTOP there), COMP test uses COMP"DISPLAY" (unsigned COMP"PACKED" refused as COMP-6).
- 2026-12-25 02:08 runtime-engineer: commit e084f97c2; progress 100 (7/7 values refused and tested, docs en/zh/ja).

- 2026-12-25 02:16 reviewer: MUST-FIX. (1) options.rs:663-664 exempts SIGN"ROCKET" from the 2.3U1 refusal, but the 2.3 page HRCDRHCDIR61 lists only ASCII and EBCDIC (refusing at 2.x needs no date for ROCKET), and the date exists: tsv row 10 and options.rs:3371 cite "What was new in 11.0", p.28 of the 12.0 Cumulative Changes. Accepting SIGN"ROCKET" at MF:2.x is a claim without evidence and contradicts the docs ("2.3 has only ASCII and EBCDIC", refused). Fix: drop the exception; refuse the ROCKET names (SIGN/DIALECT/ARITHMETIC/PERFORM-TYPE/FLAG"ROCKET") before 11.0 citing that page, tests at a level before 11.0 and at 11.0/MF; or, if out of scope, file a task and say so in the docs. (2) DIALECT sets unchecked: no gap for this task (DIALECT"ACU" is refused before 2.3U1, so its SIGN"ACU" cannot reach 2.x), but the 11.0 sets give DIALECT"MF" SIGN"DYNAMIC" and BS2000-OFFLOAD SIGN"EXTERNAL" at 2.x: belongs to T0401. Nit: the cobol.dir path (apply_outside, own=true) of the new refusal has no test pinning "refused, not passed over". Rest fine: page IDs in tests, message checked, nothing runs, outside source covered, docs en/zh/ja, compatibility note.

- 2026-12-25 02:15 runtime-engineer: review fix 648a1af92: SIGN"ROCKET" exemption dropped; ROCKET of SIGN/DIALECT/ARITHMETIC/PERFORM-TYPE/FLAG refused below level 24 (Cumulative Changes 12.0 p. 28, checked in the PDF: 'What's New' of 11.0 lists the renames); tests: options.rs ROCKET at MF:10.0/23/5.0/4.0/2.3U1/2.3/16 refused (Outside and BeforeAll), MF:11.0/12.0/24/MF taken; cobol.dir test micro_focus_values_by_product_in_cobol_dir_hrcdrhcdirce_61 (refused, not passed over; EBC-COL-SEQ still passed over); interp rocket_from_11_0_cumulative_changes_12_0_p28. EC2: cobaltite-rules all ok, interp micro_focus_values 8/8, micro_focus 167/167, manual_pages 3/3, workspace check 0 warnings. Docs en/zh/ja dialect-versions + compatibility README. DIALECT-set values left to T0401.

## Result

Commit e084f97c2 on t0400-mf-23-refuse-values (on T0399 tip c21f16f83). options.rs: value_missing_at_level, called for given MF directives after missing_at_level (also outside the source / cobol.dir: always refused, not passed over): NO-SOURCETABSTOP (CE), SIGN values besides ASCII/EBCDIC (61), RECMODE"RMCOBOL" (5H), DIALECT"ACU" (2P), NOPRINT-EXT (58) refused at level < 18 or before 2.3U1; COMP"opt" (1Z) before 2.3U2; CHECKDIV ACOS/ISO2002 (1U) at level < 19 or MF:3.0. What DIALECT sets is not checked. Tests: options.rs micro_focus_values_by_product_hrcdrhcdirce_61_1z_5h_1u_2p_58 (also RECMODE"COB370" refused / COBOL370 taken at every level, pinned for the docs); interp tests/micro_focus_values.rs, 7 programs (refused under MF:2.3 and before incl. from outside the source; output at the first product). Docs en/zh/ja: dialect-versions (new bullet), compatibility README MF note, evidence/micro-focus. Review fix 648a1af92: the parameter ROCKET (SIGN, DIALECT, ARITHMETIC, PERFORM-TYPE, FLAG) refused below level 24 (Cumulative Changes 12.0 p. 28), cobol.dir path tested. Open: RECMODE"COB370"/COBOL370 naming left to T0401.

## Notes for others
- 2026-12-25 01:53 pm: dispatched; branch starts from t0399 tip c21f16f83 (T0399 ready-to-merge, batch 242).
- 2026-12-25 02:09 pm: verified e084f97c2; review dispatched (incl. SIGN"ROCKET" accepted at all levels).
- 2026-12-25 02:11 pm: review must-fix (ROCKET names before 11.0) + nit (cobol.dir test) sent back to author.
- 2026-12-25 02:16 pm: verified 648a1af92 (ROCKET before 11.0 refused, cobol.dir test); ready-to-merge (batch 243).
- 2026-12-25 03:06 pm: merged in batch 243, main be5c393f4 (3256 passed, golden 3/3, NIST same, oracle 84, mq 21).
