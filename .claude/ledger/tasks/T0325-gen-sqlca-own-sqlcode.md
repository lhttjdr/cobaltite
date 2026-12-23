---
id: T0325
title: "OpenESQL GEN-SQLCA: copy SQLCODE/SQLSTATE into the program's own items (STDSQL(YES) semantics)"
owner: procobol-engineer
priority: medium
size: M
estimate_h: 1.5
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0325-gen-sqlca-own
branch: t0325-gen-sqlca-own
depends: [T0237, T0322]
claims: [crates/cobaltite-ir/src/sql.rs (generated_sqlca), crates/cobaltite-semantics open_esql.rs, crates/cobaltite-interp tests sql/cases.rs, crates/cobaltite-java (refusal stays), docs input.md compatibility.md en/zh/ja]
evidence: [GUID-F3AFCCF2, BKDBDBESQLS015, db2z_sqlstandardlanguage (SC27-8859-02 p.334-335), db2z_definesqlcommunicationcobol (SC27-8845-02 p.323-324, p.195, Table 141 p.928)]
updated: 2026-12-23
---

## Brief

Implement what T0322 concluded (tasks/T0322-gen-sqlca-stdsql-research.md, Result; docs/evidence.md#openesql-gen-sqlca). With GEN-SQLCA, a program's own 01/77 SQLCODE and/or SQLSTATE: the generated SQLCA keeps its own fields under other names, and after each EXEC SQL statement their values are copied into the program's items. If only one is declared, the SQLCA defines the other. SQLCODE must be PIC S9(9) BINARY/COMP/COMP-4/COMP-5, SQLSTATE PIC X(5), not inside a group: anything else refused. Stays refused: own SQLCA, INCLUDE SQLCA + GEN-SQLCA, other SQLCA names, references to the renamed fields. Java: keep refusing GEN-SQLCA (its NOT_YET), extend the Java refusal test to this case. Tests name the pages above; keep gen_sqlca_of_open_esql_guid_f3afccf2 refusals. Remove the "not yet implemented" line in input.md (en/zh/ja) that T0322 wrote. Done: interp sql tests on EC2, Java sql tests, 0 warnings, docs, committed.

## Time

## Log

- 2026-12-23 pm: created from T0322 Result; dispatched from t0322-stdsql-research b85c7c659.

## Result

## Notes for others
