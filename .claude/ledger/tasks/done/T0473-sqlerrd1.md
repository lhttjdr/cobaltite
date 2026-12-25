---
id: T0473
title: "Pro*COBOL: SQLERRD(1) open item"
owner: procobol-engineer
priority: high
size: S
estimate_h: 2.5
actual_min: 51
progress: 100
state: merged
worktree: ../koopa-rs-t0473-sqlerrd-point
branch: t0473-sqlerrd-point
depends: T0445 (same description/ir sql files)
updated: 2026-12-25 16:35
commits: [a626b523a, 6e641c2a0, a75f7b7b6, f677d7e02]
claims: research first; then SQLERRD(1) sites in runtime/description sql (after T0445 if overlapping)
---

## Brief

From docs/todo.md (todo.md:755), found untagged by the T0448/T0451/T0449 review (2026-12-25). Pro*COBOL: SQLERRD(1) open item. Research first where the manual is unclear; tests naming the page; docs en/zh/ja.

## Time
- 2026-12-25 11:45 → 11:55 research-agent (10 min)
- 2026-12-25 15:50 → 16:24 procobol-engineer (34 min)
- 2026-12-25 16:24 → 16:27 procobol-engineer (3 min, PM request: research record en/zh/ja)
- 2026-12-25 16:31 → 16:35 procobol-engineer (4 min, review fix)

- 2026-12-25 16:28 → 16:33 reviewer (5 min)
- 2026-12-25 16:34 → 16:37 reviewer (3 min, re-review)

## Log

- 2026-12-25 08:30 pm: created (every open todo item gets a task).

- 2026-12-25 11:47 research-agent: Pro*COBOL 8.0.5..26 and Precompilers 1.8: SQLERRD(1),(2),(4),(6) "reserved for future use"; (5) parse offset.
- 2026-12-25 11:50 research-agent: todo item is Db2 for z/OS; conflict confirmed in Db2 12 PDFs and Db2 13 online. Found Pro*COBOL defect: Db2 scroll-count refusal fires for Pro*COBOL (description sql.rs:2743); SQLERRD(5) never set; reads_first/reads_total count (4)-(6).
- 2026-12-25 11:54 research-agent: search record committed a626b523a (docs/evidence/README.md, en only per brief). progress 30 = research done; code+tests+docs remain (est. 2.5 h, see Result).

- 2026-12-25 15:50 procobol-engineer: started code step in koopa-rs-t0473-sqlerrd-point: USQ057 (B) + Db2-wording fix (A).

- 2026-12-25 16:01 procobol-engineer: code+docs written (uncommitted): USQ057 decide in ir sql.rs sqlca_area (reads of SQLERRD 1/2/4/6/variable, writes excluded, also without statements), SqlArea.reserved/reads_reserved + AreasUse.reserved, zeros under unguaranteed in description tell and Java tell; fix A (may_count only Db2) Rust+Java; registry sql.toml, rules tests, cases.rs sqlerrd_reserved_for_future_use_usq057; docs unspecified-behaviour/inventory/evidence sql.md/using sql.md/compat en zh ja. progress 70 = code done, EC2 tests running.

- 2026-12-25 16:24 procobol-engineer: EC2: rules unspecified_sql/unspecified/manual_pages 21+10+3 ok; java unspecified 2/2 (Unspecified.java regenerated); interp --test sql 183/183; java --test sql filtered 9/9 (incl. sqlerrd_reserved_for_future_use_usq057); description+ir lib 54+1 ok; cargo check --workspace --tests: 0 warnings. Commit 6e641c2a0. Oracle suite running.

- 2026-12-25 16:24 procobol-engineer: tools/oracle-test.sh (task slot) on 6e641c2a0: 67+13+0+20+8 passed, 0 failed. state review; progress 100 = brief (USQ057 + fix A) done; C, D, E open (see Result).

- 2026-12-25 16:27 procobol-engineer: PM request: cherry-picked a626b523a (conflict at the end of docs/evidence/README.md with T0483 section, kept both), added zh/ja translations, evidence/sql.md en/zh/ja link the anchor; rules manual_pages 3/3, docs_contents 3/3 on EC2. Commit a75f7b7b6.


- 2026-12-25 16:32 reviewer: review of 6e641c2a0+a75f7b7b6: RETURN, 1 must-fix. (1) Fix A is only half done: the may_count gate covers the FETCH-with-answer branch, but the table branch (description sql.rs ~2963 `let total = match counts_rows { ... None if after || is_last || on_last => Some(Err("whether Db2 tells the rows of the cursor ..." via decide("USQ029"))) }`; Java CobolSql.java:6399) still applies Db2 rules to a Pro*COBOL SCROLL cursor (counts_rows None, ir sql.rs:3107). Scenario: USQ057=unguaranteed, DECLARE C1 SCROLL CURSOR, OPEN answered with rows, FETCH LAST from those rows (no FETCH answer, as in scrolling_of_pro_cobol), DISPLAY SQLERRD(2) -> wrong("the program looks at SQLERRD(1) or SQLERRD(2), and whether Db2 tells ... USQ029") instead of 0. unspecified-behaviour.md en/zh/ja says the opposite ("no longer meets the Db2 refusal"). Fix: gate the table-branch total on s.oracle.is_none() (or counts_rows Some(false) for Pro*COBOL cursors in ir), Rust and Java; add the table-path case to sqlerrd_reserved_for_future_use_usq057. Checked OK: refusal at lowering (before run), default/measured/unguaranteed tested at the place, MODE=ORACLE and ANSI, also without statements; SQLERRD(3)-only and write-only not hit; subscript parse (+3, 03, spaces, OF SQLCA, refmod; expressions -> None -> refused); Db2 path unchanged; OpenESQL already refused at lowering so its may_count change is moot; evidence anchors en/zh/ja match slugs; CJK spacing ok. Doubts: partly-known-text path (sql.rs ~3702, Java 8280) does not mark `reserved` not known, so "every statement leaves 0" is not strictly true there; no test asserts the unguaranteed warning at run (only the registry notice).

- 2026-12-25 16:35 procobol-engineer: review 16:32: the table-path case does not reach the Db2 rule: the Pro*COBOL SCROLL branch (description sql.rs `Some(open) if s.oracle.is_some() && scrolls`, Java CobolSql `if (s.oracle != null && scrolls)`) returns before the counts_rows/USQ029 code; pinned by a new case in sqlerrd_reserved_for_future_use_usq057 (FETCH LAST and ABSOLUTE 1 from OPEN rows under unguaranteed -> 0). Also: not_known (partly known text) leaves 0 in the reserved places (Rust+Java) with a test; run-time notice USQ057 tested via Program.unspecified_notices (what run.rs prints). interp --test sql 183/183, java sql filtered 5/5, check description+interp 0 warnings. Commit f677d7e02.

- 2026-12-25 16:37 reviewer: re-review a75f7b7b6..f677d7e02: PASS. My must-fix (1) of 16:32 was wrong: the Pro*COBOL SCROLL branch (description sql.rs:2887 `Some(open) if s.oracle.is_some() && scrolls`, Java CobolSql.java:6302) returns a Result2 without total before the counts_rows/USQ029 code, so that code is reached only by other cursors. New test case (FETCH LAST and ABSOLUTE 1 from the OPEN's rows, unguaranteed -> 0) pins it; the partly-known path now leaves 0 (Rust 3705, Java 8285, tested by EXECUTE IMMEDIATE case); the warning is tested through Program.unspecified_notices. Remaining open as in Result: C, D, E.

## Result
Research step (2026-12-25, research-agent). Search record: docs/evidence/README.md "SQLERRD(1): Pro*COBOL and Db2 for z/OS (T0473)", commit a626b523a in t0473-sqlerrd1. No product code changed.

Conclusion:
1. Pro*COBOL: SQLERRD(1) holds nothing documented. Every guide 1.8 .. 26 says "This field is reserved for future use", likewise (2), (4) and (6). SQLERRD(5) is the parse error offset. The Db2 question in todo.md does not apply to Pro*COBOL, but the code applies it anyway (defect A below).
2. Db2 for z/OS (the todo.md item, IBM dialect, so medium by the 2026-12-25 rule): the conflict is real and the same in Db2 12 (PDF) and Db2 13 (online). Table 236 says each field "contains the number of rows". The AP Guide says "together form a double-word value", with SQLERRD(1) as the "High-order word" in its C example. No other version or manual settles it, so refusing a read of SQLERRD(1) stays right. SQLERRD(2) = n is right under both readings for n < 2^31.

Evidence (page IDs):
- Pro*COBOL Programmer's Guide 19 and 23, 8.3.4.5 "SQLERRD", p. 8-9: "SQLERRD(1) This field is reserved for future use. SQLERRD(2) This field is reserved for future use." The same in 8.0.5, 9.2, 10.2, 11.1, 11.2, 12.1, 12.2 and 26, and in Precompilers 1.8 ch08.htm.
- Pro*COBOL ja 19/26, error-handling-and-diagnostics.html, GUID-FC85E714-9147-4B58-A6FD-D54FA4710920: 「このフィールドは、将来の使用に備えて確保されています。」
- Pro*COBOL 19, 8.3.3.4 "Parse Error Offset": "an offset is stored in the SQLCA variable SQLERRD(5)". Figure 8-2: SQLERRD OCCURS 6 PIC S9(9) COMP, with no VALUE.
- Db2 12 SQL Reference SC27-8859-02, Table 236, p. 2423 (each field); FETCH, pp. 2040-2041 ("returned in the SQLERRD1 and SQLERRD2 fields").
- Db2 12 AP&SQL Guide SC27-8845-02, p. 763: "together form a double-word value", high-order/low-order. DB2_NUMBER_ROWS is DECIMAL(31,0).
- Db2 13 online: same texts (topic sqlca-description-fields; SSEPEK_13.0.0 .../db2z_determinenumberrowsstaticscrollablecursor.html).
- MF OpenESQL, iaf1742952518103 (VC 12.0): SQLERRD(1) "SQL server error number". Already refused, no change.

Defects found and the exact changes:
A (Pro*COBOL, HIGH; a misleading refusal). With an explicit answer or a real database (a.line == 0), a SCROLL cursor of Pro*COBOL gets counts_rows None. `may_count` is then true, and a program that reads SQLERRD(1)/(2) (or SQLERRD with a variable subscript) is refused with "whether Db2 tells the rows of the cursor ... as it has its own answer in the description". That is Db2 wording, and wrong for a database.
  Fix: crates/cobaltite-description/src/sql.rs:2743
  `let may_count = c.scrolls && c.counts_rows != Some(false) && s.oracle.is_none() && s.open_esql.is_none();`
  Test (cases.rs, next to scrolling_of_pro_cobol): an answer-driven Pro*COBOL SCROLL FETCH LAST, then DISPLAY SQLERRD(2). It must not give the Db2 message. It gives the refusal of B instead.
B (Pro*COBOL, HIGH; "refuse what is unknown"). A read of SQLERRD(1), (2), (4) or (6) is silently left as it was, which assumes that SQLLIB does not write it. Fix: in crates/cobaltite-ir/src/sql.rs sqlca_area (~2727, next to the OpenESQL refusal), for self.oracle with MODE ORACLE/ANSI13/ANSI, register a new unspecified point (next free USQ code) via decide(). Text: "SQLERRD(n) of Pro*COBOL, which the Programmer's Guide reserves for future use (23, 8.3.4.5; GUID-FC85E714)". Trigger: literal subscripts 1, 2, 4, 6 or a variable subscript. Whole-SQLCA group moves stay accepted: say so openly in sql.md. Tests: the refusal at default and at a non-default policy level, each naming 8.3.4.5. Rows in docs/using/input/sql.md (Pro*COBOL table) en/zh/ja.
C (Pro*COBOL, HIGH; wrong data). SQLERRD(5), the parse error offset, is never set, so a program reads a stale value. With a database, ODPI-C dpiErrorInfo.offset gives it. With the mock, add a description key (e.g. `parse-offset`) or refuse reads of SQLERRD(5) after an error without it. Probably a task of its own (size S/M).
D (Db2, medium). crates/cobaltite-ir/src/sql.rs:2726-2727 counts SQLERRD(4), (5) and (6) as reads of (1)/(2). Fix:
  `reads_total: subscripts.iter().any(|s| matches!(s, None | Some(1 | 2))),`
  `reads_first: subscripts.iter().any(|s| matches!(s, None | Some(1))),`
  Test: INSENSITIVE cursor, FETCH AFTER, DISPLAY SQLERRD(5) is not refused (cites SC27-8859-02 Table 236 p. 2423).
E (Db2, medium). The SQLERRD(1) refusal (description sql.rs:4847) is a plain `wrong`. Route it through decide() with a USQ code, so that the policy applies and the registry names it. Under `unguaranteed`, take the double-word reading (AP Guide p. 763): SQLERRD(1) = n >> 32, i.e. 0 for any n < 2^32. `measured` has no allowed source (Db2 for z/OS). The todo.md item stays open until then. Rewrite it to say that the conflict is confirmed in Db2 12 and 13 (en/zh/ja).

Measurement to propose (procobol engineer, Oracle Free on the box, only if the PM/user accepts Pro*C plus Oracle Free as a `measured` source): build a Pro*C program with the Instant Client precompiler (the same SQLLIB as Pro*COBOL, as the code already relies on for Pro*C 19 8.4.4). Before each statement, set sqlca.sqlerrd[0..5] to -7, then print all six after: SELECT INTO, INSERT, a FETCH, a scroll FETCH LAST, and a failing `SELECT nosuchcol FROM dual` (ORA-00904). Answers: whether SQLLIB writes (1)/(2)/(4)/(6), and the (5) offsets for C.

Not done: code/tests/docs for A-E; zh/ja of the search record (the brief allowed en only).


Code step (2026-12-25, procobol-engineer), commit 6e641c2a0 in t0473-sqlerrd-point:
- B done as USQ057 (unspecified.sql.sqlerrd-reserved, scope SQL, values [zero], unguaranteed only; user decision 12:09). Literal decide("USQ057") in crates/cobaltite-ir/src/sql.rs sqlca_area, before the no-statement early return: a read of SQLERRD(1|2|4|6) or a variable subscript in a Pro*COBOL program (any MODE) is refused at lowering; writes only (Access::Write uses of the same node) and whole-SQLCA moves are not the point. Accepted: SqlArea.reserved (places 1,2,4,6) + reads_reserved -> AreasUse.reserved; description tell() and Java tell() set them to 0 after each statement.
- A done: may_count (Rust description sql.rs, Java CobolSql mayCount) only without s.oracle and s.open_esql.
- Tests: cases.rs sqlerrd_reserved_for_future_use_usq057 (interp + Java: 1,2,4,6,variable x MODE ORACLE/ANSI x default/measured; no-statement program; write only; MOVE SQLCA; unguaranteed zeros in ORACLE and ANSI; answered SCROLL FETCH LAST under unguaranteed gives 0, not the Db2 text); rules unspecified_sql sqlerrd_reserved_for_future_use_guid_fc85e714 (3 levels), counts 38/22.
- Docs en/zh/ja: unspecified-behaviour.md (307 points, USQ 38, table row, paragraph), evidence/sql.md bullet, using/input/sql.md Pro*COBOL row, compatibility README footnote 17 bullet; inventory tsv row.
- Not done: C is now T0532 (high). D and E (Db2, medium) stay open. Research record a626b523a taken into this branch with zh/ja (a75f7b7b6, docs/{,zh/,ja/}evidence/README.md "SQLERRD(1)"); evidence/sql.md links its anchor.

## Notes for others
- 2026-12-25 11:55 research-agent: needs PM: dispatch code step (A-C HIGH Pro*COBOL; D-E medium Db2), decide whether Pro*C + Oracle Free measurement counts as `measured`; C may be split off as its own task.
- 2026-12-25 11:43 pm: priority -> high (user rule 2026-12-25: bugs and valid MF/Pro*COBOL code refused are high).
- 2026-12-25 11:44 pm: dispatched as high (user rule 11:43).
- 2026-12-25 12:05 licence-check (for user decision, not legal advice): Pro*C `proc` (instantclient-precomp 19.33/21.24/23.26.4, PRECOMP_README) = OTN License Agreement (oracle.com/downloads/licenses/standard-license.html, "Last updated: 09 September 2014"): internal use "only for the purpose of developing, testing, prototyping, and demonstrating Your application and only as long as Your application has not been used for any data processing, business, commercial, or production purposes"; may not "cause or permit reverse engineering (unless required by law for interoperability)", "disclose results of any Program benchmark tests without Oracle's prior consent", or distribute it. SQLLIB runtime (Basic/Basic Lite 23.26.4 BASIC_LITE_LICENSE) = Oracle Free Distribution, Hosting, and Use Terms v1.0 (28 June 2022); DB Free = Oracle Free Use Terms (9 June 2021, per DBLIC G43241-15): use for developing/testing allowed, no reverse engineering, no benchmark clause. Verdict: (a) running proc to observe SQLCA = allowed in wording only as long as Cobaltite is not in production use (downstream runs it in production -> conflicts), "reverse engineering" undefined -> unclear; (b) publishing observed values: no clause forbids functional results (benchmark = performance, not stated) -> unclear but low; never commit proc, sqlca.h or Oracle headers. Alternative: the user's employer's Oracle agreement (README (i)/(ii)) governs if Pro*C was obtained under it.
- 2026-12-25 11:56 pm: research a626b523a verified. Code step (A-C high, D-E medium) waits for T0445 (overlapping files). Pro*C measurement as a source asked of the user.
- 2026-12-25 12:07 pm: licence check done (Notes 12:05); Pro*C decision put to the user.
- 2026-12-25 12:09 pm: USER decision: Pro*C is NOT a measured source. SQLERRD(1),(2),(4),(6) = registered point, default refuse; unguaranteed = 0 with warning. No measured level for them.
- 2026-12-25 12:22 pm: from T0445: USQ053 is taken (VAR length field in COMP on little-endian); next free USQ code is USQ054. T0445 also edits crates/cobaltite-ir/src/sql.rs (declare_var, var_length_field, varying_var).
- 2026-12-25 12:26 pm: correction: T0445 takes USQ054 (non-length+text VAR group shapes); use USQ055 for SQLERRD reads.
- 2026-12-25 12:51 pm: USQ056 reserved for T0455 (text bind cut) if it does not extend USQ051.
- 2026-12-25 12:58 pm: code reassignment: USQ055 taken by T0144 (OpenESQL run-end rollback), USQ056 reserved for T0455; T0473 uses USQ057.
- 2026-12-25 15:48 pm: dispatched (user asked to speed up high tasks).
- 2026-12-25 16:25 pm: 6e641c2a0 reported; asked to bring a626b523a (evidence README, en/zh/ja) into the branch before review. C -> T0532.
- 2026-12-25 16:28 pm: a75f7b7b6 verified; review dispatched.
- 2026-12-25 16:31 pm: review returned 1 must-fix (table-path FETCH still gets Db2 USQ029 on Pro*COBOL SCROLL). Sent back.
- 2026-12-25 16:36 pm: f677d7e02; re-review sent.
- 2026-12-25 16:36 pm: re-review PASS (f677d7e02); ready-to-merge (batch 265). D/E -> T0537.
- 2026-12-25 16:53 pm: merged in batch 265 (main 6c6a8c9d7).
