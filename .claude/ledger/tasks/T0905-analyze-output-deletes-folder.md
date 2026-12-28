---
id: T0905
title: analyze -o deletes the whole folder it is given, sources included; an upper layer is taken as a base
short: analyze -o 误删目录
state: running
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0905-analyze-output
branch: t0905-analyze-output
depends: []
claims: [apps/cobaltite-cli/src/analyze.rs, docs/ai/graph-export: -o and --base]
size: S
estimate_h: 1.5
actual_min: 0
progress: 0
updated: 2026-12-29
---

## Brief

Defects 13 and 14 of T0873 (task file, by number: how they were shown). Loss of files: `analyze --project p2 -o p2` removes the sources and ends with 0 (analyze.rs:1270, :1666). Goes into batch 291.

- Nothing is ever removed that analyze did not write. The output folder has to be absent, empty, or an earlier output of analyze (its manifest); from an earlier output only the files which it wrote go. Anything else is refused before a file is read or removed, exit status not 0, with a message that says what is there and what to do. No option that forces it.
- Refused as well: the folder of the project or one that holds it, the base (also as its manifest names it), the working folder and those above it; by links, `..` and other spellings too. An output inside the project (`out/`) stays allowed, and is not read as source.
- An interrupted run leaves a folder which the next run accepts, or the old output whole: decide and test.
- Look for the same in every other command that writes to a folder or file the user names (java, compile, format, coverage, guide, test, project, the language server, the desktop application): what do they overwrite or remove? Correct the like, list the rest.
- Defect 14: an upper layer given as `--base` is refused with a message (or works, if that is small).
- docs in three languages; the interactive use by the indexer (repeated runs into one folder) goes on without a change.

## Time
- 2026-12-29 01:45 → (open) runtime-engineer

## Cases

In the repository: design/cases/analyze-output.tsv (AOF-001 to AOF-021), design/analyze-output.md.

## Log

## Result
