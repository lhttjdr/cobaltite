---
id: T0923
title: Graph - what follows a PERFORM is lost if the performed paragraph ends with a PERFORM
short: 图：嵌套 PERFORM 后的路径丢失
state: running
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0923-perform-return
branch: t0923-perform-return
depends: [T0888, T0878]
claims: []
size: M
estimate_h: 3
progress: 0
---

## Brief
Defects by number in tasks/T0888-*.md ("## Defects": programs and causes). Defect 1, for the indexer the most important one: FLOWS_TO and REACHES are lost in most programs. Fixpoint of the exits in control.rs; the same for declaratives, PERFORM THRU, sections, nested loops, recursion of paragraphs, GO TO out of a performed range, SORT procedures, EXIT PARAGRAPH / SECTION / PERFORM. No false ways added: a return only to callers that were entered. Speed and size of the export on large programs before and after. The incremental keys and FORMAT: everything has to be exported again.
Lines of the corrected defect leave tests/flow/known.tsv and design/flow-trace.md.

## Cases

## Time

## Log

## Result
