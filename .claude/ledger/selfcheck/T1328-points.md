# T1328 review points, from studies/T1328.md (Checked) and the trials in ~/.cobaltite/scratch-moved/T1328fc (patch.py, gen/new.py, r-0.tsv, r-12.tsv)

## S1, IBM, run

P1 Is the base batch308 (or main after it)? S1 takes the IBM half of `is_method()` in the four places of `one_storage.rs` with it. Without `redefining_parameter`, USING BY VALUE B with B REDEFINES A and SET ADDRESS OF A (I_PB_bef) still ends with "A is used, but it has no address".
P2 The value has its own storage (`lower.rs`, after `passed_in_header`): is that storage in `local`, and does `Program::by_value` name it, so that `enter` (interp/src/objects.rs:504) writes there and `undefined.rs:149` sees it? Programs: J_both (two parameters, 4 and 8 bytes: Z=55 W=42), J_fact, J_ws.
P3 The address comes from `Frame::parameters` in `tell_addresses`, not from a second way of setting it; each INVOKE sets it anew: I_P_one and I_PB_one (SET at the first INVOKE only) show 8 at the second.
P4 `IF ADDRESS OF A = NULL` alone, without a SET, is a row (J_ptr: "addr", Z=55), also of D beside the parameter B (I_PD_ask). K_nullset: `IF ADDRESS OF A = NULL SET ADDRESS OF A TO ADDRESS OF W` shows 7, not 42: told under Affected and in the guide.
P5 CALLS-1923-ibm, 1927-ibm and 1927-b-ibm (address_cases.txt, design/cases/calls.tsv, guide lines 630-640 in en, zh, ja) run now for IBM and stay refused for Micro Focus until S2: are the two dialects told apart in each of these places, and in design/calls.md lines 257-262?
P6 New refusal before the run: K_guard, K_guardd (`IF ADDRESS OF D = NULL ... ELSE DISPLAY D`, B the parameter) ended or skipped the branch and are now refused with "D, as it does not have storage of its own, nor is it a parameter" (LR 6.4 p. 264, as in programs). Row, Affected, and the remedy tried.
P7 A longer record on the storage: A PIC X(12), B the parameter of 4 bytes (K_bigfirst, K_bigred): the copy has the length of the parameter; reading behind it ends with the message about the bytes and reads no other item.
P8 Order of bytes: COMP-5 parameter and a BINARY argument (K_comp5) and COMP-2 (K_last): `enter` turns the bytes round in the new storage.
P9 The method invoked again while active stays refused (K_pass), before the value of the first is lost; and I_L_one is left to T1321 S1: does the design say which of the two sets the address last?

## S2, Micro Focus, run and compiled

P10 `lower.rs`, the arm `number.is_some() && !is_method => None`: with `kept_apart` the parameter B of a method takes the pointer of A and not a place of its own. Is it brought in line with programs, or is it said why no program sees it (B is not used then)?
P11 STICKY-LINKAGE "1" and "2", A set and B used: UCA078 at the default stops M_PB_all_1 and _2, right today. Is there a row at the default and at `unguaranteed`, by reference and BY VALUE, for an instance and a class method, and does the guide name the remedy, tried in a method?
P12 Without STICKY-LINKAGE: S_nullset_0 (`IF ADDRESS OF A = NULL SET ADDRESS OF A TO Q`, B the parameter) shows the argument, not the target: another result with status 0. S_guard_0 and S_guardb_0 ran and are refused before the run. All three under Affected and in the guide with an example.
P13 Is each cell of the method compared with the same source as a program (T_ and P_ of the trials), in run and compiled, and do the rows say so?
P14 The two pages on STICKY-LINKAGE speak of programs only: does the guide say that, and is the search in docs/evidence/README.md?
P15 Java with S2: CALLS-1923-mf, 1927-mf and 1927-b-mf are translated once the refusal is gone, and the class does not compile ("cannot find symbol", T1325). Is T1135 in the base, or does Java refuse them with words and a row? CALLS-1932 is refused before the run now, in each way.

## Design review of S1 (8e14659f8a, passed), notes for the coder

P16 The words of CALLS-2106 do not say what to do: "not supported: D, as it does not have storage of its own, nor is it a parameter". They are those of programs. Add the remedy for both, where a parameter has the storage: use B, or SET ADDRESS OF D TO ADDRESS OF B before it (tried in 2106-parameter and 2106-remedy); rows and guide quote the words.
P17 Not in the sweep, which has one class: an inherited method on an object of the subclass, a method which overrides another and invokes SUPER "m1" (two methods active, each with its own copy; not refused as "called again"), and the same method on a second object while the first is active (refused, CALLS-2111). By reading they need nothing, as the copy belongs to the method and not to the class; one row for the first two.
P18 An argument of another length than the parameter stops in `enter` with "... is not described as the parameter ... of the method" before anything is written (interp/src/objects.rs:550). With two parameters, the second wrong: the copy of the first is written already; it is the method's own, and the run ends. One program with ADDRESS OF used, the words as today.
P19 CALLS-1923 and 1927 are of Micro Focus alone now and still cite the pages of Enterprise COBOL; keep those of Micro Focus.
