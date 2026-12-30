---
id: T1196
title: "check and lint: false findings on valid programs (DEPENDING ON N OF G first)"
short: "check/lint：合法程序被误报"
state: review
priority: high
size: S
estimate_h: 2.5
depends: []
claims:
  - crates/cobaltite-semantics/src
  - crates/cobaltite-lint/src/rules/file.rs
  - design/format-lint.md
  - docs/using/lint.md (en, zh, ja)
progress: 95
batch: 302
updated: 2026-12-30 13:35
actual_min: 30
worktree: /home/demo/Workspaces/koopa-rs-t1196-false-findings
branch: t1196-false-findings
commits: [f0cec7f43, ee3870412, 9fb2b9aca, 58a2bbfa5, c89387a6b]
---

## Brief

studies/found-2026-12-30.md section 2, No. 10: count_items.rs:52 judges DEPENDING ON N OF G by G; FML-036, 037, 053, 054; OLC-082.

## Time
- 2026-12-30 13:05 → 2026-12-30 13:35 one author (30 min)

## Log
- 2026-12-30 13:14: three roots, measured with target/debug/cobaltite of 12:41. (1) The name of an operand is looked for as "the first reference in the node", which is that of a qualifier: DEPENDING ON N OF G (count_items.rs), MOVE RETURN-CODE TO N OF G (address_size.rs: the valid program is REFUSED by run), counts.rs (graph: a false read of G), SET G::C in a user function (refused), SEARCH G::T, FILE STATUS G::ST (lint FIL001 missed). (2) FLW001 is told before the sections used as functions are in the flow (registers.rs put them in for the graph only). (3) DAT008 does not know the places of JSON, XML and COUNT of RM. OLC-082 has another root: the parser option `executing`; check, lint and graph read debugging lines as comments in every dialect. Left.
- 2026-12-30 13:35: handed over; precheck of 9fb2b9aca ok, 58a2bbfa5 adds tests and a row only.

- hand-over: gate.py took it as design ("small:"); it takes the code only after the design passed. Commits c89387a6b is the tip.

## Result
- Commits f0cec7f43 (names), ee3870412 (FLW001), 9fb2b9aca (DAT008), 58a2bbfa5 and c89387a6b (tests). Rows TLK-043 to 047, MDR-584, MUF-322, DFL-955, 956, FML-036, 037, 053, 054 (now ok), 124 to 129.
- Table of forms x reader x dialect, before and after: selfcheck/T1196-logs/matrix-main.log, matrix.log.
- Left: OLC-082, another root. The parser takes debugging lines as text only with its option `executing`; check, lint and analyze do not set it. A valid program WITH DEBUGGING MODE gets "problem: X is not defined" (status 1) in MF, IBM and GC, and the graph lacks the lines. Open there: programs which follow in the file without the clause, golden files, cache of analyze.
