---
id: T1034
title: Java: DISPLAY of a numeric EXTERNAL item without a value stops (IBM)
short: Java：无初值 EXTERNAL 数值项 DISPLAY 停止
state: merged
priority: high
size: S
estimate_h: 1
owner: java-engineer
worktree: koopa-rs-join-calls-294
branch: join-calls-294
depends: [T0953]
claims: [crates/cobaltite-java]
progress: 100
batch: 294
---

## Brief

Found by T0953 (its task file, Open): Java stops where run goes on. Page first (EXTERNAL without VALUE), rows, then the same in run, compiled and Java.

## Log


- 2026-12-29 09:06 Written (07): numbers of EXTERNAL records keep their characters in Java (`with_characters`). CALLS-600; five lines of three_ways/differences.tsv out, from reading only: put one back if three_ways shows it. No page tells what they start with (HRLHLHPDF40R: undefined); the bytes 0 are ours and are no registered point. The DECLARATIVES point of the notes (ddfd8042) is not done. worktree koopa-rs-join-calls-294, patches in ~/.cobaltite/patches/batch294/join-calls/joined/; not compiled.
- 2026-12-29 12:48 PM: closed, in main with 82be9a63c. Left: start bytes: T1065; the warning in DECLARATIVES: T1080.

## Time

- 2026-12-29 08:29 → 10:20 grammar-engineer (the joined tree of nine tasks, together; here a share of it)

## Result


In the joined tree (branch join-calls-294, commit 82be9a63c): EXTERNAL numbers keep their characters in Java (`with_characters`). CALLS-600, five lines of three_ways/differences.tsv gone. Guide: docs/using/status.md.

Not done: the DECLARATIVES point (ddfd8042, Java warns of "this"). The start bytes of EXTERNAL records are ours and no registered point (HRLHLHPDF40R: undefined): to be a task.

## Notes for others

### Added (PM, 2026-12-29)

Also `policy_of_file.rs::omitted_parameter_passed_on_uca001#ddfd8042`: a section of the DECLARATIVES gives Java that warns of "this" (an error with -Werror only).
