---
id: T1051
title: OpenESQL with the answers of a description: cursors stay open after DISCONNECT, CONNECT RESET and COMMIT RELEASE, FETCH gives rows with SQLCODE 0
short: OpenESQL：断开连接后游标仍可取数
state: running
priority: high
size: S
estimate_h: 3
owner: procobol-engineer
worktree: ../koopa-rs-t1051-openesql-cursors
branch: t1051-openesql-cursors
depends: []
claims: [crates/cobaltite-description/src/sql.rs, crates/cobaltite-java/src/CobolSql.java]
progress: 0
batch: 294
---

## Brief

Defects 1 and 4 of the audit T0901 (tasks/T0901-*.md, design/cases/opentp1-openesql.tsv): also RESET CONNECTION, SYNCPOINT, AT DB1 COMMIT with DB1 current, a false -19516; other-sql gives 0 to EXECUTE after DISCONNECT ALL, to too few host variables, to PREPARE of SELECT INTO. Run, compiled and Java; Affected in the guide.

## Log

## Time

## Result

## Notes for others
