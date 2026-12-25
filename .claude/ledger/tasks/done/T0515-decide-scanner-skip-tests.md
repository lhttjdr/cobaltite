---
id: T0515
title: "UB scanner: count only decide(\"CODE\") at product places, not in tests"
owner: runtime-engineer
priority: medium
size: S
estimate_h: 1
actual_min: 6
started: 2026-12-25 14:46
progress: 100
finished: 2026-12-25 14:52
state: merged
worktree: ../koopa-rs-t0515-decide-scanner
branch: t0515-decide-scanner
depends:
claims: crates/cobaltite-rules/tests/unspecified.rs
commits: [356a3934b]
updated: 2026-12-25 14:52
---

## Brief

`every_point_is_asked_for_and_every_code_asked_is_registered` (crates/cobaltite-rules/tests/unspecified.rs:106) searches for the text `decide("`. It also counts calls in test files (e.g. `registry().decide("USQ05x", …)` in unspecified_sql.rs), so a point whose place was removed or renamed (e.g. to `decided("…")`) still passes. Found in the T0455 round-3 review (tasks/T0455-plsql-char-bytes-charsets.md, 2026-12-25 13:3x).

Done: the scan skips tests/ dirs and #[cfg(test)] modules (or otherwise counts only product code); every registered code must have a literal decide at a product place; fix any code that then fails (list them in Result). Test of the scanner itself with a fixture. No docs change unless the contract in docs/unspecified-behaviour.md describes the scan (then en/zh/ja).

## Time
- 2026-12-25 14:46 → 14:52 runtime-engineer (6 min)

## Log

- 2026-12-25 pm: created from T0455 round-3 review.

- 2026-12-25 14:48 runtime-engineer: survey: only test files ask UMQ900/UMQ901 (test registry) and USQ055; USQ055 has a product place via decide_at("USQ055" in cobaltite-description/src/sql.rs:451, so the scan accepts decide_at too.
- 2026-12-25 14:50 runtime-engineer: scan rewritten (skips tests/test/benches folders, tests.rs, comments, #[cfg(test)] items; word-boundary decide("/decide_at("); fixture test added. EC2: -p cobaltite-rules --test unspecified 21/21, --test manual_pages 3/3; mutation (no decide_at) fails at USQ055 as expected; cargo check --workspace --tests 0 warnings. Progress 100% (all done-when items).
- 2026-12-25 14:51 runtime-engineer: commit 356a3934b; docs/unspecified-behaviour.md en/zh/ja line 684 updated (it describes the scan; no other running task claims it).

## Result

- Commit 356a3934b on t0515-decide-scanner: crates/cobaltite-rules/tests/unspecified.rs (codes_asked_in, without_test_items, without_comments, skip_literal, NOT_PRODUCT_FOLDERS; fixture test the_scan_counts_only_literal_decides_of_product_code), docs/{,zh/,ja/}unspecified-behaviour.md.
- Codes that failed under the product-only scan: none. USQ055 is asked through decide_at (accepted as a decide literal); UMQ900/901 are the test registry only.
- Accepted styles: decide("CODE" as free call, method (self.decide, registry().decide) or closure; decide_at("CODE". Kept: #[cfg(any(feature = "oracle", test))] items (product under the feature).
- Tests: -p cobaltite-rules --test unspecified 21/21, --test manual_pages 3/3, cargo check --locked --workspace --tests 0 warnings.
- Limits: a literal #[cfg(test)] inside a string in product code would strip the following item (fails loudly, never passes falsely); a raw string containing decide("CODE") would count.

## Notes for others
- 2026-12-25 14:46 pm: dispatched (main dc4fe1c8c, user approved box round 14:47).
- 2026-12-25 14:52 pm: 356a3934b verified; review dispatched.
- 2026-12-25 14:54 pm: review PASS (abd0d86596f83609b). Nits left: skip_literal char quote ends 1 byte early (unspecified.rs:129); fixture lacks test/benches/tests.rs skips; docs omit benches/tests.rs. ready-to-merge (next batch).
- 14:52-15:00 reviewer (8 min)
- 2026-12-25 15:10 pm: batch 262 merge started.
- 2026-12-25 15:27 merge: batch 262 green, merged in main 7052c33a7 (pushed); fm4 260 binaries 3533/0, check 0 warnings x3, golden 3/3, NIST Java 384/387/386, compiled 392/403/403, oracle 108, mq 21.
- 2026-12-25 15:27 merge: after merging T0508 the scanner test (crates/cobaltite-rules/tests/unspecified.rs) passed: every registered code incl. USQ058-USQ062 found at a literal product decide.
- 2026-12-25 15:27 pm: merged in batch 262 (main 7052c33a7), closed.
