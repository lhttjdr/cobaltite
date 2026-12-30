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
progress: 70
updated: 2026-12-30 19:54
---

## Brief

A COMP-5 item described by an SQLDA got 256 for 1 through ODBC, though the guide says COMP-5 (native byte order). Found by T0739/T1212, 2026-12-30. All types and lengths of the SQLDA, both directions, run, compiled, Java; also Db2 and HiRDB descriptors (their page decides). See also: with answers, a static CALL reads an OUT parameter and its indicator before the call, through ODBC it does not.

## Time

- 2026-12-30 18:12 → 18:31 task-investigator (study; both T1194 and T1250 in this time, 19 min)
- 2026-12-30 18:32 → 2026-12-30 18:50 feasibility-checker (check and design; T1260, T1194 and T1250 in this time)
- 2026-12-30 18:56 → 2026-12-30 19:08 feasibility-checker (designs after the return; all three in this time)
- 2026-12-30 19:12 → 2026-12-30 19:14 feasibility-checker (second return; T1260 and T1250 in this time)
- 2026-12-30 19:16 → (open) procobol engineer (code)

## Log

- 2026-12-30 18:31 task-investigator: Study done: studies/T1250.md, 3.5 h in 2 slices. OpenESQL settled by cck1742952470485: COMP-5 plain, 8192 for a COMP item, 4096 for a COMP indicator. COMP items with a plain SQLTYPE run right today and change. Open: web search for Db2 LUW and level 49, ODBC not run, decisions 1 to 4.
- 2026-12-30 18:50 feasibility-checker: Study passed, design handed over: OSD-001 to 028 in design/openesql-sqlda.md, USQ142, USQ143, warning for COMP items. HiRDB and no --sql fall under USQ142. Est. 4 h for the code (warning included). Open: web search, ODBC run.
- 2026-12-30 19:08 feasibility-checker: Design again (d8a1c1d5a), P18 to P21. Db2 by Table 33 of its guide, kept in reference/ibm; USQ142 is only for HiRDB and no precompiler. Est. 5 h: the list of items by address in three ways is new.
- 2026-12-30 19:14 feasibility-checker: Design after the second return, 24a158179: the sign of an indicator which is sent: OSD-039 to 046; a length never goes into one (USQ081).
- 2026-12-30 19:20 review, binding for the code: the row "without a warning" of "Who is affected" (address taken by a program without an SQLDA) speaks only of the number; add the indicator (OSD-046 sends NULL there), en, zh, ja.
- 2026-12-30 19:54 procobol engineer: code, tests, docs and design written, not run (no pool). The Java runtime compiles with javac; for the crates see the next line. 70 % by: code, rows and docs done, unit run open.

## Pool

After the code review, on one machine (after midnight, UTC+9). R = /home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh, W = /home/demo/Workspaces/koopa-rs-t1250-sqlda. In this order; each output into a file.

1. `$R any $W 'cargo test --locked --no-fail-fast -p cobaltite-runtime pointer && cargo test --locked --no-fail-fast -p cobaltite-rules --test unspecified --test unspecified_sql --test docs_contents --test manual_pages --test design_cases && cargo test --locked --no-fail-fast -p cobaltite-semantics ids'`
2. `$R any $W 'cargo test --locked --no-fail-fast -p cobaltite-cli --test openesql_sqlda -- --nocapture'` (249 programs, three ways; grep `kipped`; one: `COBALTITE_CASES=OSD-029`)
3. `$R any $W 'cargo test --locked --no-fail-fast -p cobaltite-interp --test sql -- descri sqlda method_4'`
4. `$R any $W 'cargo test --locked --no-fail-fast -p cobaltite-java --test unspecified --test sql'`
5. ODBC, once (OSD-006, OSD-014): `$R any $W 'bash tools/odbc-test.sh'`; grep `order_of_bytes_behind_an_sqlda_through_odbc` and `kipped`
6. Committed, once: `$R any $W 'tools/dev/precheck.sh 24a158179'`

If 4 says that Unspecified.java differs: its rows of USQ142 and USQ143 were made by a script from those of USQ128 and USQ135; `COBALTITE_WRITE_UNSPECIFIED=1` writes them.
