---
id: T1217
title: "Micro Focus: a plain record sequential file with mixed WRITEs gets x"0A" before a record written without ADVANCING"
short: "Micro Focus：顺序文件混用 WRITE 时多写一个换行字节"
batch: 308
state: merge-queue
priority: high
size: S
estimate_h: 2
sprint: 306
from_sprint: 303
depends: []
claims: []
progress: 100
branch: t1217-plain-write
worktree: koopa-rs-t1217-plain-write
updated: 2026-12-31 19:35
kind: code
phases: [study, design, code, unit]
---

## Brief

studies/points-web/files-screens.md, item 5 (UFI052): the page has that only for PRINTER, a published run has none. Wrong bytes in files today, without a word and without a point. Table: ORGANIZATION, ASSIGN (PRINTER, disk), ADVANCING BEFORE/AFTER/0/PAGE, mixed order, ADV directive, run, compiled, Java. Beside it UFI042 (LINE SEQUENTIAL, AFTER 1 and AFTER 0; the COBOL for UNIX 5.0 page wins for that version).

## Time

- 2026-12-30 14:20 → 14:48 task-investigator (both tasks in one session)
- 2026-12-30 15:03 → 15:17 task-investigator (record format)
- 2026-12-30 15:58 → 16:15 feasibility-checker: check of the study, then internal-designer
- 2026-12-30 16:23 → 16:48 feasibility-checker as internal-designer, round 2 (both tasks in one session)
- 2026-12-30 16:51 → 16:59 feasibility-checker as internal-designer, round 3 (both tasks)
- 2026-12-30 17:09 → 17:44 coder, slices 1 and 2
- 2026-12-30 17:45 → 17:55 coder, words of review round 1
- 2026-12-31 13:03 → 14:51 runtime-engineer: merge, pool tests, controls, precheck (ended by the session)
- 2026-12-31 14:55 → 15:20 runtime-engineer: precheck, diagrams, submit code
- 2026-12-31 15:22 → 15:31 runtime-engineer: return of code round 3
- 2026-12-31 15:32 → 16:26 runtime-engineer: unit loop on d37fbf161 (one session restart)

## Where it stands

- d37fbf161 on t1217-plain-write, clean; code passed, unit submitted. Logs: selfcheck/T1217-logs/precheck.log, unit.log, tests.log.
- Next: unit review; tell the user the bytes change before the merge (see Result, Affected).

## Log

- 2026-12-30 14:48: study in studies/T1217.md, 275 lines of table, 18 points; the page decides: a WRITE without the phrase advances only to a list device; one value in MF-run.toml, tried with a rule file; UFI052 must go in the same batch (Java). Hand-over: decisions D1 to D5 of the study.
- 2026-12-30 15:02: feasibility-checker: study returned; record format is missing in the table (records of several lengths, mode V, VARYING), D6 for the PM; section 9 of the study.
- 2026-12-30 15:17: study extended by the record format: section 3a, D6, D7 (new, for the PM), 126 new lines of table (398 in all; run = compiled = Java in each), points P21 to P25. Submitted again.
- PM 2026-12-30 15:19, D7: slices 1, 2 keep the length of a short record written with the phrase; slice 3 (web search of published output first) then follows HRLHLHPDFC0E, the entire record area.
- 2026-12-30 16:15: study passed; design of slices 1 and 2 handed in, 71b3d8406 in t1217-plain-write: design/files.md, 38 rows FILES-1170 to 1209, FILES-422 and 424 now for variable format; programs with expected bytes in selfcheck/T1217-programs.txt; docs tests green. UFI052 stays for variable format.
- PM 2026-12-30: tell the user before the merge: Micro Focus reports which mix WRITE with and without the phrase change their bytes.
- 2026-12-30 16:48: design round 2 handed in: missing dimensions "makers of variable format" and "ASSIGN"; narrow rule; 60 rows; 7b5834ab6; docs tests green.
- 2026-12-30 16:59: design round 3: /dev/, LPT1 by either name, RECMODE alone (FILES-1230 to 1233), cells of 17 kinds x 5 orders from a run; 9aa8d6cf1; docs tests green.
- 2026-12-30 17:07: P34 (rows compared with their programs) and the web search in docs/evidence/micro-focus.md; ba452c219; docs tests green. Design finished, for the coder.
- 2026-12-30 17:35: code of slices 1 and 2 written, staged in the worktree, not committed: nothing of it has run but the docs tests (green). 63 programs in file_cases.txt, FILES-1231 and the guide each with a test of its own. For the pool: `selfcheck/T1217-logs/pool.sh tests | controls | precheck` (controls.patch: 15 conditions behind MUT, one build).
- Other than in the design: rows FILES-1225 to 1228 are `no` in Java (refused before the run, as the design says for other pairs; the programs had `yes`), 1197 and 1210 too (EBCDIC); the path is compared without `.` and `..`; `writeWhole(record)` where the record is as long as the area.
- Found, not changed:
  - Java, a fixed file of Micro Focus without any phrase, RECORDING MODE F, a record with OCCURS DEPENDING ON as long as the area: spaces behind it, run and compiled have the bytes of the area (`~/.cobaltite/scratch-moved/T1217/code/odo.cbl`: run `AAxxxxxxCCxxxxxx`, Java `AA      CC      `). `writes_whole_area` in java/src/files.rs asks only for shorter records. Wrong bytes without a word.
  - By reading, not tried: an EXTERNAL file on a device with records of 4 and 8, UFI052 unguaranteed: compiled writes 4 bytes of the plain record (the shape of the group is Print), run 8 (its own description).
  - By reading, not tried: OPEN EXTEND of an EXTERNAL file, written with the phrase in another program only, at an indexed file: Java can give 39 where run asks UFI046 (`is_lines_of_micro_focus` looks at the program which made the object).
  - A link to /dev/stdout by another name, or /proc/self/fd/1, is a file on disk where the output is redirected to one.
- 2026-12-30 17:44: hand-over to the code review. Local: `check --tests` of runtime, ir, interp, native, llvm, java, cli without warning or error; all tests of cobaltite-rules green (docs, design cases, pages, and the hashes of the options, two lines renewed). No program has run with the new code. Patch: `selfcheck/T1217-logs/code-written.patch`, staged on ba452c219. After the pass: pool.sh tests, controls, commit with the Changed-results lines, precheck.
- 2026-12-30 17:55: code review round 1 answered (points 1 to 6, P35, P36): words in compiled.md, unspecified-behaviour.md, compatibility README (en, zh, ja), files.toml with Unspecified.java; the guide test of compile.rs runs the example with --dialect MF. With `ASSIGN TO OUTF` as it stands the example stops at UFI027 for Micro Focus, so the page says to write "OUTF". Rows FILES-1234 to 1236. FILES-1235, compiled writes 4 bytes for 8: not one line, marked `wrong`, needs a task. The Java finding is T1258. No product code changed. Patch renewed, docs and rules tests green, check of cli clean; still nothing run.
- 2026-12-30 17:57: passed by reading; the half sentence on FILES-1206 is in the compatibility README (en, zh, ja), patch renewed.
- 2026-12-31 13:10: committed staged code 5c769b695; merged origin/main 118f80ca7 as cadcec251 (conflicts: union of file_cases.txt blocks, files.tsv rows, design/files.md sections, README/other-results en zh ja, evidence micro-focus.md; probes PROBE35 from main + PROBE36 same-line; ir files.rs import without IntoWithVarying). Local docs tests green (docs_contents, manual_pages, design_cases). Pool tests running.
- 2026-12-31 13:25: pool tests tests-1.log on cadcec251: file_cases 67/68 (FILES-1208 program had unquoted F, opened file "F"; row/matrix say literal f.dat: corrected test program 82575f082, no product code); docs+guide file_cases tests 7 ok; runtime 72 ok; rules 178 etc ok; ir 24 ok; java lib ok; java suites one red: files_and_calls external_file_with_one_advancing_program_ufi052 expected level fixture (now RECORDING MODE V) to run in Java with unguaranteed, but design says Java refuses variable-format EXTERNAL before run: test updated 1109c06f1. Rest of suite still running.
- 2026-12-31 14:15: targeted-1.log all green on i-0093dd7053ef96046 (FILES-1208 1/1; java files_and_calls 46/46 with the updated variable EXTERNAL test; hitachi_cases 1/1; usage_bytes 1/1; three_ways extra tests 9/9). Controls: MUT0 green, MUT1..15 red (MUT6 kills FILES-1227, the connector-WholeArea side; 1225 is already NextLine). Amended last commit 25e0e5ecc with Changed-results for the two compile fixtures and the rule. Precheck started base 118f80ca7.
- 2026-12-31 15:17: precheck of 25e0e5ecc against 118f80ca7 ok (1153 s; on i-0093dd7053ef96046), diagrams 14/0; the run of 14:40 had failed only for lack of disk (precheck-nodisk.log). Submitted at gate code.
- 2026-12-31 15:22 to 15:31: return of code round 3 answered in d37fbf161 (no product code): FILES-1237, 1238 pass in run, compiled, Java; words of P37 to P39; tests.log green.

- 2026-12-31 15:58: after a session restart: precheck of d37fbf161 against 118f80ca7 is whole and ok (1336 s); unit.log was cut after its first command (unit-cut.log), the unit commands run again on i-055ba96c4ac00b4df.

- 2026-12-31 16:26: unit run whole (43 binaries, 1539 passed, 0 failed, 6 ignored); unit submitted.

## Result

Branch t1217-plain-write, d37fbf161 (product code as 25e0e5ecc) (base main 118f80ca7). Logs: selfcheck/T1217-logs/precheck.log, tests-1.log, targeted-1.log, controls.log, diagrams.log.

Affected (other bytes than before; no message): Micro Focus dialects, run, compiled and Java.
- A record sequential file on disk of fixed format which has WRITE with and without ADVANCING in one program (also if the WRITE with the phrase is never executed), or an EXTERNAL file whose programs all describe it so. A WRITE without the phrase now writes the record area only: no x"0A" before it, and a short record has the rest of the area behind it (length of the longest record).
- plain, BEFORE 1, plain of records of 4: before "\nAA  BB  \n\nCC  \n", now "AA  BB  \nCC  ". Guide report (heading AFTER PAGE, two plain lines): before "\x0cHeading \nline 1  \nline 2  \n", now "\x0cHeading line 1  line 2  \n".
- EXTERNAL file of two programs, which stopped with UFI052, now runs; with UFI052=unguaranteed it now writes other bytes, without a warning.
- Unchanged: every WRITE with the phrase or none; variable format; LINAGE, REPORT, printer files; LINE SEQUENTIAL; EBCDIC; devices, /dev/, LPT1/LPT2; other dialects; a rule file with write-without-advancing = "next-line".
- What to do (docs/using/files.md, en zh ja): write AFTER ADVANCING 1 LINE in each WRITE, or assign to LINE ADVANCING FILE.
- A record written with the phrase keeps its own length (by choice, not yet the record area), so such a file can have records of two lengths.
- 2026-12-31 16:32 pm: unit PASSED (d37fbf161). Joined only together with T1298 (the lint), so that no file changes without a word.
