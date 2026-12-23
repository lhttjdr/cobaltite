---
id: T0332
title: "Pro*COBOL: cursor variables (SQL-CURSOR) fetched into PIC N where NLS_LANG lacks database characters"
owner: procobol-engineer
priority: high
size: S
estimate_h: 1.0
actual_min: 0
progress: 70
state: running
worktree: ../koopa-rs-t0332-picn-cursor-vars
branch: t0332-picn-cursor-vars
depends: [T0324]
claims: [crates/cobaltite-description (cursor variable fetch), crates/cobaltite-java SQL runtime (cursor variables), apps/cobaltite-cli/tests/oracle* (new programs)]
evidence: T0324 Result (open from round 1: cursor variables into PIC N still refused); input.md PIC N receive section
updated: 2026-12-23 14:48
started: 2026-12-23 14:22
---

## Brief

T0324 made PIC N receive in the national character set for ordinary cursors, RETURNING and descriptors; cursor variables into PIC N are still refused when NLS_LANG lacks characters of the database. Make them receive the same way in Rust and Java, or keep the refusal with the page if the manual does not settle it. Tests on both Oracle containers; docs en/zh/ja.

## Time
- 2026-12-23 14:22 → (open) procobol-engineer

## Log

- 2026-12-23 pm: created from T0324 Open.
- 2026-12-23 14:22 procobol-engineer: started; reading T0324 Result and the cursor-variable refusal code.
- 2026-12-23 14:34 procobol-engineer: design: vendor oracle ResultSet::define (Stmt::define_again) redefines a ref cursor before any row; Database::nationals at the first FETCH of a cursor variable (Open.nationals per opening); later FETCH: PIC X of a defined-national column refused, PIC N of a non-national column keeps national_lossless refusal. Java: Database.nationals, CobolSql mirror. check workspace + cli/description oracle: 0 warnings.
- 2026-12-23 14:47 procobol-engineer: run 1: cli oracle 9/10 (Rust run/compiled/answers all pass incl. DATE RR-MM-DD), oracle_sjis 3/3; Java picn-curvar: DATE via defineColumnType on the ref cursor statement -> ORA-17028 'Cannot do new defines until the current ResultSet is closed' (ojdbc11 23.26.4). Java CHAR data via getNString is the server's Unicode conversion, no define needed. DATE/RAW/BINARY of a cursor variable into PIC N refused in Java (picn-curvar-date in REFUSED_IN_JAVA). progress 70% (code+tests written, docs en/zh/ja done, rerun pending).
- 2026-12-23 14:48 procobol-engineer: run 2 started (cli oracle+sjis, java sql).

## Result

## Notes for others
- 2026-12-23 14:22 pm: dispatched from t0324-picn-receive 2ed782ac5; runs beside T0328 (T0328 is tests-only; docs conflicts expected trivial).
