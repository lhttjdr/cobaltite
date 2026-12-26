---
id: T0645
title: "Pro*COBOL Method 4: a FETCH that cuts a text sets no SQLWARN1, and gives no sign without an indicator"
owner: procobol-engineer
priority: high
size: S
estimate_h: 0.4
actual_min: 5
progress: 100
state: merged
worktree: ../koopa-rs-t0632-method4-indicators
branch: t0632-method4-indicators
commits: a44ec663d 0eb39a925
depends: T0632
updated: 2026-12-26 10:10
started: 2026-12-26 05:56
claims: as T0632, same agent
---

## Brief

Seen in T0632 (its Notes for others), from the code only. A silent cut. Read what the guides say of SQLWARN(1) and of truncation in Method 4 and with descriptors (also the ANSI descriptors of T0561), compare with the static FETCH, then set it in run, Java and compiled programs; Oracle test with double-byte data; docs en/zh/ja.

## Time

- 2026-12-26 05:56 → 06:00 procobol-engineer (4 min)
- 2026-12-26 06:02 → 06:07 reviewer (1 min, of 6 for five tasks)

## Log

- 2026-12-26 06:01 procobol-engineer: written, uncommitted, not compiled. Patch C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/procobol-280/T0645.patch, on top of T0643.patch. Blocked: needs EC2.
- 2026-12-26 10:10 procobol-engineer: tested on EC2 and committed as 0eb39a925 (vendor/oracle: a44ec663d). Numbers, found defects and time: T0649.

## Result

- A FETCH of Method 4 which cuts a text sets SQLWARN0, SQLWARN1 and SQLSTATE 01004, and WHENEVER SQLWARNING acts (10.2, 8-8, 8-9, Table 8-4 on 8-23), as a static FETCH.
- No address in SELDI: the rules of a host variable without an indicator, by the same function (`cut_refused`, `cutRefused`): refused with MODE=ORACLE (4-20 against 5-5), cut with the warning with DBMS=V7 or V8 (7-4), refused there with FOR :n (8.0.5, 10-6). Before, the text was cut silently.
- Found in the same place: a NUMBER longer than its buffer of characters lost its last digits. It is now written shorter, as for a host variable (12.2, 4-8: 123456789 in 6 is 1.2E08), or refused where the guides do not show the form.
- ANSI descriptors (T0561) and GET DESCRIPTOR set SQLWARN1 already: read in the code, no change.
- Tests: `oracle_method_4_cut_text_warns_8_8_8_9_4_20` (double-byte text; both rule sets); with a database oracle/method4ind.cbl and oracle-sjis/method4ind-82a0.cbl.

EC2 commands (one run for the five tasks of this worktree; filter `test result|FAILED|panicked|error:|overflow|signal`):

1. `ec2.sh t0632-method4-indicators 'cargo check --locked --workspace --tests'`
2. `ec2.sh t0632-method4-indicators 'cargo test --locked --no-fail-fast -p cobaltite-rules'`
3. `ec2.sh t0632-method4-indicators 'cargo test --locked --no-fail-fast -p cobaltite-interp --test sql'`
4. `ec2.sh t0632-method4-indicators 'cargo test --locked --no-fail-fast -p cobaltite-java --test sql --test unspecified'`
5. `ec2.sh t0632-method4-indicators 'cargo test --locked --no-fail-fast -p cobaltite-cli --test compile sql'`
6. once 1 to 5 pass: `ec2.sh t0632-method4-indicators 'tools/oracle-test.sh'` (oracle and oracle_sjis)


## Notes for others
- 2026-12-26 05:42 pm: created from T0632; batch 280.
- 2026-12-26 06:02 pm: written; review of the patches dispatched.

## Review

- 2026-12-26 06:07 reviewer: **PASS**, T0645.patch, by reading, nothing compiled.
  - SQLWARN0/1 and 01004: 8-8, 8-9. Same path as a static FETCH, reset per statement, Rust and Java equal.
  - No address in SELDI with MODE=ORACLE: the guide has no sentence for Method 4. 4-20 (error) and 5-5 (no error) contradict each other for a missing indicator, so the refusal is the one a static FETCH has. It hits only a text which is really cut; Sample 10 sets SELDI for every item. It does stop a program which leaves SELDI 0 and lives with the cut, and there is no level to accept it, as for the static FETCH: not a point of this patch.
  - NUMBER too long for its buffer: 123456789 in 6 is 1.2E08 (4-8); fractions which do not fit are refused, before they were cut silently. Sample 10 sizes the buffer by PRECISION + 2, so it is not hit.
  - Expected values of the new test calculated by hand and equal.
- 2026-12-26 06:07 pm: review PASS; ready for the EC2 round of batch 280.
- 2026-12-26 10:13 pm: re-review of the late fixes PASS; in the full test of batch 280.
- 2026-12-26 10:33 pm: batch 280 pushed, main df52d6b2f.
