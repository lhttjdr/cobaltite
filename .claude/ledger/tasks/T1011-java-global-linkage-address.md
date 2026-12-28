---
id: T1011
title: Java - panic and wrong value with a GLOBAL item of LINKAGE and SET ADDRESS
short: Java：GLOBAL 连接项与 SET ADDRESS 出错
state: running
priority: high
size: S
estimate_h: 3
owner: java-engineer
worktree: ../koopa-rs-t1011-java-based-storage
branch: t1011-java-based-storage
depends: [T0883]
claims: [crates/cobaltite-java/src/sharing.rs]
progress: 70
actual_min: 10
batch: 294
updated: 2026-12-29 07:44
---

## Brief

Finding 5 of the second review of T0883: glob.cbl, ptr2.cbl, ptr2s.cbl make cobaltite java panic in record_of (sharing.rs, owner has no arm for Area::OuterBased); ptr.cbl (IBM, GC): the callee does SET ADDRESS OF B TO Q with Q the address of X, Java shows other values than run. Programs: ~/.cobaltite/patches/batch294/t1011/.

## Log

- 2026-12-29 07:28 Worktree on 1a1e5556a with the uncommitted tree of T0883 (second return) staged under it; own changes are the diff against that tree (id in scratch T1011/base-tree).

- 2026-12-29 07:44 Written, not compiled, not committed: `owner` knows OuterBased; a record which is where a pointer says can be each storage whose address is taken (`by_pointer`). Rows CALLS-475 to 498 with `run` as expected (old binary; 485 and 492 measured with cobc 3.2). Old Java: panic in the GLOBAL rows, wrong in 485, 487 to 492, 494 to 497, right in 493. Patch: ~/.cobaltite/patches/batch294/t1011-on-t0883-return3.patch, on top of t0883-return3.patch.
- To look at once it compiles: the words of the refusals of CALLS-483 and 484, and the generated Java of a GLOBAL based record in a contained program, which the panic hid until now.

## Time

- 2026-12-29 07:28 → 2026-12-29 07:44 java-engineer (6 of these minutes were T0883)

## Result

## Notes for others

- Inside one program (no CALL), a record at the address of another item, older defects: IBM `STRING x(4:3) x(1:3) INTO b` with b at x: run `defdef`, Java `defabc`; MF `MOVE x(1:4) TO b(3:4)`: run stops (BYTE-MODE-MOVE), Java goes on. Refusing all which could overlap would refuse right programs: needs a check at run time.
