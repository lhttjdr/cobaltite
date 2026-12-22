---
id: T0186
title: "COBSQL: narrow COBSQL_NOT_YET to programs with COMP/COMP-4/BINARY items or byte use of SQLCA/ORACA/SQLDA; run the rest as plain Pro*COBOL"
owner: procobol-engineer
priority: high
size: S
estimate_h: 0.8
actual_min: 0
progress: 0
state: running
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0186-cobsql-comp-refusal
branch: t0186-cobsql-comp-refusal
depends: [T0185, T0163]
claims: [crates/cobaltite-semantics COBSQL refusals (cobsql.rs, options.rs COBSQL_NOT_YET), crates/cobaltite-interp/tests/cobsql.rs, docs/{,zh/,ja/}compatibility.md #cobsql]
evidence: [tasks/T0185-cobsql-comp-host-variables.md Result (test names and page IDs): fcx1742952535182, wsr1742952511382, znh1742952511316, vue1742952535100, SE 4.0 SP2 dbcsql.htm, Pro*COBOL Developer's Guide 26ai G44201-03 F.1/F.1.2, GS 10.2 A96113-04 2-2]
commits: []
updated: 2026-12-22
---

## Brief

T0185 concluded (a): the COMP→COMP-5 conversion under COBSQL cannot be done exactly (pages disagree on scope), but it only concerns USAGE COMP, COMP-4 and BINARY. So: refuse COBSQL programs that have COMP/COMP-4/BINARY items (all sections, copybooks too), refuse NOMAKESYN/KEEPCOMP (no conversion: incompatible on x86), refuse byte-level use of SQLCA/ORACA/SQLDA (they hold COMP items); run every other COBSQL program as plain Pro*COBOL with its options. Replace COBSQL_NOT_YET and the test cobsql_programs_are_refused_yet with exact refusals and running tests. Plain Pro*COBOL and non-COBSQL MF unchanged. Update compatibility.md #cobsql (en/zh/ja), the version table row for COBSQL (with sources), todo.md.

## Time

## Log

## Result

## Notes for others
