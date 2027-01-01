---
id: T1398
title: "OpenESQL: a NULL without an indicator in SELECT INTO and CALL is refused in all three ways with misleading words"
short: "OpenESQL：SELECT INTO 和 CALL 取到 NULL 且无指示变量时被误拒，提示也不对"
state: running
priority: high
size: S
estimate_h: 5
owner: task-investigator
depends: [T1379]
after: []
claims: []
kind: code
batch: -
phases: [study, design, code, unit]
progress: 25   # study submitted; 1 of 4 loops
updated: 2027-01-01 13:47
---

## Brief

- Found by the study of T1379 (studies/T1379.md: table of all statements and front ends). FETCH is T1379; SELECT INTO and CALL are refused in run, compiled and Java with words which do not tell the cause.
- Done: one rule for every statement which gives a value to a host variable, by the pages named there; guide in three languages; tests in three ways.

## Log
- 2027-01-01 13:26 task-investigator: started (study); read T1398 brief, studies/T1379.md, design/openesql-null.md of T1379 and T1379-guide.md.
- 2027-01-01 13:37 task-investigator: read the t1379 worktree (268f521b86): goes_on_after_null (runtime/src/sql.rs:1072) read only at description/src/sql.rs:7026 and ir/src/unknown.rs:100; give_back refusal at description/src/sql.rs:8239; Java copies at CobolSql.java:13910, :10311, :15635; to_odbc.rs:910; can_arise does not read Cursor.query.
- 2027-01-01 13:38 task-investigator: pages checked: OpenESQL 9.0/10.0/11.0/12.0 SELECT INTO, CALL, EXECSP, INTO, SQLCA, SQLSTATE, SQLCODE, ANSI92ENTRY, FETCH, GET DIAGNOSTICS, SQLDA, UNSAFE_NULL (no page gives NULL codes/contents for SELECT INTO/CALL); Pro*COBOL 10.2 4-20, 5-4, 6-2, 6-16, 7-4, 7-7, 8-23, 14-30; Db2 SC27-8845-02 file pages 169, 838, 1422, 1437, SC27-8859-02 file page 2091. Web search: Bing, Google (429), DuckDuckGo (captcha), Yahoo! JAPAN 3 queries, nothing new.
- 2027-01-01 13:39 task-investigator: trials on main binary (target/debug/cobaltite, 12-31 21:52): s1/s1a/s2/c1/c2 exit 3 with today's refusals; js1/jc2 in Java exit 3 with the same; compiled pending (pool). studies/T1398.md written (88 lines); study submitted to gate.py.

- 2027-01-01 13:45 pm: decisions on studies/T1398.md: D1 (b) SELECT INTO/CALL take what the SQLCA and SQLSTATE pages give for every statement (0, 22002, SQLWARN2); -19425 and its ANSI92ENTRY sentence name FETCH only and stay FETCH's. D2 (a) S1 and S2 in T1398 (SELECT INTO, static CALL/EXECSP); S3 (CLOSE of a call cursor, dynamic CALL, ODBC CALL) is T1415, after T1398. D3 dynamic CALL is out of T1398. D4 (a) the words of the mark and of the USQ084 refusal name the statement's page (silent) and the SQLCA/SQLSTATE pages.
- 2027-01-01 13:47 feasibility-checker: study checked, PASS S1+S2; section Feasibility added to studies/T1398.md and selfcheck/T1398-points.md P1-P13 written; gate pass. Reading in t1379 (268f521b86) and devbox trials (`/tmp/T1398-feas/`): one predicate `goes_on_after_null` and the two existing sinks `put_row` and `give_back` (gate it on `goes_on_after_null()`, not open_esql), trigger after `answered`; refusal today is at `:8238`, so CALL with an indicator on every parameter is refused too (trial c3); ANSI92ENTRY stop and -19425 are FETCH only under D1(b); `cases.rs:16509` ODBC SELECT INTO turns round with S1; USQ084 registry+Java+docs missing from told; tests, compiled, Java and ODBC wait for the pool, no Oracle needed.

## Time
- 2027-01-01 13:26 → 13:39 task-investigator (13 min)
- 2027-01-01 13:40 → 13:47 feasibility-checker (7 min)

## Result

Study handed in: `studies/T1398.md` (88 lines; gate.py submit T1398 study).

- **Pages:** OpenESQL 9.0 and 12.0 SELECT INTO (mfn1743705299572 / ahi1742952516498), CALL (sje1743704545245 / iaq1742951816041), EXECSP (gmc1742952483983), INTO (iuy1743705298754 / yqf1742952515713) say nothing of NULL/indicator; generic SQLCA (uva1743705301390 / iaf1742952518103) SQLWARN2 and SQLSTATE (odn1743705312997 / fne1742952527671) 22002; -19425 and the ANSI92ENTRY sentence are FETCH only. No page gives SQLCODE/SQLSTATE/SQLWARN or the item's contents for SELECT INTO/CALL. Pro*COBOL: ORA-01405, 22002 (14-30, 8-23), undefined with UNSAFE_NULL (5-4), error for CALL as for blocks (6-16, 6-2). Db2: error (file 169), indicator for CALL params (file 838), -305 only in samples (1422, 1437), 22002 only rowset FETCH (SQL ref file 2091).
- **Today (main binary):** run and Java refuse s1/s1a/s2 (`the description of the input has NULL for :D/:TB(2), which has no indicator`) and c1/c2 (`{ null = true } in \`sets\`, which is for Pro*COBOL`), exit 3; compiled the same (T1379 compiled.log; pending here).
- **Not all:** `goes_on_after_null` + `can_arise` `uses` is not enough: CALL's values reach `give_back` (description/src/sql.rs:8236-8241), not `put_row`; the `null_of_open_esql` trigger sits inside `if !s.into.is_empty()` (:3343); `can_arise` misses `Cursor.query.uses` (CLOSE of a call cursor) and dynamic CALL (ways at run time); ODBC CALL refuses at to_odbc.rs:910; Java hardcodes Fetch (CobolSql.java:13910) and mirrors giveBack (:15635).
- **Size:** S1 SELECT INTO 1.5–2 h; S2 static CALL/EXECSP 2–3 h; S3 call cursor + dynamic CALL + ODBC CALL 1–2 h (own task if decided).
- **Decisions for the PM:** D1 codes of SELECT INTO/CALL (no page); D2 scope (SELECT INTO / static CALL / call cursor and dynamic / ODBC); D3 compiled cost of dynamic CALL; D4 words of the mark and USQ084.

## Notes for others

- T1398 depends on T1379 (blocked on a pool machine, progress 90); start from its branch tip.
- Found outside the task: none new. Confirmed T1379 study's Db2 page numbers are PDF file pages; printed folios: 149 (error), 818 (CALL params).
