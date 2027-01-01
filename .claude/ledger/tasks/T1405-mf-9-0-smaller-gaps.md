---
id: T1405
title: "Micro Focus 9.0: ARITH, UUID4, CONTENT-OF, DECLARE with typedef and OCCURS, a comma without a space, CBL_STRING_CONVERT, CBL_GET_ERROR_INFO, reasons for bare refusals"
short: "Micro Focus 9.0：ARITH、UUID4、DECLARE 等几处还不支持的写法"
state: planned
updated: 2027-01-01 13:50
priority: high
size: M
estimate_h: 9
actual_min: 13
progress: 100
owner: task-investigator
depends: [T1402]
after: []
claims: []
kind: code
batch: -
phases: [study, design, code, unit]
---

## Brief

- studies/T1401.md rows 7 to 11 and 15; tasks 5, 6 and 9 of its section 7. To be cut in three when it starts.

- From the check of T1402: at 9.0 and 10.0 `**`, `B-AND` and `B-OR` in a level 78 end as "not supported: K"; at 9.0 `SET ... AS` a type on a pointer can end as "not supported: G AS TYPE2": reasons.

## Log
- 2027-01-01 13:37 task-investigator: study (loop 0) started; read T1401 rows 7-11, 15 and section 7 tasks 5, 6, 9, T1402 findings, ledger neighbours; T1402 is not in main (batch311), devbox binary is Dec 31 21:52, so trials at 9.0 use --dialect MF:VC-9.0 --rules MF.
- 2027-01-01 13:50 task-investigator: study written, studies/T1405.md (102 lines). Pages: 9.0-ja GUID-6BDF1E81 (ARITH: COMPAT 18 digits; EXTEND by dialect MF 38/ENTCOBOL 31), GUID-75552065 (UUID4; 12.0 H6OLAy9F…), GUID-75E60AA5 (CONTENT-OF; 12.0 y~fFqt…; copy BY REFERENCE to user function), GUID-E7356F19 + image GUID-F772A985 (DECLARE diagram has native OCCURS; example `declare name-list as names occurs 3`) and GUID-A509BE56, GUID-B798A606 example 4 (comma without space gives output) vs HRLHLHCLANU904, GUID-7334059D (CBL_STRING_CONVERT 9 args, encodings 0-8 incl Base64, statuses 0-5), GUID-32E1D4D0 (CBL_GET_ERROR_INFO Linux, statuses 1006/1011/1017), 9.0-ja GUID-2503ADE2/A5EBE446/BF6C95FF/96D1FF11/557C69E1 + HRLHLHPDF804 format 2 (Java interop, came 9.0; MF.toml says JAVA-CALLABLE since VC-8.0: contradiction); level 78 **/B-AND/B-OR from 11.0 (x8Z6XLzodKj7q); AS coercion from 10.0 (orn0QZ4XgkL2ETAB_kfGIw; 9.0 USAGE/SET have none). Fetched 9.0-ja GUID-7334059D and GUID-32E1D4D0 from amc with T1401's CA bundle (/tmp/T1405/pages).
- 2027-01-01 13:50 task-investigator: trials with devbox binary (/tmp/T1405/p): ARITH extend/compat bare "not supported: the option arith…" (MF.toml:378 no page/forms → options/mf.rs:1310 Refused("")); UUID4/CONTENT-OF bare "not supported: function …" (ir/functions.rs:692 unsupported); DECLARE typedef runs but OCCURS refuses with untrue "only tells of these in managed COBOL" (semantics/build.rs:1222-1257 skip; ir/sections.rs:568); max(8,9) → "not supported: 8,9" and a(8,9 + c(5)) → "not supported: 8,9 + c(5)" (base.rs:276-287 commaSeparatesDigits only inside subscript for MF; max(8, 9) and example 4 with spaces give the manual outputs; e(1,2) splits two subscripts); CBL routines warning + stop per libraries.tsv:170,96; level 78 **/B-AND/B-OR at 9.0/10.0 bare "not supported: k" (constant_expressions.rs:110-136 + operands.rs:895); SET AS at 9.0: four forms bare plus false "there is no TYPEDEF TYPE2…", `set p1 as type1 to p2` RUNS at 9.0/10.0/12.0; Java: >>JAVA-CALLABLE/>>JAVA-SHAREABLE run silently (check/java too), $set java-shareable and $set javapackagename bare, >>JAVA-PACKAGE-NAME Incomplete parse, CALL "Java.…" → no program. Main HEAD differs from the binary only in pointer_coercion.rs (7a85decf4d, MOVE as SET).
- 2027-01-01 13:50 task-investigator: cut into three slices: S-A features and reasons (ARITH, UUID4, CONTENT-OF, reasons for level 78 ops / SET AS / Java directives; 6-8 h, optional S-A2 reasons only 2-2.5 h), S-B DECLARE OCCURS + comma (3.5-4.5 h), S-C CBL_STRING_CONVERT + CBL_GET_ERROR_INFO (3.5-6 h); total 13-18.5 h. Decisions D1-D8 in the study. Study submitted for the feasibility-checker; the web search for the open "no page tells" points is still owed.

## Time
- 2027-01-01 13:37 → 2027-01-01 13:50 task-investigator (13 min)

## Result
Study: studies/T1405.md (102 lines; basis main 0f2ab05724 and the devbox binary of 2026-12-31 21:52; T1402 is not in main yet, trials at 9.0 use --dialect MF:VC-9.0 --rules MF; pool down, nothing compiled or run in Java/LLVM). Conclusion: the items are three independent slices (S-A features and reasons 6-8 h; S-B DECLARE OCCURS and comma 3.5-4.5 h; S-C CBL_STRING_CONVERT and CBL_GET_ERROR_INFO 3.5-6 h), resting on T1402 first; inside S-A one rule serves the bare refusals (unsupported(node) and Refused("")) and one table the ARITH/Java directives. No program that runs today stops except two forms to decide (SET receiver AS at 9.0 runs today; >>JAVA-CALLABLE/>>JAVA-SHAREABLE run silently today). Open: 8 decisions D1-D8 (ARITH rules and dialect, CONTENT-OF scope, DECLARE OCCURS scope, comma vs HRLHLHCLANU904, Java directives, SET AS at 9.0, CBL_GET_ERROR_INFO and conversions, cut and row range); no row range assigned for T1405; the evidence web search is owed to the designer.

## Notes for others
