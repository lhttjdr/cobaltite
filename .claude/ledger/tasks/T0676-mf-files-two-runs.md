---
id: T0676
title: Micro Focus - two separate cobaltite runs that update one relative or indexed file lose updates silently
state: running
priority: high
owner: runtime-engineer
size: M
estimate_h: 1.5
started: 2026-12-26 17:31
updated: 2026-12-26 17:31
actual_min: 0
progress: 0
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0676-files-two-runs
branch: t0676-files-two-runs
depends: [T0628]
---

## Brief

From reading the code, not run: each run holds the file in memory and rewrites it at CLOSE, so the later CLOSE overwrites the other's updates without a message. First show it with a test of two processes. PM decision: never a silent loss. Take an operating system lock at OPEN, so that the second run gets the status the sharing table gives (9/065 for the exclusive default); where the pages allow sharing between runs, refuse with a message until the store can be shared. Same for Java and compiled programs. Look at Linux and Windows, at a lock left by a killed run, and at other dialects with the same files. T0670 (DAM and TAM) can use the same lock. Goes before T0666 if both are ready.

Evidence, tables of tests and page IDs: tasks/T0666-mf-shared-record-store-locks.md, Result. Points no page settles are registered with a code and tested where they occur. Docs in three languages.

## Time
- 2026-12-26 17:31 → (open) runtime-engineer

## Log

- 2026-12-26 12:38 pm: created from the split of T0666.
- 2026-12-26 17:27 pm: dispatched, batch 282, code first without the box.
- 2026-12-26 17:31 runtime-engineer: started; read the brief and the research of T0666.
