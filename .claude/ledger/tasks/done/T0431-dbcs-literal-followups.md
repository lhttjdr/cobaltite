---
id: T0431
title: "Quoted DBCS literal: LENGTH/BYTE-LENGTH at MF <=15; operand flag for the 6.1 note"
owner: runtime-engineer
priority: high
size: S
estimate_h: 2.0
actual_min: 47
progress: 100
state: merged
commits: [2ba56ea88, 661ad9a15, 6833aeef4, a1cb738b8, c3510de70]
updated: 2026-12-25 08:27
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0431-dbcs-literal-length
branch: t0431-dbcs-literal-length
depends: [T0428, T0443]
claims: [crates/cobaltite-interp intrinsic LENGTH/BYTE-LENGTH, crates/cobaltite-semantics DBCS literal operand flag, crates/cobaltite-ir LENGTH of items (functions.rs), crates/cobaltite-rules/unspecified]
---

## Brief

After T0428 merges: test FUNCTION LENGTH and BYTE-LENGTH of a quoted DBCS-only literal at MF levels <=15 and from 2.1 (white paper 6.1). Replace the source-text scan has_quoted_dbcs_literal (crates/cobaltite-ir/src/national.rs) with a flag set by old_nchar_literal on the operand, so the note does not appear for abbreviated/concatenated relations (IF A = N"x" OR "日本", "日" & "本"). Source: tasks/T0428-dbcs-quoted-literal-alnum.md (Log 04:29).

## Time

- 2026-12-25 07:22 → 07:38 runtime-engineer (16 min)
- 2026-12-25 07:38 → 07:46 runtime-engineer (8 min)
- 2026-12-25 08:01 → 08:20 runtime-engineer (19 min)
- 2026-12-25 08:23 → 08:27 runtime-engineer (4 min)
- 2026-12-25 07:38 → 07:41 reviewer
- 2026-12-25 08:12 → 08:25 reviewer (13 min)

## Log

- 2026-12-25 04:25 pm: created from the T0428 re-review.

- 2026-12-25 07:29 runtime-engineer: code: DbcsLiteral {No, Literal, Quoted} from value_or_dbcs_literal (flag set by old_nchar_literal), has_quoted_dbcs_literal removed; LENGTH settled (bytes at every level: NCHAR literal used as nonnumeric, lhedbc01 "Category of NCHAR Literals" + lhpdf70o NE5.1 WP1; alnum from 2.1 HRLHLHPDF70O; BYTE-LENGTH only from 21). Tests nchar2_quoted_dbcs_literal_length_white_paper_6_1_2, nchar2_quoted_dbcs_literal_note_by_operand_white_paper_6_1_2; docs en/zh/ja national-dbcs.md + compatibility README. progress 70% (code/tests/docs written; EC2 pending).

- 2026-12-25 07:38 runtime-engineer: EC2 (own target): cargo check --locked --workspace --tests 0 warnings; micro_focus_dbcs 47/47; -p cobaltite-ir -p cobaltite-interp -p cobaltite-java 75 binaries 1664 passed / 0 failed; cobaltite-rules manual_pages 3/3. Committed 2ba56ea88. progress 100%.
- 2026-12-25 07:41 reviewer: review of 2ba56ea88: MUST-FIX (evidence for LENGTH at <=15). Code part passes: the DbcsLiteral flag is set only by old_nchar_literal and reset/restored per operand in value_or_dbcs_literal; every relation subject/object, EVALUATE subject/WHEN object and abbreviated subject goes through it; concatenation parts get dbcs_literals=None so are never Quoted; the LENGTH argument restores dbcs_literals so (false,_)=>No; the level-88 path cannot reach the note. Tests at their places; BYTE-LENGTH refusals reached at NE5.1 and 15. Java: LENGTH of a literal folds to known_length, same value. Must-fix (1): bytes for an NCHAR literal at <=15 is inferred, not stated. lhedbc01 (NE5.1 WP1) says only that NCHAR literals can be *used* where nonnumeric ones can; lhpdf70o Returned Values names alphanumeric and national literals, not NCHAR ones; the nearest rule, NCHAR item length "for all purposes is the number of N, B, / and 0" (lhedbc01; HRLHLHEDBC01 2.3U2), points to characters (2 for "日本" and N"日本"). The new test pins LENGTH(N"日本")=4 and LENGTH("日本")=4 at NE5.1/SX4.0SP2/3.2/15 on that inference. Decide together with T0443: search, then refuse as an unspecified point (test at default and non-default level) or cite a page. 2.1+ (alphanumeric, HRLHLHPDF70O) is fine. Must-fix (2): national-dbcs.md en/zh/ja quote "can be used wherever nonnumeric literals can be used" (page: "All DBCS literals can be used wherever ...") and say lhpdf70o measures a "nonnumeric literal" where its Returned Values say "alphanumeric literal". Minor: no test of the concatenation case the brief names ("日" & "本", N"x" & ...).
- 2026-12-25 07:46 runtime-engineer: review items (661ad9a15): <=15 LENGTH cases removed from nchar2_quoted_dbcs_literal_length_white_paper_6_1_2 (now 2.1/3.0/MF with NCHAR, NE5.1 without; LENGTH code path unchanged); docs en/zh/ja quote lhedbc01 exactly and name lhpdf70o's "alphanumeric literal"/"national literal"; "日" & "本" test (runs at NE5.1/2.1, no refusal/note). EC2: check interp 0 warnings; micro_focus_dbcs 47/47; manual_pages 3/3. Blocked on T0443 for LENGTH at <=15 (characters, bytes or refused unspecified point). progress 85% (all but the <=15 decision).
- 2026-12-25 08:16 runtime-engineer: unblocked by T0443 (PM: high). Merged t0443-nchar-item-length (6833aeef4). Code: functions.rs micro_focus_dbcs_length: LENGTH of NCHAR/DBCS items counts characters (national_length, also ref-mod/variable via NationalLength); DBCS/NCHAR literal = new point UNC020 (national.toml; unguaranteed characters); MF:3.2 refuses DBCS item/literal (language-reference-48). Tests interp: lengths (rewritten), nchar2_quoted_dbcs_literal_length_white_paper_6_1_2 (mixed literal bytes, 10 for あいうえお), dbcs_and_nchar_literal_length_unc020_hrlhlhpdf70o, nchar_item_length_characters_lhedbc01_white_paper_074, length_dbcs_refused_mf32_language_reference_48; java dbcs_length_unc020_hrlhlhpdf70o. Unspecified.java regenerated on EC2 (+3 rows). Docs en/zh/ja: national-dbcs.md, unspecified-behaviour.md (table, count 230, UNC020 note), compatibility README. micro_focus_dbcs 50/50, java dbcs_length 1/1, java unspecified 2/2, rules unspecified 19/19. progress 90%.
- 2026-12-25 08:20 runtime-engineer: EC2: cargo check --locked --workspace --tests 0 warnings; -p cobaltite-ir -p cobaltite-interp -p cobaltite-java -p cobaltite-rules 90 binaries, 1843 passed / 0 failed. Committed a1cb738b8. progress 100%.
- 2026-12-25 08:25 reviewer: review of a1cb738b8 (diff vs 11920f214): PASS. micro_focus_dbcs_length (functions.rs:965) MF-only (Kind::Dbcs space only from MF nchar_kind/national_kind); G with NCHAR is refused upstream (national.rs micro_focus_dbcs), so is_nchar_literal = literal && nchar is right; UNC020 decided at lowering before any DISPLAY, tested at NE5.1/15/2.1/12.0, default + 3 unguaranteed spellings + measured; MF:3.2 refusal reached for G item and G literal, also under unguaranteed; language-reference-48 says "For MF only: It must not be DBCS" (checked). Java: items refused, literal cross-checked at unguaranteed. Docs en/zh/ja consistent, no stale bytes claim found. Minor: (1) no test that an NCHAR literal at MF:3.2 reaches UNC020 rather than the 3.2 refusal (functions.rs:973 exception); (2) compat README en/zh/ja line reads "Also tested: ... Tested: ..." (order); (3) variable ref-mod of a DBCS item (runtime NationalLength) untested, only constant G(2:2).
- 2026-12-25 08:27 runtime-engineer: merged t0403-dbspace-later-set (contains origin/main 03434449c) in c3510de70: national.toml UNC019+UNC020, registry 233 (status en/zh/ja, table, inventory row UNC020), Unspecified.java regenerated; lost fns vs parents: only has_quoted_dbcs_literal (removed by T0431) and instance_of_and_contains_are_refused_hrlhlhpdf60m (removed by T0426). Review follow-ups: NCHAR literal at MF:3.2 reaches UNC020 (in length_dbcs_refused_mf32_language_reference_48), variable ref-mod of DBCS item (lengths), README one test list. EC2: check 0 warnings; rules unspecified 19/19, manual_pages 3/3; java unspecified 2/2, micro_focus 66/66; interp micro_focus_dbcs 56/56.
## Result
- Code (2ba56ea88): `DbcsLiteral {No, Literal, Quoted}` (crates/cobaltite-ir/src/national.rs) returned by `value_or_dbcs_literal`; `old_nchar_literal` sets `Lowerer::quoted_dbcs_literal`, saved/restored per operand, so a literal taken inside a LENGTH argument does not mark the outer operand. Carried through conditions.rs (Item::Subject/Object, Subject::Value, compared_with_literals, compared_as_is) to `check_micro_focus_dbcs`, which adds the 6.1-2 note only when an operand is `Quoted`. `has_quoted_dbcs_literal` removed. No new refusal; no behaviour change except the note.
- LENGTH (a1cb738b8, after T0443): NCHAR and DBCS items count characters at every level; DBCS and NCHAR literals (G"", N"", quoted at <=15 under NCHAR) are the point UNC020 (refuse default; unguaranteed characters; measured refuses); quoted DBCS-only literal without NCHAR or from 2.1: bytes (4; "あいうえお" 10); MF:3.2 refuses LENGTH of a DBCS item or literal (language-reference-48). Java refuses DBCS items, gets literals only as folded numbers (test dbcs_length_unc020_hrlhlhpdf70o); Unspecified.java +3 rows. Registry count at merge: T0403 adds UNC019, T0426 others: recount.
- Tests (micro_focus_dbcs.rs): nchar2_quoted_dbcs_literal_length_white_paper_6_1_2 (NE5.1, SX4.0SP2, 3.2, 15, 2.1, 3.0, MF; without NCHAR at NE5.1; BYTE-LENGTH at NE5.1/15/MF), nchar2_quoted_dbcs_literal_note_by_operand_white_paper_6_1_2 (`A-WK = N"あいう" OR "日本"` no note; reversed order has the note).
- Docs en/zh/ja: dialects/compatibility/national-dbcs.md (two bullets), dialects/compatibility/README.md (line on the literal: LENGTH and the tests).
- Java: LENGTH folds to a constant in the IR, so Java gets the same number; the note is lowering only.
- The NCHAR item doubt is resolved by T0443 and implemented here.

## Notes for others
- 2026-12-25 07:46 runtime-engineer: blocked on T0443 (LENGTH of a quoted/N NCHAR literal at MF <=15).
- 2026-12-25 07:21 pm: dispatched code-first from origin/main 36c1ae5ff.
- 2026-12-25 07:38 pm: 2ba56ea88 reported; review dispatched. NCHAR item LENGTH doubt -> T0443.
- 2026-12-25 07:41 pm: review must-fix: LENGTH at <=15 bytes is inference -> folded into T0443; docs quote fix + concat test now; then blocked on T0443.
- 2026-12-25 07:44 pm: 661ad9a15 (docs quote, concat test, <=15 cases out); blocked on T0443 for LENGTH <=15.
- 2026-12-25 08:01 pm: unblocked by T0443; raised to high; scope: NCHAR/DBCS item LENGTH = characters, NCHAR/DBCS literal LENGTH = refused unspecified point, mixed literal bytes, MF:3.2 refusal.
- 2026-12-25 08:20 pm: verified a1cb738b8; review dispatched. Branch lacks batch 250; after T0403 passes, merge origin/main + T0403 (UNC019/UNC020 in national.toml, recount, regenerate Unspecified.java) before batching.
- 2026-12-25 08:29 pm: c3510de70 verified (merge of T0403+main, 233 points, 3 review extras); ready-to-merge.
- 2026-12-25 10:00 pm: merged in batch 252 (main c5c3ee058).
