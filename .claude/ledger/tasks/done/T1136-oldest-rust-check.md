---
id: T1136
title: The check with the oldest Rust (1.91.1) is red on main; our full test does not run it
short: 最旧 Rust 版本编译失败
state: merged
priority: high
size: S
estimate_h: 0.7
owner: grammar-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1136
branch: t1136-oldest-rust
depends: []
claims: []
progress: 100
actual_min: 3
batch: 297
updated: 2026-12-30 03:13
---

## Brief

GitHub job terminal, step 'Check with the oldest Rust', red since batch 296: internal compiler error (broken MIR) at crates/cobaltite-grammars/src/dialects.rs:844, closure 'move |v| Dialect { version: Some(*v), ..d }' in all_versions. 1) Write that line so that 1.91.1 accepts it, same result, with a comment that says why. Look for the same form (struct update from a captured value in a closure) in what batch 296 added. 2) The same check belongs into our full test before a push: say which command the workflow uses (.github/workflows/test.yml) and give the lines for ~/.cobaltite/ec2/pool-merge.sh as a proposal in the report; do not edit that script. No machine runs tonight: compile tomorrow in the pool with 1.91.1. No behaviour changes: the brief is the design (README, Stages).

## Log

- 2026-12-29 23:08 grammar-engineer: cause read in the log of GitHub job 162477950030: `[Level; 3_usize] is not a subtype of [Level; UnevaluatedConst condition_levels]`. A move closure with `..d` captures each field by itself; the new field `condition_levels` is an array of computed length. The line itself is old.
- 2026-12-29 23:08 grammar-engineer: closure rewritten, patch ~/.cobaltite/patches/batch297/t1136/t1136.patch (applies to koopa-rs-join297); not compiled, not committed. Progress 80 %: the compile with 1.91.1 and the tests are left.

## Time

- 2026-12-29 23:06 → 2026-12-29 23:08 grammar-engineer

## Result

- all_versions copies the whole `d` in the closure and sets `version`: same result, `d` is captured whole.
- Same form elsewhere (searched by script, all closures with a struct update of a captured value): no other `move` closure; no other non-test closure takes a field of computed array length by itself. The compiler named only this place in cobaltite-grammars; the crates that depend on it were not reached by 1.91.1 and are open until it runs.
- To run, in a pool machine: `cargo +1.91.1 check --locked --workspace`, then `cargo test --locked --no-fail-fast -p cobaltite-parser --test dialects`.
- Proposal for pool-lane.sh and pool-merge.sh: in the report to the PM.

## Notes for others

## Review 1 (PASS)

T1136 review by reading; nothing was compiled. The patch equals the worktree diff and applies to koopa-rs-join297.
(1) Design (the brief): PASS. It gives the cause, the place, "same result", the search for the same form and the 1.91.1 check; no behaviour changes, so no case table is needed.
(2) Code: PASS. No findings.
- Same result: `Dialect` is `Copy`. The closure copies all of `d` and sets only `version`, as `..d` did. The order and the dialects without versions (`one`) are unchanged.
- Capture: `let mut of_version = d;` uses `d` as a whole place, so under edition 2021 the move closure captures one `Dialect`, not single fields. That removes the per-field capture of `condition_levels` (dialects.rs:111) which the ICE names.
- Same form elsewhere: I found no other `move` closure with it in non-test code. `may_allow` (dialects.rs:1400, `..*self`) is not `move` and reads through `&self`, so it should capture the reference; only the compiler proves that.
- Tests: all_versions is covered in crates/cobaltite-parser/tests/dialects.rs: `micro_focus_versions_of_reserved_words` (:224) pins the full MF list and order, `lists_of_reserved_words` (:192) runs over every dialect, `versions_of_reserved_words` (:350) covers FUJITSU. None compares the other fields one by one; the whole copy makes that unnecessary.
- Open for loop 3: an ICE can hide later ones, also in dependent crates. Needed: `cargo +1.91.1 check --locked --workspace` to exit 0 (the command of test.yml:150; it needs apps/cobaltite-gui/dist/index.html), then `cargo test --locked --no-fail-fast -p cobaltite-parser --test dialects`.
- Not reviewed: the proposal for pool-merge.sh; it is only in the author's report, not in the patch.
- 2026-12-30 03:13 pm: pushed with the first part of batch 297 (6a6b5bda6).
