---
id: T0108
title: "manual_pages test: also check Hitachi page IDs (PCBL…, TCPI…) and other non-GUID/HR/BK citations"
owner: runtime-engineer
state: merged
priority: medium
size: S
estimate_h: 1
actual_min: 30
progress: 100
started: 2026-12-23 09:11
finished: 2026-12-23 09:22
worktree: ../koopa-rs-t0108-manual-pages-ids
branch: t0108-manual-pages-ids
depends: [T0066]
claims:
  - crates/cobaltite-rules/tests/manual_pages.rs
  - crates/cobaltite-rules/tests/manual_pages_exempt.tsv
  - crates/cobaltite-rules/src/options.rs (one test comment)
  - crates/cobaltite-rules/src/oracle.rs (one doc comment)
  - crates/cobaltite-interp/tests/micro_focus.rs (two comments)
  - crates/cobaltite-interp/tests/sql/cases.rs (BEHAVIOR tests)
  - crates/cobaltite-interp/tests/cics.rs (one case)
  - apps/cobaltite-cli/tests/unit_test.rs (one comment)
  - docs/{,zh/,ja/}input.md (TARGETDB paragraph)
evidence: []
commits: [4d21fe87c, f37da5b62, 149146480, e47df1c78]
updated: 2026-12-23 09:50
---

## Brief

From the T0066 review (tasks/T0066-opentp1.md, finding 6): `cargo test -p cobaltite-rules --test manual_pages` (cited_pages_are_tested) picks up only GUID-, HR… and BK… page IDs, so Hitachi OpenTP1 citations (PCBL0001–0216, TCPI…) and similar IDs (Rocket xxx1742952…, Oracle A96113-04 2-2) are never checked. Extend the matcher to the ID forms the docs now cite, then make the failures it finds pass by tests that name those pages or by an explicit, reasoned exclusion list (e.g. research-only rows "not executed yet"). EC2 needed. Report in the format of .claude/rules/handoffs.md.

## Time

- 2026-12-23 09:11 → 2026-12-23 09:22 runtime-engineer (11 min)
- 2026-12-23 09:31 → 2026-12-23 09:44 runtime-engineer (13 min, review fixes and merge)
- 2026-12-23 09:48 → 2026-12-23 09:50 runtime-engineer (docs fix after re-review)

## Log

- 2026-12-22 00:13 pm: created from the T0066 review

- 2026-12-23 09:11 runtime-engineer: started in worktree koopa-rs-t0108-manual-pages-ids

- 2026-12-23 09:15 survey: docs cite page IDs as GUID-, HR, BK, HH, HCOM (MF), xxx + 13 digits (Rocket 12.0), PCBL/TCPI + 4 digits (Hitachi OpenTP1, only in input.md and evidence.md); IBM/Oracle part numbers name books with free-form pages, left out. Old test read only compatibility(-notes).md.
- 2026-12-23 09:17 manual_pages.rs: new id_at() for all forms (no ellipsis groups), citing docs = all docs/*.md en/zh/ja but evidence.md, todo.md, syntax-diagrams.md; test ids_of_pages_in_other_forms (made-up IDs, so the test itself names no cited page). 92 uncited found: 5 named in the tests they rest on, 87 exempted with reasons (35 source, 52 pending).
- 2026-12-23 09:20 EC2: rules --test manual_pages 3/3; check --workspace --tests 0 warnings. Commit 4d21fe87c. progress 100% (all done criteria met).

- 2026-12-23 09:50 re-review passed; docs fix: input.md en/zh/ja, refused list gains COBES0201/COBES0208/PGSQL bullets, TARGETDB bullet of change-nothing list says what it decides. EC2 manual_pages 3/3. Commit e47df1c78.

## Result

- Matcher: GUID-xxxxxxxx; HR/BK/HH/HCOM + capitals/digits (8+ chars, not followed by …); Rocket `[a-z]{3}1\d{12}`; Hitachi `(PCBL|TCPI)\d{4}`. Not checked: IBM/Oracle part numbers (SC27-8713-03, A96113-04 2-2), irregular page notation after them.
- Docs scanned: all docs/*.md, docs/zh, docs/ja except evidence.md (search record), todo.md (open items), syntax-diagrams.md (generated). Before: only compatibility.md and compatibility-notes.md.
- 92 uncited pages found. Named in tests now: HRCDRHCDIR2R (options.rs micro_focus_rest_of_the_list), GUID-1DC74BAF and GUID-2A80FF01 (oracle.rs comp5_is_refused), HHNLCHUNIC03 and HHFLCHNAME05 (interp micro_focus.rs).
- After review: GUID-34A47026, GUID-BE5DA735 (now refusals with tests), qqt1742952490982 (PGSQL refusal), GUID-530BEEE6, HRRHCAPIAS04 named; 82 exemptions left (31 source, 51 pending; gmc/iaq/txg moved to pending).
- Exempted in manual_pages_exempt.tsv (first round): 35 `source:` (search lists, overviews, Rocket 12.0 copies of named 11.0 pages, not-found pages); 52 `pending:` still to be pinned: 26 OpenTP1 PCBL/TCPI pages (services not executed yet), 15 OpenESQL rule pages (GUID-34A47026, GUID-BE5DA735, GUID-CFEF4211, HRDBRHESQL13/16/17 and their 12.0 IDs, pev/rzl/iaf/djy/vup…), 5 DIALECT/prefix pages (tko, ogr, omn, pul, yke), COBSQL cpe/npw, CICS HRRHCAPIAS04, typedef GUID-68FB85DA, MFUnit GUID-530BEEE6 and GUID-EA6054B9. Several OpenESQL rules (ERRORMAP, TARGETDB) do have tests which only lack the page name; a follow-up can name them and shrink the pending list.
- Risk at merge: running tasks that add citations to any docs/*.md (T0279, T0295 edit input.md/compatibility.md) now also need tests naming their Rocket/HH/HCOM IDs, or manual_pages turns red in the batch.

## Notes for others
- 2026-12-23 09:10 pm: dispatched from main be2c74869 (more parallel work, user 09:10).
- 2026-12-23 09:22 pm: 4d21fe87c verified; sent to rules-reviewer. Merge plan: after batch 217, merge main into this branch and name/exempt any new uncited IDs before batching (manual_pages now reads every doc).
- 2026-12-23 09:31 pm: review handed back: (1) TARGETDB/BEHAVIOR/UPD_CURSOR combinations accepted against GUID-34A47026/GUID-BE5DA735 -> refuse with tests; (2) PGSQL/PGSQLAWS values untested; (3) GUID-530BEEE6, HRRHCAPIAS04 already built -> name in tests; (4) list unchecked forms in header; (5) nits. Sent back to author.
- 2026-12-23 09:45 pm: f37da5b62 + merge verified; merge commit amended with trailer (6d3b50cb8, same tree); re-review sent.
- 2026-12-23 09:48 pm: re-review passed (10 min); one docs round: input.md "Options which are refused" + TARGETDB bullet, en/zh/ja. Next batch (219).
- 2026-12-23 09:50 pm: e47df1c78 verified (docs round); ready-to-merge, batch 219.
- 2026-12-23 10:07 pm: merged in batch 218b (main 789470cce, 2927/0, NIST unchanged).
