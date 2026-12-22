---
id: T0250
title: "Pro*COBOL SQLCHECK=SEMANTICS name checks, PL/SQL under SYNTAX, option value checks"
owner: procobol-engineer
priority: high (Pro*COBOL/MF; raised 2026-12-23 after the user asked to raise similar tasks)
size: M
estimate_h: 2.5
actual_min: 18
progress: 100
state: merged
worktree: ../koopa-rs-t0250-procobol-sqlcheck
branch: t0250-procobol-sqlcheck
depends: [T0248]
claims: [Pro*COBOL option parsing, SQLCHECK handling, docs/input.md]
evidence: [Pro*COBOL 19c SQLCHECK, RELEASE_CURSOR, HOLD_CURSOR, MAXLITERAL option pages]
commits: [7ead266e7]
updated: 2026-12-23 07:07
started: 2026-12-23 06:49
finished: 2026-12-23 07:07
---

## Brief

From T0245 (P5/P6): SQLCHECK=SEMANTICS does not check table and column names against the database or description; a PL/SQL block under SQLCHECK=SYNTAX is not refused; values of RELEASE_CURSOR, HOLD_CURSOR and MAXLITERAL are not checked. Fix per the 19c option pages, with tests naming them. Start after T0248 (shared option parsing).

## Time
- 2026-12-23 06:49 → 07:07 procobol-engineer (18 min)

## Log

- 2026-12-23 pm: created from T0245 Result.
- 2026-12-23 06:49 procobol-engineer: started; read T0245 P5/P6, T0248 Result.
- 2026-12-23 07:05 procobol-engineer: evidence: 19c 14.7.54 GUID-314BF652 (SYNTAX: "PL/SQL blocks are not allowed", same 10.2 14-28, 8.0.5 7-35, 1.8 ch. 6), 6.1.4 GUID-10E4FE55, D.3 GUID-A93A8256, D.3.1.2 GUID-5667B44F; option pages 14.7.16/.20/.29/.31/.32/.51/.60. Code: rules oracle::only_how (cmd line + inline via semantics build.rs), grammars pro_cobol strict: PL/SQL under SYNTAX/NONE, new module pro_cobol/semantics.rs (DECLARE TABLE name checks), MAXLITERAL misplaced inline. Docs en/zh/ja input.md + compatibility. check clean on EC2; tests running. progress 70
- 2026-12-23 07:07 procobol-engineer: tests green on EC2 (see Result); committed 7ead266e7; state review. progress 100 (all parts: evidence, PL/SQL, names, values, docs, tests)

## Result

Committed 7ead266e7 on t0250-procobol-sqlcheck (from main 626fdc19d; 12 files).

- Strict mode (cobaltite-grammars pro_cobol.rs, new pro_cobol/semantics.rs): a PL/SQL block with SQLCHECK=SYNTAX/NONE is reported (19c 14.7.54 GUID-314BF652, 6.1.4 GUID-10E4FE55; 10.2 14-28; 8.0.5 7-35; 1.8 ch. 6). SEMANTICS: tables of SELECT/INSERT/UPDATE/DELETE/cursor query must be in DECLARE TABLE unless USERID (D.3.1.2 GUID-5667B44F); columns checked against DECLARE TABLE also with USERID (D.3 GUID-A93A8256): qualified by table/alias, unqualified only when every table is declared with columns. Not checked: AT, @dblink, names in PL/SQL blocks, MERGE, CTE/derived/JSON_TABLE, pseudocolumns and niladic functions. MAXLITERAL inline after the first EXEC SQL or twice is reported (14.7.31 GUID-EF5CB1FC). pro_cobol::Options gets `userid`.
- Values (cobaltite-rules oracle::only_how): ERRORS/HOLD_CURSOR/RELEASE_CURSOR/XREF YES|NO, LTYPE LONG|SHORT|NONE, MAXLITERAL/MAXOPENCURSORS a whole number (no range on the pages), SQLCHECK SEMANTICS|FULL|SYNTAX|LIMITED, NONE only up to 8.0.5 (for_release). Command line/config (last occurrence) and inline (cobaltite-semantics build.rs).
- Tests (EC2): check --workspace --tests 0 warnings; -p cobaltite-rules all green (incl. manual_pages); -p cobaltite-grammars green; -p cobaltite-parser --test dialects 127/127, --test plsql 32/32; -p cobaltite-semantics green; -p cobaltite-interp --test sql 126/126; -p cobaltite-java --test sql oracle_options + inline_options 2/2; -p cobaltite-cli --test input 47/47. New: sqlcheck_semantics_of_pro_cobol (parser), values_of_the_options_which_do_nothing (rules), cases.rs oracle_options extended (Rust and Java).
- Existing tests adjusted: versions_of_pro_cobol gives PL/SQL blocks SQLCHECK=SEMANTICS; reserved_words_of_pro_cobol expects the block message under SYNTAX; options_of_pro_cobol_in_strict_mode FULL case adds USERID.
- Docs: input.md new "SQLCHECK of Pro*COBOL" + option table row; compatibility.md footnotes 16/17; en/zh/ja. No todo item to remove.
- Open (documented): 14.7.54 and 6.1.4 also ask for USERID with PL/SQL blocks while D.3.1.2 allows DECLARE TABLE only; not required. LTYPE page says "Cannot be entered inline" but Table 14-2 marks it inline; left taken (does nothing). Not run: golden/NIST (no grammar change).

## Notes for others
- 2026-12-23 06:48 pm: dispatched from main 626fdc19d.
- 2026-12-23 06:54 pm: raised to high.
- 2026-12-23 07:10 pm: verified 7ead266e7; ready-to-merge (golden in the batch).
- 2026-12-23 08:22 pm: merged in batch 215 (main 2871605c0, pushed).
