---
id: T1250
title: "OpenESQL SQLDA: an entry of SQLTYPE 500 (496, 492 by reading) is read and written big-endian"
short: "OpenESQL：SQLDA 整数项字节序错误"
state: running
priority: high
size: S
estimate_h: 5
depends: [T1212]
claims: []
branch: t1250-sqlda
batch: 304
progress: 75
updated: 2026-12-30 20:17
---

## Brief

A COMP-5 item described by an SQLDA got 256 for 1 through ODBC, though the guide says COMP-5 (native byte order). Found by T0739/T1212, 2026-12-30. All types and lengths of the SQLDA, both directions, run, compiled, Java; also Db2 and HiRDB descriptors (their page decides). See also: with answers, a static CALL reads an OUT parameter and its indicator before the call, through ODBC it does not.

## Time

- 2026-12-30 18:12 → 18:31 task-investigator (study; both T1194 and T1250 in this time, 19 min)
- 2026-12-30 18:32 → 2026-12-30 18:50 feasibility-checker (check and design; T1260, T1194 and T1250 in this time)
- 2026-12-30 18:56 → 2026-12-30 19:08 feasibility-checker (designs after the return; all three in this time)
- 2026-12-30 19:12 → 2026-12-30 19:14 feasibility-checker (second return; T1260 and T1250 in this time)
- 2026-12-30 19:16 → 2026-12-30 20:07 procobol engineer (51 min, code)
- 2026-12-30 20:17 → (open) procobol engineer (code, return 1)

## Log

- 2026-12-30 18:31 task-investigator: Study done: studies/T1250.md, 3.5 h in 2 slices. OpenESQL settled by cck1742952470485: COMP-5 plain, 8192 for a COMP item, 4096 for a COMP indicator. COMP items with a plain SQLTYPE run right today and change. Open: web search for Db2 LUW and level 49, ODBC not run, decisions 1 to 4.
- 2026-12-30 18:50 feasibility-checker: Study passed, design handed over: OSD-001 to 028 in design/openesql-sqlda.md, USQ142, USQ143, warning for COMP items. HiRDB and no --sql fall under USQ142. Est. 4 h for the code (warning included). Open: web search, ODBC run.
- 2026-12-30 19:08 feasibility-checker: Design again (d8a1c1d5a), P18 to P21. Db2 by Table 33 of its guide, kept in reference/ibm; USQ142 is only for HiRDB and no precompiler. Est. 5 h: the list of items by address in three ways is new.
- 2026-12-30 19:14 feasibility-checker: Design after the second return, 24a158179: the sign of an indicator which is sent: OSD-039 to 046; a length never goes into one (USQ081).
- 2026-12-30 19:20 review, binding for the code: the row "without a warning" of "Who is affected" (address taken by a program without an SQLDA) speaks only of the number; add the indicator (OSD-046 sends NULL there), en, zh, ja.
- 2026-12-30 19:54 procobol engineer: code, tests, docs and design written, not run (no pool). The Java runtime compiles with javac; for the crates see the next line. 70 % by: code, rows and docs done, unit run open.
- 2026-12-30 20:07 procobol engineer: all crates and tests compile without a warning (selfcheck/T1250-logs/check.txt); docs 11 of 11, unspecified and unspecified_sql 73 of 73 (docs.txt, rules.txt); precheck.py text finds nothing. No program was run with the new code.

## Pool

After the code review, on one machine (after midnight, UTC+9). R = /home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh, W = /home/demo/Workspaces/koopa-rs-t1250-sqlda. In this order; each output into a file.

1. `$R any $W 'cargo test --locked --no-fail-fast -p cobaltite-runtime pointer && cargo test --locked --no-fail-fast -p cobaltite-rules --test unspecified --test unspecified_sql --test docs_contents --test manual_pages --test design_cases && cargo test --locked --no-fail-fast -p cobaltite-semantics ids'`
2. `$R any $W 'cargo test --locked --no-fail-fast -p cobaltite-cli --test openesql_sqlda -- --nocapture'` (249 programs, three ways; grep `kipped`; one: `COBALTITE_CASES=OSD-029`)
3. `$R any $W 'cargo test --locked --no-fail-fast -p cobaltite-interp --test sql -- descri sqlda method_4'`
4. `$R any $W 'cargo test --locked --no-fail-fast -p cobaltite-java --test unspecified --test sql'`
5. ODBC, once (OSD-006, OSD-014): `$R any $W 'bash tools/odbc-test.sh'`; grep `order_of_bytes_behind_an_sqlda_through_odbc` and `kipped`
6. Committed, once: `$R any $W 'tools/dev/precheck.sh 24a158179'`

If 4 says that Unspecified.java differs: its rows of USQ142 and USQ143 were made by a script from those of USQ128 and USQ135; `COBALTITE_WRITE_UNSPECIFIED=1` writes them.

## Result

Uncommitted in koopa-rs-t1250-sqlda on 24a158179; the same as a patch: ~/.cobaltite/scratch-moved/T1250/code/t1250.patch. All 46 rows have a test: 249 programs three ways (`apps/cobaltite-cli/tests/openesql_sqlda.rs`), one test through ODBC, one for check, lint and graph, one for the guide.

What the design did not say, and the code has; the page tells it now, and it needs a reviewer:

1. The model did not know Db2. `Options::db2` and `Model::db2` bring it from `--sql db2`, the project file, the backend and Java.
2. NULL which is sent is no reason for USQ142 or USQ143, whatever integer or length stands there: no number is sent.
3. A parameter of a prepared call of OpenESQL which comes back (OUT, INOUT) with SQLTYPE 448 or 456 is refused as a FETCH is. No row has it.
4. The words of USQ142 for a length name Db2 alone as the precompiler, as OpenESQL leads to USQ143.
5. `SqldaOrder` has `HiRdb` beside `Open`, for the words of the message.

## Notes for others

- 24a158179 does not compile in Java: `isAlphanumeric(int)` stands twice in CobolSql.java, from the join of T1192. Taken out here and in koopa-rs-t1194-sql, the same one of the two. At 19:50 it was still twice in the trees b302two, b303try, t1187, t1188, t1191, t1192, t1193 (two trees), t1226, t1236, t1254, t1256, t1257, t1261, t1268, t1269.
- Files which T1194 and T1260 change too: crates/cobaltite-description/src/sql.rs, crates/cobaltite-interp/tests/sql/cases.rs, crates/cobaltite-java/src/CobolSql.java, crates/cobaltite-java/tests/sql.rs, docs/dialects/compatibility/README.md and docs/using/input/sql.md, both in en, zh, ja. Other functions and paragraphs.
- The web was searched in English only for USQ142 and USQ143; docs/evidence/sql.md says so.
