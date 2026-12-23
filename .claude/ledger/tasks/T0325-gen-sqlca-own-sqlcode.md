---
id: T0325
title: "OpenESQL GEN-SQLCA: copy SQLCODE/SQLSTATE into the program's own items (STDSQL(YES) semantics)"
owner: procobol-engineer
priority: medium
size: M
estimate_h: 1.5
actual_min: 15
progress: 85
state: running
worktree: ../koopa-rs-t0325-gen-sqlca-own
branch: t0325-gen-sqlca-own
depends: [T0237, T0322]
commits: [87a583649]
claims: [crates/cobaltite-ir/src/sql.rs (generated_sqlca), crates/cobaltite-semantics open_esql.rs, crates/cobaltite-interp tests sql/cases.rs, crates/cobaltite-java (refusal stays), docs input.md compatibility.md en/zh/ja, crates/cobaltite-runtime/src/sql.rs (SqlArea own_code/own_state), crates/cobaltite-description/src/sql.rs (tell, not_known)]
evidence: [GUID-F3AFCCF2, BKDBDBESQLS015, db2z_sqlstandardlanguage (SC27-8859-02 p.334-335), db2z_definesqlcommunicationcobol (SC27-8845-02 p.323-324, p.195, Table 141 p.928)]
updated: 2026-12-23
---

## Brief

Implement what T0322 concluded (tasks/T0322-gen-sqlca-stdsql-research.md, Result; docs/evidence.md#openesql-gen-sqlca). With GEN-SQLCA, a program's own 01/77 SQLCODE and/or SQLSTATE: the generated SQLCA keeps its own fields under other names, and after each EXEC SQL statement their values are copied into the program's items. If only one is declared, the SQLCA defines the other. SQLCODE must be PIC S9(9) BINARY/COMP/COMP-4/COMP-5, SQLSTATE PIC X(5), not inside a group: anything else refused. Stays refused: own SQLCA, INCLUDE SQLCA + GEN-SQLCA, other SQLCA names, references to the renamed fields. Java: keep refusing GEN-SQLCA (its NOT_YET), extend the Java refusal test to this case. Tests name the pages above; keep gen_sqlca_of_open_esql_guid_f3afccf2 refusals. Remove the "not yet implemented" line in input.md (en/zh/ja) that T0322 wrote. Done: interp sql tests on EC2, Java sql tests, 0 warnings, docs, committed.

## Time

- 2026-12-23 12:13 → 12:28 procobol-engineer (15 min)
- 2026-12-23 12:31 → (open) procobol-engineer (review fixes)

## Log

- 2026-12-23 pm: created from T0322 Result; dispatched from t0322-stdsql-research b85c7c659.
- 2026-12-23 12:13 started; read T0237 code (generated_sqlca, sqlca_area, description tell).
- 2026-12-23 12:18 claims extended: runtime SqlArea gets own_code/own_state, description tell() copies them (only writer of area.code/state); T0282 claims description binds, no overlap with tell.
- 2026-12-23 12:22 EC2: first run 1 fail (test item name D clashed with DATA), fixed.
- 2026-12-23 12:25 EC2: interp --test sql 142/142; java --test sql 145/145; cobaltite-description 35/35; check --workspace --tests 0 warnings; rules manual_pages 3/3.
- 2026-12-23 12:26 commit 87a583649; docs input.md + evidence.md en/zh/ja; compatibility.md unchanged (OpenESQL Running cell already ✔ with refusals of open points; Java "not yet" line still true). progress 100 (all brief items done).

## Result

Commit 87a583649 in t0325-gen-sqlca-own (on b85c7c659).

- IR (sql.rs generated_sqlca): own 01/77 SQLCODE (PIC S9(9) BINARY/COMP/COMP-4/COMP-5) and SQLSTATE (PIC X(5)) accepted with GEN-SQLCA; wrong picture, in a group, declared twice, or SQLCODE/SQLSTATE OF SQLCA (renamed field) refused with SC27-8845-02 / SC27-8859-02 / COBES0003. sqlca_area: with GEN-SQLCA always the generated SQLCA, plus own_code/own_state.
- runtime SqlArea: own_code, own_state (serde skipped when None). description tell(): own SQLCODE gets the code, own SQLSTATE the five bytes of the SQLCA SQLSTATE after each statement; not_known marks them too.
- Tests (cases.rs): gen_sqlca_own_sqlcode_copied_after_each_statement_bkdbdbesqls015, gen_sqlca_own_sqlcode_sqlstate_defined_by_sqlca_guid_f3afccf2, gen_sqlca_own_sqlcode_picture_refused_db2z_definesqlcommunicationcobol; gen_sqlca_of_open_esql_guid_f3afccf2 refusals kept (SQLCA, in-group, other names, INCLUDE SQLCA, nested). Java: first two in NOT_YET; gen_sqlca_is_refused_in_java_guid_f3afccf2 also with own SQLCODE/SQLSTATE.
- Not tested: native back end (compiles; uses the same description tell()), real Oracle (OpenESQL not on Oracle path).

## Notes for others
- 2026-12-23 12:27 pm: 87a583649 verified (trailer, clean, no downstream wording); claims extended (runtime sql.rs, description sql.rs) accepted. Review dispatched.
- 2026-12-23 12:31 pm: review a7f3c581e (20 min): blocking defect: skip_serializing_if on SqlArea own_code/own_state breaks postcard SqlMeta for every compiled EXEC SQL program. Doubts: OCCURS, LINKAGE, missing tests, nits. Sent back.
