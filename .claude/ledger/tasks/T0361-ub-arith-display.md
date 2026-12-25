---
id: T0361
title: "UB module: arithmetic and DISPLAY (UAR, UDI)"
owner: runtime-engineer
priority: medium
size: M
estimate_h: 3.0
actual_min: 0
progress: 70
state: running
started: 2026-12-25 11:18
updated: 2026-12-25 11:45
worktree: ../koopa-rs-t0361-ub-arith-display
branch: t0361-ub-arith-display
depends: T0359
claims: crates/cobaltite-rules/unspecified (UAR, UDI rows), interp arithmetic/DISPLAY refusal sites, Java counterparts, docs unspecified-behaviour + inventory
---

## Brief

Item 3 of the split list in tasks/T0356-unspecified-behaviour-policy.md (Result); design in docs/unspecified-behaviour.md, rows in docs/unspecified-inventory.tsv (after T0356 merges).

User decisions 2026-12-24: one central module (registry, resolver, one diagnostic path); global default `refuse` plus per-rule overrides by code/name/prefix; `measured` only from GnuCOBOL (GC), Oracle Free, IBM MQ developer queue manager, else still refused; the 14 rules accepted today as open/assumed join the registry and are refused by default too (tests and examples that need them get an explicit override).

Every entry: test naming the manual pages searched; Rust/Java/native equal; docs en/zh/ja; compatibility.md where support changes.

## Time
- 2026-12-25 11:18 → (open) runtime-engineer

## Log

- 2026-12-24 pm: created from T0356 split list.
- 2026-12-25 11:22 runtime-engineer: read design + inventory; scope per split list is UAR (11 rows) + UDI = directives/options/run-time configuration (58 rows), not DISPLAY (title). UDI041-052 are test duplicates (no codes); UAR005 already UAR001 (T0413); UAR008 is a Java limitation (not a point); inventory UDI007 (AUTOCLOSE) is a Cobaltite limitation. Real places about 45 UDI + 9 UAR. Size: M is wrong, L: remaining estimate 6-7 h. Plan: first commit = UAR compile-time points + MF directive points of options.rs; then SQL options, configuration.rs, given.rs, dialects.rs, run-time undefined results.
- 2026-12-25 11:45 runtime-engineer: coded: registry UAR002-004,006,007,012 (arithmetic.toml), UDI001,003-005,009-040,059 (directives.toml), retired UAR005,008, UDI041-052,060; options.rs places ask decide() (helpers unsettled/unsettled_why; for-file path now also reports Unsettled), ir UAR places + UDI038 in calls.rs (syntax::refused_point), UDI001 in description given.rs with program policy (interp + native callers); UDI006 now asked (NOT_YET_ASKED shrinks). Tests: interp micro_focus_defaults (34 directive cases x5 levels), micro_focus (UAR 6 cases x4 levels, UDI038), micro_focus_dbcs (UDI006), options (UDI009, UDI059), ebcdic (UDI001), cli unspecified (check JSON UDI031/UDI009). Docs en/zh/ja + inventory. First EC2 run: interp UDI038 case needed RTNCODE-SIZE; rules unspecified needed UDI010-013 entries (fixed). Deferred: UDI002 (grammars strict mode, no policy; outside claims), UDI053-058 (runtime configuration read without policy), UAR009-011 (run-time undefined results shared with Java/native texts). progress 70 (basis: 49 of 60 real places moved; tests+docs written, not yet green).

## Result

## Notes for others
- 2026-12-24 10:53 pm: brief addition (lesson of 2026-12-24 round): every registered point needs a test that drives a program to its refusing place and pins the code (point()/unspecified_text), at the default and a non-default level, test name/comment citing the manual page; an unreachable place is not a point (retire the code). Self-check this before reporting; reviewers reject otherwise.
- 2026-12-25 11:18 pm: dispatched (user "继续"; box up for other tasks).
