---
id: T0303
title: "manual_pages: pin the 52 pending pages in tests; T0118 doc minors"
owner: runtime-engineer
priority: medium
size: M
estimate_h: 1.5
actual_min: 13
progress: 100
state: merged
worktree: ../koopa-rs-t0303-manual-pages-pending
branch: t0303-manual-pages-pending
depends: T0108, T0118
claims: crates/cobaltite-rules/tests/manual_pages_exempt.tsv; tests naming those pages; docs/compatibility.md (Executing programs list); docs/todo.md (OpenTP1 item), en/zh/ja
evidence: T0108 Result (52 `pending:` lines: 26 OpenTP1 PCBL/TCPI, 15 OpenESQL, 5 DIALECT/prefix, 2 COBSQL, 1 CICS, 1 TYPEDEF, 2 MFUnit); T0118 review minors
commits: [5e8c9a556, c8adc9140]
updated: 2026-12-23
---

## Brief

1. For each `pending:` line in manual_pages_exempt.tsv whose behaviour is already implemented and tested (e.g. OpenESQL ERRORMAP, TARGETDB), add the page ID to the existing test's name or comment and delete the exemption. Pages whose behaviour is not implemented stay `pending:` with the reason.
2. docs/compatibility.md "Executing programs": add a bullet for HITACHI-run and FUJITSU-run (one known rule, the rest unknown), like RM-run.
3. docs/todo.md: the OpenTP1 item also covers executing the DML (CD/SEND/RECEIVE/COMMIT/ROLLBACK under HITACHI).
Done: manual_pages green, docs en/zh/ja, committed, no new warnings.

## Time

- 2026-12-23 10:20 → 2026-12-23 10:30 runtime-engineer (10 min)
- 2026-12-23 10:31 → 2026-12-23 10:34 runtime-engineer (3 min, review items)

## Log

- 2026-12-23 pm: created from T0108 Open and the T0118 review.
- 2026-12-23 10:24 runtime-engineer: 51 pending (not 52). OpenESQL ODBC pages (SQLSTATE/SQLCODE, INIT autoconnect, CONNECT errors, type mapping, DIALECT/prefixes) are in input.md "A database through ODBC", researched but not built (T0144 blocked), so they stay pending. Pinnable: iaf, rzl, pev (OpenESQL answers), cpe, npw (COBSQL directives), GUID-68FB85DA (grammar %except MF). parser tests/dialects.rs is claimed by T0307, so the SAME AS test is in semantics tests/typedef.rs.
- 2026-12-23 10:27 runtime-engineer: EC2: rules manual_pages+cobsql 3+18 ok, semantics typedef 18 ok, interp sql open_esql 19 ok; check --workspace --tests 0 warnings.
- 2026-12-23 10:30 runtime-engineer: committed 5e8c9a556; progress 100 (brief items 1-3 done).
- 2026-12-23 10:34 runtime-engineer: review items 1-4: options.rs P(cp) refusal names CP/cpe1742952510998, INIT=S/X refusal names Db2 INIT/pev1742952501134; cobsql test asserts ILGEN/JVMGEN without COBSQL too; todo OpenTP1 split (ch. 8 vs 3000-3-D55-A0). EC2: rules cobsql 18 + manual_pages 3 ok, interp open_esql 19 ok, check 0 warnings. Commit c8adc9140.

## Result

- Pinned 6 pages and removed their exemptions: cpe1742952510998 and npw1742952538665 (rules tests/cobsql.rs: P(cp) after COBSQL refused; ILGEN/JVMGEN refused), GUID-68FB85DA (semantics tests/typedef.rs: strict MF reports SAME AS, GC not), rzl1742952189757, iaf1742952518103, pev1742952501134 (interp tests/sql/cases.rs: error maps; SQLERRD(1)/(2) refused; INIT=X added beside INIT=S).
- 45 stay pending with sharper reasons: 15 OpenESQL through ODBC incl. 5 DIALECT/prefix (not built, T0144), 3 T-SQL, 26 OpenTP1, 1 MFUnit.
- compatibility.md en/zh/ja "Executing programs": bullet for HITACHI-run and FUJITSU-run (run.communication only). todo.md OpenTP1 item also covers the DML under HITACHI.
- Tests: see Log 10:27. No support change, so no version-table change.

## Notes for others
- 2026-12-23 10:20 pm: dispatched from main 2e8dcc4ae.
- 2026-12-23 10:30 pm: 5e8c9a556 verified; review dispatched.
- 2026-12-23 10:32 pm: review passed (pass, 5 doubts); 4 small items sent back (cobsql.rs:368 assertion, P(cp) and INIT=S/X reasons, todo.md:873 wording).
- 2026-12-23 10:35 pm: c8adc9140 verified (4 items); ready-to-merge, batch 221.
- 2026-12-23 11:21 pm: merged in batch 221 (main 281986121, 2947/0).
