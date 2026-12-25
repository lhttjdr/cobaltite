---
id: T0230
title: compatibility.md MF directive counts - refused-whole 66 vs 33 + 35 listed (off by 2, since before batch 202)
owner: docs-writer
priority: 2
size: S
estimate_h: 0.2
actual_min: 4
progress: 100
state: merged
worktree: ../koopa-rs-t0230-compat-counts
branch: t0230-compat-counts
depends: []
claims: [docs/{,zh/,ja/}compatibility.md (MF directive count lines and the "others" table only), crates/cobaltite-rules/tests/mf_directives.rs (counts assertion, read only unless it is wrong)]
evidence: [batch 202 merge report: 178 accepted + 33 refused in part + 66 refused whole = 277; the table has 35 entries; 33 + 35 = 68 != 66; before: 33 + 36 = 69 vs 67]
commits: [2febd934c]
updated: 2026-12-22
---

## Brief

Find what the three counts mean (the mf_directives test pins [66, 35, 178] or similar) and why the prose and the table disagree by 2; make the docs say what the test and code say, in en/zh/ja. If the code count itself is wrong, report instead of changing it.

## Time

- 2026-12-22 21:56 → 22:00 docs-writer (4 min)

## Log

- 2026-12-22 pm: created from the batch 202 merge report.
- 2026-12-22 21:57 docs-writer: mf_directives.rs `each_directive_of_the_list` pins [Whole, Partly, Accepted] = [66, 33, 178] of 277. Whole = DOTNET + 32 IL… (33) + 33 others. The docs table of "others" listed 35: `JAPANESE` (8V) and `NCHAR` (4J) are Partly in the code (refused only `"1"`, accepted at level 2), as the prose already says. The Partly table had 27 rows + "5 more" (NO form only) but only 4 are NO-only (CANCEL, CSI, FASTSORT, FCD3), and lacked JAPANESE/NCHAR: 27 + 5 = 32, not 33. The code count is right.
- 2026-12-22 21:58 docs-writer: en/zh/ja: "35 others" -> 33, table regenerated from the test's Whole list (33 entries, JAPANESE and NCHAR removed); Partly table: rows JAPANESE `"1"` and NCHAR `"1"` added, "5 more" -> "4 more" (now 29 + 4 = 33). Uncommitted in worktree, git diff --stat 39 lines per file. progress 100 (all three counts match the test).
- 2026-12-22 22:01 docs-writer: committed 2febd934c on PM request (docs only, manual_pages in next batch).

## Result

Docs-only, commit 2febd934c in t0230-compat-counts: docs/{,zh/,ja/}compatibility.md now say 33 + 33 whole, 29 rows + 4 NO-only partly, matching mf_directives.rs [66, 33, 178]. Cause: JAPANESE and NCHAR moved to Partly (accepted but level 1) without the tables following; "5 more" was 4. Code count correct, not changed. For the batch: cargo test -p cobaltite-rules --test manual_pages (pages cited: 8V, 4J already tested in mf_directives.rs). No new claim without a test.

## Notes for others
- 2026-12-22 21:55 pm: dispatched (box down).
- 2026-12-22 21:59 pm: 2febd934c verified (docs only); ready-to-merge, manual_pages in the next batch.
- 2026-12-22 23:06 pm: merged in batch 203, main 227b88e88 pushed.
