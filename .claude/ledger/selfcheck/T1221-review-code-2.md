# T1221, code round 2 (uncommitted on f1d39771e = T1221-logs/code-written.patch, checked identical): RETURN, for one condition in Cobol.java

Read: Cobol.Left, who counts as a start, the messages, the guide in en, zh and ja, design/coverage.md, COV-137 to 140 and their tests; the difference to code-round1.patch. Nothing of the patch was compiled or run by me; controls-record.log is the author's.

## Holds the run

1. **False 0, new with the correction of A3: a class of the user which extends a translated one counts as the program's own start.** `isStart` takes `<clinit>` of a translated class with a `main` at the bottom of the stack as "the JVM starts that class itself". The JVM also initializes the superclass before the `main` of the class which it starts, and then nothing of that class is on the stack.
   Tried with small classes of the same shape (~/.cobaltite/scratch-moved/T1221-review/code1/clinit/sub): `public class Mine extends Ends`, whose `main` calls `new Ends().run()` and catches RuntimeException. `java Mine` gives the bottom `Ends.<clinit>`, as `java Ends` does; a class which only uses Ends gives its own `main`.
   Effect: a subscript error of the JVM in ENDS is taken by Mine and never comes to `Cobol.failed`. The record is `whole` without its lines, and the PERFORM around it is told 0 though it was executed. It needs a program with such a static block (pointers of IBM or MF, class library). The translated classes are public and not final.
   The comment of `start` ("were it another one which uses it, that one's `main` or thread would be at the bottom") and step 1 of "The record" in the design say otherwise.
   Way: for `<clinit>` ask also which class was started. `sun.java.command` was `Mine` in the one case and `Ends x` in the other: its first word has to be the class; anything else (absent, a jar) stays `other-main`, whose remedy "start it by its own class" is then true. A line in COV-043 and in records_which_are_not_whole, with a program that has the static block.

## Does not hold the run, correct it in the same go

2. COV-137 cannot turn red, so the open `control` line on it is not true (by reading). Without `Left.here()` in `DivisionByZero` the DISPLAY in ON SIZE ERROR is still covered, and it tells the COMPUTE and the IF as executed. Use `ON SIZE ERROR CONTINUE`: then only the record tells of the COMPUTE.
3. design/coverage.md, step 1 of "The record": "It and adds a hook".
4. The numbers in docs/ai/ai-loop.md (32, 303-315; zh, ja) are still those of before: known, measured in the run, before the hand-over.

## Answered

- A1: every VirtualMachineError, also as a cause, is `full`, before anything is noted; message, design and guide say stack or memory. A2: the driver is a start. A3: both static blocks, with point 1 as the rest.
- B4 to B8: remedy of "has no record" and its guide line; a class not in the report or not in the folder; `dumped`; usage; design. The three languages say the same.
- C9: `here`, `of` and `loaded` ask FILE before any lock: no cost left without the property.
- D10 to D12, D14: tests and lines are there. D13: PERFORM-TYPE is there; the size error see 2.
- The sweep fails on each reason `Run ...` but a full stack or memory.
