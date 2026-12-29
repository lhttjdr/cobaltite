---
id: T1072
title: Micro Focus: FDCLEAR clears the record area also after a WRITE that failed with an invalid key
short: MF：FDCLEAR 在写入失败后仍清空记录
state: running
priority: high
size: S
estimate_h: 1
owner: runtime-engineer
worktree: ../koopa-rs-t1072-fdclear
branch: t1072-fdclear-invalid-key
depends: [T0978]
claims: [crates/cobaltite-ir/src/files.rs]
progress: 0
batch: 294
---

## Brief

clear_after_write clears also after a WRITE that fails; record_cleared_after_write pins it for status 48. HRLHLHPDFC0E: at an invalid key the WRITE fails and the record area is not affected; HRCDRHCDIR35 says only at each write operation. Correct run, compiled and Java for the invalid key; search (web too) for the other failures (48, 24, 34), then settle or register.

## Log

## Time

- 2026-12-29 09:55 → (open) runtime-engineer

## Result

## Notes for others
