---
id: T1227
title: "run panics when a GC program calls an IBM one, or the reverse (RETURN-CODE length, interp lib.rs:1796)"
short: "GC 程序调用 IBM 程序时 run 崩溃"
state: review
priority: high
size: S
estimate_h: 2.5
depends: []
claims: []
batch: 304
progress: 0
updated: 2026-12-30 18:39
---

## Brief

Found by T0702. Table: each pair of dialects, run, compiled, Java; and Java's null error when a GC program opens a relative file that an MF program of the run has open.

## Time

- 2026-12-30 18:12 → 18:39 task-investigator (T1257, T1258, T1227, T1188 in one session)

## Log

- 2026-12-30 18:39: study: also compiled programs give a wrong number (1792 for 7) and write 4 bytes into 2 (IBM with DYNAM). lib.rs:1832, emit.rs:4703, calls.rs:2419. The null error of Java is cured by T0702 (batch 303). 2 h. Decisions D1 to D3. studies/T1227.md, selfcheck/T1227-points.md, T1227-matrix.tsv.
