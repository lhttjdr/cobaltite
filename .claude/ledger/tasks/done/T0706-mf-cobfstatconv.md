---
id: T0706
title: Micro Focus - COBFSTATCONV accepted, refused at the start of the run if the variable or CONVERTSTATUS is set
state: merged
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.7
actual_min: 9
progress: 100
depends: [T0689, T0690]
started: 2026-12-27 19:24
updated: 2026-12-27 20:43
claims: [crates/cobaltite-rules/src/options.rs, crates/cobaltite-runtime/src/outside.rs, crates/cobaltite-java/src/Cobol.java]
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0704-mf-directives
branch: t0704-mf-directives
---

## Brief

Row c of the table in section 4 of tasks/T0692-mf-entcobol-four-directives.md (work, tests, page IDs; evidence in sections 1 to 3). 

## Time

- 2026-12-27 19:24 → 19:28 runtime-engineer
- 2026-12-27 19:41 → 19:45 runtime-engineer (points of the review)
- 2026-12-27 19:48 → 19:49 runtime-engineer (two points of the second look)

## Log

- 2026-12-26 17:59 pm: created from the split of T0692.
- 2026-12-27 19:28 runtime-engineer: written, NOT COMPILED. T0706.patch goes from tree a149c63ed to 82916714e. The three patches applied in order on 88306ceba give that tree.
- 2026-12-27 19:28 runtime-engineer: COBFSTATCONV sets a flag of the program (Settings, IR, native meta; meta VERSION 34 → 35, to be renumbered at the merge if another task raised it). run and compiled refuse before the first statement if the variable is set, also by setenv of cobconfig, and at the statement of a program which sets it (fhstat 4.6.1 of Object COBOL 4.1). Java the same, but it does not read cobconfig.
- 2026-12-27 19:28 runtime-engineer: CONVERTSTATUS in extfh.cfg was refused by run and compiled with or without the directive; Java ignored it and now refuses it with the same words.
- 2026-12-27 19:28 runtime-engineer: rows of hashes.tsv which change, and why: COBFSTATCONV (taken, sets converts_file_status); every DIALECT of the mainframe whose first refused item was COBFSTATCONV: VSC23, VSC24, COBOL370 to 372, COB370 to 372, ENTCOBOL, OS390, now HOSTFD or INDD, and MVS, now FLAGAS"S"; a new row (none) converts_file_status, for the new field; the combinations after these. NOCOBFSTATCONV only where it comes after COBFSTATCONV. Not written by hand.
- 2026-12-27 19:28 runtime-engineer: MF.toml has page and place of the directive already; only a comment there changed.
- 2026-12-27 19:45 runtime-engineer: points of the review done, NOT COMPILED. T0706.patch goes from tree 77824c078 to 79146f76f.
- 2026-12-27 19:45 runtime-engineer: (1) COBFSTATCONV in `environment` of the description of the input is refused like the variable of the computer, in run, compiled and Java. Compiled programs and main in Java now ask after the description is read, so a description which cannot be read is told first, as in run. Other ways to set a variable: ENVIRONMENT-VALUE, SET by name and setenv of cobconfig were covered; none else found.
- 2026-12-27 19:45 runtime-engineer: (2) Java test file_status_conversion_without_main_hrcdrhcdir1w: a driver in Java calls run() without main, with the variable and with descriptions.
- 2026-12-27 19:45 runtime-engineer: (3) section "Converted file statuses (Micro Focus)" in docs/using/input/README.md (en, zh, ja); two_runs.rs converted_statuses_of_the_guide_hrcdrhcdir1w_hrflrhexfh0v runs its examples in the three ways and checks both messages.
- 2026-12-27 19:45 runtime-engineer: (4) table of option-effects.md: row for the description; Java programs translated separately; the reason for setenv (COBCONFIGJVM).
- 2026-12-27 19:45 runtime-engineer: rows of hashes.tsv: as named at 19:28, no others.
- 2026-12-27 19:49 runtime-engineer: the two points of the second look done (guide en, zh, ja; case hoststat with `false` in two_runs.rs), NOT COMPILED. T0706.patch renewed: from tree 77824c078 to ab7047a42.
- 2026-12-27 20:09 runtime-engineer: EC2, tree ab7047a42: options::dump differs in 196 options. All texts of both trees compared (13.5 million): direct changes only in COBFSTATCONV, HOSTNUMMOVE and HOSTNUMCOMPARE with "1" and "2", COMS85 and DIALECT"ANS85" (13 to 19 and 2.1 to 4.0 only), the mainframe DIALECTs, their lists, and the new field. Every other option differs only after DIALECT"ANS85", which is taken there now. No unexpected row.
- 2026-12-27 20:43 runtime-engineer: union of the lists on EC2 (tree ab7047a42): check 0 warnings; 14 library crates and 14 test targets of the CLI; 3 failures in all, all of them tests and corrected; those three and cobaltite-rules rerun green. No correction of its own. The patch has its rows of hashes.tsv; final tree 8ec9f92c2, equal to the worktree.

- 2026-12-27 21:43 pm: merged with batch 289, main 3d3c97cf4.

## Result

COBFSTATCONV is taken; a run is refused where the variable COBFSTATCONV (of the computer or of the description of the input) or CONVERTSTATUS names a converter. Tests: options.rs, outside.rs, interp and Java file_status_conversion_hrcdrhcdir1w_bkfhfhfstas007, compile cases cobfstatconv-mf, cobfstatconv-variable-mf, cobfstatconv-set-mf, cobfstatconv-described-mf, extfh-convertstatus-mf; Java without main; the user guide in two_runs.rs. Tested on EC2.

Limit: in Java a program translated separately is refused when it is called, not when the run starts (in option-effects.md). ENTRY is no gap: an entry point can only be called after the program itself (HRPGRHPROG03). Not reading setenv of cobconfig is right for the JVM (HRRTRHRTCF01).

## Review

2026-12-27 19:36 reviewer: **RETURNED**. The code is right as far as read, but for point 1; the rest is tests and docs. Nothing compiled.

1. One way is left in which it is ignored in silence: a description of the input with `environment = { COBFSTATCONV = "hoststat" }`. ACCEPT FROM ENVIRONMENT gives the program hoststat, but `refuse_status_converter` (outside.rs:47) asks only the environment of the computer, and so do compiled programs and Java: the statuses stay unconverted without a word. Refuse it there too, with a test, or say in the table of option-effects.md that only the computer's environment counts.
2. Java, the check in `run()` (procedures.rs:566) is not reached by any test: with a `main`, main refuses first, and the test only counts the calls in the source text. Two ways depend on it: a program translated separately, and the driver of unit tests (unit.rs). Run one with the variable set; tests/programs.rs:552 has a program started by Java code without main.
3. The user guide says nothing (docs/using/, en, zh, ja), though existing runs now stop: Java with CONVERTSTATUS in extfh.cfg, which it ignored before, and any run with the directive and the variable. Who is affected, the message, what to do (unset the variable, remove the line, or NOCOBFSTATCONV), with an example which a test runs. The paragraph "Where `extfh.cfg` is" of docs/using/input/README.md is near.
4. option-effects.md, table at #cobfstatconv (en, zh, ja): "Java do the same" and "Refused before the first statement" do not hold for a program translated separately, which is refused when it is called. Say so. For `setenv`, give the reason: COBCONFIG is for native COBOL, JVM COBOL has COBCONFIGJVM (HRRTRHRTCF01), which Java refuses.

The two limits of Java which the author names:
- ENTRY: no gap. An entry point can only be called after the program itself was (`isCalled`, HRPGRHPROG03), and that call makes the check and also guards every later setting of the variable. Correct the Result.
- `setenv` of cobconfig: by HRRTRHRTCF01 not reading it is right for the JVM, and the user guide says it. No refusal or warning needed, only point 4.

Checked and right: run and compiled ask after cobconfig is read; the servers of OpenTP1 have the check too; both ways to set a variable (ENVIRONMENT-VALUE and by name) go through `set_variable_of`; CONVERTSTATUS has the same words in Java as in run, also in other letters and before the first tag. Every way out of `Settings` to IR, native meta and dump has the new field. Not registered, so no level to test. MF.toml keeps COBFSTATCONV to the first line. No compile error found.
Expected rows of hashes.tsv: as named in the log, no others.

2026-12-27 19:48 reviewer, second look (tree 79146f76f): **PASS**, with two small points to do before the commit (no third look needed). By reading only; nothing compiled.

- Points 1 to 4 are done. The refusal for `environment` has the same words in run, compiled and Java, with tests in outside.rs, interp, a compile case, Java with and without main, and two_runs.rs.
- Order: no statement runs and nothing is displayed before the refusal. Before it, compiled programs now read the description and set up the MCS (with an address in COBALTITE_MCS they connect to it), as run does already; Java's main only parses the description. An unreadable description is told first, as in run. EXEC SQL without a description is still told after it.
- Guide: the test takes both messages and the three examples from en, zh and ja, and runs them in the three ways.

To do:
1. Guide, en, zh, ja: the sentence on `false` can be read as a way out while the variable of the computer is set. It is not: the run is still refused (the Java test has that case, hoststat with "unset"). Say that the variable of the computer counts all the same, and add `refuses(&with, Some("hoststat"), Some(&unset), of_variable)` to the test in two_runs.rs, as run and compiled have no test of it.
2. Guide, en, zh, ja: "A run which names one stops before its first statement" does not hold where a program sets the variable (refused at that statement) or for Java translated separately (refused at the call). option-effects.md has it right; limit the sentence or point there.
