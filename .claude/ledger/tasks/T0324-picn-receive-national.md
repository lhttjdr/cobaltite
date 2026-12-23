---
id: T0324
title: "PIC N receive side: INTO/FETCH/RETURNING in the national character set (no silent replacement character)"
owner: procobol-engineer
priority: high
size: M
estimate_h: 2.0
actual_min: 0
progress: 55
state: running
worktree: ../koopa-rs-t0324-picn-receive
branch: t0324-picn-receive
depends: [T0282, T0314, T0323]
claims: [crates/cobaltite-description sql (receive into PIC N), oracle back end, crates/cobaltite-java CobolSql.java fetch into PIC N, apps/cobaltite-cli tests/oracle.rs lists, tests/oracle samples, docs input.md compatibility.md en/zh/ja]
evidence: [CHARSET_PICN=NCHAR_CHARSET default: Pro*COBOL 19 14.8.5; 12.2 4.9.6.2, 4-34]
updated: 2026-12-23 13:27
---

## Brief

From T0282 Open (tasks/T0282-procobol-pic-n-nvarchar2.md, Result): PIC N host variables are now sent as NVARCHAR2 (AL16UTF16), but INTO / FETCH / SELECT INTO / RETURNING into PIC N still receive CHAR data in NLS_LANG's set, and a character of a VARCHAR2 column that NLS_LANG lacks is silently replaced. A silent wrong value is a defect: receive PIC N in the national character set (define the column as national / NCHAR fetch), so the item gets AL16UTF16 of the real character; where that is not possible, refuse. Same in interpreter, compiled and Java (getNString / the T0314 fetch path). Also add picn-table-block to REFUSED_ALSO_IN_JAVA in tests/oracle.rs. Branch from T0323's reviewed tip (T0314 + T0282 merged in). Done: Oracle tests on EC2 (run/compiled/Java byte for byte), page IDs, docs en/zh/ja, 0 warnings, committed.

## Time
- 2026-12-23 13:03 → (open) procobol-engineer

## Log

- 2026-12-23 pm: created from T0282 Open.
- 2026-12-23 13:03 procobol-engineer: started; reading T0282 Result and the receive path.
- 2026-12-23 13:25 procobol-engineer: code written (Rust + Java + samples + docs en/zh/ja). Design: Cursor::nationals (runtime + IR cursor_locators, like locators); Database::open gets nationals; oracle.rs defines PIC N columns as NVARCHAR2 (national_define), RETURNING National (NVARCHAR2 out); LONG/CLOB/LONG RAW into PIC N refused (national_refused); FETCH into PIC X of a national-defined column refused before fetch; cursor variable into PIC N refused where NLS_LANG lacks DB chars (national_lossless); Value::Chars into PIC N (descriptors) via national_received (same rule). Java: forRows defineColumnType(NVARCHAR, FORM_NCHAR), getNString, Open.nationals, Logged logs nationals only when some (old logs unchanged). Outside claims but needed for the signature: crates/cobaltite-ir/src/sql.rs (cursor_locators), crates/cobaltite-runtime/src/sql.rs (Cursor field), apps/cobaltite-cli/src/schema.rs (one open call). cargo check workspace --tests and description/cli with oracle feature: 0 warnings. progress 55% (code+docs done; tests and measurement left).
- 2026-12-23 13:27 procobol-engineer: EC2 test batch started (interp sql, java sql, ir, manual_pages, oracle-test.sh with JA16SJIS start): ~/t0324-test.log.

## Result

## Notes for others
- 2026-12-23 13:03 pm: dispatched from t0323-java-send-raw f7511024e (T0323 in review; contains T0282, T0293, T0314).
