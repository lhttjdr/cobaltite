---
id: T0775
title: Pro*COBOL - show which options are in force and where each comes from (pcbcfg.cfg, CONFIG=, project, command line, EXEC ORACLE)
state: blocked
priority: high
owner: procobol-engineer
size: S
estimate_h: 0.8
progress: 40
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0722-openesql-options
branch: t0722-openesql-options
depends: [T0746]
claims: [option output of the CLI for Pro*COBOL]
commits: []
---

## Brief

T0746 makes a file under ORACLE_HOME change the options, and nothing shows it. The user must be able to see it. Look first whether a command already lists directives or settings and extend that, in text and JSON; else propose the smallest place. Each option: value, source (file and line, command line, project, default). Oracle's precompiler prints option values for `?` (Programmer's Guide, "Entering options"): find the page and follow it where it fits. Tests; guide in en/zh/ja: the sentence that no command shows it goes.

## Time

## Log

- 2026-12-26 21:12 pm: created from the report of T0746; sent to its author, code first.
- 2026-12-27 00:46 procobol-engineer: on hold for the box round of T0746. Written: rules (default_value, in_force, with_sources) and project (precompiler_option_sources) with unit tests, not compiled; saved in patches/T0775.patch, increment on T0746.patch, taken out of the worktree. Open: `cobaltite rules` (options with source, --project, --json), CLI tests, docs.

## Result

## Notes for others
- 2026-12-26 21:21 pm: paused by the user (token limit); agent stopped, work uncommitted in the worktree, may be ahead of the saved patch. Resume here.
- 2026-12-27 00:32 pm: on hold, to save tokens; resume after batch 283.
