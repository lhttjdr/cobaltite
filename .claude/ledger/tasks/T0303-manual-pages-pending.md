---
id: T0303
title: "manual_pages: pin the 52 pending pages in tests; T0118 doc minors"
owner: runtime-engineer
priority: medium
size: M
estimate_h: 1.5
actual_min: 0
progress: 0
state: planned
worktree: ../koopa-rs-t0303-manual-pages-pending
branch: t0303-manual-pages-pending
depends: T0108, T0118
claims: crates/cobaltite-rules/tests/manual_pages_exempt.tsv; tests naming those pages; docs/compatibility.md (Executing programs list); docs/todo.md (OpenTP1 item), en/zh/ja
evidence: T0108 Result (52 `pending:` lines: 26 OpenTP1 PCBL/TCPI, 15 OpenESQL, 5 DIALECT/prefix, 2 COBSQL, 1 CICS, 1 TYPEDEF, 2 MFUnit); T0118 review minors
updated: 2026-12-23
---

## Brief

1. For each `pending:` line in manual_pages_exempt.tsv whose behaviour is already implemented and tested (e.g. OpenESQL ERRORMAP, TARGETDB), add the page ID to the existing test's name or comment and delete the exemption. Pages whose behaviour is not implemented stay `pending:` with the reason.
2. docs/compatibility.md "Executing programs": add a bullet for HITACHI-run and FUJITSU-run (one known rule, the rest unknown), like RM-run.
3. docs/todo.md: the OpenTP1 item also covers executing the DML (CD/SEND/RECEIVE/COMMIT/ROLLBACK under HITACHI).
Done: manual_pages green, docs en/zh/ja, committed, no new warnings.

## Time

## Log

- 2026-12-23 pm: created from T0108 Open and the T0118 review.

## Result

## Notes for others
