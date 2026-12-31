# T1339 review points (P1-P13), from studies/T1339.md (Checked), cases.md and the trials in ~/.cobaltite/scratch-moved/t1338-feas

P1 `emit_activation` (activations.rs): is the check of `own` left out only for `computes_only`, and does `check_subscripts_beside` (NOBOUND with NOBOUNDOPT) still refuse beside a computing function? It hangs in the walk which is left out. Program: `T (J) + ADDUP (X Y)` with NOBOUNDOPT.
P2 `computes_only` is known in semantics `check` only behind the loop over the units, `one_in_each_unit` is called in it: where is it known now, also for a function which refers to another one?
P3 `one_in_each_unit`: one that does more in the middle of three, `ONE (Y) + SHOW (X) + ONE (Z)` runs; `ONE (Y) + SHOW (X) + ONE (X)` is refused with "can change the operand X"; two that do more are refused in every order of the three.
P4 `emit_leaf` (conditions.rs) takes one reference of the subject and one of the object: `IF ONE (X) + ONE (Y) = 1 OR 2` and `IF 3 = ONE (X) OR ONE (X) + ONE (Y)`, run and compiled, no internal error of `all_emitted`. And its own test for two functions which do more: over all of them, not the first of each side.
P5 STICKY-LINKAGE"2": `IF PUREF (X) = 1 OR CHANGE (K)`, `EVALUATE PUREF (X) WHEN CHANGE (K)` and `COMPUTE Z = PUREF (X) + CHANGE (K)` after `PUREF (X K)` are refused; with CHANGE (Y) they run. Is the refusal at one place (`check_beside_in`, at the node of the other reference), also where that node is the root of the scope?
P6 The words of P5 name K, though the statement does not write it, and the function which keeps it; the remedy was tried as it is written.
P7 `kept_links` (reach.rs) knows only units around this one: is it said that T1338 has to widen it, and does P5 use the same list?
P8 Operand and receiver in LINKAGE with both parameters of the unit one storage (`CALL "SUB" USING T1 T1`): `ADD ADDUP (LA LB) TO LA LB` gives 60 60 from 12, run and compiled.
P9 Several receivers: `COMPUTE LA LB = LB + ONE (LA)` uses one activation; the second receiver does not see the first.
P10 The tests of MUF-277, 278, 279 use F, which only computes (user_function_cases.rs): each keeps its refusal with a function which changes its parameter, and the old program becomes a row that runs. No refusal lost: count them. Row 230 stays refused.
P11 An error inside: `SHOW (A) + ONE (0)` with a division by zero: is it told as a known limit in design and guide, in en, zh and ja?
P12 The modifier behind a reference, `F (I) (I:1)`, runs for a computing function and is refused for one which changes I; ON SIZE ERROR (T1346) and a function in an argument (T1348) stay refused with their own words.
P13 A function with a counter in WORKING-STORAGE or PERFORM VARYING does not count as computing: does the guide say so with an example, so that the refusal is understood?
