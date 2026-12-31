---
id: T1393
title: "Micro Focus CASE: find, export, SCP003, SCP004 and the search of the language server still take names of programs in any letters"
short: "Micro Focus：查找、导出、检查和编辑器查程序名时还不分大小写"
state: planned
priority: high
size: M
estimate_h: 3
depends: [T1150, T1286]
claims: [crates/cobaltite-graph/, crates/cobaltite-lint/, apps/cobaltite-cli/, apps/cobaltite-lsp/]
---

## Brief

- With CASE (the default of Micro Focus on UNIX from level 16) a CALL finds a program only by the letters as written. These five still ignore upper and lower case ("not yet" in docs/using/program-names.md and the compatibility table), so an index names a call which does not exist at run time, and SCP003/SCP004 say nothing where the run ends.
- Done: they ask the same function as run does; the "not yet" goes; tests at both settings.

## Log

## Time

## Result

## Notes for others
