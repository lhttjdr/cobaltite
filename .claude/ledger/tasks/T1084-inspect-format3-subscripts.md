---
id: T1084
title: INSPECT TALLYING ... REPLACING evaluates its subscripts late
short: INSPECT 第三格式下标求值过晚
state: running
priority: high
size: S
estimate_h: 1.5
owner: runtime-engineer
worktree: ../koopa-rs-t1046-b295
branch: t1046-b295
depends: [T1054]
claims: [crates/cobaltite-interp]
progress: 60
batch: 295
---

## Brief

Found in T1054: X3.23-1985 VI-99 rule 15 (and RM/COBOL) say once, before the format 1 statement; we evaluate them late. MF and IBM pages to be named; run, compiled, Java; rows and tests.

## Log

- 2026-12-29 10:39 runtime-engineer: cobc 3.2 measured (default, ibm, mf, cobol85: one statement after the other, late). IBM p. 360 and HRLHLHPDF90C have "only once as the first operation in the execution of the INSPECT statement" for all formats, X3.23-1985 VI-99 rule 15 for this one. Written, not compiled: `add_tally_and_replace` in held.rs, test `inspect_tallying_and_replacing_iso_vi_99_ibm_p360_mf_hrlhlhpdf90c`, INS-014 to 018, guide (en, zh, ja), design, evidence. A function after REPLACING which depends on a counter is refused.
- 2026-12-29 10:50 runtime-engineer: example for REPLACING in the guide (en, zh, ja) with its test; the refusal names the pages of ISO and IBM too. Patch 3 made anew. Not compiled.

## Time

- 2026-12-29 10:34 → 10:39 runtime-engineer (writing; tests to come)

## Result

## Notes for others
