---
id: T0361
title: "UB module: arithmetic and DISPLAY (UAR, UDI)"
owner: runtime-engineer
priority: medium
size: M
estimate_h: 3.0
actual_min: 43
progress: 100
state: merged
started: 2026-12-25 11:18
updated: 2026-12-25 12:12
commits: [9f89275ca, 32d5011e6, 15a1a66d3]
worktree: ../koopa-rs-t0361-ub-arith-display
branch: t0361-ub-arith-display
depends: T0359
claims: crates/cobaltite-rules/unspecified (UAR, UDI rows), interp arithmetic/DISPLAY refusal sites, Java counterparts, docs unspecified-behaviour + inventory, docs/dialects/compatibility/screens.md
---

## Brief

Item 3 of the split list in tasks/T0356-unspecified-behaviour-policy.md (Result); design in docs/unspecified-behaviour.md, rows in docs/unspecified-inventory.tsv (after T0356 merges).

User decisions 2026-12-24: one central module (registry, resolver, one diagnostic path); global default `refuse` plus per-rule overrides by code/name/prefix; `measured` only from GnuCOBOL (GC), Oracle Free, IBM MQ developer queue manager, else still refused; the 14 rules accepted today as open/assumed join the registry and are refused by default too (tests and examples that need them get an explicit override).

Every entry: test naming the manual pages searched; Rust/Java/native equal; docs en/zh/ja; compatibility.md where support changes.

## Time
- 2026-12-25 11:18 → 11:51 runtime-engineer (33 min)
- 2026-12-25 12:01 → 12:09 runtime-engineer (8 min)
- 2026-12-25 12:10 → 12:12 runtime-engineer (2 min)

## Log

- 2026-12-24 pm: created from T0356 split list.
- 2026-12-25 11:22 runtime-engineer: read design + inventory; scope per split list is UAR (11 rows) + UDI = directives/options/run-time configuration (58 rows), not DISPLAY (title). UDI041-052 are test duplicates (no codes); UAR005 already UAR001 (T0413); UAR008 is a Java limitation (not a point); inventory UDI007 (AUTOCLOSE) is a Cobaltite limitation. Real places about 45 UDI + 9 UAR. Size: M is wrong, L: remaining estimate 6-7 h. Plan: first commit = UAR compile-time points + MF directive points of options.rs; then SQL options, configuration.rs, given.rs, dialects.rs, run-time undefined results.
- 2026-12-25 11:45 runtime-engineer: coded: registry UAR002-004,006,007,012 (arithmetic.toml), UDI001,003-005,009-040,059 (directives.toml), retired UAR005,008, UDI041-052,060; options.rs places ask decide() (helpers unsettled/unsettled_why; for-file path now also reports Unsettled), ir UAR places + UDI038 in calls.rs (syntax::refused_point), UDI001 in description given.rs with program policy (interp + native callers); UDI006 now asked (NOT_YET_ASKED shrinks). Tests: interp micro_focus_defaults (34 directive cases x5 levels), micro_focus (UAR 6 cases x4 levels, UDI038), micro_focus_dbcs (UDI006), options (UDI009, UDI059), ebcdic (UDI001), cli unspecified (check JSON UDI031/UDI009). Docs en/zh/ja + inventory. First EC2 run: interp UDI038 case needed RTNCODE-SIZE; rules unspecified needed UDI010-013 entries (fixed). Deferred: UDI002 (grammars strict mode, no policy; outside claims), UDI053-058 (runtime configuration read without policy), UAR009-011 (run-time undefined results shared with Java/native texts). progress 70 (basis: 49 of 60 real places moved; tests+docs written, not yet green).
- 2026-12-25 11:49 runtime-engineer: committed 9f89275ca. EC2 green: rules lib 79, mf_directives 4, manual_pages 3, unspecified 19; interp ebcdic 18, micro_focus 181 (4 ignored), micro_focus_dbcs 56, micro_focus_defaults 6, options 38, sql 158; semantics options, ir lib passed; cli unspecified 10; java unspecified 2, micro_focus 67, programs 34; workspace check --tests 0 warnings.
- 2026-12-25 11:51 runtime-engineer: UDI053-058 left open: cobaltite-runtime configuration.rs has 11 Taken::Default tuners (not only the inventory's 5), all parsed without a policy; moving them means passing the policy into configuration parsing (runtime and native), and Java reads no COBCONFIG. UAR009-011 left open: the run-time Fault::Undefined texts are shared by Rust, Java and native and need a policy at run time. Both are follow-up work. progress 82 (basis: 49 of 60 places moved; the 11 left are listed). ec2.md line removed, target/tmp deleted.
- 2026-12-25 12:09 runtime-engineer: review return (3 must-fix) fixed in 32d5011e6: AUTOCLOSE now a not-yet refusal citing BKUIUIWNSYS004, message pinned in options.rs tests; Java test size_error_without_phrase_with_hexadecimal_floating_point_is_not_yet_in_java (IBM rules with run.size-error-decimal undefined: run gives DONE, Java refuses) for retired UAR008; registry test points_without_values_are_refused_at_every_level (scans the unsettled/unsettled_why/refused_point/UDI001 calls, 44 codes, no values, refused at refuse/measured/unguaranteed), comments fixed. EC2: workspace check --tests 0 warnings; rules lib options 52, unspecified 20; java hexadecimal 12; cli compile compiled_programs_do_what_run_does 1/1 (includes command-line-linkage-ebcdic-mf). Docs: UAR008 bullet names the Java test (en/zh/ja), inventory UDI060 row text.
- 2026-12-25 12:12 runtime-engineer: PM addition: docs/dialects/compatibility/screens.md (en/zh/ja) now says AUTOCLOSE is refused as not done yet (its page BKUIUIWNSYS004 tells that EXIT PROGRAM ends the window syntax and the screen is shown again); removed it from the list of what no page tells. Commit 15a1a66d3, docs only, no EC2 run.

## Result

- Moved 49 places onto the registry, each asked with decide("CODE"): UAR002-004, 006, 007, 012 (arithmetic.toml); UDI001, 003-040, 059 (directives.toml); UDI006 is now asked. Retired: UAR005 (= UAR001), UAR008 (Java limit), UDI041-052 (test duplicates), UDI060 (AUTOCLOSE, a Cobaltite limit). Unspecified.java regenerated.
- Tests at each place, at the default and at non-default levels: interp micro_focus_defaults (34 directive cases x5 levels), micro_focus (6 UAR cases, UDI038), micro_focus_dbcs (UDI006), options (UDI009, UDI059), ebcdic (UDI001), semantics options (Sure + code), cli unspecified (check JSON, exit 1, run prints nothing).
- Docs: unspecified-behaviour.md en/zh/ja (277 points; UDI 40, UAR 7), unspecified-inventory.tsv.
- Open: UDI002 (grammar strict mode, no policy, outside claims), UDI053-058 (run-time tuners, configuration parsed without a policy; 11 tuners), UAR009-011 (run-time undefined results). Suggest follow-up tasks.
- crates/cobaltite-ir/src/operands.rs: one-line edit (UAR004 in power). T0480 also edits this file, so the merge may need a trivial resolve.

## Notes for others
- 2026-12-24 10:53 pm: brief addition (lesson of 2026-12-24 round): every registered point needs a test that drives a program to its refusing place and pins the code (point()/unspecified_text), at the default and a non-default level, test name/comment citing the manual page; an unreachable place is not a point (retire the code). Self-check this before reporting; reviewers reject otherwise.
- 2026-12-25 11:18 pm: dispatched (user "继续"; box up for other tasks).
- 2026-12-25 11:52 pm: 9f89275ca verified; review dispatched; 11 left places -> T0492-T0494. One-line edit in operands.rs overlaps T0480 claims (merge fix expected).
- 2026-12-25 12:01 pm: review (a6e2cb7eb51007db1) must-fix 3 (UDI060 text, UAR008 Java test, nonexistent tests in comments) sent back. Inventory gap -> T0496.
- 2026-12-25 12:10 pm: 32d5011e6 verified (clean). Sent back for screens.md:154 (stale AUTOCLOSE text); re-review after.
- 2026-12-25 12:11 pm: 15a1a66d3 verified (clean); re-review sent to the original reviewer.
- 2026-12-25 12:13 pm: re-review (a6e2cb7eb51007db1) passed; ready-to-merge. Nit (AUTOCLOSE message wording) relayed to T0496.
- 2026-12-25 12:26 pm: merged in batch 256 (main f0f88393e).
