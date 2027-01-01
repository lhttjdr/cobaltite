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
- In Java a PERFORM is a call of a method. With `any-end-comes-back`, in a program where the end of another range than the innermost can be reached (`meets_other_ends`: a GO TO, EXIT SECTION, or a range over the end of another), every range goes through `perform`, `Cobol.AnyEnd` has the entries, and `Cobol.CameBack` leaves the calls down to the one which comes back.
- A program which has one that can be active within itself, or calls others, runs in a thread with a stack of 512 MB (`Cobol.nesting`); a full stack ends the run with a text for the error 154.
- `End::Altered` reads the last ALTER of its paragraph in this call. Of a program which has come back it stays until the program is cancelled.

## ALTER, for each call

**Each call begins with the GO TOs as they are written, and when it ends the call around it has its own changes again.** Micro Focus: "Whenever an instance of a function, method or program is activated […] the GO TO statements referred to by ALTER statements are set to their initial states" (`lyz1742953030681`, VC 12.0 en; HRLHLHCPRO01U958, ED 2.1 en); after EXIT PROGRAM the state of the caller "is identical to that which existed at the time it executed the CALL" (HRLHLHPDF907, ED 7.0 en).

| A call begins | GO TO which ALTER can change | When it ends |
| --- | --- | --- |
| of a program which has not come back | as written | the call around it has what it had |
| of a method, by each INVOKE | as written | the same; what this one changed is gone |
| of a function of the user | as written (MUF-076) | gone |
| of a program after it came back | as the last call left it: "the state of the program […] remains unchanged from its state when last exited" (HRLHLHPDF804, ED 7.0 en) | stays for the next CALL |
| after CANCEL, and of an INITIAL program | as written | |

The page on the active state says of a program too that each activation begins anew. That and HRLHLHPDF804 contradict each other for the fourth line; Cobaltite keeps the change there (CTL-405). Inside of a recursion they agree. The fourth line holds also for a program which is recursive, when no activation of it is running (CTL-419).

**A paragraph in an independent segment** (50 and above, where `run.independent-segments` renews them) is renewed by control which comes into the segment from elsewhere. Neither the CALL nor the way back from it is that: the call begins with all as written, and the one around it goes on in its segment with its changes (CTL-406).

**A USE procedure** is of the call in which it is executed (CTL-408). A GLOBAL one for a contained program is of the last call of its program (CTL-417).

### Where the change is

The change is no place in the memory of the program, so `Program::local` does not have it. Each way has its own store:

- **Run.** `Loaded::altered` has those of the call which is active. `Frame::altered: Option<HashMap>` has those of the call around: at the entry of a call the map is taken out of `Loaded` and an empty one is left, where the program has not come back (`enter_program_at`) or is a method (`enter`, `enter_method` of `objects.rs`). `None` in all other frames, also in that of a GLOBAL declarative. `leave` puts it back, and so does `unwind` of `cics.rs`, which ends calls without `leave`, from the innermost frame outwards. Frames of a link level which `unwind` drops go with it: their map is never written into the level which stays, also where that one has the same program loaded (CTL-420). `activate` clears the map as before.
- **Run, segments.** `renew_segment` is asked after a step only if the number of active calls (`callers.len()`) is what it was before it. The number of the program does not tell it, as it is the same on both sides of such a call.
- **Compiled.** `@alt<program>.<paragraph>` has those of the active call. `cbl_enter` of a program with `alters` whose `active` is above 1 puts their values on `Ctx::altered[id]`, a stack for each program beside `activations`, and sets them to -1; `cbl_came_back` takes them off. The table of `cbl_alters` tells where they are; it is emitted where a program has ALTER and is recursive, not only with links of CICS. `Below` of `levels.rs` has the stacks, as it has `activations`, and `restart_level` empties them. The entry of a method stores -1 behind `cbl_enter`, as `activate` does. Segments need nothing: a jump into one has its own label, a CALL has none.
- **Java.** `saveFrame` has the fields of ALTER and the field of the segment, and sets them to null and 0 for the new call, but only while an activation of the program is running (`Cobol.isRunning`, which `Cobol.enters` and `Cobol.leaves` count at every call of a program which can be called while it is running). When none is running, `saveFrame` gives null and the call begins as the program was last left, and `restoreFrame` does nothing (CTL-405, CTL-419). `restoreFrame` gives the fields back after a call which was running; a method has an object for each INVOKE.

### IBM: refused in a recursive program

**ALTER in a program with RECURSIVE, or in a method, is refused before anything runs** (`Lowerer::alter`, so in `run`, `compile`, `java` and `check --json --for`): "Do not use the ALTER statement in programs that have the RECURSIVE attribute, in methods, or in programs compiled with the THREAD option" (Enterprise COBOL 6.4 Language Reference, p. 317; the same in each edition which has RECURSIVE: 3.1 to 6.5, OS/390 and VM 2.2, Linux on x86 1.2, ILE COBOL 6.1 and 7.3). The condition is `is_recursive` and `Recursion::Recursive`, the value which only the rules of IBM have. The statement is refused where it stands, also if it is never reached.

`not supported: ALTER in R, which is RECURSIVE, as Enterprise COBOL does not allow it (Enterprise COBOL 6.4 Language Reference, p. 317). Use GO TO ... DEPENDING ON with an item of LOCAL-STORAGE, or an IF`; in a method `ALTER in a method, as …`.

A program with LOCAL-STORAGE and without RECURSIVE runs (CTL-412). The remedy which the message names runs: `GO TO ... DEPENDING ON` with an item of LOCAL-STORAGE (CTL-418). Programs with THREAD need RECURSIVE too (p. 103). Not yet: the other elements which the page names for a recursive program (p. 102), such as GO TO without a procedure-name.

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
- **VALUE of a level 88 and of a level 78**: an operator has a space after it (HRLHLPDF603S001), so `1 -1` is two literals. A level 88 has both; a level 78 of Micro Focus is refused (`refuse_signs_as_operators` of cobaltite-semantics), and GnuCOBOL takes the sign for the operator. VALUE of a data item with several literals is refused by the format of the dialect (HRLHLHPDF414IMG; `several_values`).
- **SET condition-name TO TRUE** places the first literal by the rules of VALUE (HRLHLHPDFC03, HRLHLHPDF40R; the rule `run.set-condition`): JUSTIFIED does not count, and an edited item takes a nonnumeric literal or a figurative constant as it is written, a numeric literal as if it were moved. The word ZERO is no numeric literal: it gives zeros, and the condition is true after it (NUM-400 to 411 of [the table of numbers](cases/move-arithmetic.tsv)).
- **SET condition-name TO FALSE** places the literal of the FALSE phrase by the same rules (HRLHLHPDFC03; format 4 of SET in the Language Reference of Enterprise COBOL 6.4, and in that of RM/COBOL 12, pp. 406 and 408). For GnuCOBOL it is a MOVE (cobc 3.2). The standard of 1985 has only TO TRUE; the phrase came with that of 2002 (FCD of 2001, list of changes, item 142), so ISO1985 runs it and `strict` reports it. `Lowerer::false_condition_value` gives it.
- **NUMERIC of a binary item** is true with each value which the PICTURE can have (HRLHLHPDF60H names COMP, COMP-X and COMP-5 for the test). The run compares the number with the limits of the PICTURE.
- **A class without its operand after WHEN** is tested for the selection subject, which has to be an item, or a function which gives characters (HRLHLHPDF903, HRLHLHPDF60H); the function is not yet executed. In every other dialect it is refused, as the grammar reads it in all. An item can be called DBCS, KANJI or JAPANESE where the dialect does not have that class. The grammar has `abbreviatedClassCondition`; a class-name alone is taken for an item by the grammar and is recognised when it is lowered.
- **EXIT SECTION in Java** goes to an empty unit at the end of the section, which is there only if the section has such a statement: the unnamed paragraph of HRLHLHPDF907. So it leaves the PERFORM of the last paragraph too, in every dialect (CTL-263, 283 to 285): Language Reference of Enterprise COBOL 6.4, p. 345; CD 1.2 of ISO/IEC 1989:20xx, p. 481, general rule 12; cobc 3.2.
- **FROM and BY of VARYING and AFTER** are evaluated each time the item is set or takes a step, never once for the loop (HRLHLHPDFB01; Enterprise COBOL Language Reference 6.4, p. 420; ANSI X3.23-1985, VI-113 to VI-118). The item of AFTER gets the value of FROM at the start and after each step of an item around it, and its step from its own BY. An expression in FROM or BY is ours: the pages have a literal, an identifier or an index-name there, and it follows the same steps.
- **In Java** the loop is written from the operations of the phrase: the first one is FROM, the last one the step. Between them FROM of an AFTER phrase stands once more for each phrase around it, also as a sum (CTL-365 to CTL-372).
- **PERFORM-TYPE in Java**: `Cobol.Performs` has the PERFORMs which have not come back. If an outer one comes back, an exception leaves the methods of those within it.
- **Conditions are evaluated from left to right, and only as far as the truth value needs it**: HRLHLHPDF60Q001 has the order and "if and when it is necessary", ANSI X3.23-1985 (VI-62) that the evaluation "terminates as soon as a truth value for it is determined".
- **Other dialects**: IBM has the rule for NOT and that for SET too (Language Reference of 6.4, pp. 198, 287, 288, 443); RM/COBOL that for SET; GnuCOBOL neither (measured). Only Micro Focus has a page for PERFORMs which stay active; in GnuCOBOL they do so too (measured with cobc 3.2). `GC+IBM` and `GC+MVS` have the value `any-end-comes-back`, see below. `ISO1985` takes over the value of `GC`, as the standard does not define it.
- **`-std=ibm` and `-std=mvs`: the end of any active range comes back**, the innermost of those which end there, and ends all executed after it. A PERFORM TIMES has one count. The end of a last paragraph and then that of its section are two places, and EXIT SECTION goes behind the first. The rule gives what cobc 3.2 gives for some 1,000 random programs with PERFORM, THRU, TIMES, GO TO, EXIT and SORT (CTL-231 to CTL-241 are such ones), and for declaratives (CTL-220, CTL-242). Three of them end abnormally with cobc, where a SORT is executed again which was left.

## Refusals

- With `any-end-comes-back`: a SORT executed again after it was left (CTL-229, CTL-239, CTL-240; with cobc 3.2 the programs of these rows go on). For GnuCOBOL with any rules: GO TO out of the DECLARATIVES (CTL-222, CTL-223, CTL-230), RECURSIVE (CTL-226, CTL-227) and XML PARSE (CTL-228); the rows have what cobc 3.2 shows.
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
- For IBM and RM/COBOL a PERFORM executed again ends the one before; no page of them tells it.
- What the graph says of the order of statements is not compared with these programs. Lint names no paragraph or statement as never executed whose output a row expects.
