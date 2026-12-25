---
id: T0581
title: "BMS Screen::shown and web same_name treat ISO-2022-JP rows as plain ASCII (kanji shown as letters)"
owner: runtime-engineer
priority: medium
size: S
estimate_h: 1.5
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0581-bms-shown-iso2022
branch: t0581-bms-shown-iso2022
depends: T0567
claims: crates/cobaltite-description/src/bms.rs (shown, same_name), tests, docs/execution/cics.md
---

## Brief

From T0567 (tasks/T0567-iso2022-outside-cobsql.md, Result/Open): `Screen::shown()` and the web `same_name` in bms.rs treat all-ASCII rows as plain text, so an ISO-2022-JP map sent by an ISO-2022-JP program shows its kanji bytes as ASCII letters (wrong output). Decode ISO-2022-JP rows, or refuse before showing; test at the place; Java equal or refused; docs en/zh/ja. Also consider a compiled (native) test case for T0567's refusals if cheap.

## Time

## Log

- 2026-12-25 pm: created from T0567's report.

## Result

## Notes for others
- 2026-12-25 22:57 pm: from T0567 review: no compiled (native) test drives a program to the ISO-2022-JP refusals (UFI015 etc.); add one here.
- 2026-12-25 23:41 pm: dispatched from origin/main 91307ac59.
