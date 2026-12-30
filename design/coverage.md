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
| `apps/cobaltite-cli/src/coverage_java.rs` | `coverage jacoco`: from the lines of JaCoCo and the record to the probes of the program |

Check, lint and graph do not lower with coverage.

## Data and states

- `Condition::Observed` is there only with `Options::coverage`. Its `decision` is `usize::MAX` until a counted branch numbers it; one which stays so is evaluated and not recorded.
- `Statement::number` is the number in the text. The list `Program::statements` keeps the order of the lowering, which differs: SEARCH comes to WHEN before AT END, CALL and INVOKE to the NOT phrase first and every other statement to it last, however they are written, and USE is not lowered.

## Steps

Each statement and each edge of a counted branch adds one to its count when control comes to it. The condition of a counted branch is a decision, whose simple conditions are numbered in the order of the text.

Adding a file to another (`added`, in `cobaltite-cli` and in `cobaltite-native`): programs are the same by id, file, hash and session, unless a place has another statement id in the one than in the other; then both are kept. Entries are joined by id or statement, case and place, and what is only in one is taken over.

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

1. at its start notes whether the `main` at the bottom of the stack is that of a translated class (it has `COBOL_LINES`) or the driver of a test suite, and adds a hook for the end of the JVM and a handler for exceptions which nothing takes;
2. notes `file:line` of each frame on the stack when one of the exceptions above is made (`StackWalker`), and for a run-time error those of its stack trace and of its causes where it arrives. **A line on the stack is a line being executed**, so also the lines above the program which a GoBack comes back to are rightly there;
3. at the end of the JVM appends to the file, in one write: `run <session> <how>`, then the lines. `<session>` is the id which the agent of JaCoCo has in the same JVM (`org.jacoco.agent.rt.RT.getAgent().getSessionId()`), which is in the report too as `sessioninfo id`.

`ends`, `failed` and `nesting` note that the run came to its end before they call `System.exit`. In `Cobol.nesting` a second thread waits for the program, so a live thread alone does not mean that the program still runs.

`<how>` is `whole`, or why the record is not:

| `<how>` | When |
| --- | --- |
| `other-main` | started by a class of the user, which can take an exception without the runtime |
| `running` | the JVM is ended from outside, as by SIGTERM, while a translated program runs |
| `cut` | a stack trace has as many frames as the JVM gives (1024 if `-XX:MaxJavaStackTraceDepth` sets no other number), or none |
| `dumped` | the agent does not write at the end alone (`output` other than `file`, or `jmx=true`) |

A file which is there and does not begin with `cobaltite record 1` is left as it is, with a message. A JVM which is killed (SIGKILL) writes neither its counts nor a record: the report has nothing of it.

### From the lines to the probes

`coverage jacoco <report.xml> <classes> [--record <file>] …`. The report **has its record** if each `sessioninfo` has one `run` with its id and `whole`, the same number of times. Then:

1. A place is **executed** if one of its lines is covered or recorded.
2. It is also executed if a recorded place which is not covered comes after it with no other way in between: back through its block, and from the start of a block to the only one which goes on to it. A block to which several go on ends this: there JaCoCo has a probe on each way. Of those which go on to it, one with an uncovered place is not known.
3. Every other place with a line of Java is **not executed**.
4. A place was **passed** if it was executed and none of its lines is recorded and not covered. Behind one which was not passed nothing of its block was executed.
5. A probe has the state of the next place with Java code in its block. If none follows: executed if the last place before it was passed, or if the block has none and the only one going on to it is a PERFORM or CALL which was passed; not executed if that place was not executed or not passed; else not known. A PERFORM with TIMES, UNTIL or VARYING does not count here: its place is that of the loop.
6. As before: a statement was executed if one of its phrases or a statement in it was; a procedure, if a statement of it was.

Without its record, one rule: what is covered was executed, a program was not if nothing of its file of Java is covered (a contained program has the file of the outer one), and **everything else is not known**.

What is not known is left out of the file, and the command says so on the standard error, with the reason and what to do:

```
<program>: not known: 7 statements, 4 branches, 2 procedures. <reason>
```

| Reason | Text |
| --- | --- |
| no `--record` | `The report does not tell what an exception left. Run it with -Dcobaltite.record=<file> beside the agent of JaCoCo, and give --record <file>.` |
| a session without a whole run | `Run <session> of the report <has no record \| was started by another main \| was still running \| has a stack longer than its trace: add -XX:MaxJavaStackTraceDepth=1000000 \| was dumped before its end>.` |
| no Java code | `They have no Java code.` |

## Decisions

- **The graph is the measure of the ids**: an index keeps them. Nothing but `statements_in_text` numbers a statement. One which the flow of control does not have is an internal error with coverage, not a number of its own.
- **Recorded, not concluded.** To conclude from the program which places an exception can have left tells too much as not known (1 of 10 statements known after a run-time error), and is wrong for what it does not think of. The runtime knows the lines.
- **The translated program stays as it is**: only the runtime records, and only with the property. What is measured is what is delivered.
- **The session id** joins record and report, not the time: runs can be at the same time, and several can be in one report.
- **Without the record no 0** but for a program which was never started: a statement told as not executed though it ran is a wrong answer which nobody sees.
- **Ruled out: the missed branches of JaCoCo** (`mb`): the branch into a block which an exception leaves is missed too.
- **Not joined by the order of the lists**: `coverage jacoco` leaves out what it does not know, so the lists of two files differ.
- **What takes a condition apart looks through `Condition::Observed`**, so that a program is taken or refused alike with coverage and without. SEARCH ALL needs the parts of its WHEN (`split` in `searching.rs`) and drops the marks: SEARCH counts no branch, so they are in no decision.

## Refusals

None of its own. The WHEN which SEARCH ALL refuses is refused in the same words.

## Known limits

- What `coverage jacoco` does not know is in its message only, not in the file and the reports.
- With the record each GOBACK of a called program walks the stack, so a run with many CALLs is slower.
- A copybook which several programs or paragraphs copy has one place for all in the classes (COV-066).
- SEARCH has no counted branches and no conditions: the statements of AT END and WHEN tell where control went.
- A statement of a copybook copied several times in one program has the id of its first copy and the counts of all, so coverage does not tell which copy was executed (COV-023).
