---
id: T1295
title: Java: a longer parameter of a called program (Area beyond its storage, beyond_parameter words)
short: Java：被调程序参数比实参长（Area 越界措辞）
state: todo
priority: high
size: S
estimate_h: 3.5
owner: -
worktree:
branch:
depends: [T1232]
claims: []
progress: 0
---

## Brief

Slice D split off T1232 by feasibility return 2026-12-31: Java Area allowed past its storage (shareWith size<=other.size, shareFrom part refusal, characters storage words), use-time beyond_parameter words ('X goes up to byte N, but the program was called with something of M bytes') in get/put/text/part/carry; lifting shared_storage calls.rs:2663, give :3139, fits :1438 is not enough; affects MF UKC-126 longer-mf, parts, call-by-item T1149 cases; rows UKC 135-180 allocated to T1232 - take new range from PM.

## Log

## Time

## Result

## Notes for others
- 2026-12-31 16:18 pm: from T1232 (UKC-144): Java passes `R(1:N)` shorter than the parameter as a copy padded with spaces: other bytes than run (`GH ` against `GHI`), without a word, in every run without such a file. Belongs here.
- 2026-12-31 pm: from T1232: UKC-156 too (a part of a parameter's item which runs past the item, A1(2:N): spaces in Java).
- 2026-12-31 16:52 pm: from T1232 P19: `CALL 'SUB' USING R(1:N) R`, SUB changes B and then shows A: run GHZ, Java stops with '(1:3) is not within 2 characters'.
