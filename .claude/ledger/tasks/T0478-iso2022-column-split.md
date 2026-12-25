---
id: T0478
title: "ISO-2022-JP: a character split across columns 72/73 gives the wrong message (character_starts_with ignores escape sequences)"
owner: runtime-engineer
priority: medium
size: S
estimate_h: 0.75
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: T0456
claims:
---

## Brief

From T0456 (tasks/T0456-cobsql-unsaved-text.md, Open): in ISO-2022-JP a 72/73 split is refused with "column 72: bytes X'34' are no character" instead of the "both columns 72 and 73" message, in saved file and editor alike. Cause: cobaltite_core::util::character_starts_with does not follow escape sequences. Fix and test at the place; docs en/zh/ja if the message is documented.

## Time

## Log

- 2026-12-25 10:13 pm: created from T0456's notes.

## Result

## Notes for others
- 2026-12-25 11:43 pm: priority -> medium (user rule: bugs in other dialects are medium).
