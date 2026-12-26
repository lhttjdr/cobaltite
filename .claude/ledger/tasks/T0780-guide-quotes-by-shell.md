---
id: T0780
title: User guide - directives with quotation marks on the command line, by shell (POSIX, cmd.exe, PowerShell 5.1 and 7)
state: planned
priority: medium
owner: docs-writer
size: S
estimate_h: 0.4
progress: 0
depends: [T0777]
claims: [docs/using/calls.md, docs/using/input/README.md, docs/using/copybooks.md]
commits: []
---

## Brief

`--directives 'PROTOTYPE"REQUIRED WARNING"'` works in a POSIX shell, fails in cmd.exe (single quotes do not quote) and in Windows PowerShell 5.1 (inner quotation marks are dropped). cmd.exe: `--directives "PROTOTYPE\"REQUIRED WARNING\""`. One place in the guide with the form for each shell (or a directives file, which needs none), linked from the pages that show such commands; en, zh, ja. The Windows forms are tried on the workstation with a program built on EC2 (run only).

## Time

## Log

- 2026-12-27 01:34 pm: created from the review of T0682.

## Result

## Notes for others
