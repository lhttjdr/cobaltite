---
id: T1379
title: OpenESQL: FETCH of a NULL without an indicator: run goes on, a compiled program stops with 'not supported in a compiled program'
short: OpenESQL：取到 NULL 且无指示变量时，编译程序中止
state: running
priority: high
size: S
estimate_h: 4
actual_min: 16
owner: internal-designer
worktree: koopa-rs-t1379
branch:
depends: []
claims: []
progress: 15   # study of four loops handed in
batch: -
---

## Brief

Found by T1314 (2026-12-31). First what the page says of a NULL without an indicator (SQLCODE, SQLSTATE 22002), then one answer in run, compiled and Java; the guide does not tell it.

## Log

- 2027-01-01 06:11 task-investigator: study written, studies/T1379.md. Tried in run, compiled and Java with answers of a description (logs in ~/.cobaltite/scratch-moved/t1379-study); ODBC and Oracle only read; no web search (the browser server does not start).
- 2027-01-01 06:11 Cause: description/src/sql.rs:7029-7032 calls m.not_known, which compiled programs always refuse, and not host_not_known; and can_arise (ir/src/unknown.rs:79) does not name the FETCH of OpenESQL. Estimate for slices A and B: 2.5 to 4 h. Open: the cost in speed (A5), decisions D1 to D3.

- 2027-01-01 06:14 pm: decisions on studies/T1379.md: D1 yes, the checks are on for programs with a FETCH without an indicator, if the release timing allows it (bound: a program without such a FETCH pays nothing; one with it at most 5 % while no NULL came); if not, a cheaper mark is looked for before the design. D2 yes: T1398. D3 yes: the text of Server Express for SQLERRMC; guide, evidence and message are corrected. The line of T1314 in sql_compiled.rs:39 goes with it.
- 2027-01-01 06:37 feasibility-checker: study checked and passed (studies/T1379.md, Checked; points): release build, compiled with a FETCH without indicator +0 to +3 % while no NULL comes (load 21 to 75, not quiet), IR unchanged without one; arm and can_arise both needed; SQLDA not tried.

## Time

- 2027-01-01 05:01 → 05:03 task-investigator (study), stopped by the usage limit
- 2027-01-01 05:57 → 2027-01-01 06:11 task-investigator (study), 16 min with the two before

## Result

## Notes for others
