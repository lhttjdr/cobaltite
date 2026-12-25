---
id: T0557
title: "Tests pinning the T0555 version claims (ACU 10.1.1/10.2.1, Hitachi editions, ISO 1985/2014 functions)"
owner: runtime-engineer
priority: low
size: S
estimate_h: 1
actual_min: 14
progress: 100
state: merged
updated: 2026-12-25 19:36
commits: 4777a6478 0c0dc6cee
worktree: ../koopa-rs-t0555-versions-followups
branch: t0555-versions-followups
depends: T0555
claims: tests under crates/cobaltite-rules/tests and crates/cobaltite-parser/tests/diagrams (version lists), function registry tests; code only if a test shows a defect
---

## Brief

Same branch as T0555 (c70252ba0), so the docs and their tests merge together. Write the tests listed in T0555's Result, item list "Tests to hand to an engineer", items 2-5, each naming its source:
- 2. ACU 10.1.1 and 10.2.1 add no syntax: ACU diagrams stay `versions: 8.1.3-10.2`, naming the release-note ECN lists.
- 3. Hitachi per edition: functions and syntax by edition, naming 付録D GD450588 and 付録C GD450576.
- 4. ISO 1985: exactly the 42 functions of X3.23a-1989 sections 2.5-2.46 (FIPS 21-3 Table 1).
- 5. ISO 2014: exactly the 86 functions of N4561 clause 15.
Item 1 (ILE V6R1 COMP-5) waits until ILE has versions: skip it and say so.
If a test shows that Cobaltite's lists differ from the source, that is a defect: fix it at its source if small (same commit, docs en/zh/ja, compatibility table), otherwise report it to the PM and leave that test out.
Done: tests on EC2 (rules, parser diagrams as touched), manual_pages if page IDs are cited, 0 warnings, committed on t0555-versions-followups, never red.

## Time
- 2026-12-25 19:29 → 19:33 reviewer (4 min; review of c70252ba0 and 4777a6478, also logged in T0555)
- 2026-12-25 19:35 → 19:37 reviewer (2 min; re-review of 0c0dc6cee)

- 2026-12-25 19:18 → 19:29 runtime-engineer (11 min)
- 2026-12-25 19:33 → 19:36 runtime-engineer (3 min; review fixes)

## Log

- 2026-12-25 pm: created from T0555 Result; dispatched on the T0555 branch.
- 2026-12-25 19:18: started. Read the sources locally: pdftotext of N4561 gives clause 15 = 87 headings (15.7 ABS to 15.93 YEAR-TO-YYYY), not 86 as T0555 wrote; FIPS 21-3 gives 42 (2.5 to 2.46), equal to OF_1989; GD450588 and GD450576 confirm the Hitachi items.
- 2026-12-25 19:22: defect (small): ISO:1985 refusal said "the amendment of 1989 is not here" though FIPS 21-3 is; now names FIPS PUB 21-3; ISO:2014 names FCD 1.0 (N4561). Docs 86 -> 87 (dialect-versions, evidence, en/zh/ja); national-dbcs ISO rows; todo item 5 drops COBOL2002 tests.
- 2026-12-25 19:27: EC2: check --workspace --tests 0 warnings; ir functions::tests 3/3; parser diagrams acucobol|hitachi 4/4; interp programs functions_of_other_dialects 1/1; rules manual_pages 3/3, docs_contents 3/3.
- 2026-12-25 19:29: committed 4777a6478 on t0555-versions-followups.

- 2026-12-25 19:33 reviewer: review of c70252ba0+4777a6478: MUST-FIX (small). Counts verified with pdftotext: N4561 clause 15 = 87 headings 15.7-15.93, names identical to the test list; FIPS 21-3 TOC 2.5-2.46 = 42, identical (OCR noise only). Old refusal texts appear nowhere else (git grep); no Java or golden copies. en/zh/ja equal (22 added lines each in dialect-versions). ILE V6R1: only manual facts, stated as not used for versions, OK. Must-fix: dialect-versions.md (en/zh/ja) Hitachi bullet says tests pin that the formats the histories add are in 04-70, but hitachi_syntax_by_edition_gd450576_gd450588 checks only lr190a, lr71a, lr492b; dynamic-length elementary items (lists c22, lr433t1) and Japanese group items (03-01/03-02) are not checked. Extend the test or narrow the sentence. Nits: todo.md T0038 item ends with a resolved clause ("COBOL 1985 has the text of its amendment, FIPS PUB 21-3"); item 5 still says "T0015 for the others".
- 2026-12-25 19:36: review fixed in 0c0dc6cee: hitachi_syntax_by_edition also checks lr433t1, lr433t2, lr435t1 (dynamic length, ch. 22) and lr40b (GROUP-USAGE NATIONAL, Japanese group items) of 03-01; Hitachi bullet (en/zh/ja) says the listed functions and formats are pinned, all but the STRING rule of 04-70 (no format); todo.md: FIPS 21-3 clause dropped, "T0015 for the others" dropped. EC2 parser diagrams hitachi 2/2.

- 2026-12-25 19:37 reviewer: re-review of 0c0dc6cee: PASS. lr433t1, lr433t2, lr435t1 (c22) and lr40b (c1) are syntax rows of 04-70 with specs of versions 04-70, so the extended test matches the lists; en/zh/ja bullet now excepts only the 04-70 STRING rule; both todo nits removed.

## Result

- Commits 4777a6478 (13 files, +203/-37) and 0c0dc6cee (review fixes) on t0555-versions-followups.
- Tests: functions::tests::iso_1985_functions_are_the_42_of_x3_23a_1989_sections_2_5_to_2_46_fips_21_3, iso_2014_functions_are_the_87_of_n4561_clause_15 (exact sets: each source name known, every other name this file knows refused; the 11 added = OF_ISO2014), hitachi_functions_by_edition_gd450576_gd450588 (crates/cobaltite-ir/src/functions.rs); diagrams.rs acucobol_10_1_1_and_10_2_1_add_no_syntax_ecn_4483_4540, hitachi_syntax_by_edition_gd450576_gd450588 (lr190a, lr71a, lr492b, lr433t1, lr433t2, lr435t1, lr40b of 04-70; STRING rule of 04-70 has no format, std50a missing).
- Defects found and fixed: N4561 clause 15 has 87 functions (docs said 86); ISO:1985 refusal named the FCD 2001 Annex D and said the amendment was not here, now FIPS PUB 21-3; ISO:2014 refusal now names FCD 1.0 N4561 (programs.rs expectations updated).
- Item 1 (ILE V6R1 COMP-5) skipped: ILE has one version (7.3) in the grammar and rules, so there is no V6R1 level for a test to reach; it waits until ILE gets versions.
- Compatibility table: no support change; its ISO row already cites FIPS 21-3 and FCD 2010.

## Notes for others
- 2026-12-25 19:29 pm: 4777a6478 verified; branch review (T0555+T0557) sent.
- 2026-12-25 19:33 pm: review must-fix (Hitachi bullet wider than test) + todo nits sent to T0557 author.
- 2026-12-25 19:35 pm: 0c0dc6cee verified; re-review sent.
- 2026-12-25 19:36 pm: re-review PASS; ready-to-merge at 0c0dc6cee (merge test covers the unrerun check).
- 2026-12-25 19:42 pm: in batch 270.
- 2026-12-25 20:00 pm: batch 270 red only through T0552; stays ready-to-merge, rerun pending.
- 2026-12-25 20:20 pm: merged in batch 270 (main 5b64b76ce).
