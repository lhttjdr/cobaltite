---
id: T0863
title: Our own checks before a review - clippy, exhaustive matches, refusals without a test, docs in three languages
state: merged
worktree: ../koopa-rs-t0863-precheck
branch: t0863-precheck
priority: high
owner: general-purpose
size: M
estimate_h: 1.2
actual_min: 55
progress: 100
commits: [b44721742]
depends: []
claims: [tools/dev/precheck.sh, workspace lints in Cargo.toml, skill task-work, rules/testing.md]
---

## Brief

Asked by the user on 2026-12-28: can a linter rule out part of the review returns? Now: no clippy or fmt settings, neither runs in CI or in the skills; our own checks (dialect_questions, manual_pages, docs_contents, unspecified) run only with the whole crate, so in batch 290 they came after the reviews.

One command, tools/dev/precheck.sh, that an author runs before a commit goes to review, on the changed files against main:

1. cargo check with 0 warnings, and clippy with a small set of lints chosen for real defects. First clippy::wildcard_enum_match_arm for the matches on Operation and other enums of the IR (undefined.rs `_ => Vec::new()` was returned twice in T0707). Existing hits get a baseline; only new ones fail. No style lints, no mass reformatting.
2. The four own checks named above.
3. New: a refusal text or code added in the diff which no test names; a changed docs page whose zh or ja page did not change; ledger ids and dates in docs.
4. The related tests of the changed crates, and that the committed tree compiles without uncommitted files.

Measure it on the commits returned in batch 290 (5c7839e27, d2be68043, 2a066e083, d7aaaaad0 + 01796c94a, 90bb6b465): which returns would it have stopped? Drop a check which finds nothing or cries wolf.
Beside it, for file sharing: tests that generate the order of OPEN/CLOSE of two descriptions and compare with a simple model (T0844 and T0859 had only hand-picked orders). Own task if it is large.

## Time

- 2026-12-29 00:01 → 00:56 general-purpose (55 min, about 25 of them waiting for the build lock)

## Log

- 2026-12-28 23:13 pm: created at the user's question.
- 2026-12-29 00:50 general-purpose: b44721742 on t0863-precheck (main 794f46937 taken in). Each check was run on the commits of batch 290, each against its parent, in a worktree of its own (removed).
- 2026-12-29 00:55 general-purpose: precheck of b44721742 against 794f46937: ok (25 s), 31 rule tests; precheck_test.py 11/11.

## Result

`tools/dev/precheck.sh [--no-tests] [<base>]`, its text checks in `tools/dev/precheck.py`, tests `python3 tools/dev/precheck_test.py` (11). Named in the skill task-work and in rules/testing.md.

What it finds in batch 290 (runs of the command, --no-tests):

| Commit | Result | Return behind it |
| --- | --- | --- |
| 90bb6b465, the merged work of the tasks, 126 s | FAILED | `_` in 8 matches of the IR, among them the operations and conditions of HOSTFD which T0707 forgot; 6 refusals no test has (4 of MCF, 2 comparisons of a CLOB, T0842); lines of 14 new or changed inventory rows (UTP030 and UTP031 of T0608); dialect_questions and unspecified red |
| 5c7839e27, 81 s | FAILED | dialect_questions and unspecified red (from the merge before it). Its own return, `forgetting_uses`, is not in its diff: found only against the base of the task |
| 8911ba963 | FAILED | `_` at undefined.rs:628 hides SetObject, SetClass, Point: what 36c34e871 then added |
| 2a066e083 (text only), d2be68043, d7aaaaad0 | ok | not found: errors of logic (rollback of TEMPPUT, a level 77, Java without the change) |
| 01796c94a (text only) | ok | not found: order of CLOSE, gate |
| 288011fba, passed its review, 77 s with its tests | ok | |

Not caught by any check: a value or rule which differs from the page, order of locks, a case next to the one worked on outside the IR matches, a refusal with a test which does not reach all of its places.

False hits: the text checks on 126 commits of main and the batch leave 116 clean. The other 10 have wrong totals or lines of the inventory, which were wrong at that commit; no refusal, spacing or language hit among them.

Left out, as they cry wolf:
- lines of older inventory rows which move with each change of their file (up to 50 a commit; they are put right at the merge);
- all 1549 hits of wildcard_enum_match_arm: only Operation, End and Condition, only a match naming 5 variants or more, only where the diff touches it (30 such matches exist);
- a rule changed in Rust and not in Java or native: of 63 commits on the files of keyed and shared files 32 change one side only, mostly rightly; of 284 changes of files with the same name in interp and native 222.

Not done: tests with a generated order of OPEN and CLOSE against a simple model; a task of its own.
