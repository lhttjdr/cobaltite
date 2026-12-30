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
