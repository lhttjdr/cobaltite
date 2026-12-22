---
id: T0211
title: MF size error without ON SIZE ERROR - keep the 3 documented cases, refuse the rest at run time
owner: runtime-engineer
priority: high
size: M
estimate_h: 1.2
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0211-mf-size-error
branch: t0211-mf-size-error
depends: [T0209, T0196, T0192]
claims: [crates/cobaltite-runtime/src/number.rs put (~558), MF-run.toml comp-5/truncation, interp/native arithmetic store paths, docs semantic-rules.md]
evidence: tasks/T0209-mf-size-error-without-on-size-error.md (Result: cases, pages, 9 proposed tests, evidence draft)
commits: []
updated: 2026-12-22
---
## Brief
Implement T0209: documented — (1) HOSTARITHMETIC DISPLAY/COMP-3/COMP-6 target, no float source, no **, no function, <=31 digits: cut high-order digits (HRCDRHCDIR8C); (2) COMP/BINARY/COMP-4 under TRUNC: cut to picture (PIC 99 COMP ADD 150 -> 63); (3) NOTRUNC/COMP-X/COMP-5 fitting the bytes: whole value. Everything else (NOHOSTARITHMETIC DISPLAY/COMP-3/COMP-6, TRUNC"ANSI" COMP, beyond bytes for NOTRUNC/COMP-X/COMP-5 incl. comp-5 = "wraps", HOSTARITHMETIC uncovered cases, float overflow, COMP directive) refused at run time only when the size error happens without ON SIZE ERROR. Interp, native and (MF where Java runs it) Java alike. Check NIST/golden MF expectations do not rely on the guess. Tests (9) with pages; docs en/zh/ja; evidence.md.
## Time
## Log
## Result
## Notes for others

- 2026-12-22 15:40 pm: dispatched (code only, box down; tests in the next approved round).
