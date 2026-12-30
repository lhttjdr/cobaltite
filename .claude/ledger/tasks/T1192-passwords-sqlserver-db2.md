---
id: T1192
title: "Passwords in statements of SQL Server and Db2 are hidden"
short: "SQL Server/Db2 语句里的密码会显示出来"
state: running
priority: high
size: S
estimate_h: 1.5
depends: []
claims: []
progress: 0
batch: 302
updated: 2026-12-30 13:04
---

## Brief

studies/found-2026-12-30.md section 2, No. 6, with G6 (section 4): find every output that shows the text of a statement (ir, java, analyze, run --json, messages, traces), not only the two.
