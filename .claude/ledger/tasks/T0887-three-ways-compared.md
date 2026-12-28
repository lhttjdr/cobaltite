---
id: T0887
title: Every test program runs in run, compiled and Java, and all that can be seen is compared
short: 三种方式自动对比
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
progress: 30
updated: 2026-12-29 01:50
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

## Design
- **Programs**: `three_ways/corpus.rs` reads every `tests/*.rs` of all crates with `syn` and follows each `#[test]` with the values known from the text (literals, `format!`, helper functions of the file and its modules, closures, loops over lists). A text with a PROGRAM-ID which reaches something outside of the file is a program; lists of them run together; the dialects are those named on the way. Nothing is registered. Programs in files (`tests/**/*.cbl`, `*_cases.txt`) come next to them. NIST has its own comparison of `run` and Java reports (nist.rs) and stays there.
- **Fast**: the grammars take 0.65 s of each command, everything else about 0.2 s for all three ways. One worker process per CPU loads them once, analyses in process as the command does, forks for `run`, clang -O0 against the shared runtime, `javac` in a JVM which stays, a JVM of its own for each program (so its real exit status is seen). What differs is run again with the three real commands, and only what those show is a finding. A few programs always go through the real commands.
- **Compared**: standard output, standard error (without the note on assumed rules), exit status, the files in the folder. What is not the same in two runs of `run` is left out and counted.
- **Not yet** (`not_yet.tsv`): way, part of the message, reason. A refusal whose message fits no line fails, a line which nothing needs fails.
- **Known defects** (`defects.tsv`): way, id of the program (`file::test#hash`), cause. One which no longer differs fails.
- Default: a sample; `COBALTITE_GOLDEN=full`: all.

## Cases

## Log
- 2026-12-29 01:24 runtime-engineer: started
- 2026-12-29 01:50 runtime-engineer: extraction finds 27188 programs (12055 in interp, java and cli tests); first comparison of 1/12 with the real commands works: 2.3 s of CPU each, 2 s of it the grammars. Progress by steps: extraction, fast runner, lists, generated programs.

## Result
