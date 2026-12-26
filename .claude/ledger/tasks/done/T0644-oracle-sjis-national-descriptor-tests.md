---
id: T0644
title: "Permanent JA16SJIS tests for ansinchar and indminus2-ansi (T0561 ran them by hand)"
owner: procobol-engineer
priority: medium
size: S
estimate_h: 0.3
actual_min: 2
progress: 100
state: merged
worktree: ../koopa-rs-t0632-method4-indicators
branch: t0632-method4-indicators
commits: a44ec663d 0eb39a925
depends: T0561, T0623
updated: 2026-12-26 10:10
started: 2026-12-26 06:00
claims: apps/cobaltite-cli/tests/oracle_sjis.rs, apps/cobaltite-cli/tests/oracle/ansinchar*
---

## Brief

Both programs matched at port 1532 with literals in Shift_JIS, run and Java, by hand. Add them to oracle_sjis.rs, compiled programs too if the harness has them. Do it with the next Oracle task (T0632).

## Time

- 2026-12-26 06:00 → 06:01 procobol-engineer (1 min)
- 2026-12-26 06:02 → 06:07 reviewer (1 min, of 6 for five tasks)

## Log

- 2026-12-26 06:01 procobol-engineer: written, uncommitted, not compiled. Patch C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/procobol-280/T0644.patch, on top of T0645.patch. Blocked: needs EC2.
- 2026-12-26 06:09 procobol-engineer: review point done: no plus in the ROWS lines of method4ind-82a0.out; oracle/method4ind.out keeps it, as its .args has --dialect mf. In T0647-review.patch; time counted in T0647.
- 2026-12-26 10:10 procobol-engineer: tested on EC2 and committed as 0eb39a925 (vendor/oracle: a44ec663d). Numbers, found defects and time: T0649.

## Result

Four programs in apps/cobaltite-cli/tests/oracle-sjis (run, compiled, Java with and without orai18n.jar); PROGRAM_COUNT 75. The .out files are written by hand from the guides, to check in the first run.

- `ansinchar-82a0`: items with NATIONAL_CHARACTER 2 in characters, and without it in bytes; numbers in COMP and COMP-5 (T0643).
- `indminus2-ansi-82a0`: -2 for a LONG RAW of 32768 bytes, 4000 for a text of 2000 characters.
- `method4ind-82a0`: indicator 6 and SQLWARN1 for three characters in four bytes (T0632, T0645), COMP with the rules of IBM.
- `varchar-short-82a0`: a block and a VARCHAR, whole with the length field at 10, USQ096 with 5 (T0634).
- Most likely to differ in the first run: Java with the LONG RAW and with the VARCHAR given by a block.

EC2 commands (one run for the five tasks of this worktree; filter `test result|FAILED|panicked|error:|overflow|signal`):

1. `ec2.sh t0632-method4-indicators 'cargo check --locked --workspace --tests'`
2. `ec2.sh t0632-method4-indicators 'cargo test --locked --no-fail-fast -p cobaltite-rules'`
3. `ec2.sh t0632-method4-indicators 'cargo test --locked --no-fail-fast -p cobaltite-interp --test sql'`
4. `ec2.sh t0632-method4-indicators 'cargo test --locked --no-fail-fast -p cobaltite-java --test sql --test unspecified'`
5. `ec2.sh t0632-method4-indicators 'cargo test --locked --no-fail-fast -p cobaltite-cli --test compile sql'`
6. once 1 to 5 pass: `ec2.sh t0632-method4-indicators 'tools/oracle-test.sh'` (oracle and oracle_sjis)


## Notes for others
- 2026-12-26 04:40 pm: created from T0561.
- 2026-12-26 05:31 pm: dispatched from main 43bb80a51 in t0632-method4-indicators, code first without the box (batch 280).
- 2026-12-26 06:02 pm: written; review of the patches dispatched.

## Review

- 2026-12-26 06:07 reviewer: **MUST-FIX** (1), T0644.patch, by reading, nothing compiled.
  1. `apps/cobaltite-cli/tests/oracle-sjis/method4ind-82a0.out`, lines 1, 2 and 11: `ROWS +0000000000`, `+0000000001`, `+0000000000` have the sign of the Micro Focus rules. The program has no .args, so it runs with `--dialect ibm`, where DISPLAY of a PIC S9(9) COMP-5 has no plus: `ROWS 0000000000`, as in all programs of tests/oracle with that DISPLAY and `--dialect ibm` (method4.out, method4for.out, fetchvar.out). Drop the three plus signs, or show SQLERRD(3) through SHOWN-N.
  - The rest calculated by hand and equal: method4ind-82a0 (82A082A2, 6, 0, 0, -1, 99, WW); ansinchar-82a0 (3 of 4 characters, 4; 8 bytes into 3: one character, 8; RETURNED 4, 4, 8); indminus2-ansi-82a0 (-2; 4000 bytes, two characters and a blank in 5 bytes); varchar-short-82a0 (6, then USQ096 with 5 and 6). 71 + 4 = 75 programs.
- 2026-12-26 06:07 pm: one test fix sent back; then ready, no further review.
- 2026-12-26 06:09 pm: test fix reported (T0647-review.patch); ready for the EC2 round of batch 280.
- 2026-12-26 10:13 pm: re-review of the late fixes PASS; in the full test of batch 280.
- 2026-12-26 10:33 pm: batch 280 pushed, main df52d6b2f.
