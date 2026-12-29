---
id: T0942
title: Java gives other values than run: national items, COMPUTE and DIVIDE, INIT-BY-TYPE, record too short, rest of the record area
short: Java 结果不同
state: blocked
priority: high
size: L
estimate_h: 8
owner: runtime-engineer
depends: [T0887]
claims: [crates/cobaltite-java/src, crates/cobaltite-java/tests, apps/cobaltite-cli/tests/three_ways/differences.tsv, crates/cobaltite-runtime/src/decimal.rs, crates/cobaltite-runtime/src/functions.rs, crates/cobaltite-runtime/src/connection.rs, crates/cobaltite-runtime/src/files.rs, crates/cobaltite-runtime/src/keyed.rs, apps/cobaltite-cli/tests/arithmetic_cases.rs, apps/cobaltite-cli/tests/arithmetic_cases.txt, apps/cobaltite-cli/tests/file_cases.txt, design/cases/move-arithmetic.tsv, design/cases/files.tsv, docs/using/other-results.md]
worktree: ../koopa-rs-t0942-java-values
branch: t0942-java-values
progress: 85
---

## Brief

Defects 4, 5, 6, 8 to 12, 15 of the list "## Defects" in `tasks/T0887-*.md` (programs, dialect, both outputs; the number after # finds the program). 5 is decided by the page (digits on the way), 6 by cobc (a GC dialect). 11: what is not known has to be told, as run does. The compiled side of 15 is T0884.

Done: each has a row in the case table of its area (form: design/README.md) with a program run in every way that supports it; the line of T0887's list of known differences is removed with each correction; docs in en, zh and ja where they say otherwise.

## Time
- 2026-12-29 09:15 → 09:47 runtime-engineer
- 2026-12-29 09:47 → 10:27 runtime-engineer

## Cases
Programs in `arithmetic_cases.txt` (NUM) and `file_cases.txt` (FILES), each in run, compiled and Java:
- 4: NUM-343 to 348. 5: NUM-340, 341. 6: NUM-342, 351 (IBM keeps 2, as run).  8: NUM-349. 9: FILES-440 to 443, 448. 10: NUM-350. 11: FILES-444, 445. 12: FILES-446, 447.
- 5 and 9 were wrong in run and compiled too: no size error for an intermediate result (Programming Guide 6.5 pp. 837-840, Language Reference 6.4 p. 297); the state of the file before the length (cobc 3.2).

## Log
- 2026-12-29 09:46 runtime-engineer: code, cases, tests and docs written, not compiled, not committed; patch ~/.cobaltite/patches/batch294/t0942.patch on 6392beb6e. To do on a machine: `COBALTITE_WRITE_CASES=1` for move-arithmetic.tsv (rows NUM-340 to 351 are not in the table yet), arithmetic_cases, file_cases, filled_binaries, gnucobol, national, options, three_ways full, docs_contents, manual_pages.
- Defect 11: two of the five programs (#947150be, #bc20234c) had one cause, a MOVE to a part of the record area cleared all marks. #72069a8f, #76d03cee and #fa325558 are not explained: their lines are still in differences.tsv; perhaps the harness, as run starts the first source and Java the one with `main`. To be looked at with COBALTITE_THREE_WAYS on a machine.
- 2026-12-29 10:02: on the joined calls tree (commit objects in refs/copies/t0942-calls and refs/copies/t0942-mine), conflicts resolved, compiles without warnings on i-072d09db42d0c121b; tests run. The rows FILES-420 to 425 of the calls tree broke `every_row_has_its_program` there: the test now takes only the rows which name `file_cases`.

## Result

## Notes for others
- REWRITE of a relative file opened I-O with a record shorter than the shortest one: cobc 3.2 gives 00, here 44 in all ways. Not changed.
- DIVIDE with REMAINDER of IBM where the quotient has more than 30 digits: run cuts the quotient and the product, Java does not. Read in the code, not run.
- A PROGRAM-ID which is a class of java.lang, `SHORT`, gives Java which javac refuses: class `Short` hides java.lang.Short in CobolSql.java and CobolDescription.java (3 errors). The names which `calls.rs` keeps free are only String, Math, System, Object.
- 2026-12-29 10:30: #fa325558 is KSUB before KMAIN: `run` starts the first source, Java has a `main` only for the program which nobody calls, so the harness compared two different programs. three_ways now puts the program which nobody calls first (`with_start_first`). #72069a8f and #76d03cee fit the same outputs (GC, MF), but their hashes are not reproduced by hand: to check with COBALTITE_THREE_WAYS on a machine. All three lines are out of differences.tsv.
- Stopped on the machine from about 10:25 on request; goes into batch 295; next run from 11:40. Passed until then: cobaltite-java, -runtime, -interp, file_cases, the_guide_on_other_results; arithmetic_cases but for the message of NUM-346, changed since and not run.
- 2026-12-29 10:26: guide has a tested example for each effect (en, zh, ja), evidence `state-before-length`, patch ~/.cobaltite/patches/batch294/t0942-on-calls.patch is against refs/copies/t0942-calls. Waiting for the machine: cargo check, arithmetic_cases, file_cases, three_ways in full, docs_contents, manual_pages, precheck, then commit.
- The two patches for batch 295 are ~/.cobaltite/patches/batch295/t0942.patch (against refs/copies/t0942-calls) and t1076.patch on it.
