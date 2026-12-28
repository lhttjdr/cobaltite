---
id: T0926
title: Commands that write over files of the user - java, export, probe, coverage, format, desktop
short: 其他命令覆盖用户文件
state: running
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0926-overwrite
branch: t0926-overwrite
depends: [T0905]
claims: []
size: S
estimate_h: 2.5
progress: 70
---

## Brief
Points 3, 4 and 6 of "Review 1" in tasks/T0905-*.md: `java -o src` writes over the user's `A.java`; `export`, `probe`, `coverage report --format html` likewise; `coverage merge`, `coverage dump`, `format` and the save commands of the desktop application are not looked at yet; `-o copy/REC.cpy` over a copybook that was read; `analyze --program <mistyped>` removes the earlier output before the name is checked. The rule of design/analyze-output.md for every command: nothing is written over that the command did not write itself, unless the user says so. Repeated runs into one folder go on.

## Cases

`design/cases/written-files.tsv` (WRF-001 …), and AOF-024, AOF-025 in `design/cases/analyze-output.tsv`; rule and decisions in `design/written-files.md`.

## Time

- 2026-12-29 02:42 → 02:48
- 2026-12-29 03:33 → (open) runtime-engineer

## Log

- One rule for all commands in `apps/cobaltite-cli/src/targets.rs` (`checked`, `marked`, `write`); compiled programs have the same check in `crates/cobaltite-native/src/coverage.rs`.
- `analyze --program` analyses in a temporary folder first; the earlier output goes only once the program is found.
- "May follow" of Review 2 of T0905: exception told in full in design and docs (en, zh, ja), row AOF-025 with a test, the sentence on the manifest corrected.
- Uncommitted in the worktree. Nothing was compiled or run, not even `cargo check`: no machine was named.
- To run: `-p cobaltite-cli --test written_files --test analyze_output --test graph --test coverage --test unit_test --test compile --test check_for --test input --test format --test format_encoding --test guide_strict --test line_endings --test project`, `-p cobaltite-native`, docs tests (`docs_contents`, `manual_pages`), precheck.

- 03:34 branch fast-forwarded to 247fa695b (T0889), changes stashed and put back; conflicts only in the docs indexes (union) and `analyze-output.tsv`. Rows have 12 columns; AOF-021 `graph` is `n/a`.
- 03:34 `cobaltite test --coverage` looks at the file of coverage before the first test case; tests for it and `coverage jacoco` (WRF-028, WRF-029).
- 03:34 machine i-0a94cfdbb3aaaaa7b until 05:50.

## Result

Code, tests, design and docs written, not compiled. Waits for a machine.

## Added by the PM

From T0905 (read, not tried): `run --coverage` and `coverage jacoco` write over a JSON file that is no coverage file; compiled programs replace any such file; `parse -o <folder>` writes two sources of one name to one XML file.

From "Review 2" of T0905, "May follow": two small windows of the exception, a row and a test for it, one sentence of the design.
