---
id: T0887
title: Every test program runs in run, compiled and Java, and all that can be seen is compared
short: 三种方式自动对比
state: ready-to-merge
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0887-three-ways
branch: t0887-three-ways
depends: []
claims: [a new test file of cobaltite-cli and its list of exceptions]
size: L
estimate_h: 5
actual_min: 199
started: 2026-12-29 01:24
progress: 100
updated: 2026-12-29 06:14
---

## Brief

The audits of 2026-12-29 (T0869) found defects that no test saw, because a program was tested in one of the three ways only, or the exit status was not compared.

- One runner: takes COBOL programs with their input, runs them with `run`, compiled and as Java, and compares output, messages, exit status and every file written, byte for byte. A difference fails the test; no expected result is needed.
- Fed by the programs the repository already has: those in the test files, testdata, call_cases, NIST. New ones are picked up without being registered.
- What one way refuses as "not yet" is a line in a list with its reason and task; a line that is no longer true fails the test. No difference in result is ever listed there: it is a defect, noted under "## Defects" in this file with program and outputs.
- Then generated programs: the statements times their operand kinds (usage, sign, size, group, table element, reference modification, EXTERNAL, LINKAGE) from a fixed seed; crates/cobaltite-java/tests/random.rs is a beginning. For GnuCOBOL dialects cobc may be compared too; never a compiler of IBM, Micro Focus, Fujitsu or Hitachi.
- Fast enough for the full test of a batch (programs bundled, about 2 minutes on 32 cores), and a small sample in the normal test.
T0882 changes the harness of the cobaltite-java tests (exit status): do not edit that file.

## Time
- 2026-12-29 01:24 → 2026-12-29 02:52 runtime-engineer (88 min)
- 2026-12-29 03:34 → 2026-12-29 04:43 runtime-engineer (69 min)
- 2026-12-29 04:46 → 2026-12-29 05:06 runtime-engineer (after review 1)
- 2026-12-29 05:07 → 2026-12-29 05:29 runtime-engineer (full run, tables; with T0953)

## Design
- **Programs**: `three_ways/corpus.rs` reads every `tests/*.rs` of all crates with `syn` and follows each `#[test]` with the values known from the text (literals, `format!`, helper functions of the file and its modules, closures, loops over lists). A text with a PROGRAM-ID which reaches something outside of the file is a program; lists of them run together; the dialects are those named on the way. Nothing is registered. Programs in files (`tests/**/*.cbl`, `*_cases.txt`) come next to them. NIST has its own comparison of `run` and Java reports (nist.rs) and stays there.
- **Fast**: the grammars take 0.65 s of each command, everything else about 0.2 s for all three ways. One worker process per CPU loads them once, analyses in process as the command does, forks for `run`, clang -O0 against the shared runtime, `javac` in a JVM which stays, a JVM of its own for each program (so its real exit status is seen). What differs is run again with the three real commands, and only what those show is a finding. A few programs always go through the real commands.
- **Compared**: standard output, standard error (without the note on assumed rules), exit status, the files in the folder. What is not the same in two runs of `run` is left out and counted.
- **Not yet** (`not_yet.tsv`): way, part of the message, reason. A refusal whose message fits no line fails, a line which nothing needs fails.
- **Messages** (`messages.tsv`): way, part of run's message, part of the way's, why.
- **Known defects** (`differences.tsv`): way, id of the program (`file::test#hash`), cause. One which no longer differs fails.
- Default: a sample; `COBALTITE_GOLDEN=full`: all.

## Defects
From 26695 programs of the tests and 7711 generated ones (all of them in the workers; the 236 programs of the tests that differ in more than messages were run again with the three real commands: 230 differ there too; of the 142 generated ones 61 were run again, all differ). Expected is what `run` does, unless said. A program is found by its hash in `apps/cobaltite-cli/tests/three_ways/differences.tsv` of the branch, where each line has its cause. Known before, not counted: T0869 defect 2 (14 generated: `goback-giving`), 17 (6: #9aa3cf82, #90181e5c), T0894 defects 6 (#fde86296, #3d2d2f09) and 7 (#00d4ba7b), T0899 defect 5 (#d36ace9d).

### Silent wrong result, Java
1. **The first program has parameters and gets none** (103 programs, all dialects). `LINKAGE SECTION. 01 P PIC X(9). PROCEDURE DIVISION USING P. DISPLAY P. GOBACK.` started alone: run "P is used, but the program was called without it", 3; Java shows 9 spaces, 0. #cef79bc8
2. **The first program has RETURNING** (10). `PROCEDURE DIVISION RETURNING L. MOVE 'A' TO L. EXIT PROGRAM.`: run "gives back L with RETURNING, so it has to be called by another program", 3; Java 0. #643517c8
3. **The check that an item has a number is missing in some places** (45). An item without VALUE, or with a space, in an arithmetic statement or relation: run "C does not have a valid number in it, but X"20"" (163), 3; Java 0. #da0db70a MF, #a812f7f7 IBM, #e4ef9227 IBM, #2562cbb2 MF.
4. **National items**: `MOVE ZERO TO N IF N = ZERO AND N NOT = SPACE`: Y, Java N (#84a510c9); `N IS ALPHABETIC`, `ALPHABETIC-LOWER`, `NUMERIC`: Y, Java N (#8529b950, #756b7c9e, #c9db33af, 3 generated); `INSPECT N TALLYING K FOR LEADING SPACES` of ' ab': 01, Java 00 (#7c4fa50b); `N(4:2)` of N(4) is not refused (#f9249a2f); MOVE ZERO to N(2:2), and its comparison (2 generated).
5. **COMPUTE N = A * A / A / A ON SIZE ERROR**, A = 18 nines, IBM: run SE and 0, Java 1.00 (#2436e671). To decide by the page which is right: the number of digits on the way.
6. **DIVIDE SV BY 7 GIVING TV REMAINDER R**, TV PIC 9(3)PP, SV 1234.50, GC: run +534 (the quotient as it is stored, 100), Java +2. cobc tells which. `generated::GC divide-remainder display-scaled`
7. EXITPROGRAM directive: right with 247fa695b (seen by the tool, its lines are gone).
8. **INIT-BY-TYPE**: the first value of an index-name is another one (#e5098721, #7aa365ca).
9. **A record too short by its OCCURS DEPENDING ON, the file not open**: status 48 for 44 (#0fe002ab, #89c8f8d1).
10. **COMP-5 with SYNCHRONIZED without VALUE**, GC: 0000 where run has other bytes (#3699ece0).
11. **The rest of the record area after a shorter record**: R moved to W, second CALL: run shows nothing for W (undefined), Java `ABC   ` (#76d03cee, #72069a8f); run stops at R, Java goes on (#bc20234c, #947150be); Java stops, run does not (#fa325558).
12. **DISPLAY .. UPON ENVIRONMENT-VALUE of a text with X"00"**: neither ON EXCEPTION nor NOT ON EXCEPTION; run EXCEPTION (#67bef05d).
13. **BY VALUE to a parameter which is described without it**: run refuses at the CALL, Java 0 (#854e5c6b, #2bc2f585).
14. **USE FOR DEBUGGING**: 14 programs which run refuses at the start (several for one name, together with ALL PROCEDURES, a data item for IBM, an item in it which is not supported): Java translates them without a word (#24ea6686, #66a94252).
15. **GOBACK GIVING of an item with spaces**: run 163, compiled ends with 32, Java with 0 (#de2ad4d4). The compiled side is T0884's area.

### Crashes (found by the second session)
36. **`cobaltite java` panics**, crates/cobaltite-java/src/areas.rs:720 "it is in a group of the area": an elementary item of level 01 whose area is needed. Smallest: `01 X PIC X(8) VALUE "old". ACCEPT X FROM ENVIRONMENT NM ON EXCEPTION .. DISPLAY W X.` (#eb1c0554, 10 of these, and tests/compile/environment-undefined-mf.cbl), and `PROCEDURE DIVISION USING Q RETURNING P` with P 9(4) (#ce012400, #ada961f0, #488e67b4; 9). 20 programs, all MF.
37. **`cobaltite java` panics**, crates/cobaltite-java/src/sharing.rs:94 index out of bounds: `01 L GLOBAL PIC X(4).` in the LINKAGE SECTION, `SET ADDRESS OF L` in a contained program (#d7bb4b76).
38. **run, compile and java overflow their stack**: `01 A. 02 B PIC 9 OCCURS 1 TO 5 DEPENDING ON A.` (#c6b5ad3a, #e53ee0b3): the size of A depends on A.

### Java stops or does not compile, where run goes on
16. **An item with P in its PICTURE compared with a text or in EVALUATE**: `IF TV = SPACES`, TV 9(3)PP: `Cobol.digits(tv, 3) + "00".isEmpty()`, parentheses missing (#69c925a9, #7d82df4d, 16 generated).
17. **An index-name in a TYPEDEF used twice**: the variable is defined twice (#76ea2bf9, #82deab9b, #1920ee3d).
18. **SET of a level 88 of a FILLER**: `g.filler` does not exist (#a26c1796).
19. **An item for a parameter of a prototype which is a pointer**: String and long (#88599256).
20. **A lone carriage return in a line**, GC: copied into a comment, so the rest is code (#75a55fbd, #e9497117).
21. **MOVE of N'12' through N(2) to 9(3)**: 012, Java "' 1 2' is not a number" (#775c65a5); `N = LOW-VALUE`: "not valid UTF-8 or UTF-16" (#7e69cfa9).
22. **ACCEPT of a text into a numeric item which is EXTERNAL**, or has P: run takes it, Java "'Som' is not a number" (4 generated).
23. **FOLD-CALL-NAME"LOWER", CALL N(1:8)**: "ABCDEFGH is not among the programs" (#7dbff931).
24. **READ of a last record which is shorter, with FILE STATUS**, GC: "reading a whole record of B failed with the status 00" (#c12099e6).
25. **CANCEL of a program which another source has**: "there is no program" (#d2e19b98). **DELIMITED argument**: "'z' is not a number" (#74a21437). **INSPECT REPLACING of a 9(1) item** with a byte which is no digit (#d99edabc).
26. **MOVE of zoned items with other characters**, GC: refused as "not supported in Java", but when the statement is reached, after output (#5caa7c70, #c2654949, #62001cef): it has to be refused at the start.
27. Only with -Werror: `1 / 0` for DIVIDE 1 BY 0 (#cf327c79), a cast too many for GOBACK GIVING 9(9) COMP (2 generated).

### Compiled programs
28. **Panic: CALL of a missing program with ON EXCEPTION**: `CALL 'SUB' ON EXCEPTION DISPLAY 'NONE' END-CALL.`: NONE, compiled "index out of bounds", crates/cobaltite-native/src/described.rs:450, abort (#d7600bf4 IBM, #ae7bd819 GC). Easy to reach: high.
29. **A recursive program with programs in it**: after the inner run came back, a program in it sees a wrong parameter: `INNER <X'00'> 03 03`, expected `INNER 2 03 03` (#cc5cef0d MF, #2501ab20 IBM).
30. **An item with the address NULL as argument**, GC: "has no address", run passes it (#654d045a, #c6d4980e, #a76308db).
31. **EXTERNAL file written with ADVANCING in one program and without in another**: run refuses, compiled writes, 0 (#f921e5b0).
32. **EXEC CICS or DL/I without a description of the input**: run refuses at the start, the compiled program runs to the first EXEC (seen in about 600 programs before those with EXEC were left out; with a COMMAREA only: #b9964560).
33. A program which calls itself without its parameter: another message, as the program is looked at first (#2b00b6f0).

39. **GOBACK GIVING of characters, called without GIVING** (`GOBACK GIVING E(1:4)`): run goes on, compiled "not supported in a compiled program yet" when it is reached, after output (#5fdf5b69 and 4 more; tests hold it): has to be refused at the start, or done.
40. **Java: a numeric item as argument for a PIC X(2) parameter** which moves "ZZ" to it: "'ZZ' is not a number" (tests/compile/calls.cbl); T0883's area.

### Messages only (reasons in messages.tsv)
34. Java names no item in the run-time errors (about 500 pairs), has the position of the statement or none, shows texts of its library ("Index 3 out of bounds for length 3", "/ by zero", "Rounding necessary", "Overflow"), and leaves out the code of an unspecified point (UOO001 ..). Bad for the AI loop: it reads these messages.
35. `cobaltite java` does not tell the rules which are only assumed when it translates; run and compile do.

### Positions in messages (found after review 1, seen before as "(position)")
41. **Java names the CALL, not the GOBACK GIVING**, where what is given back does not fit the item after RETURNING: run `m1.cbl:5:5`, Java `m0.cbl:9:5` (about 25 programs, all MF, #387d77ce, #4f6372ac: another file).
42. **Java names the statement, not the file or operand in it** (OPEN, SORT USING, MERGE, OPEN of several files; about 45 programs, #aac13e4b, #8657d62d).
43. **run names the wrong statement**: after a method which the class library called (`Dictionary "atPut"`, `detect`), an error has the position of the END of that method; Java has the INVOKE (#aa56a9f7 oo-dictkeys-mf, #34d19b54 oo-iterators-mf). A defect of run.
44. **CALL RETURNING an edited item**, IBM (PIC XXBXX, the called program gives back 'ab cd'): run and compiled edit it once more, `ab  c`, Java keeps the bytes, `ab cd`. SETTLED by the page: Enterprise COBOL for z/OS 6.5 Language Reference, CALL, RETURNING phrase (p. 332 of the text; the same words in 4.2 and COBOL for Linux 1.2): "When identifier-5 is of any other usage [than INDEX, POINTER, ... OBJECT REFERENCE], the rules for the MOVE statement are used." So the characters are edited once more: run and compiled are right, Java is wrong. Corrected in Java together with T0960. 3 generated programs, `generated::IBM call-returning edited-text ..`; found by point 4 of the review: Java refused the whole source, so none of its snippets had been compared.
45. Java has the path of a file in a message as it was given, run the whole path (#fc8db24f; line in messages.tsv).

Not defects: `$IF` for code of the JVM or native (3), two programs with a pipe whose order nobody decides.

## Cases
design/cases/three-ways.tsv of the branch

## Log
- 2026-12-29 01:24 runtime-engineer: started
- 2026-12-29 01:50 runtime-engineer: extraction finds 27188 programs (12055 in interp, java and cli tests); first comparison of 1/12 with the real commands works: 2.3 s of CPU each, 2 s of it the grammars. Progress by steps: extraction, fast runner, lists, generated programs.

- 2026-12-29 02:46 runtime-engineer: machine given back. Run there before: all programs in the workers (f2), the 236 different ones of the tests and 61 generated ones with the real commands. After that, not built yet: the tables (not_yet 118 lines, messages, differences 284 lines in 48 causes), `.cbl` files as a source, (position) and (code) in messages.tsv, design/three-ways.md and its cases.
- 2026-12-29 02:51 runtime-engineer: findings sorted; nothing committed, as the last changes are not compiled. Needs a machine: a build, a full run (about 15 min on a loaded machine), corrections of the tables, precheck.
- 2026-12-29 03:50 runtime-engineer: 247fa695b taken in; full run on i-0a94cfdbb3aaaaa7b: 35354 programs, 90 lines missing (new programs, crashes of the translator which the workers hid). Defects 36 to 40.
- 2026-12-29 04:05 runtime-engineer: tables complete; each worker is kept on one processor with all it starts; sample and unit tests pass; last full run started.
- 2026-12-29 04:27 runtime-engineer: folders cobol/ and java/ made for each program (files in them are compared too); 16 programs at once in all (COBALTITE_TEST_JOBS); ps: 19 cobaltite in all on the machine during a run of 162 programs. At load 181, 113 of 145 cobaltite processes were of two_runs of another task, 31 of three_ways. Last full run started.
- 2026-12-29 04:43 runtime-engineer: full run: 35354 programs, 12 min 25 s with 16 at once on a shared machine, one line of messages.tsv not needed any more, removed; after it the sample and precheck pass. Committed 158cce47d.
- 2026-12-29 05:06 runtime-engineer: points 1 to 8 and the small ones done in the worktree, not committed: made-up results for 1 to 6 (all told), sample green in 45 s. The limit of steps cut 33 tests; it is higher now for tests with programs, which gives 732 more programs (28375). Waits for the full run on a machine named by the coordinator; the lines and the counts in not_yet.tsv follow from it.
- 2026-12-29 05:18 runtime-engineer: full run on i-0cd464944c086fd77: 36086 programs in 10 min 16 s, 42 findings: 25 programs without an end, 10 which show the time or their folder, 2 panics of run (defect 38), 3 of defect 44, 3 lines of messages.tsv not needed any more. Tables corrected.
- 2026-12-29 05:29 runtime-engineer: f2fc62968 committed; the 42 run again and pass; sample 11 passed, 1 ignored; precheck against 158cce47d ok. Open: the numbers for the wide patterns of not_yet.tsv, which need a full run.

## Result
After review 1: f2fc62968 (points 1 to 8; made-up results in ways.rs::tests and differences_need_a_line).
Commit 158cce47d on 247fa695b. One commit, not two: a second state would have needed one more full run. Precheck against 247fa695b: ok.
The full run failed only for one line of messages.tsv that no program needed; the line is out and the full run was not repeated.
Not done: `*_cases.txt` files are not read (the case tests compare the three ways themselves); programs with EXEC SQL, CICS or DL/I; 4042 programs in versions whose storage rules are not known; 2 minutes for all programs (108 min of CPU: about 3.5 min on 32 free cores). A difference of a program with a pipe fails nothing.

## Review 1 (RETURN)

T0887 RETURN (158cce47d). Read from the code only: nothing built or run. Paths are under /home/demo/Workspaces/koopa-rs-t0887-three-ways/apps/cobaltite-cli/tests/.

**Must change: green while a difference exists**
1. **A panic in `run` is left out.** `Found::compare` (three_ways/ways.rs) runs `run` again and compares stderr. std writes `thread 'x' (<os id>) panicked at`, and the id is new each time. So where `run` panics and compiled or Java go on, the result is "run is not the same twice", `left_out`, green. The same holds for a stack overflow while the program runs.
2. **`left_out` never fails and names no program.** Only a count per reason is printed. `compile did not end in time` and `java did not end in time` are left out although `run` ended, so a translator that hangs is green. A 20 s time-out of `run` in a worker is final (`o.left_out.is_none()` in `compared`), but TWC-015 says the real commands decide. Only unknown versions and EXEC should be left out freely; the rest needs a line or fails.
3. **A refusal by the real commands is dropped.** `compared` keeps the worker's `refused` and discards `real.refused`. If the worker takes a program and the real `compile` or `java` ends with 1, `differs` is empty: green. That is what TWC-016 is for. Also, `refuses()` keeps only lines with "not supported", so after a worker crash any other error with status 1 is lost.
4. **A refused group of 20 is not compared.** `generated()` checks `differs` and `is_at_the_end` of a group, not `refused`. If Java or compiled refuses the joined source though each snippet was taken alone, that way runs for none of the 20, and the summary still counts them as run.
5. **`(position)` in messages.tsv is wider than its reason.** The reason is "position of the statement, or none"; `known_message` strips both positions, so a wrong line or file in Java passes. The test covers only the missing position.
6. **Unneeded lines fail only in the full run** (`if is_full` in `judged`). In the sample, a `differences.tsv` program that ran and now does the same passes. It can fail there too, as that program did run. In the full run the message gives the whole line, which is enough to correct it.
7. **Endless programs can stay behind.** Each program gets its own process group (`process_group(0)`, `setpgid`), and its 20 s limit lives in the worker. Ctrl-C or a kill of the worker leaves a looping program without a limit; there is no parent-death signal.
8. **Losses are not told.** A test that yields no program, or is cut at `STEPS` (three_ways/corpus.rs), is not counted, and pipe programs are not in the output. All counts are `println!`, so a passing run shows them only with `--nocapture`; design/three-ways.md does not say so.

**May follow**
- not_yet.tsv: `COMPUTE `, `DIVIDE `, `CALL of `, `SORT ` match by statement, wider than their reasons. A program Java newly refuses there passes; `refused.tsv` would show it but is deleted on success. Keep counts.
- A `java` line in differences.tsv covers every later symptom of that program, a panic too.
- `COBALTITE_GOLDEN=full` with `COBALTITE_THREE_WAYS` reports nearly all lines as unneeded. stderr is compared by lines, so CR and the last newline are lost, not "byte for byte".
- `each` always takes the first 16 processors, so two runs on one machine share them. `three-ways-<pid>` stays after a failure or an interruption, and nothing removes it later.

**Your questions 3 to 5:** Each cause in differences.tsv is in "## Defects", some only by hash with their older task; none is called "accepted" (`$IF` and pipes: "not a defect"). Not there: the compiled message without the item name (`environment variable`, messages.tsv:34). EXEC, unknown versions and pipes are in the design; `*_cases.txt` is not, and the branch tracks no file of that name. Sample: 1 in 100, at most 16 programs at once; its duration is recorded nowhere, please add it.

## Review 2 (PASS)

T0887 review (one point open) and T0953 review.

**T0887, commit f2fc62968 in t0887-three-ways:** review points 1 to 8 are done.
- **Full run** on i-0cd464944c086fd77: 36086 programs in 10 min 16 s. It was red with 42 findings, now all in the tables. They were run again apart from the 3 unneeded lines of messages.tsv; the full run was not repeated.
- **Findings:** 25 loops without an end, 10 programs not the same twice, 2 panics of `run` (defect 38), 3 of new defect 44, 2 of them new differences once the folder name was left out.
- **Defect 44** (IBM, CALL RETURNING an edited item): run and compiled give `ab  c`, Java `ab cd`; the page has to decide. 45 is a file path in a message. Both are in the task file.

**T0953, commits c95a9c49c and 59f57390f in t0953-crashes, on f2fc62968:** none of the four panics or overflows any more.
- 28: compiled code does ON EXCEPTION.
- 36: Java refuses ACCEPT FROM ENVIRONMENT in words.
- 37: a contained program can use the GLOBAL item in Java; SET ADDRESS OF it there is refused.
- 38: run, compile and java refuse with "A is not an integer" (HRLHLHPDF40F; cobc refuses it too), also when no statement uses the table.

**Tests:**
- T0887: sample 11 passed, 1 ignored.
- T0953: ir and interp suites on the last commit, 0 failed. The whole java suite, 0 failed, ran before 59f57390f; after it only `pointers`, 20/20.

**Precheck:**
- f2fc62968 against 158cce47d: ok (rules 40 passed; three_ways 11 passed, 1 ignored).
- 59f57390f against f2fc62968: commit, text, check, clippy, rules, tests ok (rules 40; compile and three_ways 47 passed, 1 ignored; interp programs 90; ir 4; java 26).

**Docs:** design/three-ways.md, new design/tables-and-linkage.md, a case table for each. User docs: none.

**Affected:** none. The programs now refused crashed the translator before.

**Time:** T0887 42 min after the review, T0953 62 min; both 95 %.

**Open:**
- T0887: the counts for the wide patterns in not_yet.tsv (COMPUTE, DIVIDE, CALL of, SORT) need one more full run.
- Java still runs a first program with RETURNING, which run refuses (T0941, defect 2); 5 lines in differences.tsv.
- `cobaltite check` passes a program with a circular table.
- DEPENDING ON another group or a non-integer is refused only where a statement uses the table; cobc refused the group I tried at its description.

**Needs:** a machine for about 12 min for that full run, best on 59f57390f, as it confirms both sets of tables.

**Details:** /home/demo/Workspaces/koopa-rs/.claude/ledger/tasks/T0887-three-ways-compared.md and T0953-crashes-found-by-three-ways.md
