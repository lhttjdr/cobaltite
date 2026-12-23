---
id: T0352
title: "Pro*COBOL: scalar PIC X binds follow PICX (default CHARF keeps trailing blanks), Rust and Java"
owner: procobol-engineer
priority: high
size: M
estimate_h: 3.5
actual_min: 66
progress: 55
state: running
commits: [55dbd8478]
worktree: ../koopa-rs-t0342-host-text-blanks
branch: t0342-host-text-blanks
depends: T0350 T0342
claims: [crates/cobaltite-description/src/sql.rs, crates/cobaltite-description/src/nls.rs, crates/cobaltite-java runtime CobolSql.java, apps/cobaltite-cli/tests/oracle*]
evidence: tasks/T0342-host-text-trailing-blanks.md (Notes for others 1-3); Pro*COBOL Programmer's Guide 10.2, pp. 4-23, 14-25
updated: 2026-12-23
---

## Brief

A scalar PIC X input bind is trimmed whatever PICX says (`host_value` -> `sent_chars(.., true)`), but the default PICX=CHARF keeps trailing blanks (Programmer's Guide 4-23, 14-25). Under the default, Oracle gets the blanks (CHAR semantics: affects comparisons with VARCHAR2 columns, stored values, and first-byte + X'20' -> U+FFFD at JA16SJIS). Make binds follow PICX exactly in Rust and Java (cross-check byte-equal), fix expectations that assumed trimming (e.g. tests/oracle sjiscut) only where the manual and a real-database run agree, and, if it falls out naturally, make the before-blanks refusal exact (note 2). Tests citing the pages; docs en/zh/ja. Second commit on the T0342 branch after T0342 is green.

## Time

- 2026-12-23 17:29 → 17:46 (17 min) procobol-engineer
- 2026-12-23 18:10 → 18:59 (49 min) procobol-engineer

## Log

- 2026-12-23 pm: created from T0342 Notes 1-2; same author and worktree.
- 2026-12-23 17:45 code: BindKind::Char(n) (plsql-base), Executing.keeps_blanks (PICX=CHARF), char_kind in to_database.rs, OracleType::Char(n) in oracle.rs; Java "Char" kind, setFixedCHAR / setObject(FIXED_CHAR); CONNECT user/password trimmed (3-2); SQLDA codes 1/8/96 trim only for 1. Touches paths beyond claims (plsql-base lib.rs, sql/to_database.rs, sql/oracle.rs, sql/database.rs, CobolDatabase.java, interp tests/sql/cases.rs, docs): all needed by the bind kind; no other running task claims them as far as board shows.
- 2026-12-23 17:50 work kept separable: T0352 as stash on T0342, applied in a temporary worktree koopa-rs-t0352-picx-charf (detached) for EC2 runs.
- 2026-12-23 17:58 EC2 run 1 (t0352 worktree): check 0 warnings; interp sql 148/150, java sql 167/169: host_tables_in_blocks (table elements got blanks) and blocks_of_pl_sql_by_the_interpreter (CHAR(5) bind raised ORA-06502 instead of the too-long refusal, which the guide says is cut, 26 6.1.3.2).
- 2026-12-23 18:03 fix: host tables unchanged (element flag in host_value / hostValue; char_kind excludes occurs) -> todo 44; in PL/SQL (blocks, is_plsql) CHARF goes as VARCHAR2 with its blanks (bound(plsql), Java bind(plsql), interpreter VARCHAR2 32764) -> todo 45. New tests/oracle picxcharf, picxvarchar2 (+ .interpreter) measuring stored LENGTH, CHAR/VARCHAR2 comparison, block LENGTH.
- 2026-12-23 18:04 EC2 run 2: check workspace + cli --features oracle 0 warnings; interp sql 150/150; java sql 169/169. Oracle runs queued behind T0344's flock.

- 2026-12-23 18:40 oracle run (t0352 tree): picxcharf/picxvarchar2 as predicted (also with the interpreter); samecharset-bytes stores E38182FF2020 (CHARF blanks, HEX widened to X(12)); jhostbytes stores E28992202020; Java ORA-17004 for setObject(FIXED_CHAR) with oracle.sql.CHAR -> bytes path back to setCHAR (todo 46).
- 2026-12-23 18:55 rerun: check 0 warnings; interp sql 150/150; java sql 169/169; oracle 10/10; oracle_sjis 6/6. Earlier on this code: description nls 15/15, manual_pages 3/3, plsql-base+plsql lib ok. Tree identical (write-tree) moved onto T0342 commit; committed 55dbd8478. Temp worktree and stashes removed.
- 2026-12-23 19:05 reviewer: reviewed 55dbd8478 (read-only). Expected-output changes (sjiscut, invalid-8220, samecharset-bytes, jhostbytes) follow PICX default CHARF (4-23, 14-25) and the real-DB runs: justified. Findings: (1) todo 46 is a silent Rust/Java divergence (Java setCHAR on the same-set bytes path compares nonpadded, Rust binds CHAR): refuse or fix now; merged with running T0350 (UTL_RAW.CAST_TO_VARCHAR2 at JA16SJIS, same CobolDatabase.bind, claimed by T0350) Java at JA16SJIS loses CHAR semantics too. (2) todo 44 (CHARF host-table elements trimmed) gives silent wrong values vs the guide: fix or refuse, not leave open. (3) todo 45 PL/SQL block bind type is a guess (VARCHAR2): measure soon; doubt. (4) SQLDA/descriptor code 96 now keeps blanks but sent_kind still binds VARCHAR2, unlike VAR CHARF -> CHAR; no test for the SQLDA 1/8/96 values in Rust or Java. (5) input.md:1387 and the test comment say for CHARF 'not known whether they go'; T0352 established they go (sjiscut row 3 EFBFBD). (6) CobolDatabase.java edited while T0350 (running) claims it. Doubt: CHAR(n) binds of PIC X over 2000 bytes untested.

## Result

Committed 55dbd8478 (second commit on t0342-host-text-blanks after 5f81edd08). Scalar PIC X binds follow PICX: CHARF (default) keeps trailing blanks and binds a CHAR of the item size (BindKind::Char; Java setFixedCHAR), VARCHAR2 trims; VAR CHARF/CHAR same; SQLDA 1 trims, 8/96 keep; CONNECT user/password trimmed. Tests: picx_charf_keeps_trailing_blanks_14_25, tests/oracle picxcharf + picxvarchar2 (with interpreter), updated sjiscut/invalid-8220/samecharset-bytes/jhostbytes per real-DB runs. Docs input.md, compatibility.md en/zh/ja; todo.md 42-46 (before-blanks refusal, shown text, host tables, blocks bind VARCHAR2, Java bytes path). Note 2 (exact before-blanks refusal) not done: todo 42.

## Notes for others
- 2026-12-23 19:00 pm: commits verified (trailer ok, tree clean); review dispatched (55dbd8478 on t0342-host-text-blanks).
- 2026-12-23 19:05 pm: review: changes requested (items 1-4 + doubts; see reviewer line). PM decision: items 1 (Java CHARF compare unpadded when charsets equal, todo 46) and 2 (host-table elements trimmed under CHARF, todo 44) are silent wrong results: fix or refuse before merge, not todo. Also 3 (SQLDA 96 sent as VARCHAR2; tests for 1/8/96), 4 (input.md:1387 text), doubt 45 measured on the real DB, >2000-byte CHAR(n) test. Blocked until T0350 (CobolDatabase, RAW path) merges: T0352 then rebases on main and keeps CHAR semantics on the RAW path too.
- 2026-12-23 19:34 pm: rework dispatched in ../koopa-rs-t0342-host-text-blanks: merge t0342-only (8eb4d5bd4) and t0350-java-sjis-paths (b6f239c98) into the branch first, then fix the review items. Code now; tests wait for the next box (no box up).
