---
id: T0928
title: Micro Focus - NUMERIC of binary and packed items, class conditions in WHEN, SET TO FALSE, 88 of BLANK WHEN ZERO; EXIT SECTION and GO TO without a name in Java
short: MF 被拒绝的条件写法
state: blocked
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0928-mf-conditions
branch: t0928-mf-conditions
depends: [T0927, T0915]
claims: []
size: M
estimate_h: 5
progress: 70
---

## Brief
Defects of the audit T0899, by number in its task file ("## Defects", with pages and programs); rows in design/cases/control-flow.tsv. Defects 7, 8, 9, 10 and 12; the 7 rows which only Java refuses. Defect 6 is in T0915.
Every corrected row changes from `defect` to `ok` in run, compiled programs and Java, with neighbour rows. Micro Focus only, unless another dialect's manual says the same.

## Cases
control-flow.tsv: all former `defect` rows corrected (none left); new rows CTL-187 to CTL-201. mf-perform-type.tsv: Java marks, MPT-024 changed, MPT-025 new.

## Time
- 2026-12-29 11:33 → 11:45 runtime-engineer
- 2026-12-29 11:22 → 11:27 runtime-engineer

## Log
- 11:45: code, tests and docs written; NOTHING compiled or run (no machine), so not committed. Patch ~/.cobaltite/patches/batch295/t0928.patch on a7707779f.
- UDT068 (NUMERIC of a binary item beyond its PICTURE) registered; the browser search of the web is not done, evidence `mf-numeric-class-of-binary` says so.

## Result
Commands for the machine (M), through tools/dev/pool-run.sh M /home/demo/Workspaces/koopa-rs-t0928-mf-conditions '<command>':
1. `cargo check --locked --workspace --tests` (0 warnings)
2. `COBALTITE_WRITE_UNSPECIFIED=1 cargo test --locked -p cobaltite-java --test unspecified` and copy back Unspecified.java (three rows of UDT068 were written by hand)
3. `cargo test --locked --no-fail-fast -p cobaltite-cli --test control_cases --test unspecified`
4. `cargo test --locked --no-fail-fast -p cobaltite-java -p cobaltite-interp -p cobaltite-semantics -p cobaltite-ir -p cobaltite-rules`
5. `COBALTITE_GOLDEN=full cargo test --locked --release --no-fail-fast -p cobaltite-cli --test golden` (grammar changed)
6. `cargo test --locked --no-fail-fast -p cobaltite-cli --test three_ways` in full: decides not_yet.tsv (EXIT SECTION and GO TO taken out, PERFORM-TYPE narrowed) and whether differences.tsv needs a line for "left within another"
7. cobc 3.2: scratch t0928/{a,b,c}.cob (`WHEN NUMERIC`, `SET … TO FALSE`, `COMP NUMERIC`)
8. commit, then `tools/dev/precheck.sh a7707779f`
At the merge: the Java marks `no` of the MPT programs of T0929 in directive_cases.txt become wrong; T0941/T0942 change procedures.rs and statements.rs too.

## Added by the PM

"Review 1" of T0899, points 7, 8, 13, 14: rows which only Java refuses are defects; COBCH0379 and COBCH0658; programs which run today and would stop with defect 12 are named in the guide.
