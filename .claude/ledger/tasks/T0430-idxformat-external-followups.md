---
id: T0430
title: "IDXFORMAT: EXTERNAL file across programs; compile case for GLOBAL/EXTERNAL propagation"
owner: runtime-engineer
priority: medium
size: S
estimate_h: 0.5
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0430-idxformat-external-followups
branch: t0430-idxformat-external-followups
depends: [T0416]
claims: []
---

## Brief

After T0416 merges: an EXTERNAL indexed file declared in program A without IDXFORMAT and opened only in B with IDXFORMAT: native refuses, interpreter runs; make them agree (find the page that says which declaration governs, else refuse in both). Add a compile case covering is_opened propagation into GLOBAL owners and EXTERNAL groups. Source: tasks/T0416-idxformat-extfh.md (Log 04:21).

## Time

## Log

- 2026-12-25 04:22 pm: created from the review of T0416.

## Result

## Notes for others
- 2026-12-25 05:03 pm: dispatched (user: medium too, code first). Box is down; each start needs user approval via the PM. When only tests are left write "waiting for box" in the Log and report.
