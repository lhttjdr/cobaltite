---
id: T0481
title: "LOB COPY with amount 0: DBMS_LOB.COPY likely ORA-21560; mock copies nothing"
owner: procobol-engineer
priority: medium
size: S
estimate_h: 0.75
actual_min: 0
progress: 80
state: running
worktree: ../koopa-rs-t0481-lob-copy-zero
branch: t0481-lob-copy-zero
depends: T0471
claims: LOB mock (Rust/Java), apps/cobaltite-cli/tests/oracle.rs LOB cases
---

## Brief

From T0471 (tasks/T0471-lob-mock-differences.md, Open): EXEC SQL LOB COPY with amount 0 probably raises ORA-21560 in DBMS_LOB.COPY (check the DBMS_LOB 19 page, reference/oracle/plsql-packages-19/DBMS_LOB.html), but the mock copies nothing. Read the page, measure on Oracle Free (task slot), make the mock (Rust and Java) match or refuse; tests naming the page; docs en/zh/ja.

Also measure (from the T0471 review, tasks/T0471-lob-mock-differences.md): LOAD amount 0 of a file not in bfiles (mock now -21560, was "not in bfiles"); READ ONLY error (changed(), 13-15) vs 21560 order on the zero path; reset of the FILE CLOSE ALL session state by COMMIT/ROLLBACK RELEASE alone (untested).

## Time
- 2026-12-25 12:27 → (open) procobol-engineer

## Log

- 2026-12-25 pm: created from T0471 report.
- 2026-12-25 12:28 procobol-engineer: started; read DBMS_LOB 19 COPY (GUID-092C14BA: INVALID_ARGVAL for amount < 1) and the LOB mock.
- 2026-12-25 12:38 procobol-engineer: measured on Oracle Free 23.26.4 (task container, sqlplus PL/SQL probe): DBMS_LOB.COPY amount 0 -> ORA-21560 pos 3, nothing copied, also into a row not locked (else ORA-22920) and a LOB opened READ ONLY (else ORA-22294); LOADFROMFILE amount 0 -> ORA-21560 also of a nonexistent file (amount 2: ORA-22289), into a READ ONLY LOB, unlocked row; COPY dest_offset 0 + amount 0 -> position 4. Code: mock COPY 0 -> 21560; zero path skips lock/READ ONLY checks (changed_by_none, USQ004 kept); DB path sends amount 0 for COPY too and no longer asks the length first (nonexistent file); FILE CLOSE ALL after RELEASE before CONNECT refused (mock gave -22289, database ORA-01012). Tests written (cases.rs lob_amount_zero, oracle.rs loberrors). progress 60 (code+tests written, not compiled; docs left).
- 2026-12-25 12:43 procobol-engineer: check --workspace --tests 0 warnings; interp sql lob 2/2, java sql lob 3/3. Docs en/zh/ja: using/input/sql.md, databases.md, compatibility README, evidence/sql.md (T0481 table). progress 80; running full interp/java sql + manual_pages, then oracle-test.
- 2026-12-25 12:45 procobol-engineer: interp sql 158/158, java sql 186/186, description lib 41/41, manual_pages 3/3. Committed 747863598. oracle-test (task slot, KEEP=1) running.

## Result

## Notes for others
- 2026-12-25 12:27 pm: dispatched (deps merged in batch 256, main f0f88393e).
