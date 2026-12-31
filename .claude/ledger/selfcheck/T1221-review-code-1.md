# T1221, code round 1 (uncommitted on f1d39771e = T1221-logs/code-written.patch, checked identical): RETURN

Read: the whole patch, each row COV-030 to 045, 062 to 065, 100 to 136, binding points 3 and 4 of round 4 and 9 to 14 of round 2. Nothing of the patch was compiled or run. Trials: ~/.cobaltite/scratch-moved/T1221-review/code1 (small Java programs of my own; Java text written by target/debug/cobaltite of main, 12:41).
The derivation in jacoco_lines.rs (statements, edges, procedures) follows the design: no false 0 or 1 found there by reading. The faults are in the record.

## A. Wrong results

1. **False 0: a full memory is recorded as `whole`** (cause: `question`, how a run ends). Cobol.java `Left.of`: only StackOverflowError is `full`. The JVM fills the trace of an OutOfMemoryError up to 32 frames, whatever MaxJavaStackTraceDepth says (code1/oom, Java 17: 200 calls deep, 32 frames; ArrayIndexOutOfBounds at the same depth 204). 32 < 1024, so the run is `whole`, and a PERFORM or CALL further out than 32 frames is told 0 though it was executed, unless its method is among the 32 too. Example: ENDS calls DEEP RECURSIVE, whose storage fills the memory: the CALL in ENDS is told 0 (code1/oom/R.java: recursion which keeps 64 KB a call, 4 runs, always 32 frames, `main` not among them, also with MaxJavaStackTraceDepth=1000000). A later OutOfMemoryError has 0 frames: `no-trace`, and its remedy (-XX:-OmitStackTraceInFastThrow) does not help. The runtime itself expects this end (`Cobol.nesting`: "or the memory with what each keeps").
   Every VirtualMachineError: not whole, with a text which names stack or memory, and `run --coverage`. Design table, message, guide in three languages, a row and a test (error more than 32 calls deep; the PERFORM at the outside is not told 0).
2. **`cobaltite test --java`: every record is `other-main`** (cause: `reader`). `Left.start` asks only `isTranslated` (COBOL_LINES) of the class of `main`. The driver CobaltiteUnitTest has none (java/src/unit.rs:75-140, `table: String::new()`). The design (step 1, and the row `other-main`) says "or the driver of a test suite". COV-044 (`records_of_test_cases_in_java`, "each run whole") will be red.
3. **A valid program started by its own class is `other-main`** (cause: `valid`). The comment says the runtime is loaded "by the first statement of `main`". Where the class with `main` has a `static { ... }` which names Cobol, it is loaded before `main`: the bottom frame is `<clinit>` (code1/clinit prints it). Two places write such a block:
   - java/src/lib.rs:1152, `Cobol.Addresses.pointers(4)`: a program of IBM or MF with SET ADDRESS OF, by default (code1/ptr.cbl, both dialects);
   - java/src/data.rs:887-889, `static X program = new X()` and `Cobol.loaded`, also in the class with `main` when the class library calls back (`has_program_object`, `calls_back`).
   14 of the 213 programs with a `main` in the author's own samples (gen7, sweep1) have one. All their zeros are lost, and message and guide say "started by another main: start the program by its own class", which the user did. Accept `<clinit>` of a translated class at the bottom only if that class has the `main`; a class of the user which starts it has its own `main` at the bottom and stays `other-main`. A row and a test for both blocks.
   The sweep COV-132 does not show 2 or 3, as "not known" is no error in it: let it fail on each `Run ...` reason. There each program is started by its own class and has its own record, so every one of them is a fault (or a listed end, as a full stack).

## B. Messages which are not true, or have no remedy

4. `Run <id> of the report has no record.` (jacoco_lines.rs:147, also "that with its id is of another time", :149) has no remedy, and the guide's table "When a record does not count" has no line for it in en, zh and ja. It is what everybody sees who joins runs with and without the property, and who runs **classes and a runtime translated by an older cobaltite**, which ignores the property without a word. Say: run it with the property, translate again if the classes are of an older cobaltite, make jacoco.exec and the record anew. The remedy tried in the test (COV-106, COV-125).
5. `They have no Java code.` is told of a program whose class is not in the report or not in <classes>: `places()` skips it (`let Some(lines) = lines.get(java) else { continue }`), so all its statements are NoCode. Example: a program given as source and never called, with the folder of `classdumpdir`, which has only loaded classes (the way of docs/ai/ai-loop.md); or the wrong folder. A reason of its own, with a row.
6. `dumped` for classes instrumented before the run: the text says "use output=file without jmx=true", which such a user has. Name the other cause (run it with -javaagent, not with instrumented classes).
7. The usage of `cobaltite coverage` (coverage_report.rs:425) has no `--record`; main.rs and coverage_java.rs have it.
8. design/coverage.md is not what the program says and writes (cause: `claim`): `4 branches, 2 procedures` (code: edges, sections and paragraphs); `<class>.java is not in <classes>.`; `was dumped before its end`; no line for Edge, Start, "It is not known whether <class> was loaded", "is not named", "another version"; the record has `at <class> <line>`, not `<file>:<line>`; jacoco_lines.rs is not in "Parts". The small rest of SIGTERM (round 2, point 11) is not under "Known limits".

## C. Cost without the property

9. `Left.here`, `of` and `loaded` are `static synchronized` and ask `FILE != null` inside: each GOBACK of a called program, each size error of a power or of floating point takes a lock in every run in Java. The task and the guide ("without the property the runtime does nothing") promise none. Ask FILE first, then a synchronized method.

## D. Rows whose test does not reach them

10. COV-115: only `jmx=true` is run; `output=tcpserver` and classes instrumented before the run are not.
11. COV-043: "or in a thread of a test framework" is not run, only the `main` of the user.
12. COV-121: "but for the recorded lines, which are executed" is not asserted; only UNUSED is looked at.
13. The size errors which the statement takes itself (`HexFloat.SizeError`, `Functions.DivisionByZero`, `NoPower`; design, table of what leaves a line) have no row and no test, and COV-117 looks only at classes without a trace. Without `Left.here()` in their constructors nothing named turns red, and the COMPUTE is told 0. A row: `COMPUTE K = 0 ** 0 ON SIZE ERROR ...` in MF (accepted in Java, code1/srchm.cbl); the COMPUTE is executed. Name the test for `ComesBack` and `CameBack` (PERFORM-TYPE) in COV-030 too: by default COV-132 runs a hundredth.
14. tools/dev/tests-for.tsv: Cobol.java, CobolUnit.java, Functions.java, HexFloat.java and cobaltite-ir/src/statements.rs do not name `java:record` and `cli:jacoco`; a later change of the record would not run its tests.

## E. Known to the author, needed before the hand-over

15. docs/ai/ai-loop.md (32, steps 7 and 8, 291, 303-315), in en, zh and ja, and tools/ai-loop/drill.py: commands without the property and `--record`, and counts with zeros which are no longer told (a suite keeps no .java, so it loses all of them).
16. T1221-code.tsv has 4 lines of proof; `valid`, `refusal`, `when`, `told`, `control`, `question` are still comments. Two samples: "one entry less than its SMAP" is true (lib.rs:1165); "a suite ... has no text of its classes" is true, but the driver was not looked at (point 2).

## Answered

- Binding point 3 (text of the class against its SMAP) and 4 (sections by the resolved name): in the code, COV-136, COV-134. Round 2, points 9, 10, 12, 13: in the code; 11: see 8; 14: see 15.
- False 0 or 1 by ELSE IF, READ, AFTER, TEST AFTER, sections, ALTER, empty sections, ENTRY, copies, changed text, left-out classes, joined runs, one sessionid: each has its condition and its test.
- PERFORM S3 0 TIMES (COV-038): right. The remedy for a full stack: true.
- WHEN numbers of `edge_to` are those of `evaluate` (a WHEN without statements counts); SEARCH whose index is beyond the table has a line of its own; paragraphs stay methods also with GO TO; runtime methods which catch an exception of a lambda of the translated class keep it within one statement.
- The guide says in three languages that scripts without `--record` lose their zeros, and what to set.

## Doubt, no reason for the return

- The report made with `--classfiles` of another build than <classes>: JaCoCo tells all as missed, and the hashes of <classes> fit the record. The command cannot see it; one sentence in the guide.
- JSON PARSE and a description note the stack also where the runtime takes the exception itself (`Fault`, `Problem`, `NotJson`, `NotFilled`): the paragraph is then not known, and "An exception left their paragraph" is not true. On the safe side.

Common cause of 1 to 3: the ends and the starts of a run were taken from the model (a `main`, a trace with all frames), not from what the JVM and the translation do. Go through each place which writes a class with `main`, and each error which the JVM makes itself.
