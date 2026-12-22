---
id: T0230
title: compatibility.md MF directive counts - refused-whole 66 vs 33 + 35 listed (off by 2, since before batch 202)
owner: docs-writer
priority: 2
size: S
estimate_h: 0.2
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0230-compat-counts
branch: t0230-compat-counts
depends: []
claims: [docs/{,zh/,ja/}compatibility.md (MF directive count lines and the "others" table only), crates/cobaltite-rules/tests/mf_directives.rs (counts assertion, read only unless it is wrong)]
evidence: [batch 202 merge report: 178 accepted + 33 refused in part + 66 refused whole = 277; the table has 35 entries; 33 + 35 = 68 != 66; before: 33 + 36 = 69 vs 67]
commits: []
updated: 2026-12-22
---

## Brief

Find what the three counts mean (the mf_directives test pins [66, 35, 178] or similar) and why the prose and the table disagree by 2; make the docs say what the test and code say, in en/zh/ja. If the code count itself is wrong, report instead of changing it.

## Time

## Log

- 2026-12-22 pm: created from the batch 202 merge report.

## Result

## Notes for others
- 2026-12-22 21:55 pm: dispatched (box down).
