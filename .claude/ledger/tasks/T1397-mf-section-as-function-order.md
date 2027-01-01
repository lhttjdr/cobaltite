---
id: T1397
title: "Micro Focus: a section used as a function which changes an item beside it gives a value by the order, without a word"
short: "Micro Focus 9.0：条件里把节当函数用时，先后顺序不对，结果错"
state: blocked
wait_reason: "调查要补：11.0 和 12.0 也有这种写法，手册还说同一语句里多个这样的调用顺序不保证；等 T1338 之后由原作者补"
priority: high
size: S
estimate_h: 5
depends: [T1339]
after: [T1350]
owner: -
claims: []
kind: code
batch: -
phases: [study, design, code, unit]
---

## Brief

- `SEC (VALUE 4) + ONE (X)` where the section SEC sets X gives 108; taken in the other order it is 21. No message, run and compiled (T1339 author and reviewer, programs in ~/.cobaltite/scratch-moved/T1339-code/).
- Done: the rule of T1339 (what does more than compute stands alone, or beside items it cannot change) holds for sections used as functions too, by the same code, or the page which gives the order is followed. Guide in three languages, run, compiled, Java.

## Log

- 2027-01-01 06:20 runtime-engineer: study handed over, studies/T1397.md; 50 programs in three ways (~/.cobaltite/scratch-moved/T1397/three-ways.log).

- 2027-01-01 06:24 pm: decisions on studies/T1397.md: D1 (a) conditions first, a page settles them (HRLHLHPDF60Q001), then the refusals; D2 (a) the set of items a section reads and writes; D3 (b) told at the run where the second line comes, never by a DISPLAY which cannot be reached; D4 medium: these sections are in release 9.0 alone. To be cut in three when it starts (5, 5 and 2 h). Also open: they run at releases without them (2.3 U2, 10.0, 12.0) and with GC without a word: a line of `check` belongs to slice 1.

- 2027-01-01 06:28 pm: D4 again: high (user 2027-01-01: release 9.0 is in use). This task is slice 1, conditions (5 h); slice 2, refusals and MOVE, is T1399; slice 3, UNTIL, SEARCH, EVALUATE, is T1400.

- 2027-01-01 07:11 feasibility-checker: study PASS for slice 1, points 1 to 8 of studies/T1397.md "Feasibility" binding; selfcheck/T1397-points.md. After T1339 and T1350.

- 2027-01-01 07:57 internal-designer: no design; back to the study, as two of its facts do not hold. (1) The sections are not in 9.0 alone: the English pages of 11.0 and 12.0 have them (VC 12.0 en: ccl1742952179203, eqx1742953047483, ccu1742953068843, xgo1742952254119 format 4; VC 11.0 en: XRxNTV4Da4Nh5LKwV0UOBA, XeNgKpMpISqwaIxbLi1O8A); only 10.0 is without the marks, and `check --strict` tells the releases already (strict-mode.md). (2) A page tells the order: eqx1742953047483, "Where you have multiple functional performs specified in the same statement, the order of evaluation is not guaranteed. If those functional performs use the same working-storage or local storage items, results may be undesirable". To be decided by the study: does that hold for two sections in two simple conditions of one IF, against HRLHLHPDF60Q001 (from left to right); what it means for T1399 and T1400; and whether "used as a sending item" there still carries A1. One section behind AND or OR is not touched by it.

- 2027-01-01 08:40 pm: back to its study, two facts do not hold (designer a1e72, Log below): the sections are in 11.0 and 12.0 as well, not in 9.0 alone; VC 12.0 eqx1742953047483 says that with several functional performs in one statement the order of evaluation is not guaranteed: it bears on an IF with two such sections, on T1399 and T1400. The part which the page settles (an operand of a condition before a section behind AND or OR) may stand alone: the study says so.

## Time

- 2027-01-01 06:30 → 2027-01-01 07:11 feasibility-checker (counted in T1350)

- 2027-01-01 06:11 → 06:20 runtime-engineer (study; the return of T1339 in between)

- 2027-01-01 07:40 → 07:57 internal-designer, loop 1 design (stopped at the pages)

## Result

## Notes for others

- Sections with parameters are in 9.0 alone by the pages, but run at VC 2.3 U2, 10.0 and 12.0 and with GC without a word: no task yet.
