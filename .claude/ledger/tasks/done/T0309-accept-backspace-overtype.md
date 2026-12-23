---
id: T0309
title: "Research: what Backspace restores in overtype mode of an ACCEPT field (original value or the content before typing)"
owner: manual-researcher
priority: low
size: S
estimate_h: 0.5
actual_min: 13
progress: 100
started: 2026-12-23 11:29
finished: 2026-12-23 11:42
commits: [00568a121]
state: merged
worktree: ../koopa-rs-t0309-backspace-research (docs/evidence.md only)
branch: t0309-backspace-research
depends: T0302
claims: docs/evidence.md
evidence: T0302 re-review (tasks/T0302-dli-screen-texts-encoding.md Log): runtime screen.rs restores by position from the original value, so after a Delete shifted the text, Backspace shows EF twice; no manual page found yet for overtype Backspace
updated: 2026-12-23 11:42
---

## Brief

Find what MF (screen section ACCEPT, ADIS) documents for Backspace in overtype mode: does it restore the original value at that position, the content just before the typing, or a space? Search MF manuals (ADIS keys, ACCEPT UPDATE), SE 4.0 SP2, Visual COBOL ja. Record searches in evidence.md. If a page decides it, open an implementation task; if none, the current rule stays and the search is recorded.

## Time
- 2026-12-23 11:29 → 11:42 manual-researcher (13 min)

## Log

- 2026-12-23 pm: created from the T0302 re-review.
- 2026-12-23 11:30 manual-researcher: started; reference/ files live only in the main checkout (git-ignored), searched there.
- 2026-12-23 11:37 manual-researcher: found it. SE 4.0 SP2 uikeyc "Backspace Character" (pops the restore buffer; Delete, Clear to end of field, Clear field push into it; empty -> space/zero; insert mode pops the overflow buffer) and uiadcf "Auto-restore during backspace in replacement editing mode" (default 1: previously overtyped characters restored; 2: spaces). Same in VC 11.0 ja BKCICIADISS043 (function 14) and BKCICIADCFS023 (fetched, same hash as VC 8.0 copy). RM/COBOL 12 UG p. 213, 382: destructive backspace, padded with the prompt character. Progress 60% (evidence found; docs and commit left).

- 2026-12-23 11:42 manual-researcher: docs written (evidence.md en/zh/ja section mf-backspace-replace-mode; compatibility.md MF screen paragraph en/zh/ja citing uikeyc and BKCICIADCFS023 only, as BKCICIADISS043 is named by no test yet); reference README row + SHA256SUMS line for VC 11.0 ja BKCICIADCFS023; commit 00568a121. No cargo run (manual_pages not run; the cited BKCICIADCFS023 is named in crates/cobaltite-rules/rules/MF-run.toml). Progress 100%.

## Result

- Conclusion (MF, Adis): Backspace in replace mode moves back one character and puts there a character popped from the restore buffer (LIFO): the overtyped characters come back, not the value at ACCEPT start by position, not the prompt character. Delete, Clear to End of Field, Clear Field also push into that buffer; Clear Screen empties it. Empty buffer / invalid char: space (alphanumeric) or zero (numeric). Insert mode: Backspace and Delete fill the end from the overflow buffer (chars pushed out by inserts). ADISCTRL "Auto-restore during backspace in replacement editing mode" option 2: spaces.
- Evidence: SE 4.0 SP2 uikeyc (Standard Adis Key Functions: Backspace Character, Delete Character, Clear*, Insert Single Character), uiadcf (option text), uiadis (PIC 9(5) example); VC 11.0 ja BKCICIADISS043 (機能 14) and BKCICIADCFS023 (fetched, same bytes as 8.0); Object COBOL 4.1 uiadcf.
- Unclear in the manual: typing-over pushes into the restore buffer only per the option text; buffer size; whether moving to another field empties it; Retype pops "the restore buffer" though Backspace pushes to the retype buffer.
- Other vendors (context): RM/COBOL 12 UG p. 213/382 destructive backspace padded with the prompt character; Hitachi COBOL2002 3021-3-602-50 p. 256 does not say what remains. GnuCOBOL: as measured in tools/screens (not re-measured).
- Commit 00568a121 in t0309-backspace-research. Docs: docs/{,zh/,ja/}evidence.md, docs/{,zh/,ja/}compatibility.md, reference/README.md, reference/SHA256SUMS.

## Notes for others
- 2026-12-23 11:29 pm: dispatched from main 281986121 (research; evidence/docs edits in this worktree).
- 2026-12-23 11:42 manual-researcher → pm: please open an implementation task (runtime screen.rs, --dialect MF): restore buffer (LIFO; fed by overtyping, Delete, Clear to End of Field, Clear Field; emptied by Clear Screen), overflow buffer for insert mode (Backspace/Delete fill the end), space/zero when empty; refuse what the manual leaves open (buffer across fields) or state the chosen reading. Tests must name BKCICIADISS043 and BKCICIADCFS023; then compatibility.md may cite BKCICIADISS043 too. Also the edits went beyond claims docs/evidence.md to docs/compatibility.md (en/zh/ja) and reference/README.md + SHA256SUMS, as the dispatch note allowed; no running task claims them.
- 2026-12-23 11:43 pm: 00568a121 verified (docs/evidence/reference rows only); ready-to-merge; implementation split into T0320.
- 2026-12-23 12:16 pm: merged in batch 223 (main 9bf5f0934, 2976/0).
