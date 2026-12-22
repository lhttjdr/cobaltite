---
id: T0272
title: "Tests: IBM (TAG) partial-word COPY REPLACING; interpreter EVALUATE WHEN data-name (HRLHLHPDF903)"
owner: grammar-engineer
priority: medium
size: XS
estimate_h: 0.3
actual_min: 6
progress: 100
state: merged
worktree: ../koopa-rs-t0272-tag-evaluate-tests
branch: t0272-tag-evaluate-tests
depends: []
claims: [crates/cobaltite-cobol tests (replacing), crates/cobaltite-interp tests (evaluate), docs compatibility.md:1143-1150]
evidence: [tasks/done/T0269-lowering-defects-audit.md Result; IBM LR 6.4 pp. 693-694; MF HRLHLHPDF903]
updated: 2026-12-23
commits: [07367ec2c]
---

## Brief

From T0269: add an IBM-dialect test of `COPY ... REPLACING ==(TAG)== BY ==X==` on `(TAG)-ERR-NO` (IBM LR 6.4 pp. 693-694) and one sentence in compatibility.md (en/zh/ja) citing it beside the MF example; add an interpreter test of EVALUATE x WHEN data-name compared for equality, naming HRLHLHPDF903. Tests only, plus the doc sentence.

## Time

- 2026-12-23 06:48 → 06:54 grammar-engineer (6 min)

## Log

- 2026-12-23 pm: created from T0269 Open.
- 2026-12-23 06:50 grammar-engineer: tests written (issues.rs ibm_replaces_parts_of_words_in_parentheses_lr_6_4_p_694; interp micro_focus.rs evaluate_when_data_name_compares_for_equality_hrlhlhpdf903), doc sentence en/zh/ja; LR 6.4 p. 693 text checked by pdftotext. Running on EC2. progress 60 (code+docs done, tests pending)

- 2026-12-23 06:53 grammar-engineer: EC2 tests: cobaltite-parser --test issues 69/69, cobaltite-interp --test micro_focus 163 passed 4 ignored, cobaltite-rules --test manual_pages 22/22 + 2/2; cargo check --locked --workspace --tests 0 warnings. Commit 07367ec2c. progress 100.

## Result

Done in 07367ec2c (branch t0272-tag-evaluate-tests): `ibm_replaces_parts_of_words_in_parentheses_lr_6_4_p_694` (crates/cobaltite-parser/tests/issues.rs; (TAG)-ERR-NO -> X-ERR-NO and Example 3 :TAG: under the IBM dialect, IBM LR 6.4 SC27-8713-03 pp. 693-694); `evaluate_when_data_name_compares_for_equality_hrlhlhpdf903` (crates/cobaltite-interp/tests/micro_focus.rs; equality, NOT, ALSO, space padding); one sentence in docs/{,zh/,ja/}compatibility.md beside the MF (TAG) example. No source change; no replacing code touched.

## Notes for others
- 2026-12-23 06:48 pm: dispatched from main 626fdc19d.
- 2026-12-23 06:53 pm: verified 07367ec2c; ready-to-merge.
- 2026-12-23 07:28 pm: merged in batch 214 (main d8963a744, pushed).
