---
id: T0237
title: "OpenESQL GEN-SQLCA: a generated SQLCA in the data division"
owner: procobol-engineer
priority: medium
size: M
estimate_h: 2.0
actual_min: 27
progress: 100
state: merged
worktree: ../koopa-rs-t0237-gen-sqlca
branch: t0237-gen-sqlca
depends: [T0234]
claims: [crates/cobaltite-semantics/src/resolve.rs (SQLCA names), cobaltite-ir SQL area, cobaltite-java SQL]  # also touched: crates/cobaltite-rules/src/options.rs (GEN-SQLCA option), crates/cobaltite-semantics/src/open_esql.rs (new), crates/cobaltite-interp/tests/sql/cases.rs, docs input/evidence/compatibility en zh ja
evidence: [tasks/T0234-openesql-remaining-options.md Notes; page GUID-F3AFCCF2 vs error COBES0003 to be read closely first]
commits: [c90f3ad85, a10170413]
updated: 2026-12-23 12:00
---

## Brief

Split from T0234. Implement GEN-SQLCA (OpenESQL generates the SQLCA when the program declares none) or refuse it with the page. Read GUID-F3AFCCF2 and COBES0003 first: they appear to conflict; record the reading in evidence.md. Semantics name resolution (resolve.rs), IR and Java (cross-check). Tests naming the pages; docs en/zh/ja; compatibility. Start after T0159 and T0234 are merged.

## Time
- 2026-12-23 11:29 → 11:49 procobol-engineer (20 min)
- 2026-12-23 11:53 → 12:00 procobol-engineer (7 min)

## Log

- 2026-12-23 pm: created from T0234 Needs (author estimate 2-3 h; raw 2.5 x 0.8).

- 2026-12-23 11:31 procobol-engineer: started in worktree koopa-rs-t0237-gen-sqlca; reading GUID-F3AFCCF2, HRDBRHSQLE01, HRDBRHESQL15.

- 2026-12-23 11:36 procobol-engineer: reading: GUID-F3AFCCF2 (ED 7.0/8.0 en, 3.0-11.0 ja; tlz1743705309072, rdc1743377755734, yez1742952524397) = SQLCA of INCLUDE SQLCA; its Comments (copybook defines SQLCODE/SQLSTATE also when the program does) clash with COBES0003 (HRDBRHSQLE01) and say nothing of which name wins; STDSQL(YES) only on that page. Decision: implement when the program declares none of SQLCA/SQLCODE/SQLSTATE; refuse otherwise and in nested programs (COBES0004). Recorded in docs/evidence.md#openesql-gen-sqlca.
- 2026-12-23 11:42 procobol-engineer: design: rules options.rs GenSqlca; semantics open_esql.rs (HRDBRHESQL15 table) + resolve.rs names BuiltIn when GEN-SQLCA (qualifiers checked against the groups); IR sql.rs generated_sqlca: hidden 136-byte area in own memory, places in Lowerer.sqlca, starting values per FirstValue/INIT-BY-TYPE + VALUEs; sqlca_area takes SQLSTATE from it. Java: NOT_YET (places without items; translation refuses such a program).
- 2026-12-23 11:47 procobol-engineer: EC2: check --workspace --tests 0 warnings; interp --test sql 139/139 (new gen_sqlca_of_open_esql_guid_f3afccf2: equal output to the SQLCA written out, plain, DEFAULTBYTE"0", INIT-BY-TYPE; refusals); java --test sql 141/141; rules --lib options 42/42; manual_pages 3/3; semantics --lib 18/18. target/tmp removed. Committed c90f3ad85. Progress 100% (all brief items: implement-or-refuse, tests naming pages, Java NOT_YET with reason, docs en/zh/ja, compatibility).
- 2026-12-23 12:00 procobol-engineer: review fixes: (2) generated_sqlca refuses any item named as in HRDBRHESQL15 (own message for names other than SQLCA/SQLCODE/SQLSTATE); (3) test INCLUDE SQLCA (openesql copybook, preprocessing) + GEN-SQLCA refused, without GEN-SQLCA lowers; evidence line en/zh/ja, input bullet en/zh/ja; (4) Java lib.rs refuses GEN-SQLCA, test gen_sqlca_is_refused_in_java_guid_f3afccf2. EC2: check --workspace --tests 0 warnings; interp --test sql 139/139; java --test sql 142/142; manual_pages 3/3. Committed a10170413. compatibility unchanged (Java was already refused/NOT_YET).

## Result
GEN-SQLCA accepted: a program declaring none of SQLCA, SQLCODE, SQLSTATE gets the HRDBRHESQL15 SQLCA (names, qualifiers, starting values, status of each statement incl. SQLSTATE). Refused with the program's own SQLCA/SQLCODE/SQLSTATE (COBES0003 vs GUID-F3AFCCF2 reading) and in nested programs (COBES0004). Java NOT_YET (reason in crates/cobaltite-java/tests/sql.rs). Commit c90f3ad85 on t0237-gen-sqlca. Tests: interp sql 139/139, java sql 141/141, rules options 42/42, manual_pages 3/3, check 0 warnings. Review fixes a10170413: any other SQLCA name declared by the program (SQLERRD, SQLWARN0, SQLEXT ...) and EXEC SQL INCLUDE SQLCA with GEN-SQLCA are refused (ir/sql.rs generated_sqlca, HRDBRHESQL15 + COBES0003); Java translate refuses GEN-SQLCA explicitly (java/src/lib.rs, test gen_sqlca_is_refused_in_java_guid_f3afccf2); evidence+input en/zh/ja. Own SQLCODE/SQLSTATE refusal unchanged (T0322). Open: Java implementation of the generated SQLCA (needs fields without semantic items); hover pictures (backend semantics.rs) not added.

## Notes for others
- 2026-12-23 pm: unblocked (T0234 merged) but held: OpenESQL is not the user's priority (Pro*COBOL is); re-rank later.
- 2026-12-23 11:28 pm: dispatched from main 281986121 (CobolSql.java shared with T0314 fetch and T0315 ORACA: stay in own region).
- 2026-12-23 11:49 pm: c90f3ad85 verified; review dispatched. Java GEN-SQLCA (NOT_YET) noted for later.
- 2026-12-23 11:53 pm: review a1ddf3ad6 (25 min): no confirmed bug. Back to author for: (2) any other SQLCA field name (SQLERRD, SQLWARN0 ...) declared by the program must be refused like SQLCA/SQLCODE/SQLSTATE (resolve.rs:801 silently picks the user item; check only at sql.rs:2529); (3) test + evidence line for INCLUDE SQLCA together with GEN-SQLCA; (4) Java: assert translate refuses (not just NOT_YET skip). Point (1), STDSQL(YES) for own SQLCODE/SQLSTATE, goes to research T0322; the refusal stays until then. Merges in batch 224.
- 2026-12-23 12:01 pm: a10170413 verified (trailer, clean, no downstream wording): 3 review points fixed; small and targeted, no second review. ready-to-merge, batch 224. Note for T0322: base its branch on a10170413 when merging docs.
- 2026-12-23 12:29 pm: merged in batch 224 (main c981ab820, 2990/0).
