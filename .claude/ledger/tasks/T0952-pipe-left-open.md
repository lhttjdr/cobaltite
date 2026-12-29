---
id: T0952
title: Pipes - a pipe left open at the end of a run loses its point UFI020 without a word
short: 未关闭的管道丢失提示
state: running
priority: high
owner: runtime-engineer
depends: [T0877]
claims: []
size: S
estimate_h: 1.5
progress: 0
---

## Brief

Found by the review of T0877. A file assigned to a pipe whose command ends with another status, and STOP RUN before CLOSE: `run` gives exit 0 and no message, at `refuse` and at `unguaranteed`; `close_all` (crates/cobaltite-interp/src/files.rs:843) never takes the refusal.

- The end of a run closes the pipe as CLOSE does: same point, message and exit status, in run, compiled and Java. Read the pages, examples included, for what the end of a run does with an open pipe.
- Rows for STOP RUN, GOBACK and an error at the end, in the main program and in a called one.
- docs/using says who is affected.

## Log

## Time

## Result
