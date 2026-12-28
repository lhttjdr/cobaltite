---
id: T0709
title: Micro Focus - OUTDD: DISPLAY, EXHIBIT and TRACE to the external file
short: DISPLAY 写外部文件
state: review
priority: high
owner: runtime-engineer
size: L
estimate_h: 3.0
actual_min: 30
progress: 100
depends: [T0708]
---

## Brief

Row f of the table in section 4 of tasks/T0692-mf-entcobol-four-directives.md (work, tests, page IDs; evidence in sections 1 to 3). 

## Cases

design/cases/mf-outdd.tsv (OUT01 to OUT21) in the branch t0708-indd-outdd, with the page or article and the test of each; design/mf-outdd.md has the decisions.

Points no page settles: the layout of a record of R (UDI030, refused by default, `unguaranteed`: 120 of 121), and a line which no DISPLAY ended when the run ends (UDI079, new).

## Time

- 2026-12-29 02:50 → 03:01 runtime-engineer: T0709
- 2026-12-29 04:34 → 04:53 runtime-engineer

## Log

- 2026-12-26 17:59 pm: created from the split of T0692.

- 2026-12-29 03:00 runtime-engineer: code (run, compiled, Java), tests, docs in three languages and design written, nothing built yet: no machine is named. The state of T0708 before it is kept apart, for a commit of its own.

- 2026-12-29 04:34 runtime-engineer: merged onto 38f3dc39d in the worktree, uncommitted; first build runs.

- 2026-12-29 04:53 runtime-engineer: committed; precheck against 38f3dc39d on i-0cd464944c086fd77: all steps ok but one Java test, see Result.

## Result

Commit **8ee1327a4** in t0708-indd-outdd, on 38f3dc39d (T0708).

- `DISPLAY` without `UPON`, upon `SYSOUT` or its mnemonic writes the external file of OUTDD: extended, shared by the run unit, long text goes on in the next line, `WITH NO ADVANCING` too. Run, compiled and Java.
- Refused: records of `R` (UDI030, unguaranteed `text-first`), and at the end of the run a line which no DISPLAY ended (new UDI079, unguaranteed `written`). So a plain DISPLAY of the dialects from 2.2 Update 2 on stays refused by default, as they set `R`.
- Lines (`L`) need `platform` in the rules, as WRITE does. `EXHIBIT`, and `READY TRACE` with `TRACE`, stay refused as without OUTDD.
- Cases OUT-01 to OUT-22, page design/mf-outdd.md; guide, option-effects.md and compatibility table in three languages; 447 points, inventory 707 rows.
- GUID-1A961A27 (JVM COBOL) is in manual_pages_exempt.tsv as `source:`: only the old text of UDI030 named it.

Precheck of 8ee1327a4 against 38f3dc39d: commit, text, check, clippy, rules ok; **tests FAILED: 1** of 148 java, `accept_with_indd_hrcdrhcdir3o`, which found the empty mark `one.cobaltite-reads` left by run. That fits the cause of T0875 (82d520c9d, not in this branch). The java micro_focus suite passed 3 of 3 runs after it (142 each) on the same commit. Not proved with 82d520c9d merged. The rest: rules checks 40, cli 31, interp 34, ir 4, llvm 2, runtime 210, 0 failed. cli `compile` 37 passed on the tree before the last edits of a guide test, the exempt list and a design page.
