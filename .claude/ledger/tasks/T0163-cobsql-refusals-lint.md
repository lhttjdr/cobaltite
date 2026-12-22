---
id: T0163
title: "MF COBSQL (c): semantics refusals and lint SQL007 (CSQL-I-003)"
owner: procobol-engineer
priority: high
size: M
estimate_h: 2.5
actual_min: 0
progress: 0
state: running
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0163-cobsql-semantics
branch: t0163-cobsql-semantics
depends: [T0162]
claims: [cobaltite-semantics COBSQL checks, cobaltite-lint SQL007, docs/lint.md]
evidence: [tasks/T0122-cobsql-implementation.md Result (design, page IDs incl. qzy1742952329320); docs/todo.md COBSQL paragraph]
commits: []
updated: 2026-12-22
---

## Brief

Part of the T0122 split (see T0122 Log 2026-12-22 PM line and its Result for the design). Tests name the pages; docs en/zh/ja; todo.md loses what is done.

## Time

- 2026-12-22 09:41 → (open) procobol-engineer

## Log

- 2026-12-22 pm: created from the T0122 split

## Result

## Notes for others
- 2026-12-22 PM: user asked whether COBSQL affects Pro*COBOL. Requirement: plain Pro*COBOL (no COBSQL) behaviour unchanged; all existing Pro*COBOL tests stay green. Also check: MF page qzy1742952329320 says Pro*COBOL comments out the next line when an EXEC SQL has text in 73-80 and no closing period; find whether the Oracle Pro*COBOL guide says the same for standalone Pro*COBOL (T0123 ignores 73-80 with a remark); if so, that is a T0123 follow-up, not a COBSQL-only rule.
