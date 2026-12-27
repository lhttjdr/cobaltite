---
id: T0702
title: Other dialects - two cobaltite runs that update one relative or indexed file lose updates silently
state: planned
priority: medium
owner: runtime-engineer
size: S
estimate_h: 0.6
actual_min: 0
progress: 0
depends: [T0676]
---

## Brief

T0676 locks the file only for Micro Focus. For IBM, GnuCOBOL, Fujitsu, Hitachi, ACU and RM find what each manual says about a file open in another run, then use the same lock with the status the manual gives; GnuCOBOL may be measured. Never a silent loss.

From the final review of T0676: in a folder without write permission CLOSE now writes in place (before: status 30), so two runs of the other dialects can undo each other's changes there too.

## Time

## Log

- 2026-12-26 17:45 pm: created from the report of T0676.

## Result
