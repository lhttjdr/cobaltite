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
progress: 0
---

## Brief
Points 3, 4 and 6 of "Review 1" in tasks/T0905-*.md: `java -o src` writes over the user's `A.java`; `export`, `probe`, `coverage report --format html` likewise; `coverage merge`, `coverage dump`, `format` and the save commands of the desktop application are not looked at yet; `-o copy/REC.cpy` over a copybook that was read; `analyze --program <mistyped>` removes the earlier output before the name is checked. The rule of design/analyze-output.md for every command: nothing is written over that the command did not write itself, unless the user says so. Repeated runs into one folder go on.

## Cases

## Time

## Log

## Result

## Added by the PM

From T0905 (read, not tried): `run --coverage` and `coverage jacoco` write over a JSON file that is no coverage file; compiled programs replace any such file; `parse -o <folder>` writes two sources of one name to one XML file.

From "Review 2" of T0905, "May follow": two small windows of the exception, a row and a test for it, one sentence of the design.
