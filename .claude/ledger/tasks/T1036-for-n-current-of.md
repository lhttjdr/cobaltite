---
id: T1036
title: Pro*COBOL: FOR :n UPDATE or DELETE ... WHERE CURRENT OF
short: Pro*COBOL：FOR 与 CURRENT OF 并用
state: blocked
priority: high
size: S
estimate_h: 2
owner: procobol-engineer
worktree:
branch:
depends: [T1028]
claims: [crates/cobaltite-description, crates/cobaltite-java]
progress: 70
batch: 294
---

## Brief

Page 7-13 calls FOR :n UPDATE ... WHERE CURRENT OF invalid. With scalar host variables to_database.rs seems to drop the FOR (without_for) and to execute the statement once. Look whether it is refused earlier; if not, refuse it as the page says, in run, compiled and Java, with rows, tests and Affected in the guide (en, zh, ja). Look at the other statements where the guides forbid FOR as well.

## Cases

G = Pro*COBOL Programmer's Guide 10.2. Rows in design/cases/procobol-statements.tsv; run, compiled, Java and check alike.

| Case | Expected | Row |
| --- | --- | --- |
| FOR :n UPDATE ... CURRENT OF, scalars | refused before the run (G 7-13) | PST-321 |
| FOR :n DELETE ... CURRENT OF, no host variable | the same | PST-322 |
| FOR :n UPDATE ... CURRENT OF, host table | the same | PST-323 |
| UPDATE ... CURRENT OF, host table, no FOR | refused before the run (G 7-5, 7-11) | PST-324 |
| WHERE CURRENT OF only in a literal, FOR and host tables | runs | PST-325; `changing_several_rows` |
| FOR :n before a LOB statement | refused before the run (G 13-6) | PST-326 |

## Log
- 2026-12-29 08:58 Table, code, tests and guide written; nothing compiled or run with cargo (javac, rustfmt parse, precheck.py text clean). Waits for the joined tree and a pool machine.
- 2026-12-29 On join-sql-294 as ~/.cobaltite/patches/batch294/join-sql/09-t1036.patch; worktree koopa-rs-join-sql2-294 (tree 1d1f51ee9), tests in commands2.txt. Nothing compiled or run with cargo.

## Time

## Result
Patch: ~/.cobaltite/patches/batch294/t1024/t1036.patch, on t1024.patch.
- It never ran: `sql_rows` of cobaltite-ir refused FOR with scalars before the run, as "it has no tables", which leads to host tables, refused next. Now the message has 7-13 or 7-5.
- Corrected beside it: a literal with WHERE CURRENT OF in a statement with host tables was refused.
- FOR before SELECT (7-13) is refused before the run, but the message names OpenESQL: L6 of T0870, in T0913.

## Notes for others
