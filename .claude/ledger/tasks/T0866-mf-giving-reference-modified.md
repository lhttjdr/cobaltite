---
id: T0866
title: Micro Focus - GIVING of a reference-modified item (GOBACK, EXIT PROGRAM, STOP RUN) is refused; GIVING ZERO has a wrong message
state: running
worktree: ../koopa-rs-t0858-exit-giving-qualified
branch: t0858-exit-giving-qualified
priority: high
owner: grammar-engineer
size: S
estimate_h: 0.7
actual_min: 0
progress: 0
started: 2026-12-29 00:25
depends: [T0858]
claims: [lowering of GIVING of GOBACK, EXIT PROGRAM and STOP RUN in cobaltite-ir, its Java and native parts and tests]
---

## Brief

Found by T0858 (tasks/T0858-*.md, Notes for others). `GIVING E(1:4)` parses but run and Java say "not supported: E(1:4) after GIVING"; the page (HRLHLHPDF907, HRLHLHPDF911IMG) allows an identifier. Also: `EXIT PROGRAM GIVING ZERO` says "ZERO is not defined"; `GIVING ADDRESS X` without OF is accepted though the 11.0 picture underlines OF.

Case table first (skill task-work). Its rows include: GOBACK, EXIT PROGRAM, STOP RUN; item, qualified, subscripted, reference modified (constant and computed), figurative constants and literals; items larger than the system area (UCA022) and in the area of a file that is not open (HOSTFD, end_files); run, compiled, Java.

## Cases

## Time

- 2026-12-29 00:25 → (open) grammar-engineer

## Log

## Result

## Notes for others
