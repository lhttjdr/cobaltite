---
id: T1077
title: Micro Focus classes: check says that a parameter described in the header of a method or indexer is not defined
short: MF 类：方法头里的参数被报未定义
state: running
priority: high
size: S
estimate_h: 1
owner: java-engineer
worktree: ../koopa-rs-t1077-header-parameters
branch: t1077-header-parameters
depends: [T1027]
claims: [crates/cobaltite-semantics (check of classes)]
progress: 65
batch: 295
---

## Brief

MFC-012 in design/cases/mf-classes.tsv (state defect): USING BY VALUE i AS BINARY-LONG in the header of a method or indexer. Valid code reported by check. Correct check, graph and Java where they share the cause; row to ok with its test.

## Log

- 2026-12-29 10:57 Written on 30f00e16d (T1027), not compiled. Patch `/home/demo/.cobaltite/patches/batch294/t1077-on-t1027.patch`; run `/home/demo/.cobaltite/scratch-moved/T1077/t.sh <machine>`.
  - Cause: the items described with AS were never defined, in USING, RETURNING, YIELDING and in parentheses after the name. They are records of the linkage section now, as the AS phrase stands in place of that record (HRLHLHDPF602): `described.rs` of cobaltite-semantics. Arrays (OCCURS, PARAMS) are known by name alone.
  - run, compile and java refused such a header before by "is not defined" only; now with a text of their own, naming the item and its type (`lower.rs`).
  - Rows MFC-012 to 017 of design/cases/mf-classes.tsv; test `items_described_in_a_header_hrlhlhdpf602`. The old binary shows the defect in each form of its source.
  - Found: the operands of OPERATOR-ID are not known either, as an operator is no unit in the model (MFC-017, defect). Not done here: it changes the units of the graph.

## Time

- 2026-12-29 10:53 → 10:57 java-engineer (code only)

## Result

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
