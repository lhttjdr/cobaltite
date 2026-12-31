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

## Added by the review of the design (round 1, 2027-01-01)

P14 (return, missed in P7) Two links on one item of a third unit: U (or a called program S) gives its own W to PUREF for Q and to BUMP for Q; then `PUREF (X) + BUMP (Y)` in M. BUMP changes W, PUREF reads it, and neither gives a link. By MOVE 143 or 144, by the order. Programs and the model with U: `~/.cobaltite/scratch-moved/T1339-review/` (uab, uba, usum; sab, sba, ssum; model.py). The same with the function inside a function (VIA, VIAB).
P15 (return) Conditions and EVALUATE which run on the base and stop, but are not in "Programs which run today and stop": `IF VIA (X) = 1 OR CHANGE (K)`, `IF GIVER (X) = 1 OR PUREF (Y)`, `IF PUREF (X) = 1 OR CALLER (Y)` with PUREF (W W) in S, and `IF PUREF (X) = 1 OR PUREF (Y K)` where K was given before (right today). Each with the MOVE tried.
P16 (return) What T1341 takes: a computing function which reads behind its parameter, `RDR (A) + CHANGE (B)` with B behind A: rule 2 rests on "reads only its arguments" too.
P17 (for the coder) T1348: `PUREF (PUREF (X K))`: the inner one is first by the page, so rules 2 and 3 must not be asked of a reference and one in its own argument.
P18 (for the coder) `object_fail` asks only whether a link is given: where every reference of the source gives the same item for it, the link is the same in both readings; `check_links_beside` lets that pass for two which give. One answer for both, or the reason in the page.

## Added in round 2 (11475a0013, 2027-01-01). P14 to P18 are answered

P19 (return) Item 3, what a parameter which is left out is "used" by: `88 QBIG` below Q and `IF QBIG` in the function is `Definition::Condition`, neither the parameter nor an item. COND (X) after COND (X Y), beside CHANGE (Y): 137 or 127 by the order (cond-ab, cond-ba). Also an item below a record which redefines Q, and DEPENDING ON Q. Default: every left out parameter is used, unless no name of its storage of any kind stands in the function.
P20 (return) Item 3 goes down by references and CALL only. A program called by a literal can enter a unit with INVOKE too: CALLER calls S, S has INVOKE Acc "go", the method has BUMP (W): `K + CALLER (X)` gives 7 today, 6 by the other order (inv-sum, inv-move). Take the ways of `others_given` / `gives_away` (given.rs); any but a CALL by a literal stands for every unit of the source, methods too.
P21 (return) The commit refuses `Y + PUREF (X)`, `MOVE PUREF (X) TO T (J)`, `IF PUREF (X) = Y` and others which run right today and have no order to see. The item rule is only in the two uncommitted files; read there it is right (rows 431, 432, 453 too). The INDEX of that worktree holds the text of 16e51dd149: `git add` both files before the commit, else it puts the first design back.
Programs: `~/.cobaltite/scratch-moved/T1339-review/` (gen2.py, gen3.py).

## Round 3 (eccc42a9f8, 2027-01-01): pass. P19 to P21 are answered

P22 (for the coder) The guide's list of what stops names a function which calls beside another function too, not only beside an item: `IF ONE (X) = 1 OR CALLER (Y)` with the directive runs on the base; try it and its MOVE with the rows of MUF-454. The same for `IF IDLE (X) = 1 OR CHANGE (Y)`, IDLE not using the parameter left out.
P23 (for the coder) A row or unit test that nothing of rule 3 is asked without the directive and with STICKY-LINKAGE"1": `Y + CALLER (X)` and `ONE (X) + CALLER (Y)` run.
