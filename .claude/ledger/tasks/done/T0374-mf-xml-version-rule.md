---
id: T0374
title: "MF XML/JSON behaviour that differs by version (GUID-EA039140): a rule, not a UB point (was UXJ026)"
owner: runtime-engineer
priority: high
size: S
actual_min: 83
progress: 100
state: merged
worktree: ../koopa-rs-t0374-suppress
branch: t0374-suppress
depends: T0364
claims: crates/cobaltite-rules MF rules files, markup lowering
batch: 300
estimate_h: 1
updated: 2026-12-30 12:14
---

## Brief

Split from T0364 (tasks/T0364-ub-xml-json.md Result): the Micro Focus behaviour behind the retired UXJ026 differs by product version (GUID-EA039140), so it belongs in the version rules, with tests per version.

## Time

- 2026-12-30 09:52 → 2026-12-30 09:56 runtime-engineer, corrections of the review, 4 min

- 2026-12-30 07:41 → 2026-12-30 09:00 runtime-engineer, 79 min

## Log

- 2026-12-30 09:56: corrections of the review: guide and test for a rule file without the rule, items in the graph rows, JNU-107; precheck ok.
- 2026-12-30 08:27: a machine went away in the first run; second run: 3 rows, two lists of rules and one table check red (T too short, dialect in capitals, counts); corrected.
- 2026-12-30 08:59: controls done, selfcheck/T0374-logs/controls.log.

- 2026-12-24 pm: split from T0364.

## Result

commits: c594d2891, 428a86811 (branch t0374-suppress)

The rule run.json-all-suppressed (null at 3.0, empty-object since VC-4.0) goes with the statement as all_suppressed_is_null into run, compiled programs and Java. Rows JNU-088 to 107. The refusal is gone. National receivers are refused before the statement, so they have no row.

## Notes for others
- 2026-12-30 04:24 pm: backlog check: 59 points, next batch: Cheap and valid Micro Focus code: the values are known, only the version rule is missing.
- 2026-12-30 runtime-engineer: rows JNU-097 to 106 are taken besides 088 to 096: row-ids.md.
