---
id: T0115
title: "MQ step 2: [mq] mode \"mock\": MQI calls answered by the description"
owner: runtime-engineer
state: dropped
priority: medium
size: M
estimate_h: 3
actual_min: 0
progress: 0
started:
finished:
worktree:
branch:
depends: [T0114]
claims:
  - crates/cobaltite-description/src/mq*
  - crates/cobaltite-interp/tests/mq*
  - docs/{,zh/,ja/}input.md: MQ section
evidence: []
commits: []
updated: 2026-12-22 00:48
---

## Brief

User-approved follow-up of T0072 (tasks/T0072-…, Result): an [mq] section like [database], mode "mock": each MQI call answered by the description; MQENC_NATIVE refused where no manual gives it (MF on Linux/AIX). Tests naming pages. Done = tests naming page IDs where code changes; docs en/zh/ja; commit with trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`; never red. Report in the format of .claude/rules/handoffs.md.

## Time

## Log

- 2026-12-22 00:48 pm: created

## Result

## Notes for others

- 2026-12-22 06:20 pm: dropped: superseded by T0149-T0151 (MQ structures, client + interpreter mode, mock and two-way tests).
