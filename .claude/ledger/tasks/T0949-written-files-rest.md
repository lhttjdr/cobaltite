---
id: T0949
title: Files a command writes - what the review of T0926 left
short: 写文件规则的收尾
state: todo
priority: low
owner: runtime-engineer
depends: [T0926]
claims: []
size: S
estimate_h: 1
progress: 0
kind: code
phases: [study, design, code, unit]
---

## Brief

From Review 2 of T0926 (tasks/T0926-commands-overwrite-files.md):

1. The index is saved by its own rename (`index_cache.rs:77`), not by `targets::write`: a link given to `--index` is replaced or cut, but step 3 of design/written-files.md says "A link stays".
2. docs/using/written-files.md (en, zh, ja) does not quote the messages for a class file, a folder, or a file which is read.
3. Two Java classes of one name have no row in design/cases.

## Log

## Time

## Result
