---
id: T0840
title: PL/SQL interpreter - small differences from Oracle measured in T0783 (ORA-06550 list of 20, SYSDATE.X, CAST AS BOOLEAN into a text, CAST(TZ_OFFSET), direct CASTs beside operators)
state: running
priority: medium
owner: procobol-engineer
size: S
estimate_h: 0.5
actual_min: 4
progress: 40
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0686-given-tables
branch: t0752-java-block-tables
depends: [T0783]
claims: []
commits: []
---

## Brief

1. Oracle lists at most 20 ORA-06550 entries, we list all.
2. SYSDATE.X is PLS-00225 at Oracle, PLS-00201 here.
3. `:1 := CAST(x AS BOOLEAN)` into a text (23) and CAST(TZ_OFFSET(..) AS VARCHAR2) work at Oracle, PLS-00382 here.
4. 54 measured cases of a direct CAST beside operators, where Oracle rounds and we refuse: find the rule and carry it out.
Then the refusals named in the docs that programs use most: LENGTH, INSTR and || of a CLOB, math of binary numbers.

## Time

- 2026-12-27 14:38 → 14:44 procobol-engineer (share of one session with T0824)

## Log

- 2026-12-27 14:34 pm: created.

## Result

Code first, not compiled or run, needs EC2: `patches/T0840-1.patch` on 0104b7374 (separate files from T0824-3.patch; the two may go in either order).

- Carried out: a CAST of a text to INTEGER and the like, alone, into a numeric host variable, as the value of a function and in a constructor keeps its digits. 198 measured rows, 12 of them of the 54 (N INTEGER := G is rounded by the variable).
- Not carried out, 198 of the 384: a parameter or an outer variable, as the same parameter is 13 where the subprogram looks at it and 12.5 after the call (casts-targets.txt:2513 against :2433); beside operators, NVL, NVL2, TO_NUMBER. Expected counts of the test: (2897, 240, 42), computed from the table, not run.
- Measurements for these and for points 1 to 3 of the brief: `patches/T0840-probe-1.js` writes `T0840-probe-1.sql` (4620 blocks at PLSQL_OPTIMIZE_LEVEL 0 to 3, 238 others, and ORA-06550 lists straight in SQL*Plus). It makes and drops T_PROBE20, T_PROBE20N, T_PROBE20F and T_PROBE20P. To run at both databases; not tried yet.
- Points 1 to 3, and LENGTH, INSTR, || of a CLOB and math of binary numbers: not begun.
- To run: cobaltite-plsql, description oracle cases_of_plsql_by_oracle, rules manual_pages.

### Review of T0840-1.patch (2026-12-27 14:47): RETURNED

By reading only, on 0104b7374; nothing was built or run. Compared with the table and with the probe results of 14:45 (`patches/T0840-probe-1-cobaltite-oracle.txt`, the same at both databases).

1. **Wrong value with OTHERS (confirmed by the probe).** `R := TT(OTHERS => CAST('12.5' AS INTEGER))` for a record of two NUMBER fields gives 12.5 and 13 at Oracle, and '1e40' is ORA-06502. `constructed_value` (crates/cobaltite-plsql/src/composite.rs:490, called for OTHERS at :532 and :585) now says `Always` for each, so it gives 12.5 and 12.5 and takes 1e40. The parent commit refused it. Keep OTHERS refused (`Sometimes`), with a case. The varray at :585 was not measured.
2. **"Oracle does not round" holds only at PLSQL_OPTIMIZE_LEVEL 2 and 3.** At 0 and 1 the probe gives 13, and ORA-06502 for 1e40, for the host variable, the function and the constructor. Level 2 is the default, so carrying it out is right, but the guide, evidence/plsql.md (en, zh, ja) and the comments have to name the level. No doc or code of the repository names it now.

In order:
- The rest agrees with the table: 198 rows are carried out, 240 stay refused, 42 of them rounded at Oracle, so (2897, 240, 42) is what I count too.
- The probe confirms the CAST alone with other values (7.5, -12.5, 0.4), a host variable read again, functions of a package, stored functions and an associative array.
- Refusing parameters and outer variables is right: 13 inside and 12.5 after the call; an outer variable is 12.5 inside too once another subprogram was called.
- The refusals have cases, and the way out has one (13).

**For the 54, the probe now shows a pattern** at level 2 and 3:
- Operands without effect (`+ 0`, `- 0`, `* 1`, `/ 1`, also through N0 and N1, whose values are known) leave 12.5. Any other operand, such as `+ 1`, `* 2`, `+ 0.5`, rounds first.
- NVL(@, y) leaves 12.5 for a literal and rounds for the variable X. NVL(NULL, @), NVL2 and TO_NUMBER leave 12.5.
- So a literal operand other than those without effect can be carried out as rounded. Whether a variable has a known value is the optimizer's matter: keep that refused.

## Notes for others
- 2026-12-27 14:37 pm: 384 of the refused direct CASTs are consistent (value not rounded) and can be carried out; the 54 only after the measurements listed in the verdict of T0825.
