---
id: T1370
title: Micro Focus: an EXTERNAL record gets its null bytes only from the first program which has it; run and Java differ
short: MF：EXTERNAL 记录只按首个程序的描述置空，运行与 Java 不同
state: todo
priority: medium
size: S
estimate_h: 3
owner: -
worktree:
branch:
depends: [T1276]
claims: []
progress: 0
batch: -
---

## Brief

Code review of T1276 (2026-12-31): interp lib.rs:898-911, native ExternalStart, Cobol.external. If the first program describes no object reference (or COMP-6) in a redefinition and a later one does, IF O = NULL stops run and compiled with 'O does not refer to an object'; Java goes on. Page HRLHLHPDF40R.

## Log

## Time

## Result

## Notes for others
