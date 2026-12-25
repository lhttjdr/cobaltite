---
id: T0644
title: "Permanent JA16SJIS tests for ansinchar and indminus2-ansi (T0561 ran them by hand)"
owner: procobol-engineer
priority: medium
size: S
estimate_h: 0.3
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: T0561, T0623
claims: apps/cobaltite-cli/tests/oracle_sjis.rs, apps/cobaltite-cli/tests/oracle/ansinchar*
---

## Brief

Both programs matched at port 1532 with literals in Shift_JIS, run and Java, by hand. Add them to oracle_sjis.rs, compiled programs too if the harness has them. Do it with the next Oracle task (T0632).

## Time

## Notes for others
- 2026-12-26 04:40 pm: created from T0561.
