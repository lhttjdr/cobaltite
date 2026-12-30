---
id: T1223
title: "Points settled by the search: UCA082 (CASE, unquoted PROGRAM-ID as written), UCA052 (CBL_READ_FILE flags 128), UCA021 message"
short: "Micro Focus CASE：不加引号的程序名按原样保留；库例程读文件"
state: running
priority: high
size: S
estimate_h: 2.5
depends: [T1149]
claims: []
batch: 304
progress: 0
updated: 2026-12-30 13:50
---

## Brief

studies/points-web/calls-source.md. UCA082 before T1150: with CASE the default on UNIX from 2.2 Update 2, programs would else stop at this point. Look at thread 12030 (COBCH1613) against HRLHLHDPF602.
