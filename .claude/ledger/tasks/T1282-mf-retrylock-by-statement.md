---
id: T1282
title: "RETRYLOCK by statement (cut out of T1195)"
short: "Micro Focus：RETRYLOCK 按语句生效"
state: merge-queue
priority: high
size: S
estimate_h: 3
batch: 311
depends: [T1195]
worktree: koopa-rs-t1272
claims: []
progress: 100
updated: 2027-01-01 09:04
parent: T1195
kind: code
phases: [study, design, code, unit]
sprint: 2027-01-01
---

## Brief

The design of T1195 put lets_retry into RecordLocks of every file; that record is compared between programs with one EXTERNAL file, so programs which run today would stop (selfcheck/T1195-logs/code-external-locks.log). Direction decided by the PM: (A) only the READ carries the flag, RecordLocks loses the field, as the page speaks of READ. Matrix needs: two programs with one EXTERNAL file, with and without RETRYLOCK, FILE STATUS and USE; a second open of the path. Until then RETRYLOCK is refused late as today. Batch 305.

## Time
- 2027-01-01 06:05 → 2027-01-01 06:52 runtime-engineer (code)
- see T1272: both studies in one session
- see T1272: both designs in one session

## Log

- 2027-01-01 02:31 pm: paused since the usage limit of 00:35; uncommitted in koopa-rs-t1272 (same engineer as T1272), keep
- 2026-12-31 22:06 task-investigator: study written together with T1272 (time booked there): flag to the READ, one slice of 3 h; new: silent wrong wait with a GLOBAL file. studies/T1282.md
- 2026-12-31 22:08 pm: EXTERNAL condition by the program that has the READ; GLOBAL files belong to this task.
- 2026-12-31 23:03 feasibility-checker: passes: B1, B2, B4, B5, GLOBAL and MDR-604 proved; B3 refuted for a USE without GLOBAL: decision 3 for the PM. studies/T1282.md "Checked"
- 2026-12-31 23:04 pm: study passed; decision 3: (a), a USE that names the file in the program describing it, GLOBAL or not, or one the reading program sees.
- 2027-01-01 00:07 internal-designer: design in branch t1272: mf-directives.md "RETRYLOCK: the READ has the rule"; rows MDR-490, 600 to 606, 645 to 658; tried three ways, two runs in 54 combinations. New: a USE in the contained program alone changes a program with one setting (MDR-649).
- 2027-01-01 00:15 pm: decision 3 narrowed: only the USE in the program that describes the file counts (today's rule).
- 2027-01-01 00:28 internal-designer: return answered (81e9f26926): only the USE of the describing program counts; no program with one setting changes
- 2027-01-01 06:52 runtime-engineer: found changes saved in ~/.cobaltite/patches/t1272-found.patch, read against the design, completed (MDR-656e indexed, EXTERNAL in the table of the guide, the pinned version of the runtime); the two-run test waited for output which its program had not written yet, corrected. Code 29fcc9f4ad on aff7a00123, precheck ok. Progress 85%

- 2027-01-01 07:45 runtime-engineer: join with e2476ef2b1 committed (299d04eff2); its suites 4351 passed, 0 failed; unit submitted. Progress 95%

- 2027-01-01 09:03 runtime-engineer: return of unit answered, a1ad1d4535: MDR-655d, READ in IF of a locked record, stops in the three ways

## Result

- The wait of RETRYLOCK belongs to the READ (`ReadLocking`), in run, compiled programs and Java; `RecordLocks` has it no more. MDR-490, 600 to 606, 645 to 658.
- Affected: a contained program which reads a GLOBAL file and has another RETRYLOCK before it than the outer program: it waits now, or has 9/068 now. docs/using/directives.md, "Directives in the middle of a program", with a tested example; other-results.md.
