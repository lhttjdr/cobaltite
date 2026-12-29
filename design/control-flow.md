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
- A PERFORM left by GO TO keeps its entry, also when it is executed again (`performs_stay`, the rule `run.performs-left`). For dialects with `end-when-repeated` it ends the entry of the same PERFORM and all after it. At 10,000,000 entries the run ends with the text of the error 154.
- What a PERFORM keeps for its round, the count of TIMES or the locals of a parameterized section, is saved with the number of entries below it, so that what a GO TO left behind is not taken for it (`Kept`, `SaveFrame`, `RestoreFrame`).
- `Program::settings_at` tells for each statement and WHEN phrase whether OLDNEXTSENTENCE holds there; the flow analysis, `run`, compiled programs and Java all ask it.
- In Java a PERFORM is a call of a method. A program which has one that can be active within itself, or calls others, runs in a thread with a stack of 512 MB (`Cobol.nesting`); a full stack ends the run with a text for the error 154.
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
- **SET condition-name TO FALSE** places the literal of the FALSE phrase by the same rules (HRLHLHPDFC03; format 4 of SET in the Language Reference of Enterprise COBOL 6.4, and in that of RM/COBOL 12, pp. 406 and 408). GnuCOBOL refuses it, not yet done. The standard of 1985 has only TO TRUE; the phrase came with that of 2002 (FCD of 2001, list of changes, item 142), so ISO1985 runs it and `strict` reports it. `Lowerer::false_condition_value` gives it.
- **NUMERIC of a binary item** is true with each value which the PICTURE can have (HRLHLHPDF60H names COMP, COMP-X and COMP-5 for the test). The run compares the number with the limits of the PICTURE.
- **A class without its operand after WHEN** is tested for the selection subject, which has to be an item, or a function which gives characters (HRLHLHPDF903, HRLHLHPDF60H); the function is not yet executed. In every other dialect it is refused, as the grammar reads it in all. An item can be called DBCS, KANJI or JAPANESE where the dialect does not have that class. The grammar has `abbreviatedClassCondition`; a class-name alone is taken for an item by the grammar and is recognised when it is lowered.
- **EXIT SECTION in Java** goes to an empty unit at the end of the section, which is there only if the section has such a statement: the unnamed paragraph of HRLHLHPDF907.
- **PERFORM-TYPE in Java**: `Cobol.Performs` has the PERFORMs which have not come back. If an outer one comes back, an exception leaves the methods of those within it.
- **Conditions are evaluated from left to right, and only as far as the truth value needs it**: HRLHLHPDF60Q001 has the order and "if and when it is necessary", ANSI X3.23-1985 (VI-62) that the evaluation "terminates as soon as a truth value for it is determined".
- **Other dialects**: IBM has the rule for NOT and that for SET too (Language Reference of 6.4, pp. 198, 287, 288, 443); RM/COBOL that for SET; GnuCOBOL neither (measured). Only Micro Focus has a page for PERFORMs which stay active.

## Refusals

- Operands which the pages do not let be compared or tested: a number with decimals against characters (HRLHLHPDF60C), a numeric item with ALPHABETIC or a class-name, an alphabetic one with NUMERIC (Micro Focus), floating point with a class condition (HRLHLHPDF60H).
- An abbreviation after a condition-name (HRLHLHPDF60Q); fewer selection objects than subjects (HRLHLHPDF903); EXIT PERFORM outside an in-line PERFORM (HRLHLHPDF907).
- A class condition of a group of length 0, where the program comes to it (UDT060): HRLHLHPDF60H and HRCDRHCDIR7G contradict each other.
- SET TO TRUE with the numeric literal 0 for an item with BLANK WHEN ZERO, before the program runs (UDT061): two sentences of HRLHLHPDF40R.
- NUMERIC of a binary item with a value which its PICTURE cannot have, where the program comes to it (UDT068): no page tells the result.
- SET TO FALSE without the FALSE phrase in the VALUE clause (HRLHLHPDFC03), before the program runs.
- In Java, PERFORM-TYPE other than "MF" with DECLARATIVES, ENTRY or parameterized sections, before the program runs; and a PERFORM which comes back after the one it was executed in, where the program comes to it: its method has been left.
- More PERFORMs with one end than PERFORM-TYPE lets come back (HRCDRHCDIR53): only where the program comes to it, as the number depends on the way.

## Known limits

- A class without its operand cannot be combined with another condition in one WHEN, as `WHEN NUMERIC OR = SPACES` (HRLHLHPDF903): refused in all three ways.
- cobc 3.2 keeps PERFORMs active too, by default and with `-std=mf`, and with `-std=ibm` the first end which is reached comes back (measured). For GnuCOBOL and IBM a PERFORM executed again still ends the one before.
- What the graph says of the order of statements is not compared with these programs. Lint names no paragraph or statement as never executed whose output a row expects.
