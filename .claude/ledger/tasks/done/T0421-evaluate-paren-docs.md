---
id: T0421
title: "Docs for T0418: cobc EVALUATE measurement and test names"
owner: docs-writer
priority: high
size: S
estimate_h: 0.5
actual_min: 9
progress: 100
state: merged
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0421-evaluate-paren-docs
branch: t0421-evaluate-paren-docs
depends: T0418, T0413
claims: docs/evidence/README.md, docs/dialects/compatibility-notes/README.md (en/zh/ja)
commits: [74306bebc, 9bbc60734]
updated: 2026-12-25 04:16
---

## Brief

Add the cobc 3.2 EVALUATE-in-parentheses measurement (-std default/mf/ibm/cobol85: compared as if no parentheses) and the two test names alphanumeric_items_in_parentheses_in_evaluate_hrlhlhpdf903 and alphanumeric_item_in_parentheses_in_evaluate_by_dialect_vi_85 to docs/evidence/README.md#mf-syntax-rule-violations-t0412 and Note 22 of docs/dialects/compatibility-notes/README.md, en/zh/ja. From the T0418 tip after T0413 has merged.

## Time
- 2026-12-25 04:07 → 04:14 docs-writer (7 min)
- 2026-12-25 04:14 → 04:16 docs-writer (2 min)

## Log

- 2026-12-25 pm: created from T0418 report (tasks/T0418-evaluate-paren-structural.md, Result/report).

- 2026-12-25 04:08 docs-writer: started; read T0418 Result/Log (02:55 measurement, 03:19 refusals), verified test names in micro_focus.rs:4360/4404, programs.rs:352/403/435.
- 2026-12-25 04:12 docs-writer: evidence/README.md#mf-syntax-rule-violations-t0412: EVALUATE bullet + 2 test names; new section #conditions-where-read-t0418 (ACU WHEN = cond, XOR p. 64, OMITTED, INSTANCE OF, CONTAINS, Hitachi db); Note 22 paragraph + list; compatibility/README.md Pro*COBOL 8.0.3 row (en/zh/ja). CJK spacing check clean.
- 2026-12-25 04:13 docs-writer: commit 74306bebc. EC2 manual_pages (ec2.sh t0421-evaluate-paren-docs) 3/3 passed. Progress 100% (2 of 2 brief items + manual_pages).
- 2026-12-25 04:15 docs-writer: PM asked for a test of the 8.0.3 row: oracle:8.0.3 added to sql_with_the_version_of_pro_cobol; EC2 1/1 passed; commit 9bbc60734.

## Result

Commit 74306bebc on t0421-evaluate-paren-docs (from main 418c4b631, includes 9f3b6692f).
- evidence/README.md (en/zh/ja): EVALUATE in parentheses bullet (MF HRLHLHPDF903 6a/1c, VI-85, FCD 14.10.12 7a, IBM p. 356, cobc 3.2 default/mf/ibm/cobol85 as without parentheses; (N) vs alphanumeric still open, T0422); tests alphanumeric_items_in_parentheses_in_evaluate_hrlhlhpdf903, alphanumeric_item_in_parentheses_in_evaluate_by_dialect_vi_85. New section conditions-where-read-t0418 with the T0418 outcomes and their 3 tests.
- compatibility-notes/README.md Note 22 (en/zh/ja): EVALUATE paragraph with list and test names.
- compatibility/README.md (en/zh/ja): row Pro*COBOL 8.0.3: syntax = manual of 10.2 (guide read for tabs/CHAR binds only); strict ◐ (8.0.3 not a version; unknown versions refused, test sql_with_the_version_of_pro_cobol; nearest oracle:8.0.5); reserved ◐ (8.0.5, appendix C not archived); running ◐ 17; reference ◐ (preface, ch. 5, app. C and E missing).
- 8.0.3 test added (PM 04:14): sql_with_the_version_of_pro_cobol (cobaltite-project) refuses oracle:8.0.3, comment names A54659-01; commit 9bbc60734. compatibility/README.md was outside the claims; edited on PM note 2026-12-25.

## Notes for others
- 2026-12-25 pm: also add a Pro*COBOL row for the 8.0.3 guide A54659-01 (reference/, T0424) to docs/dialects/compatibility/README.md en/zh/ja.
- 2026-12-25 04:07 pm: dispatched from main 9f3b6692f (T0418, T0413 merged).
- 2026-12-25 04:14 pm: 74306bebc received; compatibility README edit confirmed; asked for an oracle:8.0.3 refusal test case.
- 2026-12-25 04:16 pm: checked 74306bebc + 9bbc60734 (docs en/zh/ja, manual_pages 3/3, 8.0.3 test); ready-to-merge.
- 2026-12-25 04:49 pm: merged in batch 247 (main a5d096140), pushed.
