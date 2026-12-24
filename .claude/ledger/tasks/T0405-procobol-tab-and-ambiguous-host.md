---
id: T0405
title: "Pro*COBOL: tab in EXEC SQL lines; same-named host variables without DECLARE_SECTION"
owner: manual-researcher
priority: high
size: S
estimate_h: 1.0
actual_min: 0
progress: 0
state: running
worktree: none
branch: none
depends: none
claims: none (research: findings into Result only, no repo edits)
---

## Brief

Two refusals seen on real Pro*COBOL programs (19c, MF 2.3J host). (1) A tab inside an EXEC SQL line: Cobaltite refuses with 'the manual does not say in which column the text after a tab is' (docs/using/input/README.md lines ~100-103). Find what the Pro*COBOL Programmer's Guide (19c, also 12c/18c/21c/23ai), Pro*COBOL precompiler options (FORMAT=ANSI/TERMINAL), Pro*C, and the MF 2.3J SOURCETABSTOP/tab pages say about tabs in source given to Pro*COBOL. (2) 'KEIYK-CD is ambiguous': a host variable name in VALUES (:KEIYK-CD, ...) has two definitions (group members), PROFLAGS have no DECLARE_SECTION, yet the precompiler accepts it. Find the rules for unqualified host variable references when DECLARE_SECTION=NO (all of WORKING-STORAGE is host variables), qualification with group.item, and whether a unique-path/first-definition rule exists; check PCB- messages (PCB-00224 etc.) in the Error Messages book. Page IDs for every conclusion; search record into docs/evidence/README.md is for later (no repo edits now: docs are being edited by T0399/T0404). Result: per item, the rule + page IDs, or 'silent' + every place searched.

## Time

## Log

- 2026-12-25 pm: created from a user-shown list of 7 failures of Cobaltite on real MF 2.3J + Pro*COBOL programs (screenshot 01:40); dispatched.

## Result

## Notes for others
