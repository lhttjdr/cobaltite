---
id: T0575
title: "USQ080: MODE=ANSI14/ISO14 without CLOSE_ON_COMMIT, whether COMMIT/ROLLBACK closes all explicit cursors (pages disagree) - refuse by default"
owner: procobol-engineer
priority: high
size: S
estimate_h: 0.7
actual_min: 20
commits: f469e2109
progress: 100
state: merged
worktree: ../koopa-rs-t0575-procobol-ansi14
branch: t0575-procobol-ansi14
depends: T0559 T0574
claims: crates/cobaltite-description/src/sql.rs (Session::closes_cursors), Java CobolSql closesCursors, crates/cobaltite-rules sql.toml (USQ080), unspecified registry/inventory, docs/unspecified-behaviour.md, docs/using/input/sql.md
---

## Brief

T0574 found the pages in conflict (tasks/T0574-ansi14-close-on-commit.md Result; docs/evidence/sql.md#procobol-ansi14-close-on-commit-t0574): COMMIT 3.6 (LNPCB-GUID-F6D78EC6) and ROLLBACK 3.7 (LNPCB-GUID-C323E4D2) say all explicit cursors close under ANSI modes; Table 14-1 (LNPCB-GUID-B8F5D2F9) and 14.8.6 (LNPCB-GUID-839B1E64) give CLOSE_ON_COMMIT=NO for ANSI14. Register USQ080 (next free) under the T0356 policy: under ANSI14/ISO14 with CLOSE_ON_COMMIT not given, an OPEN/FETCH/CLOSE of a cursor after COMMIT or ROLLBACK (where the answer matters) is refused at the default level and accepted with a warning at `unguaranteed` (state which reading is used). Explicit CLOSE_ON_COMMIT=YES/NO settles it (14.8.6); ANSI and ANSI13 unchanged. Change the current certain-close treatment from T0552/T0559 and fix the Session::closes_cursors comment. Tests in run and Java at the refusal places, default and non-default level, names citing the four GUIDs; Oracle test with COBALTITE_ORACLE_KEEP=1 in the task slot; regenerate Unspecified.java (COBALTITE_WRITE_UNSPECIFIED=1); counts in unspecified-behaviour.md en/zh/ja and unspecified_sql.rs.

## Time

- 2026-12-26 03:28 → 03:36 (8 min) procobol-engineer
- 2026-12-26 03:44 → 03:49 reviewer (2 min, 5 min for T0575 and T0561 together)
- 2026-12-26 04:19 → 04:40 (10 min of 21 for T0575 and T0561 together) procobol-engineer, EC2 round

## Log

- 2026-12-25 pm: created from T0574 (not settled).
- 2026-12-26 03:44 procobol-engineer: code, tests and docs written; NOTHING compiled or run (box stopped on purpose), only read by eye. Uncommitted in the worktree. State after T0575 alone: C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/t0575.patch (temporary folder; the worktree is the original). Progress 70: all is written; the compile, test and commit steps are left.
- 2026-12-26 04:36 procobol-engineer: committed alone (tree tested by itself in a second folder: check 0 warnings; rules, description --lib, interp sql 491 passed, 0 failed). Both together: cargo check --workspace --tests and cobaltite-cli --features oracle, 0 warnings. rules, description --lib, interp (all), java sql + unspecified: 1789 passed, 4 failed (the two new T0561 tests, in run and in Java: they declared the indicator COMP-5); after the fix the filters indicator_minus_2 and ansi_ pass (run 12, Java 12). tools/oracle-test.sh slot merge (AL32UTF8): description 80 + 13, oracle 39, 0 failed; oracle_sjis skipped its database tests (COBALTITE_ORACLE_JA16SJIS not set, file claimed by T0623). Target removed, slot merge given back.
- 2026-12-26 04:40 procobol-engineer: the first java run of T0575 alone was cut by my own cleanup (target deleted while it ran, 2 false failures). Run again from the commits: f469e2109 java sql 260 + unspecified 2, 0 failed; 03dcbead1 check --workspace --tests 0 warnings, interp sql 233, java sql 262 + unspecified 2, 0 failed. Folders w/t0575-* removed from the box.

## Result

Done: committed f469e2109, green alone and with T0561. With Oracle (run, compiled as the test does, Java) cursor_after_commit_with_mode_ansi14_usq080 passes. Review of the diff: PASS before; the code did not change since.

Earlier state, before the EC2 round:

Blocked: needs EC2. Uncommitted, never compiled.

- With MODE=ANSI14/ISO14 and no CLOSE_ON_COMMIT, the next OPEN, FETCH or CLOSE of a cursor which only that disputed rule closes is USQ080: refused by default and at `measured`, `unguaranteed` = closed (3.6, 3.7, as MODE=ANSI) with a warning. CLOSE_ON_COMMIT given settles it; ANSI and ANSI13 unchanged.
- Rust: `oracle.rs` (`close_on_commit_open`), `sql.rs` (`Open.unsettled`, `closes_cursors`, `frees`, `commit_settled`, `not_closed`), `sql/variables.rs` (one constructor).
- Java: `CobolSql`: the options field `closeOnCommitOpen` and its parsing, `Open.unsettled`, `closesCursors`, `frees`, `commitSettled`, `notClosed`; `Unspecified.java` rows made by a script from the TOML texts, not by the generator.
- The existing test `statements_on_a_closed_cursor_usq077_5_11_e_10` now gives CLOSE_ON_COMMIT=YES in its ANSI14 case.
- The clause asked for in the T0574 note (6.7.47) is in docs/evidence/sql.md, three languages.

Tests left (all):
1. `cargo check --locked --workspace --tests`, and `cargo check --locked -p cobaltite-cli --features oracle --tests`: 0 warnings
2. `cargo test --locked --no-fail-fast -p cobaltite-rules` (unspecified_sql, unspecified, manual_pages, lib)
3. `cargo test --locked --no-fail-fast -p cobaltite-description --lib`
4. `cargo test --locked --no-fail-fast -p cobaltite-interp` with the filters `cursor_after_commit_with_mode_ansi14_usq080`, `statements_on_a_closed_cursor_usq077`, `open_of_an_open_cursor`, `cwh_sql99`
5. `cargo test --locked --no-fail-fast -p cobaltite-java --test sql --test unspecified` (if `unspecified` differs: `COBALTITE_WRITE_UNSPECIFIED=1` and copy Unspecified.java back)
6. `COBALTITE_ORACLE_KEEP=1 tools/oracle-test.sh`, task slot (new `cursor_after_commit_with_mode_ansi14_usq080`; also `statements_on_a_closed_cursor_usq077`, `open_of_an_open_cursor_and_close_of_a_closed_one_by_mode`)

## Notes for others
- 2026-12-25 21:25 pm: note from T0574 review: in docs/evidence/sql.md (en/zh/ja) 6.7.47 MODE sits under "When MODE=ANSI"; ANSI14 is on the close-all side only because the parenthesis excludes ANSI13|ORACLE (4.4.4 and 7.5 name ANSI14). Add that clause when touching the section.
- 2026-12-26 03:28 pm: dispatched (t0575-procobol-ansi14), code first without the box; estimate 0.7 h.
- 2026-12-26 03:44 pm: review with T0561 dispatched.

## Review

- 2026-12-26 03:49 reviewer: **PASS** (read only; nothing compiled or run, the tests listed in Result are still due).
- Point: really unsettled. Read in the 26 guide: 3.6 and 3.7 close all explicit cursors with ANSI14; Table 14-1 and 14.8.6 give CLOSE_ON_COMMIT=NO, other cursors stay open.
- Places: `commit_settled` / `commitSettled` is the first step of `not_closed` / `notClosed`, before answers or database. Default, `measured`, `unguaranteed`, given YES/NO, FOR UPDATE, WITH HOLD, CWH_SQL99=NO, RELEASE and REQUEST END are each driven by a program. Run and Java have the same conditions and message.
- toml, Unspecified.java, inventory, counts (352 / 62 / 74) and the docs in en, zh, ja agree. No compile error found by reading.
- 2026-12-26 03:49 pm: review PASS; ready for the EC2 round of batch 279 (commit apart from T0561).
- 2026-12-26 04:01 procobol-engineer: one correction after the PASS: the total of the inventory in unspecified-behaviour.md (en, zh, ja) is 575, not 574; t0575.patch redone, nothing else in it changed.
- 2026-12-26 04:40 pm: 03dcbead1 verified; batch 279.
- 2026-12-26 05:30 pm: merged in batch 279 (main d6a30128a), pushed.
