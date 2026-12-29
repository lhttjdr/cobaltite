---
id: T0952
title: Pipes - a pipe left open at the end of a run loses its point UFI020 without a word
short: 未关闭的管道丢失提示
state: blocked
priority: high
owner: runtime-engineer
depends: [T0877]
claims: []
size: S
estimate_h: 1.5
progress: 80
---

## Brief

Found by the review of T0877. A file assigned to a pipe whose command ends with another status, and STOP RUN before CLOSE: `run` gives exit 0 and no message, at `refuse` and at `unguaranteed`; `close_all` (crates/cobaltite-interp/src/files.rs:843) never takes the refusal.

- The end of a run closes the pipe as CLOSE does: same point, message and exit status, in run, compiled and Java. Read the pages, examples included, for what the end of a run does with an open pipe.
- Rows for STOP RUN, GOBACK and an error at the end, in the main program and in a called one.
- docs/using says who is affected.

## Cases

STOP RUN and CANCEL execute an implicit CLOSE and no USE procedure (HRLHLHPDFC06, HRLHLHPDF805, Enterprise Developer 2.1), so UFI020 is reached there as at CLOSE. The table is PRT-022 to PRT-030 of design/cases/policy-at-run-time.tsv in the worktree.

## Log

- 2026-12-29 10:28 runtime-engineer: code, tests, docs (en, zh, ja) and design written, uncommitted in ../koopa-rs-t0876-keyed-side-file on d8d8c5a37. First run: 2 of 21 tests of policy_of_file failed: an implicit CLOSE was asked by the policy of the program which ended the run; now by that of the program whose OPEN started the command. The last form was never compiled or tested: runs stopped until about 11:40, batch 295.

## Time

## Result
