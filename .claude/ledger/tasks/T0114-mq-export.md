---
id: T0114
title: "MQ step 1: recognize MQI CALLs (CALL 'MQxxx' with CMQV copybooks) in CFG/DFD export"
owner: runtime-engineer
state: running
priority: high
size: M
estimate_h: 2
actual_min: 0
progress: 0
started:
finished:
worktree: ../koopa-rs-t0114-mq-export
branch: t0114-mq-export
depends: []
claims: [crates/cobaltite-graph (MQI calls in CFG/DFD), docs/{,zh/,ja/}graph-export.md MQ section]
  - crates/cobaltite-graph/**
  - crates/cobaltite-semantics/src/** (MQI call recognition only)
  - docs/{,zh/,ja/}graph-export.md
evidence: []
commits: []
updated: 2026-12-22 01:25
---

## Brief

User-approved follow-up of T0072 (details and page IDs: tasks/T0072-mq-opentp1-mcs-implementations.md, Result). AI goal: the indexer's CFG/DFD JSON should show MQI calls (MQCONN, MQOPEN, MQPUT, MQGET, …) as such, with queue names/handles as data flow where the CMQV copybooks give the layout. Tests naming the MQ manual pages. EC2 needed (approved for the round). Done = tests naming page IDs where code changes; docs en/zh/ja; commit with trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`; never red. Report in the format of .claude/rules/handoffs.md.

## Time
- 2026-12-22 01:27 → (open) runtime-engineer

## Log

- 2026-12-22 00:48 pm: created

- 2026-12-22 01:25 pm: dispatched; EC2 approved by the user for this round; worktree from main

## Result

## Notes for others
