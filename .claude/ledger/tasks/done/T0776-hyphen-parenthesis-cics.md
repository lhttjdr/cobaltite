---
id: T0776
title: EXEC CICS and EXEC DLI - A-(B) in an argument may read the name "A-"
state: merged
priority: medium
owner: procobol-engineer
size: S
estimate_h: 0.5
actual_min: 6
progress: 100
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0686-given-tables
branch: t0752-java-block-tables
depends: [T0769]
claims: [CICS.kg word rule, DLI word rule]
commits: [51d8efcdb]
---

## Brief

From T0769 (Open). By reading, `LENGTH(A-(B))` may give the name `A-`, as CICS.kg has its own word rule. Show it, then use the split of T0769; no second rule. A test either way.

## Time

- 2026-12-26 21:13 to 21:17 procobol-engineer: code only, nothing compiled or run.

- 2026-12-27 00:46 → 02:43 procobol-engineer (2 min, share of one session, set by the pm)

## Log

- 2026-12-26 21:13 pm: created and sent to the author of T0769.
- 2026-12-26 21:17 procobol-engineer: by reading, CICS has the defect and DLI has not. CICS.kg uses the rule of SQL.kg now. Tests, docs and patch written; not compiled.
- 2026-12-27 02:42 procobol-engineer: one commit 51d8efcdb for T0752 T0737 T0711 T0757 T0765 T0766 T0769 T0776: only the whole tree was tested, not each task alone. Unit suites 173 binaries, golden full 3/3, NIST samples (run, Java), check 0 warnings (with the feature oracle too). Oracle at both sets: whole suite, then 14 affected tests again after the last fix. no change after the review.

- 2026-12-27 02:55 pm: reviewed PASS and joined in branch batch283 (44211597d); Spot took the box 4 minutes into the full test. Waits for the full test of the next round (batch 284).

- 2026-12-27 13:02 pm: merged with batches 284 to 286, main 91fe02e7a.

## Result

Patch `C:/Users/lhttjdr/.cobaltite/patches/T0776.patch`, on bb79e92c7 + T0752 + T0757 + T0765 + T0766 + T0769 (the six give the worktree exactly).

- CICS, defect by reading: the loop of `word` in CICS.kg put the hyphen which `EndingHyphens` had taken off back on the name. `word` is `sql::cobolWord` now, which takes a hyphen only with a part of a word after it. No second rule.
- DLI, no defect by reading: its names are those of Cobol.kg. `SEGLENGTH(A-(B))` is refused as an expression, like `SEGLENGTH(A - (B))`; pinned with a test, not changed.
- Java refuses every EXEC CICS, so there is no test in Java.
- Tests: `a_difference_with_a_parenthesis_in_an_option_8_3_1_1` (interp, cics.rs), two cases in `names_in_special_places` (semantics, model.rs), two in `what_is_refused` (interp, dli.rs).
- Docs: docs/dialects/compatibility/execution.md (en, zh, ja).

To run in the round: `cargo test --locked --no-fail-fast -p cobaltite-grammars -p cobaltite-parser -p cobaltite-semantics -p cobaltite-interp`; golden full together with T0769, as a grammar changes.

## Notes for others
- 2026-12-26 21:18 pm: waits for T0769; both reviewed together.
- 2026-12-26 21:21 pm: paused by the user (token limit); agent stopped, work uncommitted in the worktree, may be ahead of the saved patch. Resume here.
- 2026-12-27 00:37 pm: review started.

### Review

2026-12-27 00:39 cobaltite-reviewer, T0776.patch of 00:36, by reading only. **PASS**, on condition that the tests and golden full pass, together with T0769.

- The rule of SQL.kg takes the same words as the old one of CICS.kg, but for hyphens at the end: they stay as tokens of the value. Names of options have none, and a value takes any token between balanced parentheses, so no option and no value reads differently except `A-(B)` and `A- (B)`, now a difference.
- `sql::cobolWord` is private, which only means that it makes no node; Cobol.kg uses rules of `sql::` and `cics::` in the same way.
- The tests show the length and the subscript, and the names in the semantics. DLI is pinned by two refusals.
- 2026-12-27 00:39 pm: review PASS, with T0769; waits for the EC2 round.
- 2026-12-27 00:45 pm: box up; compile, test, commit.
