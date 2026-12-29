---
id: T1097
title: check says the operands of OPERATOR-ID are not defined: an operator is no unit in the model
short: MF 类：OPERATOR-ID 的操作数误报未定义
state: blocked
priority: high
size: S
estimate_h: 2
owner: java-engineer
worktree: ../koopa-rs-t1097-operator-unit
branch: t1097-operator-unit
depends: [T1077]
claims: [crates/cobaltite-semantics, crates/cobaltite-graph]
progress: 90
batch: 295
---

## Brief

Row MFC-017 (T1077). Make OPERATOR-ID a unit like a method; the graph gets units of that kind (format number if needed); check, lint, graph, tests.

## Log

- 2026-12-29 11:08 Written, not compiled. Patch with T1077 `/home/demo/.cobaltite/patches/batch294/t1077-t1097-on-t1027.patch` (alone: `t1097-on-t1077.patch`); run `/home/demo/.cobaltite/scratch-moved/T1097/t.sh <machine>`.
  - `operatorDefinition` is a unit (semantics, lint); ids `OPERATOR +(V:TYPE C,V:TYPE C)`, for IMPLICIT and EXPLICIT with the returned type. Graph format stays 23, which is not released.
  - run, compile and java refuse a class with an operator, naming the symbol. A class for native code with one ran before, with the operator ignored without a word: docs/using/methods.md#operator-id.
  - Rows MFC-017 to 022; the forms of OPERATORIDEXT2010IMG left design/open-forms/objects.txt.

- 2026-12-29 11:34 java-engineer: cargo check and the tests of the command line on 569d9b11d; machine ended 11:33. Joined with T1058, T1077, T0994.

## Time

- 2026-12-29 10:57 → 11:08 java-engineer (code only)

## Result

Not committed. In /home/demo/Workspaces/koopa-rs-join-java-294 (branch join-java-294 on 569d9b11d, staged, not committed); both alone: /home/demo/.cobaltite/patches/batch294/t1097-operator-unit-on-569d9b11d.patch.

- On 30f00e16d: the whole list of T1097/t.sh green but for lint flow fall_through, which fails there without the change and passes on the batch.
- On 605297e07: the list green, but probe.rs of cobaltite-rules does not compile there (a fault of that commit, corrected in 569d9b11d).
- On 569d9b11d, cut off at 11:33: cargo check clean; analyze_sources, graph, graph_cases, lint, with_data passed, check_for 21 of 22: json_after_a_variable_table_hrlhlhpdf40f fails, which is of the batch (see T0994, Notes). interp and rules had not run.

The common run is in T0994.

## Notes for others

## Review 1 (PASS)

T1058 (round 2) and T1077 with T1097, by reading the patches. All three PASS on reading. None is compiled, so each still needs a commit with test counts and precheck. I ran only cobc 3.2 and the old main binary.

**T1058: PASS**
- **Review 1 is answered.** `is_read_again` now leaves out only subscripts and reference modification. Place and length are found again in all three ways:
  - Run calls `range` again.
  - Compiled programs call `source` and `cbl_move_from` again.
  - Java no longer takes the sender once, so it reads it for each item.
- **Measured again with cobc 3.2:** CALLS-603 to 605 and 615 to 618 show exactly what the patch expects. The old values in the guide for the variable group (`3bcdef/3bcdef/3`, `5b    /5b    /5`) are what the old binary shows.
- **Before the join:** CALLS-615 to 618 are also the four new rows of T1078.patch. Renumber one side, and with T1058 also the ids in the guide test and design/calls.md.
- **Add one sentence and a case (not holding it up):** if the first item sets the count above its maximum, a program that ran now stops.
  - Example: `move '9bc' to x. move x to n y.` with `occurs 1 to 6 depending on n`. cobc and the old binary show `9bc   /9`.
  - After the patch, run finds the range again and ends with "the number of occurrences in ... is 9, and has to be from 0 to 6" (`occurrences`, crates/cobaltite-runtime/src/statements.rs:529).
  - Stopping is right, as cobc reads behind the item there. But docs/using/move.md does not say it, and whether compiled and Java stop too is not tested.

**T1077: PASS**
- **The leak into the class is closed twice:** an operator is a unit, and `in_header` gives nothing for a class or its paragraphs. The test has a class field and an operand of one name (`amount`), and a method that names `r` and `kept` of the operators.
- **The other points of review 1 are done:** `compile` is in the refusal test, and an item that is in LINKAGE and also has AS is one item (MFC-022).
- **Note:** if the two descriptions differ (`01 i pic x(4)` in LINKAGE, `i AS BINARY-LONG` in the header), LINKAGE wins without a remark in check. Run, compile and java refuse the header, so no wrong result follows. One line in design/mf-classes.md is enough.

**T1097: PASS**
- **The unit is complete where I looked:** the unit lists of semantics, lint and ir, the member lookup, the ids and their signature. The search for parts of a class (`below` in ir) now also stays out of properties and iterators, which is right.
- **The refusal** stands at the operator, before anything runs, and is tested in the three ways for all 18 symbols and for `= EXTENSION`. HRLHLHPDFX11 has the operator under the icons NET and JVM only.
- **The guide is right about who is affected.** The old binary already refuses a managed class (`class-id Money public.`) and a VALUETYPE-ID with an operator. A class without CLASS-CONTROL stops there too. So only native classes with CLASS-CONTROL change. Old, new and what to do are there in en, zh and ja, with both examples tested.
- **Notes:**
  - No test has an operator in a VALUETYPE-ID or in a nested class. Both gave "A is not defined" before, and by the code both are now known. Add them to `operators_are_units_hrlhlhpdfx11`.
  - No test has an operator alone in a file. The grammar takes it, and the old binary says "not supported:  is not a program", with an empty name. The outer unit probably still says that beside the new text.
  - `below` in crates/cobaltite-semantics/src/inherited.rs got the operator, but not the property and the iterator, unlike its twin in ir. Make them equal, or say why not.

**What the run has to show, as reading cannot:** the ids with `B-NOT`, `<>` and `>=` (how the tokens are split), the column 1 in the texts of `operators_refused_hrlhlhpdfx11`, and that `check` is silent for all 18 symbols.

Scratch programs: /tmp/claude-1000/s/124976812947/scratchpad/t1058/r2/m.cob, /tmp/claude-1000/s/124976812947/scratchpad/t1077/n.cbl, /tmp/claude-1000/s/124976812947/scratchpad/t1077/oo.cbl, /tmp/claude-1000/s/124976812947/scratchpad/t1077/man.cbl
