---
id: T1105
title: MF JSON and XML: URR060 at unguaranteed, and what UXJ031 rests on
short: JSON/XML 与可变表的未定点
state: review
priority: medium
size: S
estimate_h: 1.5
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1105-json-count-point
branch: t1105-json-count-point
depends: [T1078]
claims: []
progress: 75
batch: 295
---

## Brief

1. URR060=unguaranteed does not help JSON and XML: their own check of each table still ends the run (interpreter, native, Java). Shall it follow the point? 2. UXJ031 cites two rules of HRLHLHPDF40F, but the rule of NOODOSLIDE now decides the length elsewhere (af483a839): read again whether it is settled. Rows in design/cases/json-after-odo.tsv, tests in the three ways, guide json-tables.md.

## Cases

design/cases/json-after-odo.tsv: JOD-008, 014, 068, 069 changed, JOD-073 new (URR060 accepted: count 0, 1, -1, 5; item behind the table or none; GENERATE, SUPPRESS, XML, PARSE).

## Log

- 2026-12-29 12:18 written on b294-fix-rest (f206bc639); rustfmt syntax and javac clean, not compiled, no test run.

## Time

- up to 2026-12-29 12:18 runtime-engineer, together with T1106

## Result

1. JSON and XML follow URR060: one check, `statements::occurrences_of_table`, for run, compiled programs and Java.
2. UXJ031 is settled and retired: with NOODOSLIDE a group with something behind the table has all of its room (HRLHLHPDF40F), so an item there overlaps it: the message for overlapping items.

Patch: /home/demo/.cobaltite/patches/batch295/T1105-on-b294-fix-rest.patch. Native VERSION is 48 (joined tree 46, T1075 part 2 47). Waits for a machine: check, interp, java (Unspecified.java compared), rules, compile, three_ways, precheck.

## Notes for others
