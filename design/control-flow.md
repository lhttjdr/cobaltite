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
- `End::Altered` reads the last ALTER of its paragraph, which stays until the program is cancelled.

## Steps

1. The grammar reads a statement; NOT in an abbreviated relation is either part of its operator or a word of its own.
2. Each condition is lowered with the last subject and operator which were written. What a combination of operands does not allow is refused here, before anything runs.
3. PERFORM pushes an entry. At the end of a procedure the entry on top is taken if it ends there; if not, control goes on to the next procedure.

## Decisions

- **NOT before an abbreviated relation**: part of the operator before GREATER, >, LESS, <, EQUAL and =; a logical NOT before >=, <= and their words, so that it is not taken over by the next object (HRLHLHPDF60Q).
- **Only the end of the innermost active PERFORM is recognised** (HRLHLHPDFB01), also if an outer one ends at the place reached. PERFORM-TYPE changes that (HRCDRHCDIR53).
- **A PERFORM may perform the procedure it is in** (HRLHLHPDFB01), and each of them comes back.
- **EXIT SECTION goes behind the last paragraph** of the section, before what brings back a PERFORM which ends with that paragraph (HRLHLHPDF907).
- **SET condition-name TO TRUE** places the first literal by the rules of VALUE: JUSTIFIED and BLANK WHEN ZERO do not count (HRLHLHPDFC03, HRLHLHPDF40R).

## Refusals

- Operands which the pages do not let be compared or tested: a number with decimals against characters (HRLHLHPDF60C), a numeric item with ALPHABETIC, floating point with a class condition (HRLHLHPDF60H).
- An abbreviation after a condition-name (HRLHLHPDF60Q); fewer selection objects than subjects (HRLHLHPDF903); EXIT PERFORM outside an in-line PERFORM (HRLHLHPDF907).
- More PERFORMs with one end than PERFORM-TYPE lets come back (HRCDRHCDIR53): only where the program comes to it, as the number depends on the way.

## Known limits

- The rows with the state `defect` are wrong or refuse valid code: not yet corrected.
- The rows with `no` for Java are refused there: EXIT SECTION, PERFORM-TYPE other than "MF", and GO TO without a name, not yet translated.
- What the graph says of the order of statements is not compared with these programs. Lint names no paragraph or statement as never executed whose output a row expects.
