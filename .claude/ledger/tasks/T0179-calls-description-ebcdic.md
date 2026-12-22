---
id: T0179
title: CHARSET"EBCDIC": described programs (calls description, given::give) copy ASCII bytes — refuse or convert
owner: runtime-engineer
priority: high
size: S
estimate_h: 1
actual_min: 26
progress: 100
state: ready-to-merge
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0179-calls-ebcdic
branch: t0179-calls-ebcdic
depends: [T0120]
claims: [crates/cobaltite-description/src/cics/exec/control.rs (from T0120, PM 10:06), crates/cobaltite-interp described-program (calls) handling, given::give, docs/{,zh/,ja/}{cics,compatibility}.md calls notes]
evidence: [tasks/T0120-cics-dli-ebcdic.md Result/Open: under MF CHARSET"EBCDIC" a CALL to a program known only from the description copies ASCII text unchanged]
commits: [75f9724a6, da97d56af (merge of t0120-cics-ebcdic 72b0b2d3d), a74c80c45]
updated: 2026-12-22 10:12
---

## Brief

Found by T0120: under Micro Focus CHARSET"EBCDIC" the generic `calls` description (CALL to a described program) copies its ASCII values (given::give) into EBCDIC data unchanged: a silent wrong result. Convert exactly where the description's text fields are known (alphanumeric/national given values; numeric display digits; packed/binary unchanged), or refuse with a message before the program starts. Check native/Java paths behave the same (refuse if not converted). Edge inputs: alphanumeric, numeric display (signed overpunch differs in EBCDIC), packed, binary, group, non-ASCII text, CICS LINK to described program (T0120 refuses it — keep consistent).

## Time

- 2026-12-22 09:44 → 09:57 runtime-engineer (13 min)
- 2026-12-22 09:57 → 10:01 runtime-engineer (4 min)
- 2026-12-22 10:03 → 10:12 runtime-engineer (9 min)
- 2026-12-22 09:59 → 10:05 reviewer (6 min, review)
- 2026-12-22 10:12 → 10:17 reviewer (5 min, re-review)

## Log

- 2026-12-22 09:50 given::give converts texts to EBCDIC (refuses national/non-ASCII), parm text converted, rest spaces = local space; given::texts_in_ebcdic refuses non-ASCII description texts before start (interp main_parameters, native make_parameters). Tests: interp ebcdic described_calls/described_parameters/described_beyond_ascii_refused_hrcdrhcdir1t; cli compile calls-ebcdic-mf, calls-ebcdic-refused-mf. Docs compatibility.md + input.md en/zh/ja. Java refuses CHARSET"EBCDIC" entirely (unchanged). EC2 run 1 started. progress 60 (code+tests+docs written, untested).

- 2026-12-22 09:56 EC2 run 1 green: check --workspace --tests 0 warnings; description lib 21/21, interp cics 59, cics_options 15, described, ebcdic all ok; cli compile compiled_programs_do_what_run_does 1/1 (incl. calls-ebcdic-mf, calls-ebcdic-refused-mf), no Skipped. Commit 75f9724a6. Waiting for T0120 review fixes (~11:00) to merge t0120-cics-ebcdic and rerun with manual_pages. progress 85.


- 2026-12-22 10:00 merged t0120-cics-ebcdic (72b0b2d3d, clean) as da97d56af; EC2 run 2 green: check 0 warnings; description lib 21; interp cics 59, cics_options 17, described 10, dli 14, ebcdic 15; rules manual_pages 2/2; cli compile 1/1, no Skipped. progress 100 (all brief items converted or refused, tested).

- 2026-12-22 10:04 review (reviewer, read-only, 75f9724a6 + merge da97d56af): FIXES NEEDED. (A, blocking) COMMAND-LINE-LINKAGE + CHARSET"EBCDIC": given.rs:204-208 command_line_parameter puts the ASCII command line into EBCDIC data unconverted (interp described.rs:255, native described.rs:251): silent wrong result, while ACCEPT FROM COMMAND-LINE (Operation::Outside) is refused under EBCDIC (cobaltite-ir ebcdic.rs:93). Fix: refuse in command_line_parameter when charset::ebcdic() (one place covers run and native, before start); interp ebcdic.rs + cli compile test citing HRCDRHCDIR1T/GUID-5C6BEF2F; add to the "Refused for now" list of compatibility.md CHARSET en/zh/ja. Convert only with a page (search to evidence.md). (B, should) control.rs:228-238 (T0120) is an over-refusal: Number::put/write converts zoned to EBCDIC (number.rs:606-610, is_ebcdic = Zoned && ebcdic), confirmed; it also refuses COMP-5/COMP-X (Repr::Native/Integer/Wrapped) and COMP-1/2, which have no characters. Lift it and change cics_options charset_ebcdic_assign_numbers_and_keys_hrcdrhcdir1t to expect X'F0F0F0F4'; file is T0120's claim, so in T0120 or here once the PM releases it. Stale reason in eib.rs:103 (LINK/XCTL to described programs "not converted"): T0120 follow-up. (C, minor tests) no EBCDIC test for JUSTIFIED RIGHT (given.rs:94 RightText arm), rest = "initialized" (zoned zeros + X'40'), `returns` text, `{ hex }` verbatim. Otherwise correct: texts converted (alnum/group/edited), national/non-ASCII refused before start, parm length binary + text converted, rest spaces X'40', ASCII path unchanged (from_ascii_bytes/local are identity under ASCII), native = interp via shared given, merge clean, docs en/zh/ja CJK spacing ok, no vendor comparison, no Cargo change.

- 2026-12-22 10:11 review fixes (PM 10:04) in a74c80c45: (A) COMMAND-LINE-LINKAGE with CHARSET"EBCDIC" refused before start in given::gets_command_line (run + native); search in evidence.md#micro-focus-command-line-linkage-with-charsetebcdic (GUID-5C6BEF2F, HRRTRHRTCF05 VC 3.0-11.0/ED 5.0-11.0, HRCDRHCDIR1T, prnals 8.11: all silent); compatibility "Refused for now" en/zh/ja; tests interp command_line_linkage_refused_hrcdrhcdir1t, cli compile command-line-linkage-ebcdic-mf. (B) control.rs cics.assign number refusal removed; cics_options test expects X'F0F0F0F4'; cics.md en/zh/ja; eib.rs reason corrected (refusal kept). (C) tests described_justified_returning_and_bytes_hrcdrhcdir1t (RETURNING text is refused by MF semantics, "R after GIVING, which is not a number", so a zoned item is used), described_rest_initialized_hrcdrhcdir1t. EC2: check 0 warnings; cics 59, cics_options 17, described 10, ebcdic 18, micro_focus 126, manual_pages 2, cli compile 1/1 no Skipped.

- 2026-12-22 10:13 re-review (reviewer, read-only, da97d56af..a74c80c45): PASS. (A) given.rs:198-202 gets_command_line refuses COMMAND-LINE-LINKAGE + EBCDIC when the program has its one parameter, before start, shared by run (interp described.rs:254) and native (described.rs:250 -> not_given); tests interp ebcdic command_line_linkage_refused_hrcdrhcdir1t (also: no parameter runs) and compile command-line-linkage-ebcdic-mf; evidence.md en/zh/ja + compatibility Refused list en/zh/ja. (B) control.rs refusal removed, cics_options expects X'F0F0F0F4' and 0004; cics.md en/zh/ja; eib.rs:99-105 reason corrected. (C) JUSTIFIED RIGHT, rest initialized (X'F0F0814040'), hex verbatim, RETURNING into zoned tested. RETURNING claim checked: cobaltite-ir calls.rs:597-600 refuses a non-number after RETURNING/GIVING for MF (HRLHLHPDF804 vs GUID-DE0AF376 disagree), so a text cannot be returned; the test comment is accurate as Cobaltite's rule. Minor, not blocking: compatibility.md:4216 (pre-existing, en/zh/ja) says HRRTRHRTCF05 "is not among the manuals here", but reference/micro-focus/*-ja/HRRTRHRTCF05.html exists (SHA256SUMS) and the new evidence.md entry cites it: stale sentence, fix in a follow-up.

## Result

Under MF CHARSET"EBCDIC" (HRCDRHCDIR1T; prnals 8.11 of SE 2.0) what the description gives programs is now EBCDIC, in `run` and native alike (both use cobaltite-description `given`):
- `given::give`: texts converted (alphanumeric, right-justified, groups, edited items); numbers were already right (Number::put writes EBCDIC zoned with IBM signs; packed/binary unchanged); `{ hex }` as is; national/non-ASCII text refused.
- `parm` text converted (length binary), `rest = "spaces"` is X"40".
- `given::texts_in_ebcdic`: any non-ASCII text in parm/parameters/calls refused before the first program starts (interp `main_parameters`, native `make_parameters`).
- Java refuses CHARSET"EBCDIC" as a whole (unchanged), so nothing to do there.
- CICS LINK/XCTL to described programs stays refused (T0120), consistent with the brief.
Tests: interp ebcdic described_calls_hrcdrhcdir1t, described_parameters_hrcdrhcdir1t, described_beyond_ascii_refused_hrcdrhcdir1t; cli compile calls-ebcdic-mf, calls-ebcdic-refused-mf. Docs: compatibility.md CHARSET paragraph, input.md Values (en/zh/ja).

Review fixes: COMMAND-LINE-LINKAGE with CHARSET"EBCDIC" refused (no manual tells whether converted; evidence.md); cics.assign numbers into zoned items no longer refused. Open: The LINK/XCTL refusal to described programs could now be lifted, since give converts (T0120 area).

## Notes for others

- T0120: the review fix in control.rs refuses numbers of cics.assign into display items under EBCDIC ("put as for ASCII"). Not needed: Number::put already writes EBCDIC zoned digits with IBM signs when the charset is EBCDIC (pinned by T0179 test described_calls_hrcdrhcdir1t, X'F0F1D2' for -12, interp and native). Could be lifted in a follow-up.
