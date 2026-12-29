# Conditions and control flow

Cases: [cases/control-flow.tsv](cases/control-flow.tsv), each with its program in `apps/cobaltite-cli/tests/control_cases.txt`.

## Purpose and limits

Relation, class, sign, switch and condition-name conditions, combined and abbreviated ones, IF, EVALUATE, PERFORM, GO TO, ALTER, EXIT, NEXT SENTENCE and SET of condition-names, by the rules of Micro Focus.

- SEARCH is with the tables, exceptions of files with the files, CALL and GOBACK with the calls.
- Statements for debugging and parameterized sections use the same PERFORM, and have no rows here.

## Parts

| Where | What | Used by |
| --- | --- | --- |
| `cobaltite-grammars/kg/Cobol.kg` | the forms of the statements and conditions | all |
| `cobaltite-ir/src/conditions.rs` | conditions: abbreviations, the kinds of operands, class and sign, WHEN | run, compile |
| `cobaltite-ir/src/statements.rs` | the statements, as blocks which end with an `End` | run, compile |
| `cobaltite-interp/src/lib.rs` | the active PERFORMs and where they come back | run |
| `cobaltite-runtime/src/performs.rs` | the same with a PERFORM-TYPE other than "MF" | run, compile |
| `cobaltite-llvm` | the same as machine code | compile |
| `cobaltite-java/src/procedures.rs`, `statements.rs` | methods and loops instead of blocks | java |
| `cobaltite-semantics/src/flow.rs` | the steps and what can follow each | check, lint, graph |

## Data and states

- A procedure is a list of blocks. `End::Perform` goes to the first block of its range and names the last procedure of it; `End::Return` at the end of each procedure goes back or on.
- The active PERFORMs are a stack for each call of a program: which PERFORM, the last procedure, where to go on.
- With a PERFORM-TYPE other than "MF" each end of a range is a bucket (`Buckets`), whatever is on top of the stack.
- A PERFORM left by GO TO keeps its entry, also when it is executed again (`performs_stay`, the rule `run.performs-left`). For GnuCOBOL the count of TIMES is one for all executions of a statement (`stay-active-with-one-count`), else each has its own. For `-std=ibm` and `-std=mvs` it is one count too, and the end of any entry counts (`any-end-comes-back`). For dialects with `end-when-repeated` it ends the entry of the same PERFORM and all after it. At 10,000,000 entries the run ends with the text of the error 154.
- What a PERFORM keeps for its round, the count of TIMES or the locals of a parameterized section, is saved with the number of entries below it, so that what a GO TO left behind is not taken for it (`Kept`, `SaveFrame`, `RestoreFrame`). A GLOBAL declarative for a contained program is as a call of its program: the counts of TIMES are kept for it as one frame, and given back at its end (`Program::declared_counts`; in Java the fields for counts in `apart`; CTL-248, CTL-249, CTL-280).
- `Program::settings_at` tells for each statement and WHEN phrase whether OLDNEXTSENTENCE holds there; the flow analysis, `run`, compiled programs and Java all ask it.
- With `any-end-comes-back` the end of a procedure takes the last entry which ends there, and all after it (`Ends`, which finds it without looking at each entry). The PERFORM of a SORT procedure, of XML PARSE and of a declarative is an entry like others. A GLOBAL declarative for a contained program has a stack of its own, and an entry which was active when that program was called does not come back in it (CTL-242 to CTL-245): the frame of the declarative in run and compiled programs, in Java `CobolFile.Declarative.apart`, which puts the entries of `Cobol.Performs` aside. EXIT SECTION before an empty last paragraph goes to that paragraph in Java, with the mark that its end is passed (`leaves_through`, CTL-246).
- In Java a PERFORM is a call of a method. With `any-end-comes-back`, in a program where the end of another range than the innermost can be reached (`meets_other_ends`: a GO TO, EXIT SECTION, or a range over the end of another), every range goes through `perform`, `Cobol.Performs` has the entries, and `Cobol.CameBack` leaves the calls down to the one which comes back.
- A program which has one that can be active within itself, or calls others, runs in a thread with a stack of 512 MB (`Cobol.nesting`); a full stack ends the run with a text for the error 154.
- `End::Altered` reads the last ALTER of its paragraph, which stays until the program is cancelled.

## Steps

1. The grammar reads a statement; NOT before a relational operator is in the node of the operator.
2. Each condition is lowered with the last subject and operator which were written. Whether the NOT goes with the operator to the next object is the rule `run.abbreviated-not`. What a combination of operands does not allow is refused here, before anything runs.
3. PERFORM pushes an entry. At the end of a procedure the entry on top is taken if it ends there; if not, control goes on to the next procedure.

## Decisions

- **NOT in an abbreviated condition**: part of the operator before GREATER, >, LESS, <, EQUAL and =; before all others, as >=, <=, <>, EXCEEDS and EQUALS, a logical NOT, which the next object does not take over (HRLHLHPDF60Q). Also right after the subject, `A NOT >= B OR C`: 60Q has the rule for the whole condition, and that "NOT and the next key word" are one operator (HRLHLHPDF60A) is said of one relation, whose truth is the same either way.
- **Only the end of the innermost active PERFORM is recognised** (HRLHLHPDFB01), also if an outer one ends at the place reached. PERFORM-TYPE changes that (HRCDRHCDIR53).
- **A GO TO out of a range takes nothing off the stack**: the PERFORMs are kept on a stack (HRLHLHDRMF01U919), and the error 154 "usually results if you have used GO TO to jump out of the range of a PERFORM" (emrunt of Server Express 2.0). So a later way to that end comes back behind the first PERFORM.
- **A PERFORM may perform the procedure it is in** (HRLHLHPDFB01), and each of them comes back.
- **EXIT SECTION goes behind the last paragraph** of the section, before what brings back a PERFORM which ends with that paragraph (HRLHLHPDF907).
- **SET condition-name TO TRUE** places the first literal by the rules of VALUE (HRLHLHPDFC03, HRLHLHPDF40R; the rule `run.set-condition`): JUSTIFIED does not count, and an edited item takes a nonnumeric literal or a figurative constant as it is written, a numeric literal as if it were moved.
- **Conditions are evaluated from left to right, and only as far as the truth value needs it**: HRLHLHPDF60Q001 has the order and "if and when it is necessary", ANSI X3.23-1985 (VI-62) that the evaluation "terminates as soon as a truth value for it is determined".
- **Other dialects**: IBM has the rule for NOT and that for SET too (Language Reference of 6.4, pp. 198, 287, 288, 443); RM/COBOL that for SET; GnuCOBOL neither (measured). Only Micro Focus has a page for PERFORMs which stay active; in GnuCOBOL they do so too (measured with cobc 3.2). `GC+IBM` and `GC+MVS` have the value `any-end-comes-back`, see below. `ISO1985` takes over the value of `GC`, as the standard does not define it.
- **`-std=ibm` and `-std=mvs`: the end of any active range comes back**, the innermost of those which end there, and ends all executed after it. A PERFORM TIMES has one count. The end of a last paragraph and then that of its section are two places, and EXIT SECTION goes behind the first. The rule gives what cobc 3.2 gives for some 1,000 random programs with PERFORM, THRU, TIMES, GO TO, EXIT and SORT (CTL-231 to CTL-241 are such ones), and for declaratives (CTL-220, CTL-242). Three of them end abnormally with cobc, where a SORT is executed again which was left.

## Refusals

- With `any-end-comes-back`: a SORT executed again after it was left (CTL-229, CTL-239, CTL-240; with cobc 3.2 the programs of these rows go on). For GnuCOBOL with any rules: GO TO out of the DECLARATIVES (CTL-222, CTL-223, CTL-230), RECURSIVE (CTL-226, CTL-227) and XML PARSE (CTL-228); the rows have what cobc 3.2 shows.

- Operands which the pages do not let be compared or tested: a number with decimals against characters (HRLHLHPDF60C), a numeric item with ALPHABETIC, floating point with a class condition (HRLHLHPDF60H).
- An abbreviation after a condition-name (HRLHLHPDF60Q); fewer selection objects than subjects (HRLHLHPDF903); EXIT PERFORM outside an in-line PERFORM (HRLHLHPDF907).
- A class condition of a group of length 0, where the program comes to it (UDT060): HRLHLHPDF60H and HRCDRHCDIR7G contradict each other.
- SET TO TRUE with the numeric literal 0 for an item with BLANK WHEN ZERO, before the program runs (UDT061): two sentences of HRLHLHPDF40R.
- More PERFORMs with one end than PERFORM-TYPE lets come back (HRCDRHCDIR53): only where the program comes to it, as the number depends on the way.

## Known limits

- The rows with the state `defect` are wrong, or valid code which one of the three ways refuses: not yet corrected. With `no` only for Java they are EXIT SECTION, PERFORM-TYPE other than "MF", and GO TO without a name, not yet translated.
- For IBM and RM/COBOL a PERFORM executed again ends the one before; no page of them tells it.
- NUMERIC of an alphabetic item is executed, though HRLHLHPDF60H does not allow it; refusing it stops programs which run now.
- What the graph says of the order of statements is not compared with these programs. Lint names no paragraph or statement as never executed whose output a row expects.
