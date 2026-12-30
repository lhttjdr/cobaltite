---
id: T1227
title: "run panics when a GC program calls an IBM one, or the reverse (RETURN-CODE length, interp lib.rs:1796)"
short: "GC 程序调用 IBM 程序时 run 崩溃"
state: running
priority: high
size: S
estimate_h: 1
depends: []
claims: []
batch: 304
progress: 0
updated: 2026-12-30 13:56
---

## Brief

Found by T0702. Table: each pair of dialects, run, compiled, Java; and Java's null error when a GC program opens a relative file that an MF program of the run has open.
