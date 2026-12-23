---
id: T0320
title: "MF Adis: restore and overflow buffers for Backspace/Delete in replace and insert mode (screen.rs)"
owner: runtime-engineer
priority: medium
size: M
estimate_h: 2.0
actual_min: 14
progress: 100
state: review
started: 2026-12-23 11:44
finished: 2026-12-23 11:58
commits: [c1bf849e2]
worktree: ../koopa-rs-t0320-adis-restore
branch: t0320-adis-restore
depends: T0309
claims: crates/cobaltite-interp screen.rs (MF ACCEPT editing), screen tests, docs/compatibility.md MF screens
evidence: docs/evidence.md#mf-backspace-replace-mode (T0309); SE 4.0 SP2 uikeyc, uiadcf, uiadis; VC 11.0 BKCICIADISS043 (function 14), BKCICIADCFS023
updated: 2026-12-23 11:58
---

## Brief

T0309 found the MF rule: in replace mode Backspace moves left and puts back a character popped from a LIFO restore buffer (fed by overtyping, Delete, Clear to End of Field, Clear Field; emptied by Clear Screen; empty → space, numeric field → zero); in insert mode Backspace/Delete fill the field end from the overflow buffer; ADISCTRL option 2 puts spaces instead. screen.rs now restores the original value by position, which differs after Delete/clears, after cursor moves then overtyping, and in insert mode. Implement the buffers for MF; where the manual is unclear (buffer size, cleared on field change, Retype buffer name) refuse or document the reading taken. Tests naming BKCICIADISS043 and BKCICIADCFS023; then compatibility.md may cite BKCICIADISS043. Docs en/zh/ja.

## Time
- 2026-12-23 11:44 → 2026-12-23 11:58 runtime-engineer (14 min)

## Log

- 2026-12-23 pm: created from T0309 Needs.
- 2026-12-23 11:44 runtime-engineer: started; reading evidence and screen.rs.
- 2026-12-23 11:50 runtime-engineer: claims note: the MF editing code is crates/cobaltite-runtime/src/screen.rs (Form/Field) and crates/cobaltite-description/src/screens.rs (accept loop, OnScreen), not interp; only rules screens="micro-focus" (MF-run.toml) reach it, GC has its own screen/gnucobol.rs (unchanged). No other running/review task claims them.
- 2026-12-23 11:55 runtime-engineer: implemented Buffers (restore/overflow LIFO) in Form; typing over, Delete, clears push; Backspace replace pops restore, Backspace insert and Delete fill end from overflow; numbers: Digit entries with place, left of point only exact reversal. Refused (Reaction::Unsupported -> "not supported: ..."): entry pushed before entering the field (non-space), empty buffer after an earlier ACCEPT left non-space (OnScreen.adis_left), left-of-point other cases, clears of numbers, Delete in number with overflow. Readings documented: no size, multi-byte overtype as one entry, Undo keeps buffers, no retype buffer, ADISCTRL option 2 unavailable.
- 2026-12-23 11:57 runtime-engineer: EC2 cargo test -p cobaltite-runtime --lib screen 17/17, -p cobaltite-interp --test screens 16/16 + dli_and_screen_texts_in_source_encoding 8/8 (3 expected values in runtime unit tests changed per BKCICIADISS043: texts xCD /xCD8, encoding z EF  ). Docs compatibility.md + evidence.md en/zh/ja updated. Progress 75% (code+tests+docs done; check/manual_pages/commit left).

- 2026-12-23 11:58 runtime-engineer: EC2 cargo check --locked --workspace --tests: 0 warnings; cobaltite-rules --test manual_pages 3/3. Commit c1bf849e2. state review.

## Result

- Commit c1bf849e2 on t0320-adis-restore (on top of T0309 00568a121).
- Code: crates/cobaltite-runtime/src/screen.rs (Buffers, Piece, Field::put_back/fill_end, erase -> Result, Reaction::Unsupported), crates/cobaltite-description/src/screens.rs (OnScreen.adis_left carried between ACCEPTs, Unsupported -> "not supported: ..."). GnuCOBOL path (screen/gnucobol.rs) untouched.
- Tests: runtime unit tests backspace_takes_from_the_restore_buffer_bkciciadiss043, typing_over_fills_the_restore_buffer_bkciciadcfs023, the_end_is_filled_from_the_overflow_buffer_bkciciadiss043, backspace_in_numbers_bkciciadiss043, other_fields_and_earlier_accepts_bkciciadiss043; interp screens::restore_and_overflow_buffers_of_adis_bkciciadiss043. Changed expectations: texts (xCD , xCD8) and encoding test (z EF  ). Runs: runtime --lib screen 17/17, interp screens 16/16, dli_and_screen_texts_in_source_encoding 8/8, manual_pages 3/3, check 0 warnings.
- Not run: native compile tests (screens-keys-cut-shift-jis-mf uses the same keys as the interp test that passed; native shares cobaltite-description/runtime code), golden/NIST (no grammar change).
- Docs: compatibility.md MF screens paragraph (cites BKCICIADISS043, BKCICIADCFS023; readings and refusals listed), evidence.md bullet, en/zh/ja. Version table unchanged (screens stay ◐).
- Open: ADISCTRL option 2 not configurable (run reads no ADISCTRL); refusals stay until a page says whether field change / ACCEPT end empties the buffers.

## Notes for others
- 2026-12-23 11:43 pm: dispatched from t0309-backspace-research 00568a121.
- 2026-12-23 11:59 pm: c1bf849e2 verified (trailer, clean, no downstream wording, 9 files); edits outside claims (runtime screen.rs, description screens.rs) accepted, no overlap; review dispatched.
