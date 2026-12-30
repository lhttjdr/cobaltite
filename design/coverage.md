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
| `crates/cobaltite-java/src/lines.rs`, `smap.rs` | The lines of Java of each class with their places, for `coverage jacoco` |
| `apps/cobaltite-cli/src/coverage_java.rs` | `coverage jacoco`: from the lines which JaCoCo covered to the probes of the program |
| `apps/cobaltite-cli/src/coverage_report.rs` | The reports, with what is not known |

Check, lint and graph do not lower with coverage.

## Data and states

- `Condition::Observed` is there only with `Options::coverage`. Its `decision` is `usize::MAX` until a counted branch numbers it; one which stays so is evaluated and not recorded.
- **A statement is one copy**: `Program::statements` has one for each file, line, column and chain of COPY, as the graph has. Only a statement which is lowered again without another COPY, as a call of a parameterized section, is there once. A program in the file has `ids: 2` for this numbering; one without it is of an older version.
- **What a line of Java is for**, in the vendor section `cobaltite` of the SMAP:

  | Line | Says |
  | --- | --- |
  | `source <file> <hash>` | the source, and the SHA-256 of its text after COPY and REPLACE, as `cobaltite java` reads it. `coverage jacoco` reads the source in the same way for the comparison: conditional compilation can give `run` another text |
  | `program <line of Java> <n>` | from there on the code is of the n-th program of the source, in the order of the lowering; a contained program is a class in the same file of Java |
  | `<line of Java> <place>` and, for each COPY from the outermost, a further ` <place>` | the statement or phrase, or `-` |
  | `leaves <line of Java>` | a `throw` of `StopRun`, `GoBack` or `CameBack` |
  | `failed <line of Java>`, `started <line of Java>` | in `main`: the program ended by a run-time error; it was started here |

  `COBOL_LINES` in the Java source stays as it is: messages of errors do not name the COPY.
- **Known or not**: each probe is executed, not executed, or not known with a reason: `left`, `error`, `end` (how the run ended is not known), `no-code`, `no-class`. The file has the probes not known in `unknown` of the program: `id`, or `statement` and `case`, `position`, `why`.
- `Statement::number` is the number in the text. The list `Program::statements` keeps the order of the lowering, which differs: SEARCH comes to WHEN before AT END, CALL and INVOKE to the NOT phrase first and every other statement to it last, however they are written, and USE is not lowered.

## Steps

Each statement and each edge of a counted branch adds one to its count when control comes to it. The condition of a counted branch is a decision, whose simple conditions are numbered in the order of the text.

Adding a file to another (`added`, in `cobaltite-cli` and in `cobaltite-native`): programs are the same by id, file, hash and session, unless a place has another statement id in the one than in the other; then both are kept. Entries are joined by id or statement, case and place, and what is only in one is taken over.

### From JaCoCo to the probes

JaCoCo sets a probe at the end of a block of bytecode and before a line which calls a method, where control comes to it from the line above. A line is covered if a probe behind it was passed. So **covered means executed, and not covered does not mean not executed**: when an exception leaves a line, that line has no probe passed, nor have the lines before it back to the last probe. Tried (JaCoCo 0.8.13, Java 17): `IF K = 9 PERFORM R ELSE PERFORM S` with STOP RUN in S leaves the condition uncovered too; so does a PERFORM which came back and stands before it.

What leaves a line in a translated program:

| How the performed or called code ends | In Java | What it leaves |
| --- | --- | --- |
| comes back; EXIT PARAGRAPH, SECTION, PERFORM; EXIT PROGRAM in the first program; GO TO within the range | returns | nothing |
| STOP RUN, GOBACK in the first program, the end of the program in a performed range | `StopRun`, but `return` where nothing is behind it | each PERFORM, SORT, statement with a USE procedure, CALL and INVOKE around it |
| GOBACK, EXIT PROGRAM in a called program | `GoBack`, but `return` where nothing is behind it | each PERFORM, SORT and statement with a USE procedure of that program |
| an outer PERFORM comes back (PERFORM-TYPE other than MF) | `ComesBack`, `CameBack` | the PERFORMs within it |
| a run-time error | `RuntimeException` | the statement, and all around it |

ABEND, XCTL and RETURN of CICS and XML PARSE are not in this table: Java refuses the programs.

1. **Read** the lines of the report for the classes of the given programs, each with its program, place and COPY. A class of another source is passed over. Another hash, or a class without these lines, stops the command.
2. **How the runs ended**: by an error if a line `failed` is covered, or the line of `Cobol.nesting` or `CobolUnit` which takes an error. Known if a line `started` or the driver of the test suite is covered; else not known, and handled as an error with the reason `end`.
3. **Executed**: a covered place. All before it in its group of blocks was executed too. All behind it in the group as well, if no run ended by an error, up to the next covered place if one did. The start of the program is executed if anything in the program is.
4. **What can have been left**, L: an uncovered place
   - at the end of a block with PERFORM, SORT, a USE procedure, CALL or INVOKE, if in what it performs or calls, followed through GO TO, PERFORM and CALL, a covered line `leaves` is, of those which leave it by the table, and if the start of what it performs is not known as not executed;
   - any, if a run ended by an error or it is not known.
5. **Not executed**: an uncovered place with Java code from which no way through uncovered places comes to L. The others are not known, with the reason of L.
6. **Groups**: executed or not as one of their places tells; not executed also if control comes to them only from groups not executed; else not known. Control comes to a section or paragraph from the PERFORMs and GO TOs of it and from the end of the one before; to a USE procedure and an ENTRY point also from elsewhere, so they are never told not executed by this. A statement whose phrases have places of their own (UNTIL, VARYING, WHEN) is executed if one of them or a statement in it is.
7. **Without Java code**: a place which has none tells nothing (`no-code`); its probes are known if their group is.
8. Statements, edges and procedures take the state of their group. Conditions and MC/DC are not in the report of JaCoCo.

### Reports and adding

- A line is covered if a statement on it was executed, else not known if one is not known, else missed. Percentages are of covered and missed lines, and the text report has the number of the others beside them.
- LCOV, the XML of JaCoCo and Cobertura have nothing for a line which is not known: it is left out, and a message on the standard error tells how many.
- Adding: a count above 0 and `unknown` is the count; 0 and `unknown` is `unknown`.

## Decisions

- **The graph is the measure of the ids**: an index keeps them. Nothing but `statements_in_text` numbers a statement. One which the flow of control does not have is an internal error with coverage, not a number of its own.
- **Not known instead of 0**: a statement told as not executed though it ran is a wrong answer which nobody sees. That fewer are known after a run-time error is told with its number.
- **The place carries its COPY and program** instead of leaving out what several copies share: the translation has the code of each copy.
- **Ruled out: other Java code for coverage**, as a counter behind each call. What is measured has to be the program which is delivered.
- **Ruled out: the missed branches of JaCoCo** (`mb`, `cb`): the branch into a block which an exception leaves is missed too.
- **Ruled out: to conclude from an executed paragraph that a PERFORM was executed**: control can fall into it.
- **Not joined by the order of the lists**: `coverage jacoco` leaves out what it does not know, so the lists of two files differ.
- **What takes a condition apart looks through `Condition::Observed`**, so that a program is taken or refused alike with coverage and without. SEARCH ALL needs the parts of its WHEN (`split` in `searching.rs`) and drops the marks: SEARCH counts no branch, so they are in no decision.

## Refusals

- The WHEN which SEARCH ALL refuses is refused in the same words with coverage.
- `coverage jacoco` ends with 2 and writes no file, after the options are read and before anything is counted:
  - `<file>: the classes in <folder> were made from another text of it. Translate it again with cobaltite java --classes, and run it again under JaCoCo.` (COV-053)
  - `<class>: made by another version of cobaltite. ` and the same remedy (COV-054)

## Known limits

- SEARCH has no counted branches and no conditions: the statements of AT END and WHEN tell where control went.
- An `Error` of the JVM (no memory) in a program which does not run in `Cobol.nesting` leaves no line which tells it: what it left is then told as not executed.
- After a run-time error the report of JaCoCo does not tell which statement failed; `run --coverage` does.
