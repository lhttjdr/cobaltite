---
id: T0877
title: A point reached while running takes the policy of its own file, not of the first program
short: 设置按文件生效
state: running
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0877-policy-of-file
branch: t0877-policy-of-file
depends: [T0698]
started: 2026-12-29 01:56
claims: [the policy of a point at run time: cobaltite-interp, -llvm, -native, -java]
size: S
estimate_h: 2
actual_min: 0
progress: 0
updated: 2026-12-29
---

## Brief

docs/unspecified-behaviour.md, "Configuration": the policy of a point is that of the file of the statement. Run takes that of the first program: UCA001 `refuse` for `sub/**` and `measured` elsewhere, yet the CALL in sub/B.cbl is accepted; with the levels swapped it is refused (tried by T0873).

Places: `programs[0].unspecified` in cobaltite-interp (lib.rs, objects.rs, opentp1.rs), cobaltite-llvm and cobaltite-native; Java to be looked at. Every point which is decided while running, nested programs and copybooks included. Row "defect 4" of design/cases/unspecified-behaviour.tsv.

## Time

- 2026-12-29 01:56 → runtime-engineer (with T0698 in between)

## Cases

A.cbl in the root is the first program, sub/B.cbl the other file. Each case runs with `refuse` for A and the accepting level for `sub/**`, and the other way round. "Own" is the policy of the source file which has the statement; a nested program and a declarative have that of their file; a statement out of a copybook has that of the program which copies it, as only `encoding` of an `[[override]]` applies to a copybook.

| # | Point | Where the statement is | run | compiled | Java |
|---|---|---|---|---|---|
| 1 | UCA001 | program called from A | own | own (accepted: refused to compile, as today) | n/a: not a point there |
| 2 | UCA001 | program nested in B; copybook copied by B; declarative of B | own | own | n/a |
| 3 | UCA001 | A again, after B has come back | own of A | own of A | n/a |
| 4 | UCA002, UCA018 | B | own | own | n/a |
| 5 | UCA021 | INVOKE in a method of a class in sub | own | own | n/a |
| 6 | UCA040 | CALL in B | own | own | own (translated text) |
| 7 | UOO points of the class library | method in sub | own | own | n/a |
| 8 | UDI016 | arithmetic in B | own | own | refused altogether |
| 9 | UFI015, UFI033, UFI037, UFI038 | OPEN, READ, WRITE in B; EXTERNAL file of A and B | own of the program which runs the statement | same | n/a |
| 10 | UTP006, UTP028, UTP009 | CALL of OpenTP1 in B | own | not compiled | n/a |
| 11 | UTP008, UTP010, UTP011 | service program in sub, served | own of the service program | not compiled | n/a |
| 12 | run-time configuration, command line | no statement | first program | first program | n/a |

## Log

- 2026-12-29 02:52 runtime-engineer: code, tests, docs (en, zh, ja) and design written, uncommitted, on 631d65196; the first compile showed three findings, corrected and not compiled again. Waits for a place on machine C.
- 2026-12-29 03:55 runtime-engineer: T0698 d32de38a3 merged in, uncommitted work on it; UNS-017 set to ok, case table in the new form. cargo check of the workspace runs on i-0cd464944c086fd77; the new tests (policy_of_file.rs, opentp1.rs, xopen/mod.rs) have not run yet. Next: those, the tests of interp, runtime, native and java which are touched, commit, precheck against d32de38a3.
- 2026-12-29 04:06 runtime-engineer: first run of the new tests: all but one pass (353 passed, 2 failed: UCA040 in Java, where X"AF" and the unit test routines cannot be used, now with SQLPRC and not run again; a page of the case table, corrected). The tests of the touched crates run on i-08c0835d41f384824 (scratchpad d2.txt). Still uncommitted; to do: merge 3aca5b0c6, run, commit, precheck.
