---
id: T1047
title: Micro Focus user functions, part b: recursion, LOCAL-STORAGE, Java
short: MF 自定义函数：递归与 Java
state: running
priority: high
size: S
estimate_h: 15
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1047
branch: t1047
depends: [T0966]
claims: [function calls in crates/cobaltite-interp, crates/cobaltite-llvm, crates/cobaltite-java]
progress: 15
actual_min: 10
updated: 2026-12-31 13:01
---

## Brief

Outline in tasks/T0966-*.md and design/mf-user-functions.md (branch t0997-mf-research). Rows, code in run, compiled and Java, graph, guide.

## Log
- 2026-12-31 12:49 task-investigator: started study (loop 0).
- 2026-12-31 12:55 task-investigator: trials /tmp/t1047 with main binary (12-30 12:41): self-naming function refused "refers to itself"; function with LOCAL-STORAGE refused; plain function runs 00042 in run, Java refuses "user function MYADD in Java"; recursive program with LOCAL-STORAGE runs the same in run and Java; ALTER is not reset per activation in recursive programs (run and Java); LOCAL-STORAGE without VALUE prints blanks (run and Java).
- 2026-12-31 12:58 task-investigator: slices 2 and 3 are NOT built (T1142/T1143 built 1b/1c/1d only): rows 151, 152, 159, 164, 173, 176, 179, 180 need T1200/T1201/T1144; rows 220-222 are prototypes (T1048); recursion bullets and rows 150-180/220-222 exist only in b0567461e on t0997-mf-research.
- 2026-12-31 13:00 task-investigator: studies/T1047.md written (81 lines, 8 sections); estimate 5 h too low, revised 13-16 h in three slices S1-S3 plus roots; origin/main moved to 7422a14af (batch 305) while worktree stays 1b73754d4.

## Time
- 2026-12-31 12:49 → 13:01 task-investigator (12 min)

## Result

Loop 0 study submitted: studies/T1047.md (81 lines).
- Question: recursion and per-activation state of MF user functions (LOCAL-STORAGE, parameters, result, PERFORM/ALTER) in run, compiled and Java; not prototypes/other sources (T1048), conditions/receivers (T1144), slice 2/3 forms (T1200/T1201).
- Pages: 12.0 laz1742952179288 "always recursive", lyz1742953030681, vuj1742953030512, wcf1742953030910, oph1742953037165; ED 7.0 HRLHLHPDF306, HRLHLHPDF907, HRLHLHPDF40F, HRLHLHCPRO01U955, HRLHLHCPRO01U052; VC 11.0 ja HRLHLHPDFC06; VC 2.3 U2 ja HRLHLHCLANU045F004, HRCDRHCDIR9I. Contradiction with older lrpdfx/lrpdf3 (programs). No page: depth (MUF-169), RECURSECHECK with functions (MUF-170, browser search still due).
- Today: binary trials in /tmp/t1047; code places in grammar, semantics, ir, interp, runtime, llvm/native, java, lint, graph, check with file:line; ALTER not reset per activation (run+Java measured) and LOCAL-STORAGE without VALUE blank (run+Java measured).
- Affected: refused-today run; MUF-157 and ALTER fixes change programs that run today; check --for java changes.
- Assumptions A1-A9 for feasibility-checker; size 13-16 h (estimate 5 h too low); cut S1 run ~3 h, S2 compiled ~2 h, S3 Java ~5-6 h, roots ALTER ~1.5 h, marks ~1.5 h, graph ~2 h, MUF-170 ~1 h; deferred rows listed.
- Decisions D1-D8: scope on slice-1 base; order with T1144 (T1144 first recommended); MUF-157 root; ALTER root; MUF-170 browser search; depth policy; MUF-173 graph; row split + worktree re-cut to origin/main 7422a14af.

## Notes for others

### Cases ready (manual-researcher, 2026-12-29)

Rows, design and evidence are in commit b0567461e of branch t0997-mf-research (not pushed): `design/cases/mf-user-functions.tsv`, `design/mf-user-functions.md`, `docs/evidence/micro-focus.md#mf-user-functions`. No code; `design_cases` of cobaltite-rules has not run (needs the pool).

- New rows: MUF-150 to 173 (recursion), 174 to 180 (Java), 220 to 222 (Java and graph). "Known limits" of the design page lists the old rows which change with this part: MUF-084, 085, 089, 091, 103, 104, 147, 148.
- Settled: a function is always recursive, with or without LOCAL-STORAGE (lyz1742953030681, laz1742952179288 of Visual COBOL 12.0). LOCAL-STORAGE is needed only for a program called while it is active. No page found gives a depth of recursion.
- To register as points: MUF-157 (LOCAL-STORAGE item without VALUE: "undefined"), MUF-170 (RECURSECHECK with a function without LOCAL-STORAGE).
- Defects of programs, seen with a built binary of another worktree (koopa-rs-t0870-audit-hostvars), not of main:
  - a program with LOCAL-STORAGE which calls itself without end takes all storage and is aborted ("memory allocation of 1879048192 bytes failed", core dump) instead of ending with a message;
  - a LOCAL-STORAGE item without VALUE (PIC X and PIC 9) shows blanks without a word. It is the same point as MUF-157.
- 2026-12-31 13:00 pm: study PM decisions: S1-S3 (run, compiled, Java) on the slice-1 base, rows needing unbuilt slices deferred; T1144 first then T1047; MUF-157 LOCAL-STORAGE marks fixed at source; ALTER per activation fixed inside T1047; MUF-170 browser search first; depth reuses T1120 (>=10000); MUF-173 graph deferred; rows 150-180 here, 181-222 T1048; worktree re-cut to 7422a14af; estimate 5 -> 15 h.
