---
id: T0525
title: "RAW still arrives as hex: GET DESCRIPTOR without DATA, Java DBMS_SQL route, SQLDA SELDVTYP 23"
owner: procobol-engineer
priority: high
size: M
estimate_h: 2.5
actual_min: 0
progress: 85
started: 2026-12-25 16:02
updated: 2026-12-25 16:49
state: running
worktree: ../koopa-rs-t0525-raw-hex-paths
branch: t0525-raw-hex-paths
depends: T0519
claims: description sql (descriptor GET, method 4 SQLDA), Java CobolDatabase DBMS_SQL route
---

## Brief

Wrong data left after T0519: (1) ANSI descriptor items without DATA, read later by GET DESCRIPTOR, still hold hex, so GET into a VAR RAW host variable gets the hex characters as bytes; (2) Java's DBMS_SQL route (normal cursor with a LONG column at a JA16SJIS database) does not apply the hex-to-bytes conversion; (3) Oracle Method 4 SQLDA with SELDVTYP 23 not looked into: confirm on Oracle Free, fix if hex. Same basis as T0501/T0519.

Source: tasks/T0519-ansi-descriptor-raw-fetch.md and T0516-returning-raw-varraw.md (Result, Open). Done: code checklist of the ledger README (refusals at their place, Java same or refused before running, docs en/zh/ja, compatibility table, Oracle Free on the task slot).

## Time
- 2026-12-25 16:02 → (open) procobol-engineer

## Log

- 2026-12-25 pm: created from the T0516/T0517/T0519 report.

- 2026-12-25 16:18 procobol-engineer: code written (Rust+Java): no-DATA ANSI items of TYPE 15/23/24/95 (neg. with TYPE_CODE=ANSI) get RAW bytes (ansi_raws, cut by LENGTH with INDICATOR/SQLWARN1); SQLDA SELDVTYP 15/23/24/95 told as raws (oracle_raws); GET DATA RAW-type item vs non-RAW host (and reverse) = USQ071 refused at every level (registry, Unspecified.java, inventory, counts). DBMS_SQL route: unreachable for RAW (withLong takes only CHAR/VARCHAR2/LONG/NUMBER/FLOAT); pinned by oracle-sjis/raw-descriptor-long. Tests: cases.rs ansi_raw_items_without_data_10_12_4_31, oracle/ansiraw-get, oracle/sqldaraw. progress 50 (code+tests written; compile, test runs, docs left).
- 2026-12-25 16:27 procobol-engineer: EC2 check --workspace --tests 0 warnings; rules unspecified_sql+manual_pages 3+9 ok; interp/java sql ansi: new test failed only on expected host name (':XC'), fixed. Docs en/zh/ja written (sql.md, java.md, compatibility, unspecified-behaviour, evidence/sql.md, inventory). Running unit reruns + oracle-test.sh (task slot, with JA16SJIS). progress 75.
- 2026-12-25 16:49 procobol-engineer: Oracle run 1 (task slot): description 67/67 + 13/13, cli oracle 21/21 (ansiraw-get, sqldaraw: run, compiled, answers, Java all match), oracle_sjis 7/8: raw-descriptor-long gave SQLCODE -1405 in run/compiled/Java alike (my program: NULL LONG item without indicator; fixed with REF INDICATOR). cases test: second refusal case has SQLWARN1 blank, and TYPE_CODE=ANSI shows TYPE -23; fixed. Added oracle/ansiraw-get-ansi (TYPE_CODE=ANSI, negative codes) for the database path. Rerunning: interp/java ansi, oracle with_the_database_and_with_the_answers, in_java_with_the_database, two_codes (sjis). progress 85.
## Result

## Notes for others
- 2026-12-25 16:02 pm: dispatched after batch 263 (RAW branch merged, main 7810f2180).
