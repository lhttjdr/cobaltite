---
id: T0473
title: "Pro*COBOL: SQLERRD(1) open item"
owner: procobol-engineer
priority: high
size: S
estimate_h: 2.5
actual_min: 10
progress: 30
state: planned
worktree: ../koopa-rs-t0473-sqlerrd1
branch: t0473-sqlerrd1
depends: T0445 (same description/ir sql files)
updated: 2026-12-25 11:55
commits: [a626b523a]
claims: research first; then SQLERRD(1) sites in runtime/description sql (after T0445 if overlapping)
---

## Brief

From docs/todo.md (todo.md:755), found untagged by the T0448/T0451/T0449 review (2026-12-25). Pro*COBOL: SQLERRD(1) open item. Research first where the manual is unclear; tests naming the page; docs en/zh/ja.

## Time
- 2026-12-25 11:45 → 11:55 research-agent (10 min)

## Log

- 2026-12-25 08:30 pm: created (every open todo item gets a task).

- 2026-12-25 11:47 research-agent: Pro*COBOL 8.0.5..26 and Precompilers 1.8: SQLERRD(1),(2),(4),(6) "reserved for future use"; (5) parse offset.
- 2026-12-25 11:50 research-agent: todo item is Db2 for z/OS; conflict confirmed in Db2 12 PDFs and Db2 13 online. Found Pro*COBOL defect: Db2 scroll-count refusal fires for Pro*COBOL (description sql.rs:2743); SQLERRD(5) never set; reads_first/reads_total count (4)-(6).
- 2026-12-25 11:54 research-agent: search record committed a626b523a (docs/evidence/README.md, en only per brief). progress 30 = research done; code+tests+docs remain (est. 2.5 h, see Result).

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

## Notes for others
- 2026-12-25 11:55 research-agent: needs PM: dispatch code step (A-C HIGH Pro*COBOL; D-E medium Db2), decide whether Pro*C + Oracle Free measurement counts as `measured`; C may be split off as its own task.
- 2026-12-25 11:43 pm: priority -> high (user rule 2026-12-25: bugs and valid MF/Pro*COBOL code refused are high).
- 2026-12-25 11:44 pm: dispatched as high (user rule 11:43).
- 2026-12-25 11:56 pm: research a626b523a verified. Code step (A-C high, D-E medium) waits for T0445 (overlapping files). Pro*C measurement as a source asked of the user.
