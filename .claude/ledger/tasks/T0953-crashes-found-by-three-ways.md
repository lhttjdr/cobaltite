---
id: T0953
title: Crashes found by comparing the three ways - Java translation, stack overflow, compiled CALL with ON EXCEPTION
short: 三种方式对比发现的崩溃
state: review
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0953-crashes
branch: t0953-crashes
depends: [T0887]
claims: [crates/cobaltite-java/src/areas.rs, crates/cobaltite-java/src/sharing.rs]
size: S
estimate_h: 2
progress: 95
---

## Brief

Defects 28, 36, 37 and 38 of "## Defects" in tasks/T0887-three-ways-compared.md:

- 36: `cobaltite java` panics at crates/cobaltite-java/src/areas.rs:720 (20 Micro Focus programs, such as ACCEPT FROM ENVIRONMENT).
- 37: `cobaltite java` panics at sharing.rs:94 (GLOBAL item in the LINKAGE SECTION).
- 38: run, compile and java overflow the stack on `01 A. 02 B PIC 9 OCCURS 1 TO 5 DEPENDING ON A.`
- 28: a compiled CALL with ON EXCEPTION panics.

Correct the cause; where a form is not done yet, it is refused before anything runs. Look for the same mistake beside each (other places that index the same table, other ways to make a circle of ODO). A test for each in run, compiled and Java; the lines in differences.tsv go in the same commit.

## Cases
design/cases/tables-and-linkage.tsv of the branch (TLK-001 to 009), page design/tables-and-linkage.md.

## Log
- 2026-12-29 04:44 runtime-engineer: started; four causes found (28: described.rs reads the name of RETURNING without one; 36: no area for the items of ACCEPT FROM ENVIRONMENT and for the RETURNING item of the first program; 37: OuterBased left out in owner, nest.rs, statements.rs; 38: the place of the object of DEPENDING ON is asked for its length, which depends on itself).
- 2026-12-29 04:47 runtime-engineer: paused for the review of T0887, on again at 05:07.
- 2026-12-29 05:31 runtime-engineer: corrected with tests. cobc 3.2 on the program of 38: "'A' is not numeric"; HRLHLHPDF40F: data-name-1 "must describe an integer". Refused at the description, also when no statement uses the table.
- 2026-12-29 05:45 runtime-engineer: i-08c0835d41f384824 has a load of over 200 (several tasks): compile.rs 36/36 took 8 min, the suites of ir, interp and java about 25 min.

## Time
- 2026-12-29 04:44 → 2026-12-29 04:47 runtime-engineer
- 2026-12-29 05:07 → 2026-12-29 06:14 runtime-engineer

## Result
c95a9c49c on f2fc62968 (T0887). Precheck against f2fc62968 ok; suites of ir, interp and java 0 failed; compile.rs 36/36.
- 28: right in compiled code. 38: refused at the description in run, compile and java. 36: ACCEPT FROM ENVIRONMENT refused by Java in words; the first program with RETURNING no longer panics, but Java still runs it where run refuses (T0941, defect 2; 5 lines in differences.tsv).
- 37: a contained program uses the item in Java; SET of its address there is refused by Java.
Open: `cobaltite check` passes a program with a circular table, as it does not lower; an object of DEPENDING ON which is a group of fixed length or no integer is refused only where a statement uses the table (cobc refuses it always).
