---
id: T1114
title: CICS and DL/I: INTO a group with OCCURS DEPENDING ON uses today's length of the group
short: CICS/DL/I 读入变长组的长度
state: dropped
priority: high
size: S
estimate_h: 2
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1114-into-odo-length
branch: t1114-into-odo-length
depends: [T1069]
claims: []
progress: 0
batch: 295
---

## Brief

Found by T1069. The length used for INTO (EXEC CICS, DL/I) of an ordinary group with OCCURS DEPENDING ON is the present one, not the maximum. Read the pages first (CICS LENGTH/MAXLENGTH defaults, the rule of a receiving group under ODOSLIDE/NOODOSLIDE, URR069 of T1069), then rows, run, compiled and Java.

## Log

- 2026-12-29 pm: joined to T1124 (same root); its brief, rows and pages count there.

- 2026-12-29 12:22 Stopped by the PM before any code: only pages and code were read. The worktree has T1069's uncommitted work staged as its base (commit object a4fa44dee) and nothing of this task.

## Time

- 2026-12-29 12:04 to 12:22 (reading only, shared with T1068)

## Result

## Findings (pages and code read, nothing run)

**The premise of the brief does not hold for the default length.** Without LENGTH the length is `LENGTH OF` the group, today's length, and that is what we use.

- CICS/MVS 2.1.2 APR SC33-0512-1 p. 26: CICS uses the LENGTH special register for LENGTH, FLENGTH, FROMLENGTH, MAXLENGTH, MAXFLENGTH, and SEGLENGTH and FIELDLENGTH of EXEC DLI; another length needs the option.
- CICS TS 5.3 APG SC34-7401-00 pdf 54, 107; APR SC34-7402-00 pdf 25, 461, 495. Micro Focus: COBEC1240 (ED 11.0), HRLHLHCLANU020.
- DL/I: SEGLENGTH has to be at least the longest segment (SC18-7811-04 pdf 57, https://publibfp.dhe.ibm.com/epubs/pdf/dfsapcg5.pdf, not in `reference/` yet; copy in ~/.cobaltite/scratch-moved/t1114).

What is wrong by reading:

1. EXEC DLI LOG FROM without LENGTH writes the maximum of the group, not today's length (`area_size`, interp/src/dli.rs:118, native/src/dli.rs:152); KEYS without KEYLENGTH and KEYFEEDBACK without FEEDBACKLEN take the maximum too. A wrong result, to be tried first.
2. With an explicit LENGTH (SEGLENGTH, ...) a number of occurrences outside the table stops the program, though the length does not need it. Plan: `passed_whole` for INTO, FROM and COMMAREA in ir/src/cics.rs and dli.rs when the length is given; not for the maps.

Java refuses EXEC CICS and EXEC DLI. For T1069: by these pages the length of an unbounded group is told for EXEC CICS, so URR069 may not be needed there.

## Notes for others
