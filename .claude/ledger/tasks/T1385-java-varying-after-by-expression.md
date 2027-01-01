---
id: T1385
title: Java: PERFORM VARYING ... AFTER I FROM J + 1 BY O + 1 gets the step i = (j + 1) instead of i + (o + 1): Java loops for ever where run ends
short: Java：PERFORM VARYING 的 AFTER 步长算错，死循环
state: ready-to-merge
priority: high
size: S
estimate_h: 1.5
owner: java-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1385
branch: t1385
depends: []
claims: []
progress: 100
batch: 310
sprint: 2027-01-01
---

## Brief

Found by the unit review of T1268 (forms.tsv:397, IBM and MF; 2026-12-31 defect on main). Look at every place which writes FROM and BY of VARYING and AFTER with expressions, and at BY with a subscript or a function.

## Log

- 2027-01-01 4c985b031a: P14, words only. unit.log of this commit: control_cases 6/6, three_ways 8/8 the same, cobaltite-java 252/252, docs 11/11. Code submitted; its pass was not in gates.tsv, so unit waits for it.

- 2027-01-01 02:13 f8d05b9ad6: guide row and section (en, zh, ja), CTL-371, CTL-372; precheck ok, P1 to P13 answered in T1385-code.tsv. Design submitted; `gate.py` takes the code only after the design is passed.

- 2027-01-01 01:55 tests on c2937872fd green (tests.log): java 252, three_ways CTL-365 to 370 6 of 6 the same, NIST in Java for NC2xx, NC103A, NC132A 0 different. Not handed over: gate.py asks for selfcheck/T1385-points.md, which a reviewer writes.

- 2027-01-01 01:55 c2937872fd on t1385 (base 4e794a3a96, batch309): fix, CTL-365 to 370, design page; precheck ok (95 s). Matrix of 196 programs in 4 dialects: selfcheck/T1385-matrix.tsv, trial-new.log.
- 2027-01-01 01:30 root: `varying` of cobaltite-java/src/statements.rs took the first sum behind the first value as the step. The IR has FROM of an AFTER phrase once more for each phrase around it, so a FROM with an operator was taken for the step. Reproduced with Java of main.

- 2027-01-01 01:47 pm: java-engineer at work since about 01:20

## Time

- 2027-01-01 01:20 → 2027-01-01 01:55 java-engineer (35 min)

- 2027-01-01 01:57 → 2027-01-01 02:13 java-engineer (16 min)

## Result

One line of code: the step is the last operation of the phrase. Wrong before: every AFTER whose FROM has an operator (also with an element or function in it), any BY, TEST BEFORE and AFTER, item, index-name, RETURN-CODE. Right before: FROM with a literal, item, element, function or a sign, and VARYING itself.
Affected: Java programs with such an AFTER, which looped for ever (or gave wrong rounds where their statements change the item of FROM or leave the loop); they now do as run. No program stops that ran.

## Notes for others

- Not corrected, on main too: where FROM of an in-line AFTER names an element outside its table while the outer condition holds (`AFTER J FROM E(I)`, I past the end), run stops at the subscript, Java does not where the items are used in the loop alone (`find_loop_variables`, FROM is evaluated behind the outer test). HRLHLHPDFB01 sets both items before condition-1. trial-new.log, order-fail-local.
- cobc 3.2 refuses an expression in FROM and BY; run accepts it with --dialect GC.
- 2027-01-01 01:57 pm: when joined with T1268 (309): remove its two "java no end" lines in three_ways/differences.tsv (283, 284); a full run fails on a line nothing needs.
