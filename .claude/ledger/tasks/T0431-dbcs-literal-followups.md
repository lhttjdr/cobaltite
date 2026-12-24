---
id: T0431
title: "Quoted DBCS literal: LENGTH/BYTE-LENGTH at MF <=15; operand flag for the 6.1 note"
owner: runtime-engineer
priority: high
size: S
estimate_h: 2.0
actual_min: 24
progress: 40
state: running
commits: [2ba56ea88, 661ad9a15]
updated: 2026-12-25 08:01
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0431-dbcs-literal-length
branch: t0431-dbcs-literal-length
depends: [T0428, T0443]
claims: [crates/cobaltite-interp intrinsic LENGTH/BYTE-LENGTH, crates/cobaltite-semantics DBCS literal operand flag]
---

## Brief

After T0428 merges: test FUNCTION LENGTH and BYTE-LENGTH of a quoted DBCS-only literal at MF levels <=15 and from 2.1 (white paper 6.1). Replace the source-text scan has_quoted_dbcs_literal (crates/cobaltite-ir/src/national.rs) with a flag set by old_nchar_literal on the operand, so the note does not appear for abbreviated/concatenated relations (IF A = N"x" OR "日本", "日" & "本"). Source: tasks/T0428-dbcs-quoted-literal-alnum.md (Log 04:29).

## Time

- 2026-12-25 07:22 → 07:38 runtime-engineer (16 min)
- 2026-12-25 07:38 → 07:46 runtime-engineer (8 min)
- 2026-12-25 08:01 → (open) runtime-engineer
- 2026-12-25 07:38 → 07:41 reviewer

## Log

- 2026-12-25 04:25 pm: created from the T0428 re-review.

- 2026-12-25 07:29 runtime-engineer: code: DbcsLiteral {No, Literal, Quoted} from value_or_dbcs_literal (flag set by old_nchar_literal), has_quoted_dbcs_literal removed; LENGTH settled (bytes at every level: NCHAR literal used as nonnumeric, lhedbc01 "Category of NCHAR Literals" + lhpdf70o NE5.1 WP1; alnum from 2.1 HRLHLHPDF70O; BYTE-LENGTH only from 21). Tests nchar2_quoted_dbcs_literal_length_white_paper_6_1_2, nchar2_quoted_dbcs_literal_note_by_operand_white_paper_6_1_2; docs en/zh/ja national-dbcs.md + compatibility README. progress 70% (code/tests/docs written; EC2 pending).

- 2026-12-25 07:38 runtime-engineer: EC2 (own target): cargo check --locked --workspace --tests 0 warnings; micro_focus_dbcs 47/47; -p cobaltite-ir -p cobaltite-interp -p cobaltite-java 75 binaries 1664 passed / 0 failed; cobaltite-rules manual_pages 3/3. Committed 2ba56ea88. progress 100%.
- 2026-12-25 07:41 reviewer: review of 2ba56ea88: MUST-FIX (evidence for LENGTH at <=15). Code part passes: the DbcsLiteral flag is set only by old_nchar_literal and reset/restored per operand in value_or_dbcs_literal; every relation subject/object, EVALUATE subject/WHEN object and abbreviated subject goes through it; concatenation parts get dbcs_literals=None so are never Quoted; the LENGTH argument restores dbcs_literals so (false,_)=>No; the level-88 path cannot reach the note. Tests at their places; BYTE-LENGTH refusals reached at NE5.1 and 15. Java: LENGTH of a literal folds to known_length, same value. Must-fix (1): bytes for an NCHAR literal at <=15 is inferred, not stated. lhedbc01 (NE5.1 WP1) says only that NCHAR literals can be *used* where nonnumeric ones can; lhpdf70o Returned Values names alphanumeric and national literals, not NCHAR ones; the nearest rule, NCHAR item length "for all purposes is the number of N, B, / and 0" (lhedbc01; HRLHLHEDBC01 2.3U2), points to characters (2 for "日本" and N"日本"). The new test pins LENGTH(N"日本")=4 and LENGTH("日本")=4 at NE5.1/SX4.0SP2/3.2/15 on that inference. Decide together with T0443: search, then refuse as an unspecified point (test at default and non-default level) or cite a page. 2.1+ (alphanumeric, HRLHLHPDF70O) is fine. Must-fix (2): national-dbcs.md en/zh/ja quote "can be used wherever nonnumeric literals can be used" (page: "All DBCS literals can be used wherever ...") and say lhpdf70o measures a "nonnumeric literal" where its Returned Values say "alphanumeric literal". Minor: no test of the concatenation case the brief names ("日" & "本", N"x" & ...).
- 2026-12-25 07:46 runtime-engineer: review items (661ad9a15): <=15 LENGTH cases removed from nchar2_quoted_dbcs_literal_length_white_paper_6_1_2 (now 2.1/3.0/MF with NCHAR, NE5.1 without; LENGTH code path unchanged); docs en/zh/ja quote lhedbc01 exactly and name lhpdf70o's "alphanumeric literal"/"national literal"; "日" & "本" test (runs at NE5.1/2.1, no refusal/note). EC2: check interp 0 warnings; micro_focus_dbcs 47/47; manual_pages 3/3. Blocked on T0443 for LENGTH at <=15 (characters, bytes or refused unspecified point). progress 85% (all but the <=15 decision).
## Result
- Code (2ba56ea88): `DbcsLiteral {No, Literal, Quoted}` (crates/cobaltite-ir/src/national.rs) returned by `value_or_dbcs_literal`; `old_nchar_literal` sets `Lowerer::quoted_dbcs_literal`, saved/restored per operand, so a literal taken inside a LENGTH argument does not mark the outer operand. Carried through conditions.rs (Item::Subject/Object, Subject::Value, compared_with_literals, compared_as_is) to `check_micro_focus_dbcs`, which adds the 6.1-2 note only when an operand is `Quoted`. `has_quoted_dbcs_literal` removed. No new refusal; no behaviour change except the note.
- LENGTH: bytes from 2.1 (HRLHLHPDF70O) and without NCHAR; up to 15 with NCHAR open, waiting for T0443 (661ad9a15 removed the <=15 cases; no page states it). BYTE-LENGTH: refused below level 21 as before, 4 at MF.
- Tests (micro_focus_dbcs.rs): nchar2_quoted_dbcs_literal_length_white_paper_6_1_2 (NE5.1, SX4.0SP2, 3.2, 15, 2.1, 3.0, MF; without NCHAR at NE5.1; BYTE-LENGTH at NE5.1/15/MF), nchar2_quoted_dbcs_literal_note_by_operand_white_paper_6_1_2 (`A-WK = N"あいう" OR "日本"` no note; reversed order has the note).
- Docs en/zh/ja: dialects/compatibility/national-dbcs.md (two bullets), dialects/compatibility/README.md (line on the literal: LENGTH and the tests).
- Java: LENGTH folds to a constant in the IR, so Java gets the same number; the note is lowering only.
- Open doubt (not in this task's claim, for the PM): FUNCTION LENGTH of an NCHAR *item* gives bytes today (self.length), while lhedbc01 (NE 5.1 WP1; ja HRLHLHEDBC01 2.3U2) says the length of an NCHAR item "for all purposes is the number of N, B, / and 0s ... except where otherwise stated", and HRLHLHPDF70O says alphanumeric character positions for any class other than national. No test pins LENGTH of a PIC N item under NCHAR; suggest a follow-up to search and decide (characters vs bytes, or refuse).

## Notes for others
- 2026-12-25 07:46 runtime-engineer: blocked on T0443 (LENGTH of a quoted/N NCHAR literal at MF <=15).
- 2026-12-25 07:21 pm: dispatched code-first from origin/main 36c1ae5ff.
- 2026-12-25 07:38 pm: 2ba56ea88 reported; review dispatched. NCHAR item LENGTH doubt -> T0443.
- 2026-12-25 07:41 pm: review must-fix: LENGTH at <=15 bytes is inference -> folded into T0443; docs quote fix + concat test now; then blocked on T0443.
- 2026-12-25 07:44 pm: 661ad9a15 (docs quote, concat test, <=15 cases out); blocked on T0443 for LENGTH <=15.
- 2026-12-25 08:01 pm: unblocked by T0443; raised to high; scope: NCHAR/DBCS item LENGTH = characters, NCHAR/DBCS literal LENGTH = refused unspecified point, mixed literal bytes, MF:3.2 refusal.
