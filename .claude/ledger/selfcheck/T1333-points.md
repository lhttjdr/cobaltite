# T1333: points of the review (feasibility-checker, from studies/T1333.md and its "Checked")

P1 RM, `a` (no ALTER at all), `b` (ALTER not executed), `d` (not alone in the paragraph), `s` (section 60): output `A` (for `s` `A3`), then a message and status 3, in run and compiled?
P2 `c` (PERFORM of it, ALTER only later) and `e` (`GO TO.` alone in the last paragraph, performed): does it stop at the PERFORM, not after it?
P3 `GO TO.` after its ALTER: goes to the target; after CANCEL, and in a segment from 50 entered again: is it unaltered again, and does it stop?
P4 `GO TO P2` in a paragraph which ALTER names but did not change goes to P2, with no message?
P5 Java with RM and `apps/cobaltite-cli/tests/rm_ascii_signs.toml`: stops in a, b, c with the words of run? Is the comment "as CONTINUE (HRLHLHPDF909)" in `java/statements.rs:2113` narrowed, and the `Reach` right, so that javac does not refuse the code behind?
P6 Do GC with `-std=rm` (rules GC+RM), MF with `RM` and with `DIALECT"RM"`, IBM and ISO:1985 still go on? A row for GC+RM and one for MF with DIALECT"RM"?
P7 The key: default "continue" in the one place, RM alone changes it; in the lists of `rules/src/probe.rs`, `docs/execution/semantic-rules.md` (en, zh, ja) and wherever a test counts the keys? Is a user's rule file which extends RM the same?
P8 The message: does it name the paragraph and what to do (an ALTER before it, or a name after GO TO), and cite Language Reference 12 p. 345 and error 209 rightly? Was the remedy run?
P9 `flow`, graph, check and lint for RM: no edge from `GO TO.` to the next statement, the edge to the targets of ALTER kept; is a paragraph which is only reached by falling through now told as not reached, and is that a row?
P10 The refusal is at the statement, not before the run ("may have a compilation error"): does an RM program with a `GO TO.` which is never reached still end with 0?
P11 Inside IF, EVALUATE, a declarative and with `debugs_by_cause`: does the `Fail` stand only in the way where nothing is set, and are the lines of coverage and DEBUG as before in the other dialects?
P12 Do CTL-140, 141, 264, `gnucobol.rs:1412`, `programs.rs:1240` and `debugging.rs:163` stay unchanged, and is NIST untouched (it runs GC, IBM, ISO1985)?
P13 The guide (`docs/using/control-flow.md`, three languages): who is affected, old and new, message, remedy; and does it not claim anything for ISO 1985 or Hitachi, or call 214 of Micro Focus settled?

Added by the design review, 2027-01-01 (12204cc1bc):

P14 (return) RM with a rule file of the user which gives `run.program-names` or the five keys of `run.files`: CALL, CANCEL, contained programs and declaratives do run, in run, compiled and Java. Is there a row for `GO TO.` after CANCEL, in a program called twice (ALTER stays), in a contained program, and in a declarative, each stopping with the words and status of CTL-338?
P15 (return) Does the message give error 209 to the User's Guide 12, PDF p. 441, and only the stop to the Language Reference 12, PDF p. 345?
P16 MF with the directive `RM` (`brm` of today.log) ended with 3, "needs a screen", before `GO TO.`: a program which gets there, or the reason why none can.
P17 The compiled runs of today.log are a, c and seg only: with the code, each row in all three ways.

Second round, 2027-01-01 (3f41dfb751): P14, P15, P16 answered. For the code review:

P18 The matrix cites `today.log cancel` for URR042, but that line is still the trial with the invalid rule file. The sentence is true (seen by the reviewer with `--dialect RM` alone); the log line is to be renewed.
P19 The Java model ends the run with a STOP RUN of 3, not with `throw`: CTL-353, 355 and 356 (called, contained, declarative) have to show the words and status 3 with the real `throw`.
