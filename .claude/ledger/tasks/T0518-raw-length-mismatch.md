---
id: T0518
title: "RAW longer or shorter than a fixed VAR RAW item or the VARRAW data: what Oracle does"
owner: procobol-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 0
progress: 55
updated: 2026-12-25 16:16
state: running
worktree: ../koopa-rs-t0518-raw-length
branch: t0518-raw-length
depends: T0501
claims: description sql raw fetch refusals, docs/unspecified-behaviour.md
---

## Brief

Now refused without a page. First search the Pro*COBOL/Pro*C guides and OCI guide for truncation/padding of RAW into a fixed or varying item (indicator, ORA-01406?); if the manual settles it, implement; if not, register a point (refuse default; measured = Oracle Free behaviour, measured on the task slot).

Source: tasks/T0501-raw-fetch-into-varraw.md (Result, Open). Done: per the code checklist in the ledger README (tests naming the page at the place, Java same or refused before running, docs en/zh/ja, compatibility table, 0 warnings, committed green).

## Time

- 2026-12-25 16:02 → (open) procobol-engineer

## Log

- 2026-12-25 16:16 procobol-engineer: pages: 10.2 4-18 (Fetching Truncated Values: no error, warning, indicator = length), 4-19 (indicator table), 7-4 (DBMS=V7/V8), 4-6 (RAW fixed-length), Table 4-9 on 4-31. Code: description sql.rs fitted -> fitted_bytes (cut + indicator, refusals shared via cut_refused), set_external_host fewer bytes than fixed RAW/LONG RAW -> USQ070 (literal decide, scope SQL, no values); Java CobolSql fittedBytes/cutRefused/USQ070 same. Tests: cases.rs raw_longer_than_its_host_variable_is_cut_4_18_4_19_7_4, raw_shorter_than_a_fixed_raw_usq070, varraw_groups test updated; tests/oracle/rawcut (cbl/args/toml/out), tests/oracle-refused/raw-shorter (+Java list). Registry sql.toml USQ070, unspecified_sql.rs counts 38/22. Docs en/zh/ja: unspecified-behaviour (row, 307/USQ 38, section, inventory counts), inventory.tsv, evidence/sql.md, using/input/sql.md, compatibility. progress 55: code+docs written, not compiled; Unspecified.java regen, tests, oracle run, commit left.
- 2026-12-25 pm: created from T0501 report.

## Result

## Notes for others

- 2026-12-25 pm note (T0517 review, adff60405268b15b1): a RAW(10) holding 5 bytes fetched into a VARRAW(4) group stops with "too long" with a database, but the manual settles it: truncation is no error under DBMS=V7/V8 and the indicator gets the length (page 7-4). Cause: `fitted` returns None for Value::Bytes (sql.rs:4334). Same for the PIC X(n) VARRAW path of T0501. Fix here: cut bytes in fitted, set the indicator; Rust and Java.
- 2026-12-25 16:02 pm: dispatched after batch 263 (RAW branch merged, main 7810f2180).
