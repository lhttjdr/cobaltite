# T1141 slice A code (f9e78bfc1): unit review RETURN
U1 DLI-022: the expectation was changed to the program's 002BBB; SC19-3647-01 p. 220: "IMS disregards L at the root level", CUST is the root. The segment goes out of this case, and the defect is a row of its own (DLI-194 of the designer; T1182 corrects command codes: name it there). An expected result is never taken from the output.
U2 Guide, Micro Focus table (en, zh, ja): "The way out for all: MOVE SPACES TO the whole memory first" is not true for three entries (no `)`: AJ; `*Q`: GL; a 2-byte area length): say which way out fits which, run each.
U3 The same table: PURG of A(1:4) with LL 9 needs a case.
U4 The designer's corrections (dli.md, dli.tsv) are committed with it.
U5 Run compile.rs `returning_of_routines_of_the_run_time_system_uca040_…` and call_cases.

Code review (a117de9730d3aed72): RETURN; the rule is right. C1 = U1 (main gives 002BBB for CUST*L too: dli/exec/store.rs:424; T1182 corrects it in its DL/I part), C2 = U2, C3 = U3, and
C4 Java refusing `ims` when the program starts has no test: beside `java_refuses_mq_…` in crates/cobaltite-java/tests/descriptions.rs; the comment in dli_cases.rs names CobolInput, it is CobolDescription.
Line 18 of T1141-code.tsv is not true (stopped at p. 219).
**An expected result is never changed to what the program shows. When both differ: the page and the page behind it, then a defect row or a correction.**
