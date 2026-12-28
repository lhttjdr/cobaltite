---
id: T0670
title: OpenTP1 - two separate runs on the same DAM or TAM files
state: running
worktree: ../koopa-rs-t0670-opentp1-two-runs
branch: t0670-opentp1-two-runs
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.5
depends: [T0609]
---

## Brief

From the second review of tasks/T0609-*.md:

1. Two cobaltite runs on the same DAM or TAM files are not kept apart: a TAM table is held in memory, so one commit can overwrite the other silently. Lock the files between runs, or refuse the second run with a message. Look at what T0628 does between processes.
2. If taking back a renamed table fails, the temporary copy of the old table is deleted too: keep it and name it in the message.

Tests with two processes; docs in three languages (T0609 adds a sentence on the limit: replace it).

## Log

- 2026-12-26 12:13 pm: created from the review of T0609.
- 2026-12-26 12:38 pm: T0676 brings a lock between separate runs; use the same one here.
