---
id: T0859
title: Micro Focus - a second SELECT of one keyed file can miss the changes of another run and read old records
state: running
worktree: ../koopa-rs-t0859-keyed-second-select
branch: t0859-keyed-second-select
priority: high
owner: runtime-engineer
size: M
estimate_h: 1.0
actual_min: 0
progress: 80
depends: [T0844]
claims: [cobaltite-runtime keyed.rs, KeyedFile.java, two_runs.rs]
---

## Brief

Wrong result (old record, status 00), in Rust and Java alike; found by reading in the review of c9dda8ef3, not run yet. F and G are two SELECTs of one relative or indexed file; run 2 opens it I-O with LOCK MODE AUTOMATIC and does a REWRITE.

- Case A: OPEN INPUT G (no SHARING), OPEN INPUT SHARING WITH ALL OTHER F, CLOSE G; after the REWRITE of run 2, READ F gives the old record. G made the records without a ledger and F joins them without setting one up (KeyedFile.java `load`: `other == null && kept.ledger == null`; keyed.rs:1606-1618, only for a new store).
- Case B: open F, open G, close F, reopen F, close G, then run 2 as above. F's ledger points at the removed side file, run 2 writes a new one.

First show both with failing tests in two_runs.rs (run, compiled, Java), with the manual page that says what a reader sees; then fix both sides. No data loss seen: the changes stay in the side file.

## Time

- 2026-12-29 00:01 → (open) runtime-engineer

## Log

- 2026-12-28 22:22 pm: created from the review of c9dda8ef3 (batch 290). Not part of batch 290.

- 2026-12-28 22:49 pm: also from the review of T0844: three runs, INPUT without a clause + INPUT SHARING ALL OTHER + EXTEND SHARING ALL OTHER: the last gets the UFI025 refusal where the table gives 9/065 because of the first (.cobaltite-reads is not looked at).

- 2026-12-28 23:11 pm: tests to add here, from the last review of T0844: F and G left open at STOP RUN; F closed, reopened and closed before G; a unit test which holds the gate and checks that the look at the marks waits.

- 2026-12-29 00:18 runtime-engineer: new tests red in run, compiled and Java for case A and B (001old instead of 001new, also with the changes of a killed run beside the file) and for the three runs (UFI025 instead of 9/065); fix written in keyed.rs, one_path.rs, KeyedFile.java, CobolFile.java (these two and docs are beyond the claims; no running task claims them, looked at 00:18). Pool machine i-07ff7ea71a070f35c, own ~/src-t0859, ~/t-t0859.
- 2026-12-29 00:18 runtime-engineer: the new tests are green in all pairs. The session scratchpad is shared: T0853 and I both wrote p.sh there, so one filtered two_runs run of mine went to its machine i-062e733718aeab4a7 in ~/t0853; it had ended when I went to stop it.

## Result
