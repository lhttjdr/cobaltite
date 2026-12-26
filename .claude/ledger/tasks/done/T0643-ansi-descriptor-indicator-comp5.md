---
id: T0643
title: "Pro*COBOL ANSI descriptors: an INDICATOR host variable of PIC S9(4) COMP-5 is refused"
owner: manual-researcher, then procobol-engineer
priority: high
size: S
estimate_h: 0.4
actual_min: 6
progress: 100
state: merged
worktree: ../koopa-rs-t0632-method4-indicators
branch: t0632-method4-indicators
commits: a44ec663d 0eb39a925
depends: T0561
updated: 2026-12-26 10:10
started: 2026-12-26 05:51
claims: crates/cobaltite-ir/src/sql.rs (ansi_number_host), CobolSql.java, interp/tests/sql/cases.rs, docs/using/input/sql.md
---

## Brief

Seen in T0561. The guide names only COMP (10.2, 10-3, 10-4), but on byte-swapped platforms (Red Hat x86_64, the downstream system) host variables are COMP-5, and the option COMP5 converts COMP. Check what the guides (all versions, platform guides, option COMP5) say for the other host variables of descriptors (VALUE, COUNT, LENGTH, RETURNED_LENGTH) too, then accept or refuse with the page.

## Time

- 2026-12-26 05:51 → 05:56 procobol-engineer (5 min)
- 2026-12-26 06:02 → 06:07 reviewer (1 min, of 6 for five tasks)

## Log

- 2026-12-26 06:01 procobol-engineer: read and written, uncommitted, not compiled. Patch C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/procobol-280/T0643.patch, on top of T0632-review.patch. Blocked: needs EC2.
- 2026-12-26 10:10 procobol-engineer: tested on EC2 and committed as 0eb39a925 (vendor/oracle: a44ec663d). Numbers, found defects and time: T0649.

## Result

**Accepted.** COUNT, the number of a VALUE, TYPE, LENGTH and the others in PIC S9(4) or S9(9), INDICATOR and RETURNED_LENGTH in PIC S9(4), each COMP or COMP-5, also COMP under MAKESYN "COMP-5" = "COMP" and under NOTRUNC, which were refused too.

- Pages: 10-4 and 10-5 name only COMP (8.1.5, 9.2, 10.2, 11.2, 19, 26 read, the same). Table 4-6 (4-12) has PIC S9(n) COMP-5 beside COMP, "byte-swapped integer", in every guide; the note before Table 14-2: "on byte-swapped platforms the option COMP5 governs the use of certain COMPUTATIONAL items"; Getting Started for Windows 8.1.6 to 10.2 (10.2, 2-2): COMP-5=yes makes COMP host variables COMP-5; 19c F.1.2 (GUID-5EBBE48C): MAKESYN.
- One line against: "If COMP-5=no: The precompiler ignores COMP-5 host variables" (Getting Started, 2-2). It holds for every host variable, and static ones in COMP-5 are taken here already.
- New refusal: an item without a sign (4-13, note 4: "Only signed numbers (PIC S...) are allowed"); it was taken before, and a NULL (-1) then stopped the run with "does not fit into".
- COMP with little-endian rules stays taken, as for static host variables: the item is read by its own USAGE.
- Code: `ansi_number_host` (cobaltite-ir/src/sql.rs), so run, compiled and Java. Tests: `ansi_numbers_in_comp5_10_4_4_12_f_1_2`; with a database oracle/ansivarmf.cbl and oracle-sjis/ansinchar-82a0.cbl.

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
- 2026-12-26 06:01 procobol-engineer: found, not changed (from the code, not run): with Micro Focus rules a number from SQL which a COMP-5 item holds but its PICTURE does not (10000 to 32767 in PIC S9(4) COMP-5, an indicator or a column) is refused as "does not fit into", since Repr::Wrapped checks the PICTURE (runtime/src/number.rs, put; description/src/given.rs). COMP-5 of Micro Focus holds what its bytes hold (HRLHLHCLANU943). It hits the downstream platform: worth a high task.
- 2026-12-26 06:02 pm: written; review of the patches dispatched.

## Review

- 2026-12-26 06:07 reviewer: **PASS**, T0643.patch, by reading, nothing compiled.
  - 10-4 read: the numeric values "must be declared as either PIC S9(9) COMP or PIC S9(4) COMP"; 4-13 note 4: "Only signed numbers (PIC S...) are allowed"; Table 4-6 has S9(n) COMP-5. So an unsigned COUNT or LENGTH, which ran before, is not valid by the guide; the refusal is before the run and names the form wanted.
  - COMP stays read by its own USAGE under little-endian rules, right in value. COMP-X is kept out. Expected values of the new test calculated by hand and equal, for IBM, Micro Focus and MAKESYN.
  - Known and loud, not silent: 10000 to 32767 in S9(4) COMP-5 under Micro Focus "does not fit into" (T0647).
- 2026-12-26 06:07 pm: review PASS; ready for the EC2 round of batch 280.
- 2026-12-26 10:13 pm: re-review of the late fixes PASS; in the full test of batch 280.
- 2026-12-26 10:33 pm: batch 280 pushed, main df52d6b2f.
