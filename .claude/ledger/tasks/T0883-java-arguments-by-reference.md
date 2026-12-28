---
id: T0883
title: Java - arguments are copied in and out instead of sharing storage
short: Java 参数共用内存
state: running
worktree: ../koopa-rs-t0883-java-call-back
branch: t0883-java-call-back
priority: high
owner: java-engineer
depends: [T0882]
claims: [cobaltite-java: calls.rs and the storage of arguments, methods with RETURNING; interp tests/sql/cases.rs model_with]
size: L
estimate_h: 4
actual_min: 10
progress: 0
updated: 2026-12-29 02:33
started: 2026-12-29 02:33
---

## Brief

Defects 3, 4, 5 and 7 of T0869 (`tasks/T0869-audit-calls.md`, "## Defects": program, output, expected result and page of each).

- The cause is one: an argument BY REFERENCE is a copy which is stored back. Correct that and not each symptom; look at INVOKE and parameterized sections, which may use the same copy.
- Done for a defect: its rows of design/cases/calls.tsv are `ok` and its programs in apps/cobaltite-cli/tests/call_cases.txt run (`wrong` becomes `yes`), with the neighbour cases added; docs in three languages where they say something of it.
- One commit for each defect.

## Cases

design/cases/calls.tsv; new rows there.

## Time

- 2026-12-29 02:33 → 02:43 java-engineer (10 min; interrupted by the return of T0882)

## Log

- 2026-12-29 02:33 java-engineer: started; build folder of T0882 on the pool machine reused under the new name.
- 2026-12-29 02:37 java-engineer: PM: no build until a machine is named (that of T0882 ends at 02:48); rows and code are written without building, nothing committed before it is tested.
- 2026-12-29 02:41 java-engineer: tried with the binary of the main checkout (no build), run against Java. Also wrong in Java, same cause: WORKING-STORAGE of a recursive program passed on (also mutual recursion, USING W W there), INVOKE USING X X, INVOKE with an EXTERNAL item or data of the object, GIVING of a group's item, T(I) with I EXTERNAL or GLOBAL, an index-name, T(I + 1), T(U(I)), GIVING T(I) with I GLOBAL, SAME RECORD AREA, RETURN-CODE passed to a contained program which uses it.
- 2026-12-29 02:41 java-engineer: found beside it, high: a parameter which the called program sets only by EXEC SQL (SELECT INTO :A) is not brought back in Java, as `changed_by` of calls.rs leaves out Operation::Sql. Corrected here.
- 2026-12-29 02:43 java-engineer: stopped for the return of T0882; no code written yet, worktree clean. Design:
  - sharing.rs: storage known by record or EXTERNAL name across all programs (now only within one source unit); each parameter has the set of storage it can be, over all CALL and INVOKE to a fixpoint; what a program reaches includes INVOKE; a match shares as today; records of SAME RECORD AREA have one root; the order of the calls is repeated until nothing is added (mutual recursion).
  - calls.rs `call_one`: `take_back` of the arguments before GIVING and `returnCode` (defects 5, 7); subscripts of an argument or GIVING which the call can change are kept before it with `held_place` (defect 4); refusal where a contained program uses RETURN-CODE and gets it as argument; EXEC SQL in `changed_places` (only there, not in areas.rs).
  - Probes: scratchpad T0883/{gen.py,both.sh,p,q,s}.

## Result

## Added by the PM

From T0882 ("Notes for others" in its file: places in calls.rs for defects 4, 5, 7). Two small ones with it: a method that never uses its RETURNING item gives Java that does not compile (`return this.;`); the test helper `model_with` (crates/cobaltite-interp/tests/sql/cases.rs) drops the tree, so WHENEVER has no effect in the second of two programs in one source.

- From the review of T0882, point 5: `perform until 1 = 2 ... end-perform display "no"` gives Java that javac refuses (unreachable statement), also without a CALL.

## From the audit T0897

PST150, PST160 and PST161 (branch t0897-audit-procobol) are the same defect: a parameter which only SQL changes does not come back to the caller in Java. Not tried there: FETCH, blocks, CALL ... INTO, GET DESCRIPTOR, CICS INTO.
