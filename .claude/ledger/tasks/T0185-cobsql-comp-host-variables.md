---
id: T0185
title: "COBSQL: what happens to COMP/COMP-4 host variables (COMP→COMP-5) — research, then refuse exactly those or implement"
owner: manual-researcher
priority: high
size: S
estimate_h: 0.5
actual_min: 0
progress: 5
state: running
worktree: ../koopa-rs-t0185-cobsql-comp
branch: t0185-cobsql-comp
depends: []
claims: [docs/evidence.md section of its own, docs/{,zh/,ja/}compatibility.md #cobsql note]
evidence: [tasks/done/T0069-procobol-comp5-format.md Result: Pro*COBOL COMP5 option kept refused — only the Getting Started for Windows (10.2 A96113-04 2-2, 26 GUID-AFBB4EE2) describes it; YES converts COMP/COMP-4 "potential host variables" to COMP-5, undefined; tasks/T0163-cobsql-refusals-lint.md: COBSQL_NOT_YET kept because of "COMP->COMP-5"]
commits: []
updated: 2026-12-22
---

## Brief

T0163 kept the COBSQL_NOT_YET guard "until COMP→COMP-5 (T0069)", but T0069 is merged: it kept Pro*COBOL's COMP5 option refused. Find what the Micro Focus COBSQL pages (VC/ED all versions in reference/micro-focus, amc mirror; SE 4.0 cobsql pages) say about COMP/COMP-4/BINARY host variables under COBSQL with Oracle (COBSQLTYPE=ORACLE): is COMP5=YES passed or implied, are host variables converted, does the program see different bytes? Conclude: (a) programs without such host variables can run exactly → the guard can be narrowed to a refusal of COMP/COMP-4 host variables (with page), or (b) the conversion is described exactly → implement. Record search in docs/evidence.md. No EC2.

## Time
- 2026-12-22 11:40 → (open) manual-researcher

## Log

## Result

## Notes for others
