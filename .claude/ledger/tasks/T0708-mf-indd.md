---
id: T0708
title: Micro Focus - INDD: ACCEPT from the external file
short: ACCEPT 读外部文件
state: review
worktree: ../koopa-rs-t0708-indd-outdd
branch: t0708-indd-outdd
priority: high
owner: runtime-engineer
size: M
estimate_h: 1.5
actual_min: 65
progress: 100
started: 2026-12-29 02:23
updated: 2026-12-29 04:34
depends: [T0710]
---

## Brief

Row e of the table in section 4 of tasks/T0692-mf-entcobol-four-directives.md (work, tests, page IDs; evidence in sections 1 to 3). UDI030 is split into the end of INDD and the R record of OUTDD.

## Cases

S = settings, I = run, N = compiled, J = Java. "Stops" = the run ends at the statement with a message. The final table: design/cases/mf-indd.tsv.

| # | Input | Expected | Page | Where |
| --- | --- | --- | --- | --- |
| 1 | ACCEPT without FROM, FROM SYSIN, by a mnemonic of SYSIN; INDD plain, "f", "f 80", "f 80 L", "f 80 R" | each reads the next record; SYSIN, 80 and L are the defaults | HRCDRHCDIR3O | I N J |
| 2 | ACCEPT FROM CONSOLE, SYSIPT, DATE; NOINDD | as without INDD | HRCDRHCDIR3O | I J |
| 3 | item shorter than the record | the first characters; the rest of the record is dropped, also for the next ACCEPT | HRLHLHPDF801 | I N J |
| 4 | item longer than the record | goes on with the next records | HRLHLHPDF801 | I N J |
| 5 | line shorter than the record; empty line | spaces after it, as READ of a line sequential file | HRCDRHCDIR3O (READ) | I N J |
| 6 | line longer than the record | as READ of such a line | as 5 | I N J |
| 7 | R: last record not complete | as READ of it | as 5 | I N J |
| 8 | file missing | stops with status 35 of OPEN: no FILE STATUS and no declarative can be given for it | HRCDRHCDIR3O (READ) | I N J |
| 9 | file empty; at its end; again after the end; its end within a long item | new point UDI078: refused at the statement; unguaranteed: what was not read keeps its value | none | I N J |
| 10 | called program, also with INDD: goes on in the same file; after CANCEL too | one external file for the run unit | HRCDRHCDIR3O | I N J |
| 11 | called program with another size or kind | refused at the call, as other EXTERNAL files (COBRT226) | HRCDRHCDIR3O; community 3605 | I N J |
| 12 | the file open as a SELECT too: INPUT; OUTPUT | both read on their own; as two files on one path | one_path | I N J |
| 13 | a file of the program with the same name (FD SYSIN EXTERNAL) | another file, no conflict of descriptions | none tells they are one | I J |
| 14 | two runs at once | both read all | one_path | N |
| 15 | mapped by dd_SYSIN, DD_SYSIN, SYSIN; set by the program before the first ACCEPT | found there | HRCDRHCDIR3O, BKFHFHNAMEU002 | I N J |
| 16 | zoned numeric, group, edited, reference modified, subscripted item; COMP; national, DBCS | bytes as they are; refused for COMP, national, DBCS as today | HRLHLHPDF801 | I J |
| 17 | CHARSET"EBCDIC": L is converted, R is EBCDIC | as other files | community 5056, 5074 | I N |
| 18 | up to level 12: fourth part A or E; without it A | taken where it is what the files do; R with A and L with E refused with CHARSET"EBCDIC" | cyadir | I |
| 19 | USE AFTER ERROR ON INPUT in the program | does not count for this file | none | I |
| 20 | programs which run on main | none change: INDD was refused at the statement | | |
| 21 | nested program | the same file | HRCDRHCDIR3O | I N J |

## Time

- 2026-12-29 02:23 → 02:50 runtime-engineer
- 2026-12-29 03:56 → 04:34 runtime-engineer (points a to e of T0710 included)

## Log

- 2026-12-26 17:59 pm: created from the split of T0692.

- 2026-12-29 03:01 runtime-engineer: written, not committed; `cargo check --workspace --tests` was clean before the last edits of tests and docs, the tests have no result yet. T0709 is written on top in the same worktree: the state of T0708 alone is the git object in /tmp/claude-1000/s/124976812947/scratchpad/t0708/saved/t0708.commit plus /tmp/claude-1000/s/124976812947/scratchpad/t0708/saved/t0708-new.tgz (new files); T0709 is /tmp/claude-1000/s/124976812947/scratchpad/t0708/saved/t0709.patch and the new files. Left: Unspecified.java, tests, warnings, merge of T0710, precheck.

- 2026-12-29 04:00 runtime-engineer: on 1fe893d96 (T0710 with 247fa695b), staged in the worktree and kept as `refs/keep/t0708` (6026ddce2); T0709 is e8185ad3b on 4d30350f2. First test run: interp `micro_focus_defaults` 12/12, cli `mf_indd` 0/11, `guide_directives` 8/9, interp `micro_focus_dialects` 31/32, java `micro_focus` 138/140. Causes seen: files of lines need `platform` (BKFHFHORGSS005), so tests and guide have to give a rule file; the compiled program does not print the line of assumed rules; Java panics in nest.rs:170 with ACCEPT by INDD; one message of a DBCS item. Then points a to e of review 2 of T0710 as a commit of their own.

- 2026-12-29 04:34 runtime-engineer: committed; precheck against 1fe893d96 ok on i-0cd464944c086fd77.

## Result

Commits in t0708-indd-outdd, on 1fe893d96: **3367e6989** (INDD) and **38f3dc39d** (points a to e of review 2 of T0710).

- INDD: `ACCEPT` without `FROM`, from `SYSIN` or its mnemonic reads the external file; run, compiled and Java. UDI078 is the end of the file (unguaranteed: the item keeps its value); UDI030 is OUTDD alone. Cases IND-01 to IND-23, page design/mf-indd.md.
- Lines (`L`) need `platform` in the rules, as READ does; a line longer than the record stops the run, as READ does.
- a: UDI076, UDI077, EXHIBIT, READY TRACE and a real rule file are tested compiled and in Java. Java now translates READY TRACE and RESET TRACE with NOTRACE, which it refused.
- b: the value after DIALECT"MF" has its old origin. c: the rule was corrected, not the words: `run.program-names` of a rule file holds after FOLD-CALL-NAME. d: the branch is removed. e: in option-effects.md, three languages.

Precheck of 38f3dc39d against 1fe893d96: ok (394 s): commit, text, check, clippy, rules, tests. rules checks 40, cli compile/guide_directives/mf_indd 57, interp 46, ir 4, java 146, llvm 2, rules lib 141, runtime 210; 0 failed. No golden or NIST run (no grammar change).

## Notes for others

- **Defect found, not corrected (MFD-32, state `defect`):** with `TRACE`, `READY TRACE.` with its full stop alone on a line is taken for a compiler directive (`readyTrace` in crates/cobaltite-grammars/kg/Directives.kg) and dropped without a word; without the full stop it is refused. Needs a grammar change.
- `ORGANIZATION RECORD SEQUENTIAL` of a SELECT is refused ("not supported"), though GUID-6B4CFA02 and GUID-C343BC7C of VC 11.0 ja name it. `ORGANIZATION SEQUENTIAL` runs.
- The page BKFHFHORGSS005, cited in rules and docs for the ends of lines, is in no edition of tests/pages/editions.tsv, so no case table can cite it.
