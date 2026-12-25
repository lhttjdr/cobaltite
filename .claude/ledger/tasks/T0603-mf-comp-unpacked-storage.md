---
id: T0603
title: "COMP"UNPACKED" storage (RM bytes 00h-09h, sign 0Ch/0Dh)"
owner: runtime-engineer
priority: high
size: M
estimate_h: 3
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0603-mf-comp-unpacked-storage
branch: t0603-mf-comp-unpacked-storage
depends: T0594 T0597
claims: crates/cobaltite-rules options.rs (COMP texts ~4449/7136/7236), micro_focus_defaults.rs, interp numeric storage for COMP under UNPACKED
---

## Brief

Implement COMP"UNPACKED": one byte per digit 00h-09h, trailing sign byte 0Dh minus / 0Ch plus for signed items, none for unsigned (ldo1742952238637, BKCGCGRMDF, RM/COBOL UG 12 App. C pp. 461-462). Example: -731.24 S9(3)V99 -> 07 03 01 02 04 0D. Reword UDI016 to cover only reading an invalid sign or digit byte, and test that refusal at the default and a non-default level. Evidence: tasks/T0597-mf-comp-unpacked-printer.md (Result) and docs/evidence/micro-focus.md#mf-comp-unpacked-assign-printer (branch t0597-mf-comp-unpacked, 07d1ef498). Tests name the page IDs; docs en/zh/ja; compatibility table; Java same or refused before running.

## Time

## Log

- 2026-12-26 pm: created from T0597's Result.

## Result

## Notes for others
- 2026-12-26 00:47 pm: note: T0597 review scopes the COMP"UNPACKED" bytes to 2.3U2 on (UNPACKED parameter from 2.3U2; ED 2.2 names RM/COBOL 2.0 with plus 0Bh); "" spelling from ED 2.3U1, VC from 2.3U2.
- 2026-12-26 01:06 pm: dispatched from origin/main a480da89b.
