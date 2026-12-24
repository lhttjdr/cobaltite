---
id: T0398
title: "MF 2.3: DBSPACE $SET placement by version, refusal reasons by version"
owner: runtime-engineer
priority: high
size: S
estimate_h: 1.0
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0398-mf-23-set-reasons
branch: t0398-mf-23-set-reasons
depends: T0389, T0395 merged
claims: crates/cobaltite-rules/src/options.rs and its tests
---

## Brief

Area A: DBSPACE may be set anywhere in 2.1-2.3 and only initially from 2.3U1 (HRCDRHCDIR2J); Cobaltite refuses a late DBSPACE at every version. Area E: refusal reasons that are wrong for 2.3 (CHECKREFMOD: its 'JVM only' reason; 2.3 has no restriction), keep the refusal where it holds.
Source: T0395 Result (tasks/T0395-mf-directives-23-text.md, test names per area) and tools/mf-manuals/ja-23-directive-changes.tsv (branch t0395-mf-directives-23, merged in batch 240). Needs MF:2.3U1/2.3U2 from T0389. Tests name the page IDs; docs text in the new docs layout (en/zh/ja) and the compatibility rows.

## Time

## Log

- 2026-12-25 pm: created from T0395's proposed areas.

## Result

## Notes for others
