---
id: T0279
title: "T0273 S5: EXEC SQL text with the recorded codes to Oracle"
owner: procobol-engineer
priority: high (Japanese)
size: M
estimate_h: 1.5
actual_min: 0
progress: 0
state: planned
worktree: ../koopa-rs-t0279-literal-bytes-sql
branch: t0279-literal-bytes-sql
depends: [T0290]
claims: [crates/cobaltite-ir/src/sql.rs]
evidence: [tasks/T0273-source-literals-keep-bytes.md Result (design, step table)]
updated: 2026-12-23
---

## Brief

Step of T0273; the design and this step's scope, claims and tests are in tasks/T0273-source-literals-keep-bytes.md, Result, step S5. Keep scratch files in your own scratchpad subfolder.

## Time

## Log

- 2026-12-23 pm: created from the T0273 design.

## Result

## Notes for others
- 2026-12-23 06:35 pm note (from T0274 Open): when the source encoding differs from the NLS_LANG character set (Shift_JIS source, AL32UTF8 client), Pro*COBOL sends the source bytes as client bytes, so every non-ASCII character of a statement differs from Cobaltite's converted text; refuse that case (cite the Pro*COBOL/OCI page) as part of S5. Also test with T0253's JA16SJIS container (port 1522).
- 2026-12-23 pm note (from T0278): core util.rs now has decode_checked_kept (decoder that keeps the recorded codes) on branch t0278-literal-bytes-format; reuse instead of writing another.
- 2026-12-23 06:58 pm: narrowed per T0271 design: drop the escape plan; only fill Sql::codes in the IR from the recorded source codes, after T0290 (S3).
