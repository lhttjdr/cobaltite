---
id: T0566
title: "GUID-0B8BD1F7 claims MF 9.0, but the Japanese 9.0 page draws the 12.0 picture: move 9.0 to the @12.0 spec"
owner: grammar-engineer
priority: medium
size: S
estimate_h: 1.5
actual_min: 12
progress: 100
state: merged
worktree: ../koopa-rs-t0566-gufid-spec
branch: t0566-gufid-spec
depends: T0394
updated: 2026-12-25 22:19
commits: 7fee264dd 30d0186ed
claims: crates/cobaltite-parser/tests/diagrams/mf/*0B8BD1F7*, crates/cobaltite-parser/tests/diagrams/lists/old.tsv, crates/cobaltite-parser/tests/diagrams.rs (MF_COVERAGE 9.0, MF_STRICT MF:22), docs/{,zh/,ja/}dialects/compatibility/README.md, syntax-diagrams overview
---

## Brief

Found by T0394 (task log entry 20:07, tasks/T0394-mf-ja-2x-diagram-rows.md): the Japanese 9.0 page GUID-CF8F85BD draws GUID-CF0C407E (the 12.0 picture, arithmetic-expression after SIZE) where GUID-0B8BD1F7 claims 9.0. Do the fix described there: @12.0 spec gets `9.0 12.0` plus an `image:` line; main spec becomes 3.0-8.0 10.0-11.0; a row in lists/old.tsv; drop the 4 MF:22 known lines; update the pinned numbers in diagrams.rs; regenerate the overview (COBALTITE_WRITE_OVERVIEW=1) and the compatibility tables en/zh/ja. Parser behaviour does not change. Done: `cargo test -p cobaltite-parser --test diagrams` green, 0 warnings, committed.

## Time

- 2026-12-25 22:07 → 22:16 (9 min) grammar-engineer
- 2026-12-25 22:16 → 22:19 (3 min) grammar-engineer (PM follow-up)

## Log

- 2026-12-25 pm: created from the T0394 report.
- 2026-12-25 22:09 confirmed: reference/micro-focus/{enterprise-developer,visual-cobol}-9.0-ja/GUID-CF8F85BD.html shows GUID-CF0C407E-0604-460E-8249-19A4218993B9-low.png (sha256 ce0b593f…, both books); the picture draws TABLE OF … SIZE with integer-literal | integer-identifier | arithmetic-expression and array-contents without parentheses = the @12.0 spec.
- 2026-12-25 22:11 edited: @12.0 versions 9.0 12.0 + image: 9.0 | GUID-CF0C407E + # line, dropped the 2 MF:22 known lines (the brief said 4; the file had 2 MF:22 lines, one per sentence); main spec 3.0-8.0 10.0-11.0 + # line; lists/old.tsv row (9.0). First diagrams run: new pins 9.0 coverage(631,0,4909,81,0,0), MF:22 strict(283,147,35).
- 2026-12-25 22:15 diagrams 12/12 (overview regenerated with COBALTITE_WRITE_OVERVIEW=1: mf.md en/zh/ja, old 352/352), manual_pages 3/3, cargo check --workspace --tests 0 warnings; compatibility README note 4 and 7 tables + a T0566 bullet (en/zh/ja). Commit 7fee264dd. target/tmp removed.
- 2026-12-25 22:18 PM extended claims: mf-ja-editions-differs.tsv lost the 2 rows (ED/VC 9.0 unshown), head count 13556 → 13558 holding (claims unchanged: main spec -2, @12.0 +2 holding), T0394 head sentence updated, new T0566 head line; lists/jvm.tsv line 53 versions 3.0-8.0 10.0-11.0. diagrams 12/12 (overview current, no change). Commit 30d0186ed.

- 2026-12-25 22:22 rules-reviewer: PASS. Diff origin/main...HEAD (12 files): 9.0 ja pages ED/VC GUID-CF8F85BD show GUID-CF0C407E (sha ce0b593f..., drawn as the @12.0 spec, braces not parentheses); 8.0/10.0 show GUID-0B8BD1F7; pins 4909 and strict(283,147,35) match README tables (35.7%, 98.3%) en/zh/ja; CJK spacing ok; overview 352/352 en/zh/ja; trailers ok. No must-fix.

## Result
Commits 7fee264dd, 30d0186ed on t0566-gufid-spec. GUID-0B8BD1F7: the @12.0 spec names 9.0 (image GUID-CF0C407E, which the Japanese 9.0 page draws), the main spec 3.0-8.0 10.0-11.0; old.tsv row; 2 MF:22 known lines dropped. Pins: MF_COVERAGE 9.0 sentences 4908→4909 (the arithmetic-expression sentence); MF_STRICT MF:22 checks 285→283, gaps 37→35 (the two known gaps no longer checks, as 9.0 at MF:22 draws them). Compatibility README tables (note 4, note 7) + bullet en/zh/ja; overview regenerated. Tests: diagrams 12/12, manual_pages 3/3, workspace check 0 warnings. Parser unchanged, so no golden/NIST run. 30d0186ed: the 2 settled rows dropped from mf-ja-editions-differs.tsv (13558 holding), jvm.tsv versions 3.0-8.0 10.0-11.0; diagrams 12/12.

## Notes for others
- 2026-12-25 22:16 grammar-engineer (done in 30d0186ed at the PM's request): crates/cobaltite-parser/tests/diagrams/mf-ja-editions-differs.tsv rows 231 and 239 (GUID-0B8BD1F7 ED 9.0 / VC 9.0 unshown) are now settled by 7fee264dd and should go, with the counts of its head lines; lists/jvm.tsv line 53 still gives GUID-0B8BD1F7 the versions 3.0-11.0 (descriptive column only; 9.0 should be dropped). Both are untested text; a follow-up for the PM.
- 2026-12-25 22:07 pm: dispatched, worktree ../koopa-rs-t0566-gufid-spec from origin/main.
- 2026-12-25 22:16 pm: 7fee264dd verified; author asked to also fix mf-ja-editions-differs.tsv rows 231/239 and lists/jvm.tsv line 53 in this branch (claims extended), then review.
- 2026-12-25 22:19 pm: review PASS (ae4a9e3c345d16a72); ready-to-merge at 30d0186ed (batch 273).
- 2026-12-25 23:45 pm: merged in batch 273 (main 91307ac59).
