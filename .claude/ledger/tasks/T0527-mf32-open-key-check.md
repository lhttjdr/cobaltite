---
id: T0527
title: "MF 3.2: OPEN checks keys (status 39) although 3.2 does so only with isam_open_key_check=TRUE"
owner: runtime-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0527-mf32-key-check
branch: t0527-mf32-key-check
depends: T0503
claims: crates/cobaltite-runtime keyed.rs OPEN key check, tests, docs/execution.md
---

## Brief

Wrong result found by T0503 (tasks/T0503-mf32-cobconfig-tuners.md, Result): Vol 2 B2433-90046 ch 26 p. 19 says COBOL 3.2 does not check keys at OPEN unless isam_open_key_check=TRUE, but keyed.rs gives status 39 on a key mismatch at every MF level. For MF:3.2 take the NOKEYCHECK path by default; isam_open_key_check=TRUE is today point URR044 (T0503) — decide whether that point can now be implemented (the page settles it) and retire it if so. Test at MF:3.2 with a key mismatch: no status 39; at 4.1+/11.0 unchanged. Java: JVM COBOL reads no cobconfig; check what Java does at MF:3.2 and keep it equal or refuse before running.

Done: code checklist of the ledger README.

## Time

## Log

- 2026-12-25 pm: created from T0503 report.

## Result

## Notes for others
- 2026-12-25 15:56 pm: from T0503 re-review (tasks/T0503-*.md): (a) its run test cannot tell isam_open_key_check TRUE from FALSE until this task makes FALSE skip the check: extend it to show both. (b) Under MF:10 on an unknown platform with COBCONFIG set, a set line is refused with the "name the product" message though the missing fact is the platform (configuration.rs): fix the message while here, with a run test.
- 2026-12-25 16:21 pm: dispatched after batch 264 (main c15f90841).
