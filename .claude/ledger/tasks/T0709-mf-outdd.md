---
id: T0709
title: Micro Focus - OUTDD: DISPLAY, EXHIBIT and TRACE to the external file
short: DISPLAY 写外部文件
state: running
priority: high
owner: runtime-engineer
size: L
estimate_h: 3.0
actual_min: 0
progress: 60
depends: [T0708]
---

## Brief

Row f of the table in section 4 of tasks/T0692-mf-entcobol-four-directives.md (work, tests, page IDs; evidence in sections 1 to 3). 

## Cases

design/cases/mf-outdd.tsv (OUT01 to OUT21) in the branch t0708-indd-outdd, with the page or article and the test of each; design/mf-outdd.md has the decisions.

Points no page settles: the layout of a record of R (UDI030, refused by default, `unguaranteed`: 120 of 121), and a line which no DISPLAY ended when the run ends (UDI079, new).

## Time

- 2026-12-29 02:50 → 03:01 runtime-engineer: T0709
- 2026-12-29 04:34 → (open) runtime-engineer

## Log

- 2026-12-26 17:59 pm: created from the split of T0692.

- 2026-12-29 03:00 runtime-engineer: code (run, compiled, Java), tests, docs in three languages and design written, nothing built yet: no machine is named. The state of T0708 before it is kept apart, for a commit of its own.

- 2026-12-29 04:34 runtime-engineer: merged onto 38f3dc39d in the worktree, uncommitted; first build runs.

## Result
