---
id: T0941
title: Java starts or goes on where run refuses: parameters of the first program, RETURNING, number checks, EXITPROGRAM, BY VALUE, USE FOR DEBUGGING
short: Java 该拒绝而没拒绝
state: running
priority: high
size: M
estimate_h: 5
owner: runtime-engineer
depends: [T0887]
claims: [crates/cobaltite-java/src/missing.rs, crates/cobaltite-java/src/procedures.rs, crates/cobaltite-java/src/statements.rs, crates/cobaltite-java/src/calls.rs]
worktree: /home/demo/Workspaces/koopa-rs-t0941-java-refusals
branch: t0941-java-refusals
progress: 0
---

## Brief

Defects 1, 2, 3, 7, 13, 14 of the list "## Defects" in `tasks/T0887-*.md` (programs, dialect, both outputs; the number after # finds the program). All of them end with 0 or with other data and say nothing.

Done: each has a row in the case table of its area (form: design/README.md) with a program run in every way that supports it; the line of T0887's list of known differences is removed with each correction; docs in en, zh and ja where they say otherwise.

## Cases

Base 2871c11e6. "expected" is what run says; the source is the page of its rule. Ways: run, compiled, Java.

| # | situation | expected | source |
|---|---|---|---|
| 1 | first program with USING, MOVE/DISPLAY/ADD of the parameter | ends there: "P is used, but the program was called without it"; what is before it is shown | HRLHLHPDF601 |
| 2 | the same, parameter in IF, in the second part of AND/OR, in EVALUATE | ends only if that part is evaluated | same |
| 3 | the same, parameter never used, or only in a branch not taken | runs to the end | same |
| 4 | the same, second of two parameters | names the second | same |
| 5 | the same, used where Java has no check (STRING, READ INTO, CALL argument, contained program) | ends as run, or refused before the first statement | same |
| 6 | the same with a description which gives the parameters | runs with them | docs/translation/java.md |
| 7 | the program is called by another one in the source, or by own Java code | unchanged | same |
| 8 | one source with two programs, the first with USING | as 1 | same |
| 9 | IF with nothing to do in both branches, item without a valid number | ends: no valid number | HRLHLHPDF803 |
| 10 | the same with a subscript out of range, and with a condition which cannot fail | ends / no code | same |
| 11 | EXIT PROGRAM alone in IF, first program | as 9 | same |
| 12 | IBM: CALL RETURNING, the called program never sets its item | ends at GOBACK: no valid number | Enterprise COBOL 6.5 LR p. 332 |
| 13 | LINAGE items without a valid number | message of the item, not status 48 | HRLHLHPDFC04 |
| 14 | BY VALUE item not described as the parameter; BY VALUE for one BY REFERENCE and the reverse | ends at the CALL; what is before it is shown | HRLHLHPDF804 |
| 15 | the same in a CALL which is not executed, and with ON EXCEPTION | runs on / as run | same |
| 16 | USE FOR DEBUGGING which run refuses | same words, nothing executed | ISO 1989:1985 debug module |
| 17 | USE FOR DEBUGGING which run takes | left out, as run without --debugging | same |
| 18 | RETURNING of the first program; EXITPROGRAM | done (2649ae5f0, 247fa695b): check rows only | |

## Time

- 2026-12-29 09:57 → (open) runtime-engineer

## Log

## Result

## Notes for others
