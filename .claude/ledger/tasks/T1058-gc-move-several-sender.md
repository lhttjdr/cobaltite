---
id: T1058
title: GnuCOBOL - MOVE to several items reads a plain sender again for each
short: GC：多目标 MOVE 每次重读发送项
state: blocked
priority: medium
size: S
estimate_h: 2
owner: java-engineer
worktree: ../koopa-rs-t1058-gc-move-again
branch: t1058-gc-move-again
depends: [T1030]
claims: [crates/cobaltite-interp (MOVE), crates/cobaltite-native]
progress: 90
batch: 294
---

## Brief

Found by T1030 (tasks/T1030-*.md, Found 1), measured with cobc 3.2: MOVE x TO b y with b within x reads a plain sender again for each item; run and compiled do not, Java does. CALLS-603 to 605 are defect rows. Make run and compiled follow the measurement for the GC dialects only, and empty the line of differences.tsv.

## Log

- `Operand::is_read_again` in cobaltite-ir; run, compiled and Java ask it. CALLS-603 to 605 are `ok`, CALLS-615 is the remedy of the guide (measured with cobc 3.2 again), docs/using/move.md in three languages.
- On T1030 (joined/10).
- 2026-12-29 10:29 Waits: T1030 went first. Changes are uncommitted in the worktree, on an older T1030 state (a1cb1bd25). Run there: call_cases 2/2, arithmetic_cases 3/3, compile 43 of 44 (two programs of T1025, corrected in the calls tree since), cobaltite-interp and cobaltite-ir ok. cobaltite-java --test gnucobol did not compile (an import, corrected, not compiled since). Next: put it on the calls tree with T1030, run `/home/demo/.cobaltite/scratch-moved/T1058/t.sh`, write the patch, precheck.
- 2026-12-29 10:53 On 01b71fc74 plus 10-t1030.patch (scratch base 6c7d08453), as a patch: `/home/demo/.cobaltite/patches/batch294/t1058-on-t1030.patch`. Conflicts were lines of lists only (differences.tsv, docs/README.md in three languages). Not compiled on this base. Next: `/home/demo/.cobaltite/scratch-moved/T1058/t.sh` (i-072d09db42d0c121b), precheck, commit.

- 2026-12-29 11:08 Review 1 answered, code only, nothing compiled: a sender whose length an OCCURS DEPENDING ON tells is read again too, with its place and length found again, in run, compiled and Java. Measured with cobc 3.2 (default, -std=ibm, -std=mf): CALLS-616, 617, and a subscripted sender taken once, CALLS-618. An item after a variable table is refused for GC before, so it cannot reach this. CALLS-615 names the right file. Guide: the length, the Java row, a third example. Patch `/home/demo/.cobaltite/patches/batch294/t1058-on-t1030.patch`, run `/home/demo/.cobaltite/scratch-moved/T1058/t.sh`. Waits for a machine.

- 2026-12-29 11:34 java-engineer: machine ended 11:33 before the run on 569d9b11d had a test result; cargo check --workspace --tests of it is clean. Joined with T1077, T1097, T0994.

## Time

- 2026-12-29 09:38 → 10:29 java-engineer (in the waiting times of T1030; stopped, not finished)
- 2026-12-29 10:50 → 10:53 java-engineer (code only, no machine)

- 2026-12-29 11:01 → 11:08 java-engineer (with T1077, T1097; code only)

## Result

Not committed: no test result on the batch tip. In /home/demo/Workspaces/koopa-rs-join-java-294 (branch join-java-294 on 569d9b11d, staged, not committed); alone: /home/demo/.cobaltite/patches/batch294/t1058-gc-move-again-on-569d9b11d.patch.

- Run on the scratch base 6c7d08453, before CALLS-619 was added: arithmetic_cases 4, call_cases 2, compile 45, java gnucobol 40 and the rest without a failure; three_ways failed there with 31 lines, those seen all about library routines, the system area and arguments. Whether they come from the scratch base is to be seen in the common run.
- On 569d9b11d the compiled program also takes the marks of unset contents again for each item, as run does (conflict with the batch in emit.rs). No test: it needs EXEC SQL with a GnuCOBOL dialect.
- CALLS-619 was never run.

The common run is in T0994.

## Notes for others

## Review 1 (RETURN)

T1058 and T1077, by reading the patches. Neither is compiled on its base, so both still need a commit with test counts. I ran cobc 3.2 and the old main binary only. "After the patch" below is read from the code, not run.

**T1058: RETURN** (one point)
1. Confirmed: a sender that ends in OCCURS DEPENDING ON still gives a wrong value without a word, and the new guide says the opposite. `is_read_again` (/home/demo/Workspaces/koopa-rs-t1058-gc-move-again/crates/cobaltite-ir/src/lib.rs:1031) leaves out places with `cut` or `slides`.
   - Program (`--dialect GC`): `01 n pic 9 value 6. 01 g. 05 b pic x. 05 x. 07 e pic x occurs 1 to 6 depending on n. 01 y pic x(6).` with `move 'abcdef' to x. move x to e(2) y. display '[' y ']'.`
   - cobc 3.2 shows `[aacdef]`; the old binary shows `[abcdef]`. The patch leaves this path alone in run and compiled, and Java now asks the same function.
   - cobc also takes the length again: with x = `3bcdef` and n = 6, `move x to n y` gives y = `3bc`. -std=ibm and -std=mf give the same results.
   - The defect is older than the patch. But /home/demo/Workspaces/koopa-rs-t1058-gc-move-again/docs/using/move.md (en, zh, ja) promises the new value for every sender without subscript and reference modification.
   - Remedy: read such a sender again too, with its range or length found again (`source_at` in the interpreter, `moved_at` and the length in `cbl_move_again`, Java). Otherwise refuse it, or at least name it in the guide with a defect row. It needs a case either way.
- Right as it is: a subscripted sender (literal or item) and a reference-modified one are taken once (measured). Plain numeric, COMP-5 and edited senders are read again (measured). The marks for unknown and undefined bytes are renewed.
- Notes: no case has a subscripted sender for GC, though the guide states it. The source column of CALLS-615 names gnucobol.rs, but the case is in call_cases.txt.

**T1077: RETURN** (one cause, two effects)
1. The parameters of an operator become data of the whole class. An operator is no unit, so for the class `part("procedureDivision")` in `in_header` (/home/demo/Workspaces/koopa-rs-t1077-header-parameters/crates/cobaltite-semantics/src/described.rs:45) finds the procedure division of the first `OPERATOR-ID`. build.rs:292 then defines its AS items in the class, and `is_global` (lib.rs:829) shows all names of a class to its methods.
   - a) Valid code reported. In a class with `01 amount binary-long.`, add `operator-id + . procedure division using by value a as type Money, amount as binary-long returning r as type Money.` and a method with `display amount`. AMOUNT then has two definitions, so check says "AMOUNT is ambiguous", in the method too. The old binary has no report on AMOUNT, only on A and R. Form of the header: HRLHLHPDFX11, GUID-13A76989.
   - b) A real error is lost. `display r` in a method of that class is reported as not defined today, and would no longer be. A second operator with `a` of another type gets the type of the first.
   - MFC-017, design/mf-classes.md and the compatibility page (three languages) say that operands of operators are not known. That then holds only for the form in parentheses and for names the first operator does not have.
   - Remedy: do not look into `operatorDefinition` from the class, or make the operator a unit, which also closes MFC-017. Test: a class field and an operator parameter of one name, plus a method that uses the operator's name.
- Right as it is: the forms USING, RETURNING, YIELDING and parentheses, property and indexer against accessor, arrays inside sections, and the call prototype left out. The refusal stands where run, compile and java all lower.
- Notes:
  - The test runs the refusal with `run` and `java` only, while the docs name `compile` too. Add it.
  - Doubt: with `01 i binary-long.` in LINKAGE and also `USING BY VALUE i AS BINARY-LONG`, I has two definitions and check would say ambiguous (clean today). The refusal then advises "describe it in the LINKAGE SECTION", where it already is. HRLHLHDPF602 says "either ... or", so this may be invalid code; one definition would be safer.

**Proposed lines for cases.md**
- "A sender or receiver whose length depends on OCCURS DEPENDING ON, and whose count an earlier receiver changes."
- "A search below a unit: which nodes with their own header (operator, delegate, nested class) are not units, and do their names leak into the class?"

Scratch programs: /tmp/claude-1000/s/124976812947/scratchpad/t1058/o.cob, /tmp/claude-1000/s/124976812947/scratchpad/t1058/a.cob, /tmp/claude-1000/s/124976812947/scratchpad/t1077/am.cbl, /tmp/claude-1000/s/124976812947/scratchpad/t1077/am2.cbl

## Review 2 (PASS)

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
