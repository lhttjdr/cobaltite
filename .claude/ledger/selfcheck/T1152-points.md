# T1152 review points (feasibility-checker, 2026-12-31; from studies/T1152.md section 9, cases.md, returns of T1108)

P1 Do STR-197 and STR-198 (runs of spaces and a line end between words) run at the default level, with no point met? A design in which "space compressed" itself is a point makes both impossible.
P2 Is each point met only by a source which has the matter in doubt: `"a  b"` (two spaces in a literal), a comment line, `*>`, a hyphen in column 7, a lower-case letter outside of a literal? `EXEC S "a b" END-EXEC` with one space must run.
P3 Is each point refused where the program is lowered, so that a DISPLAY before the EXEC prints nothing, in run, compiled and Java, and is it tested at the default and at `unguaranteed`, with the text which is passed then?
P4 S has P PIC X(80) and shows P(1:25), then P: run and compiled show the first and stop at the second as for a literal. Is Java "not yet" with the reason of T1295, and is `java/src/calls.rs` `give` unchanged?
P5 S does MOVE SPACES TO P, and the EXEC is executed twice (PERFORM 2 TIMES): is the text whole the second time in the three ways?
P6 Do `EXEC ORACLE`, `EXEC TOOLS`, `EXEC IAF`, `EXEC ADO` and `EXEC HTML` give the result of today, with and without `--sql oracle` or `openesql`? One of them as CALL "ORACLE" is wrong.
P7 Do SQL, CICS and DLI without their directive keep the message of today, and do the guide and the table say that this form is not yet done?
P8 Does the name go the way of CALL (`mapped`, `cut_name`, `call_letters`, `refuses_call_program`): `EXEC s` with PROGRAM-ID S and with "s", under CASE and NOCASE; `EXEC "S"`; a dotted name; a name which is not there; a name of the library, as `EXEC CBL_AND`?
P9 Is each place which looks for `callStatement` itself in a `reader` line: `backend/index.rs:88`, `return_code.rs:213`, `dataflow.rs:238`, `user_functions.rs:386`, `prototypes.rs:597`, `any_length.rs:275`, `ir/cics.rs:1555`, `java/procedures.rs:528`, `graph/shared.rs:130`, `moved.rs:62`? S sets RETURN-CODE and M asks it after the EXEC: does check say anything wrong?
P10 Does the graph have the CALLS edge M to S, `find callers S` the statement, and `check` no complaint about sizes which `CALL "S" USING "..."` with the same text would not have? Where a `Call` has no tree for its argument: what do its readers get?
P11 Does the statement stay refused with IBM, GnuCOBOL, Fujitsu, Hitachi and RM, with a row?
P12 Are words in the text no uses of items: `EXEC S A END-EXEC` with an item A gives the letter A and not its value, and check goes on saying what it says of A today?
P13 COPY and REPLACE between EXEC and END-EXEC, with `--preprocess` and without: which text is passed, and is there a row or a refusal?
P14 Is each refusal's remedy (`CALL "S" USING` a literal with the text wanted) tried exactly as the message says it?
