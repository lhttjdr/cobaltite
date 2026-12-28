---
id: T0991
title: Micro Focus - ACCEPT with TIME-OUT AFTER
short: MF：ACCEPT 的 TIME-OUT
state: blocked
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t0991-accept-time-out
branch: t0991-accept-time-out
depends: []
claims: [crates/cobaltite-ir screens, runtime screens, docs/using/screens.md]
progress: 80
batch: 294
---

## Brief

TIME-OUT AFTER of ACCEPT; docs/using/screens.md says not yet. Evidence and expected result: ~/.cobaltite/patches/examples/micro-focus.tsv (column 7) and tasks/T0965. Try it on the newest build first. Pages cited by a test are mirrored to reference/ first.

## Log

- 2026-12-29 07:50 Table of 74 rows (ATO-001 to 074) and page written, uncommitted: design/accept-time-out.md, design/cases/accept-time-out.tsv. No code. By the old binary the phrase is refused in run and compile; `X"AF"` with "6" too.
- Found beside it: the terminal answers "late" for a limit of 0 without a look at waiting keys (cobaltite-console, key_within); `check --strict` warns about the page's own example ("does not have this screen phrase without WITH").
- Two new points proposed: CRT STATUS at a time-out (stops at the time-out only), two phrases with a time. Both without a value, as all points of the screen.
- The page links the anchor of 141b09210, which must be merged first.
- 2026-12-29 08:24 Table corrected by review 1 (83 rows: 62 ok, 15 refused, 6 no-test; the states hold only after the tests ran), page rewritten, code, tests, guide docs/using/screens.md (en, zh, ja) and three points USC048, USC049, USC050 written. NOT compiled, no Rust test run; `precheck.py text` finds nothing. Saved: ~/.cobaltite/patches/T0991.patch, to apply on 13ddc242c (branch t0991-accept-time-out: 6297cc619 of batch 293 with 141b09210 merged in, docs only).
- 2026-12-29 08:20 By mistake precheck.sh was started on the devbox in a throwaway worktree, and its `cargo check` ran about 3 minutes until it was stopped; it gave no result. Worktree and its target are deleted.
- To run on a machine: `cargo check --locked --workspace --tests`; `-p cobaltite-interp --test screens_time_out --test unspecified_screens --test screens --test screens_gnucobol`; `-p cobaltite-console`; `-p cobaltite-runtime`; `-p cobaltite-description`; `-p cobaltite-parser --test dialects --test diagrams --test gnucobol_words --test issues`; `-p cobaltite-semantics`; `-p cobaltite-java --test unspecified` (Unspecified.java was changed by hand); `-p cobaltite-rules`; `-p cobaltite-cli --test check_for --test flow_trace --test compile` (screens-*). Grammar changed: `COBALTITE_GOLDEN=full cargo test --locked --release -p cobaltite-cli --test golden --no-fail-fast`; diagram overview only if it changes; precheck.sh 13ddc242c.

## Time

- 2026-12-29 07:42 → 2026-12-29 07:50 runtime-engineer
- 2026-12-29 08:05 → 2026-12-29 08:27 runtime-engineer (with T0989)

## Result

Written, not compiled, no test run. Waits for a machine.

Affected (docs/using/screens.md, en, zh, ja):
- Programs with TIME-OUT were refused as a whole and now run; they stop at a time-out with CRT STATUS (USC049) and, with a new start at each character, at a key which enters none (USC050).
- `BEFORE TIME 0` of the window syntax: a key which was typed before is now read; the ACCEPT ended without a look at it. No setting for the old way.
- `check --strict`: no message any more for TIME-OUT without WITH, a new one for TIMEOUT without AFTER.

Open: BEFORE TIME given twice still takes the last one without a word (as before; no page looked up for it). No tests: insert mode and half a kanji at the time-out, data flow and graph of the phrase, TIMEOUT below 1 of GnuCOBOL, the word as a name by level.

## Notes for others

- 2026-12-29 07:35 manual-researcher: evidence is in commit 141b09210 in t0997-mf-research (worktree koopa-rs-t0997-mf-research), docs/evidence/micro-focus.md#mf-accept-time-out.
  Cases to pin (HRLHLHPDF801 unless said otherwise):
  - +10: ends 10 seconds after the start although characters came at 5; the item has these characters; ON EXCEPTION is executed.
  - 0 with keys waiting: no time-out; 0 without: a time-out at once.
  - a negative value: no time-out.
  - Enter before the time: NOT ON EXCEPTION. ON ESCAPE as ON EXCEPTION. No phrase: the program goes on.
  - FULL and REQUIRED do not hold the ACCEPT.
  - X"AF" function 1 with "6" and 14 (tenths) or 15 (reset at each character): executed, or refused with these pages (uiadis of Server Express 4.0 SP2).
  Not told, for a registered point: CRT STATUS after a time-out; only that key 1 is not "0" (HRLHLHPDF205).

### PM, 2026-12-29

Research accepted (141b09210). CRT STATUS after a time-out is a registered point.

## Review 1 (RETURN)

T0991, case table of ACCEPT TIME-OUT: **RETURN**, for points 1 to 4. Checked against the pages and the code; the "now" states also with small runs of the older main binary.

**Proposals**
- (1) Zero with a key waiting: **yes**. HRLHLHPDF801 (ED 2.1 en): "no timeout occurs if characters are waiting". That Tab, Enter or F3 also count is ours, as ATO-021 says.
- (2) Every key restarts the time: **no**, see point 1.
- (3) `keys` that run out are a time-out: **yes**, as a rule of ours that the guide states. See point 3.
- (4) `X"AF"` "6" with 14 or 15: **yes**, uiadis (SE 4.0 SP2, OC 4.1). HRLHLHPDF801 allows such calls before or after an ACCEPT. I found no time-out text in the Adis pages of VC 11.0 (BKCICIADISS), so keep the edition in the source.
- (5) ADISCTRL not read: **yes, if the guide says it**. The run is silent. Today only docs/dialects/compatibility/screens.md:75 says it, about Backspace.
- (6) Java refuses: **yes**. It says "not supported in Java: ACCEPT on the screen" today.
- (7) Two points without a value: **yes, both**. ATO-043: HRLHLHPDF801 has the keys "updated", HRLHLHPDF205 has no row for a time-out. ATO-015: the diagram repeats the options (`...`), and no rule speaks of one given twice.

**Must fix**
1. ATO-050 and the decision "The later page counts" are wrong. HRLHLHPDF801 itself has both: "a new keyboard action" and, in its example, "each time a new character were entered". The newest page, BKCICIADCFS023 (VC 11.0 ja), option 33, also says a character, under a heading about keystrokes. So a character restarts the time. For Tab, Left, Backspace or a refused key the pages disagree: make it a registered point, raised at that key in reset mode, as USC004 is. Add BKCICIADCFS023 to the evidence and to ATO-056.
2. ATO-001 has to say whether `CONSOLE IS CRT` is there. By the syntax rule, without it and without AT, WITH, FROM CRT, MODE IS BLOCK or EXCEPTION, the statement is format 1. The code takes any screen phrase as format 5 (`is_for_screen`, cobaltite-ir/src/screens.rs:134). Make two rows; the second is a choice of ours. ATO-072 needs the same: the diagram has the phrase only after WITH, so only the example supports "no message".
3. Missing row: the list `keys` has no entry for this ACCEPT (`keys = []`). Today that is an error ("has 0 values of `keys`, but this ACCEPT is another one"). It must stay one and not become a time-out like `""`.
4. ATO-056 and ATO-063 rely on "the guide", but docs/using has no page for the screen. Name the page (en, zh, ja) and its tested example: options 32 and 33 are not read, `X"AF"` sets them, `keys` that end are a time-out, `now` stays.

**Minor**
5. The design says BEFORE TIME stays as it is, but ATO-074 changes it for 0. Correct the page and tell it under "Affected".
6. Missing rows: zero when only a key release or a resize waits (`poll` answers true, then `read` blocks, cobaltite-console/src/lib.rs:140); strict mode for `TIMEOUT 10` without AFTER (no message about AFTER today); TIME-OUT in a window of the window syntax and with the directive MS; the Adis restore buffer after a time-out; ACCEPT FROM ESCAPE KEY after one, or "does not apply".
7. ATO-064 is `no-test`, but cobaltite-interp/tests/screens.rs:401 tests its BEFORE TIME half. Split the row.
8. "Now" is right where I ran it: the phrase is refused as not supported in ATO-001, 004, 010, 015, 016 and 027; ATO-011 and 012 are "Incomplete parse".

### PM decision, 2026-12-29 (after review 1)

The proposals of the reviewer are accepted. A character restarts the time in reset mode; for Tab, Left, Backspace or a refused key it is a registered point, raised at that key. Code may follow the corrected table without another review of it.
