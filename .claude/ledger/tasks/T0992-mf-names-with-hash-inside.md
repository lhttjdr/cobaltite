---
id: T0992
title: Micro Focus - data names with # inside or a digit after it
short: MF：名字中间有 # 的数据项
state: review
priority: high
size: S
estimate_h: 2
owner: runtime-engineer
worktree: ../koopa-rs-join-t1002
branch:
depends: [T0974]
claims: [lexer, crates/cobaltite-grammars]
progress: 70
batch: 295
---

## Brief

a#c is only answered by the misleading message that the length of MSG is not known; #1st is not read as a name. Find whether Micro Focus allows them (rules for user-defined words, NATIONAL characters of IBM), then read them or refuse with a message which says so.

## Cases
design/cases/json-xml-names.tsv JXN-017 (a#c, a-1#c, 1#c, #a#c, a#1c; #move and #1st run; 'a#c' as text). JXN-014 to 016 (#1st, #12) came with T0974.

## Log
- 11:40 In the joined tree /home/demo/Workspaces/koopa-rs-join-t1002; the common run is in T1002's Result.
- 11:32 Written, not compiled, not committed: ~/.cobaltite/patches/batch295/t0992-uncommitted.patch on batch294 (569d9b11d).
- 07:04 research done, commit 45f639019 in t0997-mf-research (worktree koopa-rs-t0997-mf-research). Not implemented.

## Time
- 2026-12-29 06:56 → 07:04 manual-researcher (research, worktree koopa-rs-t0997-mf-research)
- 2026-12-29 11:31 → 11:32 runtime-engineer (code only)

## Result
#1st and #move already run in batch294 (T0974). Here: a # after the start is refused with one message of its own (check.names.number-sign), and what followed from reading a#c as two names is no longer told.

To run: cargo check --locked --workspace --tests; cobaltite-semantics; cobaltite-interp markup; cobaltite-rules design_cases, docs_contents, manual_pages; cobaltite-cli lint, check, graph. No grammar change, so no golden.

Affected: none ran before; the message is another one (docs/using/json-names.md, en, zh, ja).

Limit: `a#` followed by a space in a statement is still the general parse error at the #.

Research (docs/evidence/micro-focus.md#mf-hash-in-names):
- # at the start of a data name: valid (MAiFIN4xY6iPJGWv~M5oZA; JSON/XML pages of T0974). Since: Visual COBOL (GUID-FA7E8BDD of 3.0 per the search engine); no older book has it.
- # inside (a#c): not valid (HRLHLHCLANU002, HRLHLHCLANU005): refuse with a message which says so. #1st: valid by two rules (1st is a name, # can stand before it); no page shows it.
- NATIONAL and NSYMBOL do not change names. IBM: @ # $ not in data names either.
- Tests: 01 #move, 01 #1st, a#c refused with its message.

## Notes for others

## Decisions (pm, 2026-12-29 07:05)
#1st is read as a name (two rules of the book); a#c is refused with a message of its own which names HRLHLHCLANU002.
