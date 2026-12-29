---
id: T0990
title: Micro Focus - SUPPRESS WHEN ALL
short: MF：SUPPRESS WHEN ALL
state: running
priority: high
size: S
estimate_h: 2
owner: runtime-engineer
worktree: ../koopa-rs-t0990-sparse-keys
branch: t0990-sparse-keys
depends: [T0921]
claims: [crates/cobaltite-ir files, runtime files]
progress: 0
batch: 295
---

## Brief

SUPPRESS WHEN ALL of ALTERNATE RECORD KEY (fhmisc, Server Express 4.0 SP2). Evidence and expected result: ~/.cobaltite/patches/examples/micro-focus.tsv (column 7) and tasks/T0965. Try it on the newest build first. Pages cited by a test are mirrored to reference/ first.

## Log

## Time

- 2026-12-29 11:19 → (open) runtime-engineer

## Result

## Notes for others

- 2026-12-29 07:35 manual-researcher: evidence is in commit 5f67747b4 in t0997-mf-research (worktree koopa-rs-t0997-mf-research), docs/evidence/micro-focus.md#mf-sparse-keys.
  Cases to pin:
  - WRITE with the suppressed value: status 0, READ by the prime key finds the record (fhmisc; FILES-166 has it).
  - READ KEY IS and START KEY = with the suppressed value: INVALID KEY, 23 (HRLHLHPDFB02, HRLHLHPDFC05; follows from fhmisc).
  - READ NEXT along the alternate key passes over these records (follows from fhmisc).
  - REWRITE to the value takes the entry away, REWRITE from it adds one (HRLHLHPDFB05; follows from fhmisc).
  - ZEROS, ZEROES, SPACES, a literal without ALL, without WHEN (diagram of HRLHLHPDF209).
  - a key with the character in some positions only is not suppressed (fhexfh, offset 6).
  Not told, for a registered point: a literal of more than one character; SUPPRESS without DUPLICATES; status 02 for a second suppressed record.

### PM, 2026-12-29

Research accepted (5f67747b4). What no page tells becomes a registered point; the inferences are marked as such in the docs.
