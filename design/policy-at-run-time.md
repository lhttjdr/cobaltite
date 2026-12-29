# The policy of a point which is decided while a program runs

Which policy counts for a point of [docs/unspecified-behaviour.md](../docs/unspecified-behaviour.md) that a statement reaches while it is executed. Cases: [cases/policy-at-run-time.tsv](cases/policy-at-run-time.tsv).

## Purpose and limits

- The policy is that of the source file of the statement. Each program of the IR has it (`Program::unspecified`), as `cobaltite_project::rules_of` made it for the file.
- Points of the parser, of lowering and of the translation to Java are decided with the program at hand and are not part of this page.

## Parts

| Where | How it knows the program |
| --- | --- |
| `cobaltite-interp`: `Machine::policy` | the current program |
| `cobaltite-ir`: `refused_calls` | the program with the CALL, before the run |
| `cobaltite-runtime`: `running.rs` | `set_unspecified` gives the policies of all programs before the run, `set_running` names the one whose statement is executed; `decide` asks it |
| `cobaltite-llvm`: `emit.rs` | the program which is compiled |
| `cobaltite-native`: `Ctx::policy` | the last of the PERFORM stacks, one for each program which is active |
| `cobaltite-java`: `calls.rs`, `procedures.rs` | the program which is translated |
| `cobaltite-java`: `files.rs`, `CobolFile.java` | `POINTS_OF_FILES` of the program: what its policy decides for each point its files can reach, for an EXTERNAL file all of them |

## Data and states

- The running program changes with each block in the interpreter (`run_at`), and when a program is entered or comes back in a compiled one (`cbl_performs`, `cbl_performs_end`). What executes programs within a statement names the earlier one again (`RunningAgain`).
- A file keeps the policy of the program which describes it. It counts only where no run gave the policies, as in the tests of the runtime.
- The runtime of Java keeps what is decided at UAR020 and UAR022, or UAR027, the points of numbers. Where programs which are translated together decide them differently, each takes its own when it starts, and the earlier ones count again when it comes back (`takes_points_of_numbers`).
- In Java a file has the decided points of one program (`decidedBy`). An EXTERNAL file is one object for all programs, so each program reaches it only through a method of its own, which gives it the points of that program before each statement. The object asks by the dialect and the clauses of the program which made it, which can be another one: so each program decides every point that such an object can ask for (`POINTS_OF_OBJECTS`). Programs translated separately need nothing else.

## Decisions

- **An EXTERNAL file takes the policy of the statement, not of the program which opened it.** The description of the point is about the statement.
- **A statement from a copybook has the policy of the program which copies it.** An `[[override]]` for a copybook gives it only an encoding, so it has no policy.
- **A pipe left open has the policy of the program whose `OPEN` started the command**, at `CANCEL` and at the end of the run (UFI020): no statement of its own closes it. Where the exit code of its command is refused, the run ends with exit code 3 and the text of the point without a place. After an error the run ends with that error, and the refusal is told before it. A text of `DISPLAY` which is lost at the end of the run (UDI079, [mf-outdd.md](mf-outdd.md)) is told before the refusal.
- **A service program of OpenTP1 decides what it left undone when it comes back** (UTP010, UTP011), and its header (UTP008) is judged with its own policy: the statement which came back is there.
- **The run-time configuration file and the command line take the policy of the first program**, as no statement reaches them.

## Refusals

The text of a refusal is that of the point. With a level that no value supports it tells which level was asked, and by this the tests see which policy counted.

## Known limits

- Java programs which are translated separately take UAR020, UAR022 and UAR027 as the program with `main` decides them. Without a `main`, as when Java code starts a program with `run`, the first program with a packed item that has an unused half byte decides UAR020 and UAR027 (`rules_without_main`); where nobody told, such a number ends the run and is never taken as accepted. What the first program told stays for the JVM: `run` cannot tell a new run from a CALL by a program translated separately. So a program of another dialect or level which Java code starts after it with `run` takes the rule of the first one, without a word (PRT-039).
- What `main` tells of UAR020 and UAR027 replaces all that an earlier program in the same JVM told: the decision, whether such a number is NUMERIC (RM/COBOL only), and whether the half byte is left out (GnuCOBOL only) (PRT-036 to 038). A program which takes its own decision when it begins (`pointsOfNumbers`) changes the decision only, as the dialect of the run stays: RM/COBOL has NUMERIC as before (PRT-041). RM/COBOL gets to Java only with a rule file which has the signs of SIGN"ASCII": with those of the dialect it is refused before anything is written (NUM-610).
- Check, lint and graph read no contents, so none of these rows is told by them: they say the same whether the half byte is zero or not (`check_for.rs::contents_of_an_unused_half_byte_are_not_told_uar020_uar027`).
- UAR022 stays in the JVM after a program of Micro Focus, also for one of another dialect which starts with its `main` (PRT-040).
- Compiled programs do not follow UCA001 and UCA018 where a level accepts them, whichever file has it.
