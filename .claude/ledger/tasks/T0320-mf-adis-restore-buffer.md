---
id: T0320
title: "MF Adis: restore and overflow buffers for Backspace/Delete in replace and insert mode (screen.rs)"
owner: runtime-engineer
priority: medium
size: M
estimate_h: 2.0
actual_min: 0
progress: 5
state: running
started: 2026-12-23 11:44
worktree: ../koopa-rs-t0320-adis-restore
branch: t0320-adis-restore
depends: T0309
claims: crates/cobaltite-interp screen.rs (MF ACCEPT editing), screen tests, docs/compatibility.md MF screens
evidence: docs/evidence.md#mf-backspace-replace-mode (T0309); SE 4.0 SP2 uikeyc, uiadcf, uiadis; VC 11.0 BKCICIADISS043 (function 14), BKCICIADCFS023
updated: 2026-12-23 11:44
---

## Brief

T0309 found the MF rule: in replace mode Backspace moves left and puts back a character popped from a LIFO restore buffer (fed by overtyping, Delete, Clear to End of Field, Clear Field; emptied by Clear Screen; empty → space, numeric field → zero); in insert mode Backspace/Delete fill the field end from the overflow buffer; ADISCTRL option 2 puts spaces instead. screen.rs now restores the original value by position, which differs after Delete/clears, after cursor moves then overtyping, and in insert mode. Implement the buffers for MF; where the manual is unclear (buffer size, cleared on field change, Retype buffer name) refuse or document the reading taken. Tests naming BKCICIADISS043 and BKCICIADCFS023; then compatibility.md may cite BKCICIADISS043. Docs en/zh/ja.

## Time
- 2026-12-23 11:44 → (open) runtime-engineer

## Log

- 2026-12-23 pm: created from T0309 Needs.
- 2026-12-23 11:44 runtime-engineer: started; reading evidence and screen.rs.

## Result

## Notes for others
- 2026-12-23 11:43 pm: dispatched from t0309-backspace-research 00568a121.
