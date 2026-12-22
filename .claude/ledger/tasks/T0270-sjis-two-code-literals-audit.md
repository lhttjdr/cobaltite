---
id: T0270
title: "Audit: Shift_JIS codes with two encodings in source literals (X'8790' vs X'81E0') through decode, IR, interp, native, Java, SQL text"
owner: runtime-engineer
priority: high
size: XS
estimate_h: 0.3
actual_min: 0
progress: 0
state: running
worktree: none (read-only on main)
branch: none
depends: []
claims: []
evidence: [T0252 review doubt]
updated: 2026-12-23
---

## Brief

Read-only audit of main. A Shift_JIS source holds a literal with NEC special or IBM extended characters that have two codes in Shift_JIS/CP932 (e.g. X'8790' and X'81E0' for ≒, X'ED40'/X'FA5C' area). Source decoding to Unicode then re-encoding may give the other code. Trace where literal bytes are kept or re-encoded: core decode (T0258 decode_checked_with), IR literal values, interpreter MOVE/DISPLAY/WRITE, native, Java, EXEC SQL text sent to Oracle, CFG/DFD JSON. For each: are the original bytes preserved? Give a minimal program, file:line and a fix proposal with size. Which encoding table is used (WHATWG Shift_JIS vs CP932 vs JIS X 0208) and what the MF manual says about the source code page (page IDs). Write Result; no code, no commits.

## Time

- 2026-12-23 05:36 → (open) runtime-engineer

## Log

- 2026-12-23 pm: created.
- 2026-12-23 05:36 start: read-only audit on main.

## Result

## Notes for others
