---
id: T1281
title: "Undefined data with published results: size error without the phrase, a digit which is none, spaces in PIC 9"
short: "Micro Focus：无效数字、溢出的已公布结果"
state: todo
priority: medium
size: M
estimate_h: 4
depends: []
claims: []
progress: 0
updated: 2026-12-30 20:21
kind: code
phases: [study, design, code, unit]
---

## Brief

studies/points-web/arithmetic-data-run.md:89 to 91: RC 7591/KB 3692 (':' in Server Express), RC 5303 (0050{ gives 0.0511, SIGN EBCDIC 0.0500), RC 17993/KB 33605 (spaces equal 0 in gnt by default; HOSTNUMCOMPARE not). As values of points with their source (evidence.md, published results), refused stays the default. Also: two more texts of the system exception handler (RC 14313, 21709); PERFORM-TYPE of RC 4327 as a ready test (ours prints the same).
