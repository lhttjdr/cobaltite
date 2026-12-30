---
id: T1155
title: Registered points that reach most programs: UAR012 (SQRT, MEAN), UXJ001, USQ081
short: 影响面大的未定点
state: review
priority: high
size: S
estimate_h: 4
actual_min: 14
owner: task-investigator
worktree: /home/demo/Workspaces/koopa-rs-t1155
branch: t1155
depends: []
claims: []
progress: 100
batch: 303
updated: 2026-12-31 06:10
---

## Brief

From studies/T0964.md, decision 5: a study of each, whether a page or a vendor example settles or narrows it.

## Log
- 2026-12-30 13:14 manual-researcher: study of the points in studies/points-2026-12-30.md (results, pages, decisions D1 to D5). No code.
- 2026-12-31 06:05 task-investigator: loop 0 study begins; read T0964, points-2026-12-30, registry (arithmetic.toml UAR012, markup.toml UXJ001, sql.toml USQ081), pages in reference/ and the code places; trials with the 12-30 binary in /tmp/T1155. progress 10% (study started).
- 2026-12-31 06:10 task-investigator: studies/T1155.md written (80 lines, 8 sections); pages verified in reference/ (UAR012 representation 0POvd.../HRLHLHCLANU038; UXJ001 acp/gla/mki; USQ081 vid/dbhost/BKDBDBHOSTS009); run, Java and compiled trials in /tmp/T1155; cut into three S/M slices 2-2.5, 1.5-2, 1.5-2 h (estimate 4 h too low); 8 decisions D1-D8; gate submitted. progress 100% (study written).


## Time
- 2026-12-31 05:56 → 06:10 task-investigator (14 min)

## Result
- studies/T1155.md: UAR012 (representation 39 digits PIC SV9(39)ES9(4), COMP-2 only for trigonometric or COMP-2 argument; MEAN/MEDIAN/MIDRANGE settled; `unguaranteed` 39 instead of 40; approximation accuracy and 39th-digit cut/round stay; trig COMP-2 -> UAR001), UXJ001 (five predefined entities give one event; `&#` refused with mki1742952461633 Table 2; Java waits for T0750), USQ081 (indicator = size of data in database; only with `odbc` feature and a database; >32767 stays). Three slices, 2-2.5 + 1.5-2 + 1.5-2 h; decisions D1-D8.

## Notes for others
- 2026-12-30 pm: section 1 (MEAN, MEDIAN, MIDRANGE, UXJ001) and 2 (UAR012 trigonometric) of studies/points-2026-12-30.md; D2: the refusal stays, unguaranteed with 39 digits.
