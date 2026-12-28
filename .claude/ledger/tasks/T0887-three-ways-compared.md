---
id: T0887
title: Every test program runs in run, compiled and Java, and all that can be seen is compared
state: running
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0887-three-ways
branch: t0887-three-ways
depends: []
claims: [a new test file of cobaltite-cli and its list of exceptions]
size: L
estimate_h: 5
actual_min: 0
started: 2026-12-29 01:24
progress: 0
updated: 2026-12-29
---

## Brief

The audits of 2026-12-29 (T0869) found defects that no test saw, because a program was tested in one of the three ways only, or the exit status was not compared.

- One runner: takes COBOL programs with their input, runs them with `run`, compiled and as Java, and compares output, messages, exit status and every file written, byte for byte. A difference fails the test; no expected result is needed.
- Fed by the programs the repository already has: those in the test files, testdata, call_cases, NIST. New ones are picked up without being registered.
- What one way refuses as "not yet" is a line in a list with its reason and task; a line that is no longer true fails the test. No difference in result is ever listed there: it is a defect, noted under "## Defects" in this file with program and outputs.
- Then generated programs: the statements times their operand kinds (usage, sign, size, group, table element, reference modification, EXTERNAL, LINKAGE) from a fixed seed; crates/cobaltite-java/tests/random.rs is a beginning. For GnuCOBOL dialects cobc may be compared too; never a compiler of IBM, Micro Focus, Fujitsu or Hitachi.
- Fast enough for the full test of a batch (programs bundled, about 2 minutes on 32 cores), and a small sample in the normal test.
T0882 changes the harness of the cobaltite-java tests (exit status): do not edit that file.

## Time
- 2026-12-29 01:24 → (open) runtime-engineer

## Cases

## Log
- 2026-12-29 01:24 runtime-engineer: started

## Result
