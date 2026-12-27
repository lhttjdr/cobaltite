---
id: T0825
title: PL/SQL interpreter - DATE ' 2020-01-02 ' (PLS-00166 here, Oracle takes it) and CAST(text AS PLS_INTEGER) (PLS-00382 here)
state: merged
priority: medium
owner: procobol-engineer
size: XS
estimate_h: 0.3
actual_min: 15
progress: 100
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0686-given-tables
branch: t0752-java-block-tables
depends: []
claims: [literals and CAST of cobaltite-plsql]
commits: [495eb5a46]
---

## Brief

Report of T0783. Measure at both databases which blanks a date and timestamp literal takes and what CAST does; correct with tests.

## Time

- 2026-12-27 11:38 → 12:00, 13:01 → 13:20 procobol-engineer (share of one session with T0783, T0819, T0823, T0824, T0825; between them the usage limit)

- 2026-12-27 13:20 → 14:00 procobol-engineer (share of one session with T0783, T0819, T0823, T0824, T0825)

## Log

- 2026-12-27 11:38 pm: created from a report of this round.

- 2026-12-27 13:20 procobol-engineer: `patches/T0825.patch`: code and tests; not compiled or run; the docs are not written yet.

- 2026-12-27 14:00 procobol-engineer: points of the review of 13:23 done, in `patches/T0783-four-2.patch`.

- 2026-12-27 17:37 pm: merged with batch 288, main 279f4e789.

## Result

Measured: 761 CASTs and 59 literals (tests/measured/casts.txt, literals.txt). A CAST takes PLS_INTEGER, BINARY_INTEGER with SIMPLE_INTEGER, NATURAL, POSITIVE and SIGNTYPE apart; another of these kinds is PLS-00382. A literal takes blanks between its parts. What was not measured is refused. Test: tests/casts_and_literals.rs.

Patches on e5ef8fc37: `patches/T0783-four-2.patch` (T0783, T0823, T0825, T0819 as one commit), then `patches/T0824-2.patch`.

### Review

2026-12-27 13:23 cobaltite-reviewer, patches/T0825.patch on T0823.patch, by reading; nothing compiled or run. **RETURNED**, for one test and the docs; no wrong result found.

- Literals: the parts and blanks follow the 59 measured lines. CAST: what is not measured is refused; the 128 measured casts which are refused are named in the test.
- **The refusal** "a CAST to INTEGER, SMALLINT, DECIMAL or NUMERIC of a value with more than 38 digits" **has no test**.
- **Programs which ran are stopped or changed; the docs must say so**, with the way out: CAST to INT and DEC; CAST of an INTEGER or NUMBER(p,s) variable to INTEGER; CAST of ROUND(x), SIGN(x) and the like to INTEGER. INT and DEC are worth measuring instead, as INTEGER is. A variable of DECIMAL, DEC or NUMERIC without a precision is now rounded to a whole number (right by the manual).
- Docs which become false: plsql.md "CAST to or from either type" of the binary numbers, its CAST section, and interpreters.md "Refused: ... CAST" of BINARY_FLOAT and BINARY_DOUBLE.

### After the review of 13:23

- 2484 CASTs between numbers measured (casts-numbers.txt, both databases): INT, DEC, variables of INTEGER and NUMBER(p,s), functions, bind variables. 81 stay refused, named in the docs. PLS-00382 is Oracle's own for many of them, such as CAST(:n AS INTEGER) of a numeric host variable.
- More than 38 digits: ORA-06502 "number precision too large", as measured; a text of 1E126 or more is refused.
- Docs in en, zh, ja, with DECIMAL, DEC and NUMERIC as whole numbers.

### Found by the runs at Oracle (14:00 to 14:25)

- A CAST of a text to INTEGER, SMALLINT, DECIMAL or NUMERIC is not rounded by Oracle where it goes straight into a NUMBER which is a numeric host variable, a parameter OUT or IN OUT, a variable of an outer subprogram, the result of a function or an argument of a constructor (casts-targets.txt, both databases: 2897 equal, 492 refused). Refused there when the value would be rounded or has more than 38 digits; the docs name it, with the way out (a variable of the block first).
- Beside this, not done: Oracle tells at most 20 entries of ORA-06550, we tell all; `:1 := CAST(x AS BOOLEAN)` into a text gives 'TRUE' at 23, here PLS-00382; `CAST(TZ_OFFSET(..) AS VARCHAR2)` goes at Oracle, here PLS-00382. The last two were so before.

- 14:34: committed as 495eb5a46 in t0752-java-block-tables; related tests green. The full cli oracle at the final code is due in round 288.

### Review of 495eb5a46 (2026-12-27 14:37): PASS, on condition of round 288

By reading only. The points of 13:23 are closed.

- Small: docs/evidence/plsql.md:230 (zh and ja :232) says 2909 blocks; the table has 2897, which the test asserts.
- **Refusing the direct CASTs is right.** Oracle gave 12.5 for `:1 := CAST('12.5' AS INTEGER)`, against the manual, so the former rounded value was wrong. The refusal has its tests and the guide names the way out.
- 384 of the 438 refused cases are measured and consistent (the value is not rounded). They could be carried out for the targets measured.
- **The 54 rounded cases are not clear enough to carry out (T0840, 4).** With a numeric host variable, `@+0`, `@*1`, `@/1` and `@+N0` stay 12.5, but `@+1` is 14 and `@+@` is 26; `NVL(@,1)` is 12.5 for the literal and 13 for the variable X. So neither the operator nor the target alone decides. That the optimizer drops operands without effect is a guess. Measure first: `@+0.5`, `@*2`, `@-1`, N0 with other values, other literals, and PLSQL_OPTIMIZE_LEVEL 0, 1 and 2. Refuse until then.

## Notes for others
