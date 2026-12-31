# Coverage of runs

## Purpose and limits

Cases: [cases/coverage.tsv](cases/coverage.tsv). What a user sees is in [docs/execution/coverage.md](../docs/execution/coverage.md).

Counts which statements, procedures and branches a run executed, and what the simple conditions of its decisions gave. This page has the rules on conditions which are taken apart, on the ids, and on what the report of JaCoCo tells.

## Parts

| Where | What |
| --- | --- |
| `crates/cobaltite-ir/src/statements.rs` | `Operation::Count` for each statement, procedure and edge; `counted` makes a decision of the condition of a counted branch |
| `crates/cobaltite-ir/src/conditions.rs` | `observed` puts `Condition::Observed` around each simple condition |
| `crates/cobaltite-interp`, `crates/cobaltite-llvm`, `crates/cobaltite-native` | Count in the interpreter and in compiled programs |
| `crates/cobaltite-semantics/src/flow.rs` | `Flow::statements_in_text` numbers the statements of each section and paragraph, for the graph and for coverage |
| `apps/cobaltite-cli/src/ids.rs` | Makes the ids of coverage of these numbers and the names of the graph |
| `crates/cobaltite-java/src/Cobol.java`, `Left` | In a run with `-Dcobaltite.record=<file>`: records the lines of Java which an exception leaves |
| `apps/cobaltite-cli/src/jacoco_lines.rs` | From the lines of JaCoCo and the record to the state of each place, statement, edge, section and paragraph |
| `apps/cobaltite-cli/src/coverage_java.rs` | `coverage jacoco`: reads the report, writes the file of coverage and says what is not known |

Check, lint and graph do not lower with coverage.

## Data and states

- `Condition::Observed` is there only with `Options::coverage`. Its `decision` is `usize::MAX` until a counted branch numbers it; one which stays so is evaluated and not recorded.
- `Statement::number` is the number in the text. The list `Program::statements` keeps the order of the lowering, which differs: SEARCH comes to WHEN before AT END, CALL and INVOKE to the NOT phrase first and every other statement to it last, however they are written, and USE is not lowered.

## Steps

Each statement and each edge of a counted branch adds one to its count when control comes to it. The condition of a counted branch is a decision, whose simple conditions are numbered in the order of the text.

Adding a file to another (`added` of `coverage_records` in `cobaltite-runtime`, for `cobaltite-cli` and `cobaltite-native`): programs are the same by id, file, hash and session, unless a place has another statement id in the one than in the other, or its text was copied in by other statements ([copied text](copied-text.md)); then both are kept. Entries are joined by id or statement, case and place, and what is only in one is taken over.

### What JaCoCo does not see

JaCoCo sets a probe at the end of a block of bytecode, and before a line which calls a method if control comes to it from the line above. A line is covered if a probe behind it was passed. When an exception leaves a line, it is not covered, nor are the lines before it back to the last probe: the condition of the IF around it, a MOVE, a PERFORM which came back. So **covered means executed, but not covered does not mean not executed**.

In a translated program these leave a line by an exception:

| What | In the runtime |
| --- | --- |
| STOP RUN, GOBACK of the first program, the end of the program in a performed range, the end of the run by the class library | `StopRun`, also `StopRun.ofLibrary` |
| GOBACK and EXIT PROGRAM of a called program | `GoBack` |
| a PERFORM within which an outer one comes back (PERFORM-TYPE) | `Performs.ComesBack`, `CameBack` |
| a run-time error | any other exception; it comes to `Cobol.failed`, `Cobol.nesting` or `CobolUnit.failed` |
| a size error of floating point or of a power, which the statement takes itself | `HexFloat.SizeError`, `Functions.DivisionByZero`, `NoPower` |

`System.exit` is called in `ends`, `failed`, `nesting` and `configurationOfJvm` only, each behind the end of the program or before its start, and `halt` nowhere. EXEC CICS and XML PARSE are refused in Java.

### The record

With the property, and only then, the runtime

1. when it is loaded notes whether a translated class (it has `COBOL_LINES`) or the driver of a test suite (`CobaltiteUnitTest`) started it: its `main` is at the bottom of the stack; or the static block of a translated class which has a `main` is, as `Cobol.loaded` in such a block loads the runtime before `main`, and the command line of the JVM (`sun.java.command`) begins with the name of that class. Without the name it is `other-main`: the JVM makes a class also before the `main` of a class of the user which extends it. It also adds a hook for the end of the JVM and a handler for exceptions which nothing takes;
2. notes the class and the line of each frame on the stack when one of the exceptions above is made (`StackWalker`), and for a run-time error those of its stack trace and of its causes where it arrives. **A line on the stack is a line being executed**, so also the lines above the program which a GoBack comes back to are rightly there;
3. at the end of the JVM appends to the file, in one write: `run <session> <how> <start> <end>`, then for each translated class which was loaded, the contained ones too, `loaded <class> <hash> <measured or not>`, then `at <class> <line>` for each line.
   - `<session>` is the id which the agent of JaCoCo has in the same JVM (`org.jacoco.agent.rt.RT.getAgent().getSessionId()`), which is in the report too as `sessioninfo id`. The times are when the runtime was loaded and when the JVM ended, in milliseconds, as in `sessioninfo`.
   - Loaded are the class whose `main` it is and those which call `Cobol.loaded`. `<hash>` is the SHA-256 of the class file as the class loader has it, before the agent changes it. Measured is a class with the method `$jacocoInit`, which the agent adds.

`ends`, `failed` and `nesting` note that the run came to its end before they call `System.exit`. In `Cobol.nesting` a second thread waits for the program, so a live thread alone does not mean that the program still runs.

`<how>` is `whole`, or why the record is not:

| `<how>` | When |
| --- | --- |
| `other-main` | no `main` of a translated class or of the driver is at the bottom of the stack: a class of the user, a thread of a test framework. It can take an exception without the runtime |
| `running` | the JVM is ended from outside, as by SIGTERM, while a translated program runs. The hook looks for this first |
| `cut` | the stack trace of a run-time error has as many frames as `MaxJavaStackTraceDepth` |
| `no-trace` | it has none |
| `full` | the stack or the memory of the JVM was full (`VirtualMachineError`): such an error has 32 frames at most, or none, whatever is set |
| `dumped` | the options of the agent are not `output=file` without `jmx=true`, or cannot be read |

STOP RUN and GOBACK are not cut, however deep: `StackWalker` gives every frame. The options are read from the arguments of the JVM (`RuntimeMXBean.getInputArguments`, which has those of `JAVA_TOOL_OPTIONS` too), the depth from `HotSpotDiagnosticMXBean`. Without a `-javaagent` of JaCoCo there, as with classes instrumented before the run, it is `dumped`.

A file which is there and does not begin with `cobaltite record 1` is left as it is, with a message. A JVM which is killed (SIGKILL) writes neither its counts nor a record: the report has nothing of it.

### From the lines to the statements

`coverage jacoco <report.xml> <classes> [--record <file>] …`. All is read from lines of Java, and from the text of the class (`<class>.java`, which `cobaltite java --classes` writes beside it): nothing follows the control of the program. A **method** is a member of the class in that text, from its head to its `}`; a paragraph is one.

The report **has its record** if each `sessioninfo` has an id which no other one has, one `run` in the record has it, that run is `whole`, it began within the times of the session, and the two ended within 10 seconds of each other.

A line of Java is, with the record:

| | Line | State |
| --- | --- | --- |
| 1 | covered, or recorded | executed |
| 2 | not covered, in a method without a recorded line, and the class is known | not executed |
| 3 | any other | not known |

- 2 holds, as an exception which leaves a method leaves it from a line of it, and that is recorded.
- A class is **known** if each run of the report has it as loaded, with the hash of the class in `<classes>`, and measured, or does not have it as loaded. A program which no run loaded is so not executed. That a class is loaded is only known of one whose text has the `main` or calls `Cobol.loaded`; another one is not known. A contained program is a class of its own in the text of the outer one.
- A recorded line of a run in which the class has another hash is passed over: it is a line of another text.
- The text of a class counts only if its `COBOL_LINES` are the lines which the SMAP of the class has: `cobaltite java -o` without `--classes` writes the text anew and leaves the class.
- Without the record, or without the text of the class: 1 for what is covered, and all else is not known.

A place in COBOL is executed if one of its lines is, not executed if all are not, else not known. A place which several programs have (a copybook) is not known. One which a program copies several times is executed if a line is, else not known, and tells nothing of a paragraph or an edge.

### Statements, edges and procedures

What `run` counts, and when the lines tell the same:

| | `run` counts | Executed | Not executed |
| --- | --- | --- | --- |
| statement | when control comes to it | its place is, or a phrase of it (UNTIL, VARYING, WHEN, a file of SORT), or a statement in it | its place is not. Without a place of its own: its phrases are not, and nothing in it is executed or not known; not with TEST AFTER |
| edge of IF and EVALUATE | when the condition has chosen it | a statement behind it is; or the statement has a covered line, and there are other edges and all of them are not executed: it always leaves by one of them, but where an exception leaves it, and then no edge in its paragraph is told as not executed | the statement is not; or the first statement behind it is not |
| edge of another statement: loops, AT END, INVALID KEY, SIZE ERROR, OVERFLOW, EXCEPTION | when the phrase is chosen. A READ of a file which is not open chooses none | a statement behind it is, but not with TEST AFTER, whose body comes before the test | the statement is not |
| edge of GO TO DEPENDING, and of a loop without statements in it | when it is chosen | never told | the statement is not |
| paragraph | when control comes to its start, by PERFORM, GO TO or from above | a statement in it is | its first statement is not |
| section | when control comes to **its** start. A PERFORM of a paragraph in it does not count for it, also not of the first one | a statement in it before its first paragraph is; or a `PERFORM` or `GO TO` of the section itself, without TIMES, UNTIL, VARYING and DEPENDING, is, and not a `GO TO` of a paragraph which an ALTER of the program names | it has some, and all its paragraphs and all statements before them are not; an empty section or paragraph is not known |

- Whether a PERFORM or GO TO names the section is asked of the program, which resolves the name: a paragraph in the section around it can have the same one.
- A parameterized section performed with arguments (`PERFORM SEC(K)`) or used as a function (`COMPUTE X = SEC(...)`) is a PERFORM of the section itself: its start is counted. Its paragraphs cannot be performed alone, so it is counted by its own statements; a statement can call several sections as functions, and each is told by its own lines, since one can end the run before another is called.
- A paragraph or section with an ENTRY statement is not known: a CALL of the entry point begins in it.
- A loop with AFTER has an edge `loop` for each condition. A body which was executed tells all of them; one which was not tells none.
- All else is not known; so is a statement without Java code, as CONTINUE, or an IF whose phrases are empty, which Java does not have.

What is not known is left out of the file, and the command says so on the standard error, a line for each program and reason, with what to do:

```
<program>: not known: 7 statements, 4 edges, 2 sections and paragraphs. <reason>
```

`Why::text` of `jacoco_lines.rs` has the words. The reasons:

| Reason | When |
| --- | --- |
| no record | `--record` is not given |
| `Run <session> of the report …` | the session has no run in the record, one of another time, the id of another one, or one which is not `whole`: each `<how>` has a text of its own. A report without `sessioninfo`, and a `<how>` which this version does not know, too |
| `Run <session> did not measure <class>`, `ran another text of <class>` | see "known" above |
| `It is not known whether <class> was loaded.` | its text has no `main` and does not call `Cobol.loaded` |
| `<class>.java … is not beside <class>.class` | also where it is the text of another translation |
| `<class> is not in the report of JaCoCo` | the report was made of other classes than `<classes>` |
| their class is not in `<classes>`, or they have no Java code | no place of the program is in a class of the folder |
| an exception left their paragraph | rule 3 |
| copies | a place of several programs, or of several copies in one |
| no Java code | a statement without a place in the classes |
| no line tells whether these edges were taken, or whether control came to the start of these sections and paragraphs | the table above |

### The proof

One test runs the programs of the tests which Java translates, those of `three_ways`, with the agent and the record, and compares each statement, edge and procedure which `coverage jacoco` tells with `run --coverage`. Any 0 or 1 which differs is an error. It prints how many are told 0, told 1 and not known, by kind and reason. A program which does not do the same in Java, or not the same twice, is left out by the lists of `three_ways`, and counted. Each program runs as it is, and once more with a STOP RUN behind one of its sentences, as the programs of the tests execute nearly all they have, and a 0 would not be tried. By default a hundredth of the programs, all with `COBALTITE_GOLDEN=full`. One JVM makes the reports of many programs.

## Decisions

- **The graph is the measure of the ids**: an index keeps them. Nothing but `statements_in_text` numbers a statement. One which the flow of control does not have is an internal error with coverage, not a number of its own.
- **Recorded, not concluded.** To conclude from the program which places an exception can have left is wrong for what it does not think of. The runtime knows the lines.
- **The lines of Java are the evidence, so the rules are about them.** Ruled out: to go back through the blocks of the lowered program. Java leaves out an IF with empty phrases, so the program has a join where Java has none, and no probe.
- **Not known in the rest of a paragraph which an exception left**, also directly before the line, and where a reader sees that it cannot have been executed, as behind a STOP RUN. Each step from the recorded line to its neighbours had a case in which it was wrong, as `} else if` above it.
- **The translated program stays as it is**: only the runtime records, and only with the property. What is measured is what is delivered.
- **The session id** joins record and report; the times only refuse. `sessionid=` of the agent can give several runs one id.
- **Without the record no 0**: a statement told as not executed though it ran is a wrong answer which nobody sees.
- **Ruled out: the missed branches of JaCoCo** (`mb`): the branch into a block which an exception leaves is missed too.
- **Not joined by the order of the lists**: `coverage jacoco` leaves out what it does not know, so the lists of two files differ.
- **What takes a condition apart looks through `Condition::Observed`**, so that a program is taken or refused alike with coverage and without. SEARCH ALL needs the parts of its WHEN (`split` in `searching.rs`) and drops the marks: SEARCH counts no branch, so they are in no decision.

## Refusals

None of its own. The WHEN which SEARCH ALL refuses is refused in the same words.

## Known limits

- What `coverage jacoco` does not know is in its message only, not in the file and the reports.
- The record of a run ended by SIGTERM is made as the JVM ends, while the program goes on for a moment. It is `running`, so nothing is told of it but what is covered.
- A report made of the classes of another build than `<classes>` has all of them as not covered, and nothing shows it.
- With the record each GOBACK of a called program walks the stack, so a run with many CALLs is slower.
- A copybook which several programs or paragraphs copy has one place for all in the classes, so it is not known (COV-100, COV-130).
- Two runs at the same time with one `sessionid`, of which one has a record and the other is in the report, are taken for one.
- SEARCH has no counted branches and no conditions: the statements of AT END and WHEN tell where control went.
- A statement of a copybook copied several times in one program has the id of its first copy and the counts of all, so coverage does not tell which copy was executed (COV-023).
