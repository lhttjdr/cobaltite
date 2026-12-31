---
id: T1253
title: "GnuCOBOL: PIC X(n) COMP-5 is a number (cobc adds the pair of CORRESPONDING); we skip it"
short: "GnuCOBOL：PIC X(n) COMP-5 按数字处理"
batch: 307
state: merged
priority: medium
size: S
estimate_h: 2
sprint: 306
from_sprint: 304
depends: [T1143, T1270]
branch: t1256-usage
claims: []
actual_min: 298
progress: 100
updated: 2026-12-31 21:00
kind: code
phases: [study, design, code, unit]
---

## Brief

From the code review of T1143. Ask every statement that takes a number, not only CORRESPONDING; values from cobc 3.2.

## Time
- 2026-12-31 07:01 → 2026-12-31 08:30 runtime-engineer (89 min)
- 2026-12-30 20:11 → 2026-12-30 20:44 feasibility-checker (0 min, counted in T1270)
- 2026-12-30 19:18 → 2026-12-30 20:00 feasibility-checker (0 min, counted in T1270)
- 2026-12-30 18:44 → 2026-12-30 19:09 feasibility-checker (0 min, counted in T1256; study check and designs of T1261, T1256, T1253)
- 2026-12-30 18:12 → 2026-12-30 18:43 task-investigator (0 min, counted in T1256)

## Log

- 2026-12-31 21:00 pushed with delivery 307 (main 29a360b0dc).
- 2026-12-30 18:12 task-investigator: study begun (T1256 and T1253 in one page, studies/T1256.md)
- 2026-12-30 18:43 task-investigator: study handed in: studies/T1256.md (T1253: section 9), selfcheck/T1256-matrix.tsv (371 cells), T1256-points.md. Slices A to F, 8.5 h for both. Progress 10 % = loop 0 of 4. Open: web search for decisions 2 and 4 (no browser in this session)
- 2026-12-30 18:54 feasibility-checker: study passed with corrections (studies/T1256.md section 11); points written; design begun in koopa-rs-t1256-usage
- 2026-12-30 19:09 feasibility-checker: design handed over: 55374eac2, design/gc-comp5-characters.md, 41 rows, matrix 305 cells, proof whole. Found: an item with a level 88 stays characters; GC+IBM MOVE "AB" to COMP-5 gives 188 with cobc and 0 with ours, for 9(4) too. Progress 30 % = study passed, design handed over
- 2026-12-30 20:00 feasibility-checker: design round 2 handed over: P10 to P15; needs T1270 first; GCX-026 to 029, 047, 060 to 087. Not yet though cobc runs them: VALUE of characters, DISPLAY of TRIM, MAX and MIN with characters
- 2026-12-30 20:00 PM: VALUE 'AB', DISPLAY FUNCTION TRIM (N), MAX/MIN with characters: what runs today with the result of cobc goes on; only what is refused or wrong today may be 'not yet', each with its row.
- 2026-12-30 20:44 feasibility-checker: design round 3 handed over: 36d27bc33, P16 to P19, 77 rows, T1253-rules.log. Findings: FUNCTION LENGTH of a part, FUNCTION MEAN of one item (GCX-099, defect)
- 2026-12-30 21:01 PM: no new work is begun (user): after what runs now it waits.
- 2026-12-31 08:25 runtime-engineer: first slice of the code written and committed: types.comp-5-characters in rule files (common text, MF number, GC number-without-level-88, GC+GCOS text); semantics has_conditions and Program::is_number/stays_characters; types.rs kind; lower.rs kind_of digits m for GC; Java data.rs number_of_item/is_text and raw byte text/accessors; operands/strings/calls/conditions/statements for chars of native COMP-5 (with_part, bytes_of_native, MOVE group/figurative, VALUE chars, comparisons by m digits or bytes, class conditions, STRING INTO, UNSTRING from, CALL, INSPECT target, part). New test apps/cobaltite-cli/tests/gc_comp5_characters.rs/.txt: 14 blocks, 10 rows GCX-001,004,005,009,026,040,060,066,069,076 run/compiled/Java green (2/2); arithmetic_cases NUM-731 now right. NOT YET DONE (Open): most other GCX rows: refusals of STRING N(1:1)/UNSTRING DELIMITED BY N/INSPECT patterns/VALUE refusals/SPACES/FILE STATUS/X(9), functions MAX/MIN/ORD-MAX/TRIM/REDEFINED reads, ARC conversions and check/lint/graph rows, GC+MF/GC+RM/GC+IBM figurative MOVE variants, 9(m) COMP-5 refusals, docs section/example and conversion steps, rules options hashes and full rules tests. Design is not wrong; time ran out. Code gate submitted with this slice (not complete; review will return the Open rows); remaining estimated 3-4 h.
- 2026-12-31 09:22 runtime-engineer: continuation code written: refusals (STRING N, UNSTRING DELIMITED BY N, INSPECT patterns, FILE STATUS, VALUE SPACES/-5/70000, X(9)/A(2)/blank), figurative MOVE variants GC/GC+MF/GC+RM/GC+IBM, ORD first byte, NativeDigits wrapper for functions (UPPER/LOWER/REVERSE/TRIM/CONCATENATE/DISPLAY/MOVE/conditions), STRING DELIMITED BY N allowed in check, grammar SET UP BY ZERO for GC, docs conversion example with END-READ, GCX-067 refmod, GCX-077 TRIM refusal, check/lint tests GCX-080..086, graph test GCX-087, cases GCX-002/003/012/015/027/064/065/069/071/075/089/094/070/096 and conversion guide test. MAX/MIN/ORD-MAX with characters and LENGTH-part/MEAN remain known limits (GCX-090..093, 099). First pool round: 43 blocks ok except guide path fixed; new cases run next. Open: pool tests for latest check/graph cases and golden (grammar change), precheck, commit, gate.
- 2026-12-31 11:15 runtime-engineer: committed b78419661 and f1930cc84 on t1256-usage; code gate submitted again: tests gc_comp5_characters 5 passed (45 blocks, guide, check/lint 080-086, graph 087), gc_add_below_zero 3 passed, golden full 3 passed (koopa 1, cobol85 510, pp 459), semantics types 30, interp micro_focus_probes 2, gnucobol literals_of_add 1, sql arithmetic with binary items 1; precheck log in selfcheck/T1270-logs/precheck.log: commit, text, check, clippy, rules, results ok; tests step lost twice with the Spot machine; docs and rules tests local green. Fixed gates: move display of cut binary only for GC readable style (MF USQ097 stays whole), OWP-083 matrix, probe entries, zh/ja rows. Known limits unchanged: MAX/MIN/ORD-MAX with characters refused, LENGTH part/MEAN (GCX-090..093, 099). Open: code review; pre-existing branch test failures debug lines message/sql cases not ours remain.
- 2026-12-31 12:15 runtime-engineer: second-return fixes committed f41bbee43: native predicates require unsigned nested COMP-5 without level 88 (level 88 stays characters everywhere; BINARY-INT refused); parts not wrapped/refused whole; Java nativeRaw for parts; semantics delimiter check restricted to picture/USAGE; numbers.md not-yet removed en/zh/ja; MAX/MIN with characters run comparing m digits (native-winner result known limit documented); guide refusals and known limits with tested examples; OWP-083 own-part rows; GCX-040 level88/parts, GCX-082 delimiter run, GCX-071 Java ORD, GCX-075 X(9)/A(2)/BWZ, GCX-094 HEX-TO-CHAR/BINARY-INT, GCX-090/093 MAX/MIN, 56 blocks green locally; types 30, probes 2, sql 1, gnucobol 1, golden full 3, docs 11, rules 46; precheck f1930cc84 on f41bbee43 ok (807 s, all steps; selfcheck logs precheck.log). Open: review; known limits MAX/MIN native result and LENGTH part/MEAN.
## Result
Code complete for T1253; review 2 fixes done. Affected: guide other-results section and rows; refusals now stop programs with COMP-5 where characters asked; MAX/MIN with characters now run comparing m digits; level 88 stays characters in all statements.
- 2026-12-31 13:05 runtime-engineer: return 3 fixes committed 82fdaadc8: zh/ja tab bullets restored after code block and blank line after CONVERT fence (en/zh/ja same); refusal sentence qualified; GCX-090 second/091/092 blocks, rows 090-093 corrected, design MAX/MIN item result qualified; selfcheck refusal/MAX rows fixed; 59 blocks + gc_add + docs green locally; precheck f1930cc84 on f41bbee43 ok 807 s; gate resubmitted.
- 2026-12-31 14:29 runtime-engineer: T1253 unit loop on 82fdaadc8 in pool: gc_comp5_characters 6 passed (59 blocks), gc_add_below_zero 3 passed (107 rows sync/20 selected), golden full 3 (1/510/459), rules 46, docs 11, types 30, probes 2, gnucobol literals 1, sql arithmetic 1. Full precheck against main: commit/text/check/clippy/rules/results ok, tests FAILED only in 6 cobaltite-java targets on base warning Cobol.java:307 (side-t1221 Left.append, unused try resource lock -Werror; precheck-main.log), not T1253. Logs tests.log/suites.log/unit.log/precheck.log/precheck-main.log in selfcheck/T1253-logs; unit gate submitted. Open: base Java warning/review decision.
- 2026-12-31 14:32 pm: T1253 unit PASSED (82fdaadc8); ready to merge into next after sprint 306 push (shares branch t1256-usage with T1270).
