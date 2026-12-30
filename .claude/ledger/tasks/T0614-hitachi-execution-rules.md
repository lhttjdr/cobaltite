---
id: T0614
title: "HITACHI execution rules (cobaltite run refuses HITACHI programs as a whole, HITACHI-run.toml)"
short: 日立执行规则
owner: runtime-engineer
priority: high
size: M
estimate_h: 4
actual_min: 6
progress: 0
batch: 302
state: running
worktree: /home/demo/Workspaces/koopa-rs-t0614-hitachi
branch: detached, from b294-fix-rest 183f1c474
depends: T0589 T0607 T0608 T0609 T0610 T0611
claims: OpenTP1 runtime (HITACHI-run.toml, interp dialect rules)
---

## Brief

Piece of the OpenTP1 split: tasks/T0589-opentp1-impl.md (Notes for others, sizes and pages) and tasks/done/T0066-*.md (Result). Builds on T0589 piece 1. Tests name the PCBL pages; docs en/zh/ja (docs/using/input/README.md#opentp1, compatibility row "Hitachi OpenTP1").

## Time

- 2026-12-30 12:48 → 13:01 task-investigator (study of T0614 and T1141 together, 13 min)

- 2026-12-29 11:58 → 12:04 procobol-engineer (reading the manuals only)

## Log

- 2026-12-30 13:01 task-investigator: study written: studies/T0614.md, selfcheck/T0614-points.md. 85 of 86 run rules without a value, 40 stop every program; 46 values proved enough with a rule file. 12 slices, about 21 h. Five decisions for the PM.

- 2026-12-29 12:04 procobol-engineer: stopped, by order: no new task before the written work is on main. No table and no file changed. What was read, with pages, is in /home/demo/.cobaltite/scratch-moved/t0614/notes.txt.
- 2026-12-26 pm: created from T0589's split.

## Result

## Notes for others
- 2026-12-26 pm: blocked: needs the user to decide whether HITACHI execution rules are high now (OpenTP1 is only usable for real with them). Split before dispatch.
- 2026-12-26 01:29 pm: user: "OpenTP1优先一些" — the OpenTP1 pieces T0607-T0611 go first; HITACHI execution rules after them (stays high, unblocked from the user question).
- 2026-12-30 04:24 pm: takes over T0459 (tasks/done/T0459-hitachi-by-value-receiving.md): Cannot be reached before the rules of T0614.

## Cut and decisions (PM, 2026-12-30)

This task: slices 1 and 2 of studies/T0614.md; the rest is T1181. Section 8: 1 (a), 2 (a), 4 (a), 5 (a) of the study. 3: a registered point, refused by default as `design.md` says; `unguaranteed` takes `7n`. The refusal comes only where the sign byte is seen (record of a file, redefinition, group move), not for each signed item.
