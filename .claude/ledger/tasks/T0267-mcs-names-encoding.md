---
id: T0267
title: "Names in the source encoding (MCS): queue and terminal names in cobaltite-mcs and native"
owner: runtime-engineer
priority: high (Japanese names)
size: S
estimate_h: 1.0
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0267-mcs-names
branch: t0267-mcs-names
depends: [T0264, T0265]
claims: [crates/cobaltite-mcs/src/cd.rs, native calls into cobaltite-mcs]
evidence: [T0257 audit, T0264 Notes for others]
updated: 2026-12-23
---

## Brief

cobaltite-mcs `cd.rs` still reads queue and terminal names lossily (UTF-8 with U+FFFD). Its functions cannot report an error, some are static, and native calls them. Make them take the source encoding and report invalid bytes as a refusal (as T0264 did for the interpreter: Objects::name_in), changing the native calls accordingly. Tests in Shift_JIS and EUC-JP, interp and native equal. Docs en/zh/ja, compatibility row.

## Time

## Log

- 2026-12-23 pm: created from T0264 Open.

## Result

## Notes for others
- 2026-12-23 06:13 pm: dispatched from main 626fdc19d (box up).
