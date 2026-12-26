---
id: T0666
title: Micro Focus - files shared between programs and processes with record locks (AUTOLOCK, FILESHARE, MS LOCKING)
state: planned
priority: high
owner: runtime-engineer
size: L
estimate_h: 3
depends: [T0628]
---

## Brief

Two opens of one path with AUTOLOCK, FILESHARE or MS LOCKING are refused today (T0641, T0628): valid Micro Focus code. Design and split: tasks/T0628-*.md, Result, pieces B and C.

- First fetch and read BKFHFHSHAFS003 and the record lock pages; downstream is COBOL Server 2.3J on Red Hat.
- B: one record store per path (indexed and relative files are held in memory and rewritten at CLOSE today). Alone it lifts no refusal.
- C: record locks with status 9/068, between programs of a run unit and between processes. Then lift the refusals with tests.
- No change of result or speed for a file opened once. Split into two tasks before dispatch if the research shows more than about 3 hours.

## Log

- 2026-12-26 11:58 pm: created from T0628.
