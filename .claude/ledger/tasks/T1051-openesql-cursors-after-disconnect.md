---
id: T1051
title: OpenESQL with the answers of a description: cursors stay open after DISCONNECT, CONNECT RESET and COMMIT RELEASE, FETCH gives rows with SQLCODE 0
short: OpenESQL：断开连接后游标仍可取数
state: blocked
priority: high
size: S
estimate_h: 3
owner: procobol-engineer
worktree: ../koopa-rs-t1051-openesql-cursors
branch: t1051-openesql-cursors
depends: []
claims: [crates/cobaltite-description/src/sql.rs, crates/cobaltite-java/src/CobolSql.java]
progress: 80
batch: 294
---

## Brief

Defects 1 and 4 of the audit T0901 (tasks/T0901-*.md, design/cases/opentp1-openesql.tsv): also RESET CONNECTION, SYNCPOINT, AT DB1 COMMIT with DB1 current, a false -19516; other-sql gives 0 to EXECUTE after DISCONNECT ALL, to too few host variables, to PREPARE of SELECT INTO. Run, compiled and Java; Affected in the guide.

## Cases

In the worktree, design/cases/opentp1-openesql.tsv: OES-001 to OES-012, OES-034, OES-035 (from the audit, now ok or refused), and new OES-044 to OES-048.

## Log

- 2026-12-29 08:56 Code (Rust, Java), tests, compiled case, tables, design page and guide written; nothing compiled or run (no machine). Patch: ~/.cobaltite/patches/batch294/t1051.patch on 6392beb6e.

## Time

- 2026-12-29 08:44-08:56

## Result

Not compiled, not run. Left: cargo check, `-p cobaltite-interp --test sql`, `-p cobaltite-java`, compile case `sql-connections-mf`, `-p cobaltite-rules`, precheck; then commit.

- New `crates/cobaltite-description/src/sql/connections.rs` (`Connections`, `connections_after`, `without_an_answer`); the same in CobolSql.java.
- The audit's -19313 and -19199 are the existing point USQ064 instead, as no page says when they come: refused by default, now with `other-sql` too.
- `closes_cursors` compares connections for ODBC as well (shared code); the ODBC tests need a run.
- On koopa-rs-join-sql-294 three places conflict: sql.rs (new Session field), sql/variables.rs (`Open {`), CobolSql.java (`Open` fields). All are added lines: keep both sides.
- Affected: docs/using/input/openesql.md, "Connections, cursors and other-sql" (en, zh, ja).
- Open: OES-048, a statement prepared before DISCONNECT is still executed after a new CONNECT (ODBC refuses it). Not looked at: the same cursor defect with CONNECT RESET and RELEASE of Db2, and DISCONNECT of HiRDB.

## Notes for others

- For a task: OES-048. With the answers of a description a statement prepared before DISCONNECT is still executed after a new CONNECT; through ODBC it is refused as not prepared. PREPARE jmt1742952515913 and DISCONNECT iij1742952484981 (ED 12.0) are to be searched for what holds.
- For a task: Db2 with the answers of a description. CONNECT RESET and RELEASE end a connection; whether the cursors of it stay open in the run was not looked at (`connections_after` is for OpenESQL only).
- For a task: HiRDB with the answers of a description. DISCONNECT, the same question, not looked at.
