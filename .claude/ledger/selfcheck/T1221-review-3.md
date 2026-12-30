# T1221, design round 3 (3d0679e5f): RETURN

Trials: ~/.cobaltite/scratch-moved/T1221-review/r2/elif, r3. The way (lines of Java only, the sweep) is right. Five rules still give a false 0 or 1.

## A. False results

1. False 1, tried with proto.py (r2/elif): `EVALUATE TRUE WHEN K = 1 MOVE 1 TO A WHEN X(I) = 2 ...`, X(I) fails. Java: `a = 1;` / `} else if (t.x[i - 1] == 2) {`. The recorded line begins with `}`; the straight run goes back from it into the other branch, so MOVE 1 is told as executed; run says 0. The same with ELSE IF. Rule: no step back from a recorded line (or the first line of its statement) which begins with `}`, `else`, `case`, `default` or `catch`.
2. False 1: another edge as "every other edge is not executed" (r3/c): READ with AT END on a file which is not open, status 47: run counts at-end 0 and not-at-end 0; the rule tells not-at-end 1. Conclude only where the edges are all ways out: IF, EVALUATE. For READ, WRITE, CALL and the others with phrases for errors: not known. Say it by statement.
3. False 1: a section by "a statement in it is" (r3/a): PERFORM P2, the second paragraph of section S: run counts section S 0 and P2 1. A section: its first statement is executed, or not known. Look at a paragraph with ENTRY in it too (not tried).
4. False 0: PERFORM VARYING I ... AFTER J ... whose inner loop ends at once (r3/a): the body has 0, but `loop` of I has 3. "The first of all behind it is not" must not reach through the condition of AFTER: a statement with more than one pair of loop and loop-exit: `loop` of the outer ones is not known when the body is not executed.
5. False 1: a record of another text (COV-088 itself says "the recorded lines are executed"; by reading): jacoco.exec and the record are both appended to; the program is changed, translated and run again. The recorded lines of the first run are lines of the old text and are read in the new one: a line never executed is told as executed, and the lines before it. Note in the record with each loaded class a hash of its class file (as a resource, before the agent changes it); a run whose hash is not that of the class in <classes> gives nothing for this class, and the class is not known.
   The same line can say whether JaCoCo measured the class IN THIS RUN (it has a method `$jacocoInit`): two runs in one report, one with excludes=, the other without: the class is "measured" by the second, and what only the first executed is told as 0.

## B. Of round 2, not answered; binding for the code

6. (9) Remedy of `cut`: with a full stack the option of the message does not help unless it is larger than the stack: say another text (the stack was full). A trace without frames is `-XX:-OmitStackTraceInFastThrow`.
7. (10) Where `output`, `jmx` and MaxJavaStackTraceDepth are read (the arguments of the JVM, JAVA_TOOL_OPTIONS, jacoco-agent.properties); what cannot be read: not `whole`.
8. (10) No `main` at the bottom of the stack (a thread of a test framework): `other-main`.
9. (11) SIGTERM: the hook looks for the running program as its first action, before JaCoCo has written; the small rest is a known limit.
10. (13) Matrix: "cut" stands for every kind of end; a STOP RUN 3000 calls deep is whole (StackWalker is not cut): a row. The other wrong cells are gone.
11. (14) docs/ai/ai-loop.md:32 "agrees with run --coverage" is not in the self-check.

## C. Matrix and proof

12. Missing in "what is told": the edge by kind of statement (IF, EVALUATE, loop, loop with AFTER, AT END, INVALID KEY, SIZE ERROR, OVERFLOW, EXCEPTION, GO TO DEPENDING), and section apart from paragraph. The model had only statements: edges and procedures were "read only", and there are points 2 to 4.
13. COV-098: by default a hundredth of the programs; the code of this task is handed over with all of them once, and the count of 0 told is printed too (the sample had 13).
