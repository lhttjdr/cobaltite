# T1221, points of the review (PM, from the review of T1189)
P1 A PERFORM not covered whose procedure was executed is unknown, not 0, with all derived from it: branch, WHEN, loop, paragraph, section, percentage; STOP RUN, GOBACK, EXIT PROGRAM, ABEND, called programs.
P2 Each copy of a copybook is its own statement with its own id (COV-023), in coverage as in the graph; run, compiled and JaCoCo alike.
P3 Classes: two programs, a contained program, another source's classes in the folder: nothing told for a program that did not run.
P4 What is not known is told by `coverage jacoco` and `coverage report` (number and places), not only in the guide; the 0 stays where every copy has Java code.
P5 The guide with an example before and after (en, zh, ja); who is affected (percentages).
P6 A statement lowered more than once without COPY (parameterized sections): is_copied.
P7 The log with --nocapture and a grep for Skipped.

Added by the design review, round 1 (they could have been named before):
P8 A certain result told as not known: PERFORM A. PERFORM B. with STOP RUN in B: A is covered only if it came back, so B was executed (~/.cobaltite/scratch-moved/T1221-review/line/k.cbl).
P9 How a run ended when it did not end: killed, dumped while it runs, several runs in one jacoco.exec of which one failed or was started by another class.
P10 What ends the run without `throw new` in the generated class: StopRun.ofLibrary, ComesBack, a called program whose source is not given.
P11 How much of a program is known after a run-time error, as a number, and why the runtime does not record the lines which an exception leaves.

Added by the design review, round 2:
P12 The step back over a join: the Java translation can drop an IF whose phrases are empty, so IR has two ways in and Java none and no probe (~/.cobaltite/scratch-moved/T1221-review/r2/c1). By which way control came (GO TO, fall-through, THRU, ALTER, start of the program, join, loop) is a dimension of the table.
P13 What JaCoCo measured: classes left out with includes/excludes, or compiled again after the run, are "missed" in the report (r2/excl).
P14 A session id which several runs share (sessionid= of the agent): equal numbers do not prove the same runs (r2/excl/two.xml, left.txt).

Added by the design review, round 3:
P15 A recorded line `} else if (...)`: what is above it is another branch.
P16 Edges by kind of statement: which statements leave by none of their phrases (READ with an error); AFTER in a loop; a section of which only a later paragraph is performed.
P17 Report and record are appended to: lines of an older text of the program, and a class which only one of the runs measured.

Added by the code review, round 1 (they could have been named before):
P18 Who is at the bottom of the stack when the runtime is loaded: `main`, `<clinit>` of the class with `main` (static blocks: pointers of 4 bytes, the class library calling back), the driver of `test --java`.
P19 Errors which the JVM makes itself: OutOfMemoryError has at most 32 frames or none, whatever MaxJavaStackTraceDepth says.
P20 A sweep which counts "not known" as no error hides a record which is wrongly not whole: there each reason `Run ...` is a fault.
P21 "Has no record": who sees it (classes of an older cobaltite, one run of several without the property) and what to do.

Added by the code review, round 2:
P22 `<clinit>` at the bottom of the stack does not name the class which was started: a class of the user which extends the translated one has the same.
P23 A test of an exception which the statement takes: is there anything else in the statement which tells it as executed (a DISPLAY in ON SIZE ERROR)? Then it cannot turn red.
