---
id: T0926
title: Commands that write over files of the user - java, export, probe, coverage, format, desktop
short: 其他命令覆盖用户文件
state: planned
priority: high
owner: runtime-engineer
worktree:
branch:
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
