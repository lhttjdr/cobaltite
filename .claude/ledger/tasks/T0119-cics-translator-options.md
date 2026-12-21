---
id: T0119
title: "CICS translator options as directives: CBL XOPTS(...) and CICSECM(...)"
owner: runtime-engineer
state: planned
priority: high
size: M
estimate_h: 2
actual_min: 0
progress: 0
started:
finished:
worktree:
branch:
depends: []
claims:
  - crates/cobaltite-rules/** (directive tables)
  - crates/cobaltite-interp/tests/cics_options*
  - docs/{,zh/,ja/}cics.md: translator options
evidence: []
commits: []
updated: 2026-12-22 00:48
---

## Brief

User-approved follow-up of T0071 (tasks/T0071-cics-ims-implementations.md, Result, page IDs there): CBL XOPTS(...) of CICS TS and CICSECM(...) of Enterprise Developer as directives. Accept LINKAGE and DLI/EXECDLI; refuse SYSEIB, NOLENGTH, SP, EXCI, FUNCTION=, OPTION=, each naming its page. Coordinate: the CICS runtime files are claimed by T0060/T0061 later; stay in the directive layer. Done = tests naming page IDs where code changes; docs en/zh/ja; commit with trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`; never red. Report in the format of .claude/rules/handoffs.md.

## Time

## Log

- 2026-12-22 00:48 pm: created

## Result

## Notes for others
