---
id: T1048
title: Micro Focus user functions, part c: prototypes, functions in other sources, AS in REPOSITORY, OPTIONAL and OMITTED
short: MF 自定义函数：原型与 REPOSITORY
state: todo
priority: high
size: S
estimate_h: 5
owner: runtime-engineer
worktree:
branch:
depends: [T1047]
claims: [function calls in crates/cobaltite-semantics, crates/cobaltite-interp, crates/cobaltite-java]
progress: 0
kind: code
phases: [study, design, code, unit]
---

## Brief

Outline in tasks/T0966-*.md and design/mf-user-functions.md (branch t0997-mf-research). Rows, code in run, compiled and Java, graph, guide.

## Log

## Time

## Result

## Notes for others

### Cases ready (manual-researcher, 2026-12-29)

Rows, design and evidence are in commit b0567461e of branch t0997-mf-research (not pushed): `design/cases/mf-user-functions.tsv`, `design/mf-user-functions.md`, `docs/evidence/micro-focus.md#mf-user-functions`. No code; `design_cases` of cobaltite-rules has not run (needs the pool).

- New rows: MUF-181 to 192 (prototypes), 193 to 207 (names and REPOSITORY), 208 to 219 (OPTIONAL and OMITTED). Old rows which change with this part: MUF-008, 059, 086.
- Settled:
  - two functions which name each other need a prototype in front ("specified previously", HRLHLHPDF206);
  - an outside name given as a literal keeps its case, else it is folded to upper case; FOLD-CALL-NAME is not for functions (axk1742953018357; HRLHLHCLAN01 of Visual COBOL 2.3 U2 ja);
  - OMITTED needs OPTIONAL and is only for BY REFERENCE; another use of an omitted parameter is error 203;
  - Net Express 3.1 has OMITTED as an argument, but not the condition (level 12).
- To register as points: MUF-185 (the definition in another source differs from the prototype), MUF-199 (AS in REPOSITORY differs from the prototype).
