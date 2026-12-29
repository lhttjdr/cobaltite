---
id: T0910
title: OpenTP1 - four small points left from the review of two runs on one file
short: OpenTP1 双进程文件收尾
state: running
priority: high
owner: procobol-engineer
worktree: ../koopa-rs-t0910-dam-small
branch: t0910-dam-small
depends: [T0670, T0675]
claims: [crates/cobaltite-description/src/opentp1/data.rs, crates/cobaltite-interp/src/files.rs, crates/cobaltite-runtime/src/keyed.rs, design/opentp1-files.md]
size: S
estimate_h: 2
progress: 0
---

## Brief
From the second review of e44882aa6 (passed):
1. UFI037 can name the wrong holder: `IS_ELSEWHERE` (interp files.rs:206, runtime keyed.rs:1936) is not reset when the lock found belongs to another run. Case: 9/068 from another process first, then READ NEXT meets a record locked by a separate run. Test for both messages.
2. design/opentp1-files.md step 2: for DAM the lock comes before 01600 (outside a transaction), 01604, 01605, 01641. Correct the sentence, add a row (READ with a short E beside an updating run).
3. data.rs:1181 `has_blocks`: the second count check cannot fire, `has_file` does not count again when it strengthens a lock. Remove it, or count again there.
4. data.rs:489: `.new` gets the permissions of the table only after it is written; create it with them (data of a 0600 table is readable for a moment). Test of the mode.
5. The data.rs line numbers in docs/unspecified-inventory.tsv no longer point at their refusals: correct them, and see whether a test can hold them.
Done: tests, precheck, committed.

## Time

- 2026-12-29 11:01 → (open) procobol-engineer

## Log
