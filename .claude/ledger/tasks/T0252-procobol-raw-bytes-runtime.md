---
id: T0252
title: "Pro*COBOL raw bytes (b): Rust runtime connects in NLS_LANG's character set and carries bytes"
owner: procobol-engineer
priority: high
size: L
estimate_h: 3.5
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0252-procobol-raw-bytes-runtime
branch: t0252-procobol-raw-bytes-runtime
depends: [T0251]
claims: [EXEC SQL runtime (cobaltite-description sql/oracle, interp sql), docs/input.md, docs/compatibility.md]
evidence: [Globalization 19 GUID-372A5104; ODPI-C dpiCommonCreateParams.encoding; JDBC 19 GUID-CFA6BCB6 (Java stays UCS2)]
commits: []
updated: 2026-12-23 05:20
started: 2026-12-23 05:20
---

## Brief

From the T0251 research (tasks/done or tasks/T0251-…, Result): with the byte API of T0251, connect always in the NLS_LANG character set; carry bytes in Bind and Cell; SQL text, error messages, column names and CLOBs in that set; Oracle does the conversion when client and database differ. Lift T0249's equal-charset refusal when SQL goes to the database (plsql = "database"); the interpreter/mock mode keeps the refusal or converts at the back end (decide, document). Java keeps the refusal: list affected programs as an expected Rust/Java difference in the cross-check with the page. Docs input.md and compatibility.md en/zh/ja.

## Time

## Log

- 2026-12-23 pm: created from the T0251 split.

## Result

## Notes for others
- 2026-12-23 pm: note from T0253: add the JA16SJIS test database lines to docs/input.md (near :1228 and :1786-1792, en/zh/ja); flip the tests/oracle-sjis/*.out files from refusal to FETCHED bytes (delete the "--- refused" part).
- 2026-12-23 pm: note from T0251 (tasks/T0251-…, Result): ODPI-C statement cache — the same SQL text prepared first without lob_locator and then with it reuses the cached statement (CLOB defined as LONG) and fails ORA-03106; the runtime prepares texts both ways, check and handle it (vendor/oracle README.cobaltite.md). Tests of vendor/oracle run via `cp Cargo.lock vendor/oracle/ && cargo test --manifest-path vendor/oracle/Cargo.toml ...` (not -p oracle).
