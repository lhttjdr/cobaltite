---
id: T0186
title: "COBSQL: narrow COBSQL_NOT_YET to programs with COMP/COMP-4/BINARY items or byte use of SQLCA/ORACA/SQLDA; run the rest as plain Pro*COBOL"
owner: procobol-engineer
priority: high
size: S
estimate_h: 0.8
actual_min: 19
progress: 100
state: ready-to-merge
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0186-cobsql-comp-refusal
branch: t0186-cobsql-comp-refusal
depends: [T0185, T0163]
claims: [crates/cobaltite-semantics COBSQL refusals (cobsql.rs, options.rs COBSQL_NOT_YET), crates/cobaltite-interp/tests/cobsql.rs, docs/{,zh/,ja/}compatibility.md #cobsql]
evidence: [tasks/T0185-cobsql-comp-host-variables.md Result (test names and page IDs): fcx1742952535182, wsr1742952511382, znh1742952511316, vue1742952535100, SE 4.0 SP2 dbcsql.htm, Pro*COBOL Developer's Guide 26ai G44201-03 F.1/F.1.2, GS 10.2 A96113-04 2-2]
commits: [66fa1e183, 0416c6083]
updated: 2026-12-22
---

## Brief

T0185 concluded (a): the COMP→COMP-5 conversion under COBSQL cannot be done exactly (pages disagree on scope), but it only concerns USAGE COMP, COMP-4 and BINARY. So: refuse COBSQL programs that have COMP/COMP-4/BINARY items (all sections, copybooks too), refuse NOMAKESYN/KEEPCOMP (no conversion: incompatible on x86), refuse byte-level use of SQLCA/ORACA/SQLDA (they hold COMP items); run every other COBSQL program as plain Pro*COBOL with its options. Replace COBSQL_NOT_YET and the test cobsql_programs_are_refused_yet with exact refusals and running tests. Plain Pro*COBOL and non-COBSQL MF unchanged. Update compatibility.md #cobsql (en/zh/ja), the version table row for COBSQL (with sources), todo.md.

## Time

- 2026-12-22 11:50 → 12:02 procobol-engineer (12 min)
- 2026-12-22 12:06 → 12:13 procobol-engineer (7 min, review fixes)
- 2026-12-22 12:03 → 12:06 reviewer (3 min, review)
- 2026-12-22 12:13 → 12:15 reviewer (2 min, re-review)

## Log

- 2026-12-22 11:55 procobol-engineer: COBSQL_NOT_YET removed (options.rs: outside/leading P(cobsql) with Pro*COBOL chosen gives no refusal; without, NOT_CHOSEN). semantics/src/cobsql.rs: refuse items of Usage::Binary (COMP, COMPUTATIONAL, COMP-4, BINARY; any section, copybooks too; SQLCA/ORACA/SQLDA groups exempt), KEEPCOMP/NOMAKESYN, bytes of SQLCA/ORACA outside EXEC SQL (word not after OF/IN/level number), any SQLDA, level-78 constant names in VALUE (usv "constants in a Value clause", read so; literals cannot be meant). Tests: interp cobsql_without_binary_items_runs (replaces cobsql_programs_are_refused_yet), cobsql_comp_items_refused, cobsql_keepcomp_nomakesyn_still_refused, cobsql_sqlca_bytes_refused, cobsql_constant_in_value_refused; CLI cobsql_runs_with_its_options (description run: END-C END_OF_FETCH=100 gives SQLCODE 100, no options gives 1403 = --sql oracle output), cobsql_chooses_pro_cobol now runs, cobsql_items_in_copybooks + COMP in copybook refused.
- 2026-12-22 12:02 procobol-engineer: EC2: check workspace 0 warnings; interp cobsql 17/17 + sql 116/116; rules cobsql 14 + manual_pages 2; lint 8 + sql 4; cli input 38/38; semantics + lint ok. Docs: compatibility.md en/zh/ja (#cobsql paragraph, bullet, comp-items paragraph, new version-table row "COBSQL of Micro Focus" with sources), todo.md (general refusal, COMP-5 and constants items removed). Commit 66fa1e183. progress 100.
- 2026-12-22 12:13 procobol-engineer: review fixes: byte use of any SQLCA/ORACA item holding a binary item (areas, SQLERRM) refused, binary fields by value run, COPY not counted (no page gives a COMP-5 SQLCA for COBSQL); level-78 definitions outside copybooks refused too, reading recorded in evidence.md#mf-cobsql (only usv read; further search left in todo.md); cobsql_end_of_fetch in sql/cases.rs (interp 117/117, java sql 118/118). check 0 warnings; interp cobsql 17; cli input 38; rules 14 + manual_pages 2; lint 8; semantics ok. Commit 0416c6083.
- 2026-12-22 12:06 reviewer: review of 66fa1e183 (+6eb4b755c): FIXES. (1) semantics/src/cobsql.rs:99-114 refuses bytes only of the names SQLCA/ORACA/SQLDA; the group and table fields holding COMP items run: SQLERRM (SQLERRML COMP in builtin/oracle/SQLCA.cpy:9), SQLERRD, ORACA ORASTXT/ORASFNM: `DISPLAY SQLERRM`, `MOVE SQLERRM TO X`, `SQLERRM(1:2)` show big-endian length bytes where COBSQL has COMP-5 (dbcsql.htm, 26ai F.1.2). Refuse byte use of any SQLCA/ORACA group/table containing binary items, or include the COMP-5 SQLCA5/ORACA variant under COBSQL, with a test. (2) cobsql.rs:80-88 reads usv "constants in a Value clause" as 78 names used in VALUE only; the other reading (a level-78 definition itself, which Pro*COBOL does not know) still runs: page unclear, so refuse level 78 outside copybooks too (covers both) or record the search in evidence.md. (3) Java: the running COBSQL path (END-C options to Pro*COBOL, cobsql_runs_with_its_options in cli input.rs) is not in interp tests/sql/cases.rs, so cobaltite-java/tests/sql.rs never cross-checks it and it is not in NOT_YET: add a cases.rs case (END_OF_FETCH=100). OK: COMP/COMPUTATIONAL/COMP-4/BINARY/group USAGE COMP/Linkage/copybook refused (Usage::Binary, REDEFINES irrelevant as all are refused); COMP-5, COMP-X, BINARY-LONG (as_native) not converted by any page, run; MAKESYN explicit runs; CSTOP/SYBASE/INFORMIX still refused; version row ◐ with sources; todo items moved; docs en/zh/ja. Doubt: `COPY SQLCA.` is refused as bytes (word after COPY), over-refusal only.
- 2026-12-22 12:15 reviewer: re-review 66fa1e183..0416c6083: PASS. holds_binary groups of SQLCA/ORACA (SQLCA, SQLERRM, ORACA ORASTXT/ORASFNM) refused for byte use outside SQL; SQLCODE/SQLERRML/SQLERRMC/SQLERRD(3) by value run (tested); IF SQLCODE etc. same path (not in holding); COPY, OF/IN, level numbers excluded; COMP-5-only SQLCA runs. Level-78 refusal skips $SET CONSTANT and COPY copybooks; builtin oracle SQLCA/ORACA(5).cpy have no 78/88, so INCLUDE SQLCA/ORACA is not hit. cases.rs cobsql_end_of_fetch picked up by Java. evidence.md + todo item for the open reading. Minor: no test with ORACA fields or SQLERRMC alone in a MOVE; INITIALIZE SQLCA is refused though value-wise (over-refusal only).

## Result

Commit 66fa1e183 in t0186-cobsql-comp-refusal. COBSQL programs now run as Pro*COBOL with the END-C options; refused exactly: COMP/COMP-4/BINARY items (copybooks too), NOMAKESYN/KEEPCOMP, SQLCA/ORACA bytes and any SQLDA, level-78 constants in VALUE, plus the T0163 refusals. Tests and docs as in the Log. Not tested: Java translation of a COBSQL program (same semantics, so the same refusals; no Java run test), real Oracle (no COBALTITE_ORACLE run). Open (todo.md): CSTOP, LSP unsaved text, indented free $SET.

## Notes for others
- 2026-12-22 12:05 PM: unify INCLUDE-vs-COPY detection (T0163 cobsql.rs copied() via Tree::copybook vs T0178 Replaced.by_precompiler) after both are on main; small follow-up, not blocking.
