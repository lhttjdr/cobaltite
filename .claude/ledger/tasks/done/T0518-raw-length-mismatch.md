---
id: T0518
title: "RAW longer or shorter than a fixed VAR RAW item or the VARRAW data: what Oracle does"
owner: procobol-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 62
progress: 100
commits: [e4350bdad, 87b90a963]
updated: 2026-12-25 17:11
state: merged
worktree: ../koopa-rs-t0518-raw-length
branch: t0518-raw-length
depends: T0501
claims: description sql raw fetch refusals, docs/unspecified-behaviour.md
---

## Brief

Now refused without a page. First search the Pro*COBOL/Pro*C guides and OCI guide for truncation/padding of RAW into a fixed or varying item (indicator, ORA-01406?); if the manual settles it, implement; if not, register a point (refuse default; measured = Oracle Free behaviour, measured on the task slot).

Source: tasks/T0501-raw-fetch-into-varraw.md (Result, Open). Done: per the code checklist in the ledger README (tests naming the page at the place, Java same or refused before running, docs en/zh/ja, compatibility table, 0 warnings, committed green).

## Time

- 2026-12-25 16:02 → 16:52 (50 min) procobol-engineer
- 2026-12-25 16:59 → 17:11 (12 min) procobol-engineer (review fix)
- 2026-12-25 16:51 → 16:59 (8 min) reviewer
- 2026-12-25 17:10 → 17:11 (5 min) reviewer

## Log

- 2026-12-25 17:11 reviewer (87b90a963): PASS. USQ070 now also in the Text|Chars branch (Rust raw_shorter, Java rawShorter, same wording "{n} bytes for {name}, which has {size} bytes of ..."), checked after the too-long check and before any write; cases.rs covers hex and text rows x RAW/LONG RAW x default/USQ070=unguaranteed/USQ=measured; oracle-refused/raw-shorter-text (SELECT 'AB' INTO RAW(4)) in REFUSED_ALSO_IN_JAVA, only CONNECT before; sql.toml what, Unspecified.java, inventory row, docs en/zh/ja agree. Nit: docs/using/input/sql.md has a stray space before a comma ("`raw_shorter_than_a_fixed_raw_usq070` , `raw-shorter`").
- 2026-12-25 17:11 procobol-engineer: review fix: text or Chars of fewer bytes than a fixed RAW/LONG RAW now USQ070 (Rust raw_shorter in set_external_host Text|Chars branch, Java rawShorter); message now "{n} bytes for {name}, which has ..."; sql.toml what widened, Unspecified.java regenerated; tests raw_shorter_than_a_fixed_raw_usq070 + text row, oracle-refused/raw-shorter-text (+Java list); docs en/zh/ja. check 0 warnings; interp sql 185/185; java sql 213/213, unspecified 2/2; rules unspecified_sql 3, unspecified 21, manual_pages 9; oracle-test task slot 67+13+21+8 all ok. Log line on rawcut.out corrected.
- 2026-12-25 16:59 reviewer (e4350bdad): 1 must-fix. (1) USQ070 covers only Value::Bytes: a text or database Chars of fewer bytes into a fixed RAW/LONG RAW is still zero-filled silently (sql.rs set_external_host Text|Chars branch `let fill = if e.kind.is_raw() { 0 }` ~4738; CobolSql.java ~9484 `Arrays.fill(bytes, e.kind.isRaw() ? 0 : ' ')`), e.g. answers rows = [["AB"]] into RW PIC X(4) VAR RAW(4), or a VARCHAR2 column into it with a database: the same unsettled 'rest of a fixed RAW' which the docs now say is refused; refuse it with USQ070 too (Rust+Java, tests at default and non-default) or narrow the docs and open a follow-up (T0541 covers VARRAW only). Checked OK: pages 4-18/4-19/7-4/4-6 (10.2 text) support cut+warning+indicator; cut_refused shared by text and bytes; the three refusals and USQ070 (RAW, LONG RAW; default, USQ070=unguaranteed, USQ=measured) reached by tests before the host variable is written; Rust/Java fitted_bytes/fittedBytes and USQ070 equal; docs en/zh/ja + compatibility. rawcut display: no hidden Java difference: the failed Java run printed 'ROWS 0000000001', what run prints for the same COMP-5 under --dialect ibm in commit.out (passes in Java); the first failure was the hand-written .out (run failed too), so 'sign differs in Java' in the log is inaccurate. Doubts (not blocking): indicator -2 (4-19) not done, so a LONG RAW longer than a PIC S9(4) COMP indicator holds is cut and then stops with 'does not fit' after the host is written (pre-existing for text); ANSI descriptor items of TYPE 15/23/24/95 now cut through fitted_bytes, untested, and refused under MODE=ORACLE even with a descriptor INDICATOR (as text already).
- 2026-12-25 16:51 procobol-engineer: tests green: check --workspace --tests 0 warnings; interp sql 185/185; java sql 213/213, java unspecified 2/2; rules all binaries ok (unspecified_sql 3, unspecified 21, manual_pages 9); oracle-test (task slot): description 67, mq 13, oracle.rs 21/21 (rawcut run/compiled/answers/Java, raw-shorter refused run/compiled/Java), sjis 8. First oracle run: my expected rawcut.out was wrong (ROWS written with a sign that the IBM DISPLAY of SQLERRD does not give); the line now goes through an edited item. Committed e4350bdad. Java note: a block with an empty VARRAW group (length 0) as bind fails in Java with "(1:0) is not within 4 characters" (Cobol.checkPart) where Rust runs; test sets RG-LEN 1; possible follow-up.
- 2026-12-25 16:16 procobol-engineer: pages: 10.2 4-18 (Fetching Truncated Values: no error, warning, indicator = length), 4-19 (indicator table), 7-4 (DBMS=V7/V8), 4-6 (RAW fixed-length), Table 4-9 on 4-31. Code: description sql.rs fitted -> fitted_bytes (cut + indicator, refusals shared via cut_refused), set_external_host fewer bytes than fixed RAW/LONG RAW -> USQ070 (literal decide, scope SQL, no values); Java CobolSql fittedBytes/cutRefused/USQ070 same. Tests: cases.rs raw_longer_than_its_host_variable_is_cut_4_18_4_19_7_4, raw_shorter_than_a_fixed_raw_usq070, varraw_groups test updated; tests/oracle/rawcut (cbl/args/toml/out), tests/oracle-refused/raw-shorter (+Java list). Registry sql.toml USQ070, unspecified_sql.rs counts 38/22. Docs en/zh/ja: unspecified-behaviour (row, 307/USQ 38, section, inventory counts), inventory.tsv, evidence/sql.md, using/input/sql.md, compatibility. progress 55: code+docs written, not compiled; Unspecified.java regen, tests, oracle run, commit left.
- 2026-12-25 pm: created from T0501 report.

## Result

- Longer RAW than its host variable (VARRAW PIC X and group, RAW, LONG RAW, LONG VARRAW): cut, SQLWARN0/1 W, SQLSTATE 01004, indicator = length (10.2 4-18, 4-19; DBMS=V7/V8 7-4); refused as for a text (no indicator MODE=ORACLE 4-20 vs 5-5; host table without indicators DBMS=V7 7-4 vs 8.0.5 10-6; block 26 6.1.3.2). Rust sql.rs fitted_bytes/cut_refused, Java fittedBytes/cutRefused. Tests: cases.rs raw_longer_than_its_host_variable_is_cut_4_18_4_19_7_4 (run+Java), tests/oracle/rawcut (DB, answers, compiled, Java).
- Fewer bytes than fixed RAW/LONG RAW: point USQ070 unspecified.sql.raw-shorter-than-fixed-raw (scope SQL, no values, refused at every level), set_external_host / setExternalHost. Tests: raw_shorter_than_a_fixed_raw_usq070 (default, USQ070=unguaranteed, USQ=measured; run+Java), oracle-refused/raw-shorter (run, compiled, Java), sql_points_are_refused_at_every_level.
- Docs en/zh/ja: unspecified-behaviour (row, 307/USQ 38, section, inventory counts 549/59/499, USQ 61/57), inventory.tsv, evidence/sql.md, using/input/sql.md, compatibility.
- Open: the rest of the data of a VARRAW after fewer bytes is set to zero bytes (pre-existing, T0501/T0517), which no page tells either; not made a point here. Java block with an empty VARRAW group fails (see log).

## Notes for others

- 2026-12-25 pm note (T0517 review, adff60405268b15b1): a RAW(10) holding 5 bytes fetched into a VARRAW(4) group stops with "too long" with a database, but the manual settles it: truncation is no error under DBMS=V7/V8 and the indicator gets the length (page 7-4). Cause: `fitted` returns None for Value::Bytes (sql.rs:4334). Same for the PIC X(n) VARRAW path of T0501. Fix here: cut bytes in fitted, set the indicator; Rust and Java.
- 2026-12-25 16:02 pm: dispatched after batch 263 (RAW branch merged, main 7810f2180).
- 2026-12-25 16:51 pm: e4350bdad verified; review dispatched. Follow-ups T0541 (VARRAW rest zero-filled, no page), T0542 (Java VARRAW length 0 bind).
- 2026-12-25 16:59 pm: review 1 must-fix (USQ070 also for text/Chars into fixed RAW). Sent back. Indicator -2 -> T0544.
- 2026-12-25 17:10 pm: 87b90a963 verified (clean); re-review sent.
- 2026-12-25 17:11 pm: re-review PASS; ready-to-merge. Nit: stray space before comma in docs/using/input/sql.md (fix in a later touch).
- 2026-12-25 17:17 pm: in batch 267.
- 2026-12-25 17:18 pm: batch 267 stopped before the test (registry conflicts with e14d504f4, about 45 min needed, box stops 17:47). Next box round, first thing.
- 2026-12-25 18:38 pm: merged in batch 267 (main 1b7641b8d).
