---
id: T0575
title: "USQ080: MODE=ANSI14/ISO14 without CLOSE_ON_COMMIT, whether COMMIT/ROLLBACK closes all explicit cursors (pages disagree) - refuse by default"
owner: procobol-engineer
priority: high
size: S
estimate_h: 2
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: T0559 T0574
claims: crates/cobaltite-description/src/sql.rs (Session::closes_cursors), Java CobolSql closesCursors, crates/cobaltite-rules sql.toml (USQ080), unspecified registry/inventory, docs/unspecified-behaviour.md, docs/using/input/sql.md
---

## Brief

T0574 found the pages in conflict (tasks/T0574-ansi14-close-on-commit.md Result; docs/evidence/sql.md#procobol-ansi14-close-on-commit-t0574): COMMIT 3.6 (LNPCB-GUID-F6D78EC6) and ROLLBACK 3.7 (LNPCB-GUID-C323E4D2) say all explicit cursors close under ANSI modes; Table 14-1 (LNPCB-GUID-B8F5D2F9) and 14.8.6 (LNPCB-GUID-839B1E64) give CLOSE_ON_COMMIT=NO for ANSI14. Register USQ080 (next free) under the T0356 policy: under ANSI14/ISO14 with CLOSE_ON_COMMIT not given, an OPEN/FETCH/CLOSE of a cursor after COMMIT or ROLLBACK (where the answer matters) is refused at the default level and accepted with a warning at `unguaranteed` (state which reading is used). Explicit CLOSE_ON_COMMIT=YES/NO settles it (14.8.6); ANSI and ANSI13 unchanged. Change the current certain-close treatment from T0552/T0559 and fix the Session::closes_cursors comment. Tests in run and Java at the refusal places, default and non-default level, names citing the four GUIDs; Oracle test with COBALTITE_ORACLE_KEEP=1 in the task slot; regenerate Unspecified.java (COBALTITE_WRITE_UNSPECIFIED=1); counts in unspecified-behaviour.md en/zh/ja and unspecified_sql.rs.

## Time

## Log

- 2026-12-25 pm: created from T0574 (not settled).

## Result

## Notes for others
- 2026-12-25 21:25 pm: note from T0574 review: in docs/evidence/sql.md (en/zh/ja) 6.7.47 MODE sits under "When MODE=ANSI"; ANSI14 is on the close-all side only because the parenthesis excludes ANSI13|ORACLE (4.4.4 and 7.5 name ANSI14). Add that clause when touching the section.
