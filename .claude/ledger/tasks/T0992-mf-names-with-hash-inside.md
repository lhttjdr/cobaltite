---
id: T0992
title: Micro Focus - data names with # inside or a digit after it
short: MF：名字中间有 # 的数据项
state: planned
priority: high
size: S
estimate_h: 2
owner: grammar-engineer
worktree:
branch:
depends: [T0974]
claims: [lexer, crates/cobaltite-grammars]
progress: 0
batch: 294
---

## Brief

a#c is only answered by the misleading message that the length of MSG is not known; #1st is not read as a name. Find whether Micro Focus allows them (rules for user-defined words, NATIONAL characters of IBM), then read them or refuse with a message which says so.

## Log
- 07:04 research done, commit 45f639019 in t0997-mf-research (worktree koopa-rs-t0997-mf-research). Not implemented.

## Time
- 2026-12-29 06:56 → 07:04 manual-researcher (research, worktree koopa-rs-t0997-mf-research)

## Result

Research (docs/evidence/micro-focus.md#mf-hash-in-names):
- # at the start of a data name: valid (MAiFIN4xY6iPJGWv~M5oZA; JSON/XML pages of T0974). Since: Visual COBOL (GUID-FA7E8BDD of 3.0 per the search engine); no older book has it.
- # inside (a#c): not valid (HRLHLHCLANU002, HRLHLHCLANU005): refuse with a message which says so. #1st: valid by two rules (1st is a name, # can stand before it); no page shows it.
- NATIONAL and NSYMBOL do not change names. IBM: @ # $ not in data names either.
- Tests: 01 #move, 01 #1st, a#c refused with its message.

## Notes for others

## Decisions (pm, 2026-12-29 07:05)
#1st is read as a name (two rules of the book); a#c is refused with a message of its own which names HRLHLHCLANU002.
