---
id: T1047
title: Micro Focus user functions, part b: recursion, LOCAL-STORAGE, Java
short: MF 自定义函数：递归与 Java
state: running
priority: high
size: S
estimate_h: 5
owner: task-investigator
worktree: /home/demo/Workspaces/koopa-rs-t1047
branch: t1047
depends: [T0966]
claims: [function calls in crates/cobaltite-interp, crates/cobaltite-llvm, crates/cobaltite-java]
progress: 0
---

## Brief

Outline in tasks/T0966-*.md and design/mf-user-functions.md (branch t0997-mf-research). Rows, code in run, compiled and Java, graph, guide.

## Log
- 2026-12-31 12:49 task-investigator: started study (loop 0).

## Time
- 2026-12-31 12:49 → (open) task-investigator

## Result

## Notes for others

### Cases ready (manual-researcher, 2026-12-29)

Rows, design and evidence are in commit b0567461e of branch t0997-mf-research (not pushed): `design/cases/mf-user-functions.tsv`, `design/mf-user-functions.md`, `docs/evidence/micro-focus.md#mf-user-functions`. No code; `design_cases` of cobaltite-rules has not run (needs the pool).

- New rows: MUF-150 to 173 (recursion), 174 to 180 (Java), 220 to 222 (Java and graph). "Known limits" of the design page lists the old rows which change with this part: MUF-084, 085, 089, 091, 103, 104, 147, 148.
- Settled: a function is always recursive, with or without LOCAL-STORAGE (lyz1742953030681, laz1742952179288 of Visual COBOL 12.0). LOCAL-STORAGE is needed only for a program called while it is active. No page found gives a depth of recursion.
- To register as points: MUF-157 (LOCAL-STORAGE item without VALUE: "undefined"), MUF-170 (RECURSECHECK with a function without LOCAL-STORAGE).
- Defects of programs, seen with a built binary of another worktree (koopa-rs-t0870-audit-hostvars), not of main:
  - a program with LOCAL-STORAGE which calls itself without end takes all storage and is aborted ("memory allocation of 1879048192 bytes failed", core dump) instead of ending with a message;
  - a LOCAL-STORAGE item without VALUE (PIC X and PIC 9) shows blanks without a word. It is the same point as MUF-157.
