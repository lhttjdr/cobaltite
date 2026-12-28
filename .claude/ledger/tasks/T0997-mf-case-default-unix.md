---
id: T0997
title: Micro Focus - CASE is the default on UNIX
short: MF：UNIX 上程序名区分大小写
state: running
priority: high
size: S
estimate_h: 3
owner: manual-researcher
worktree:
branch:
depends: [T0967, T0987]
claims: [rules of CASE and FOLD-CALL-NAME, names of programs]
progress: 0
batch: 294
---

## Brief

HRCDRHCDIR1R says that CASE is the default on UNIX; Server Express 4.0 SP2 has NOCASE, and HRCDRHCDIR3F speaks of upper-case names. Research by version and platform: the default, what CASE does to PROGRAM-ID, CALL literal, ENTRY and CANCEL, and how FOLD-CALL-NAME goes with it. Then implement for platform = unix with the versions whose page says it. Affected: CALL "s" no longer finds S (calls-128); the guide says who, old, new and what to set.

## Log

## Time
- 2026-12-29 06:56 → (open) manual-researcher (research, worktree koopa-rs-t0997-mf-research)

## Result

## Notes for others
