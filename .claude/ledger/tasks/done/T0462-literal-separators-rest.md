---
id: T0462
title: "Separators of literals: the 4 remaining items"
owner: grammar-engineer
priority: medium
size: M
estimate_h: 2
actual_min: 52
progress: 100
state: merged
started: 2026-12-25 09:38
updated: 2026-12-25 10:31
worktree: ../koopa-rs-t0462-literal-separators
branch: t0462-literal-separators
depends: 
commits: [aaa581dad]
claims: [crates/cobaltite-grammars/kg/{Cobol,CobolPreprocessing}.kg, crates/cobaltite-grammars/src/{base,decimal_comma}.rs, crates/cobaltite-core/src/{parse,decimal_comma}.rs, crates/cobaltite-parser/src/preprocessing/statement.rs, crates/cobaltite-parser/tests/{dialects.rs,copybooks/NOOP.cpy}, tools/golden-parser/cobol85_pp.corrected.tsv (SM202A row), crates/cobaltite-interp/tests/programs.rs, crates/cobaltite-java/tests/gnucobol.rs, docs/{,zh/,ja/}dialects/compatibility-notes/README.md, docs/{,zh/,ja/}evidence/README.md, docs/todo.md (Separators of literals)]
---

## Brief

From docs/todo.md (item group 14 in tasks/T0451-todo-cleanup.md Result). Separators of literals: the 4 remaining items. Start with the todo entry and the merged task named there; research first where the manual is unclear (manual-researcher, browser search included).

## Time
- 2026-12-25 09:38 → 10:30 grammar-engineer (52 min)

## Log

- 2026-12-25 08:22 pm: created from T0451's list of open todo items without a task (user: every todo item needs a task).

- 2026-12-25 10:05 grammar-engineer: measured cobc 3.2 for all 4 items (COPY REPLACING literals are text for cobc: 1,5 1.5 ,5 taken with and without DPC; 'A'-'B' concatenates only after a plain or N literal, X'41'-'B' and Z refused, 'A'-1 and -ZERO refused by category; E(C+1) two subscripts, E(C+ 1) relative, E2(C+1)=E2(C,1); C*2 C+C C +C C- 2 (C)*2 all taken). Evidence: ISO 2002 FCD 12.2.6 rule 14 NOTE, 8.7.1; IBM 6.4 LR p.74 relative subscripting spaces; MF HRLHLPDF603S001, HRLHLHCLANU045F003. Size: M looks like L, remaining ~4 h.

- 2026-12-25 10:05 grammar-engineer: code written (pre-scan marks COPY/REPLACE/$IF/$DISPLAY tokens as period; pp statement parse gets a period DecimalComma; GC '-' concatenation after a plain/N quote; spaceAroundOperator in expression/term/factor/relativeSubscript; GC signStartsLiteral for E(C+1)); tests added in parser dialects.rs, interp programs.rs, java gnucobol.rs; first EC2 run next. progress 50 (code+tests written, untested; docs open).
- 2026-12-25 10:20 grammar-engineer: EC2 parser+grammars+core all ok (dialects 155/155); cargo check --workspace --tests 0 warnings; semantics+interp all ok; java gnucobol a_minus_sign 1/1; rules manual_pages 3/3.
- 2026-12-25 10:28 grammar-engineer: golden full: cobol85_pp SM202A hash changed. Cause (checked by rebuilding without the statement.rs digit rule and diffing XML): COPY K2PRA ... BY +000004.99. was cut at "+000004." and "99." became a paragraph; now decimal +000004.99, the correct reading. Corrected hash updated in tools/golden-parser/cobol85_pp.corrected.tsv (claim added); golden full 3/3 ok. Committed aaa581dad. progress 100.

## Result

aaa581dad on t0462-literal-separators. 4 todo items handled, 2 narrower GC items left open in todo:
- COPY/REPLACE: period is the decimal point there with DPC (pre-scan in cobaltite-grammars decimal_comma.rs; preprocessor statement parse gets a period DecimalComma; period+digit no longer ends a COPY statement). GC takes either point (cobc takes them as text). Test the_decimal_point_of_copy_and_directives_is_the_period.
- GC 'A'-'B' concatenation after plain/N quote (parser, interp, Java tests); 'A'-1 refused at lowering. Open: 'A'- 'B' (tokenizer floating continuation).
- Strict mode reports unspaced binary operators and relative-subscript operators except GC (an_arithmetic_operator_has_a_space_before_and_after_it). Open: GC C- 2 (word C-).
- GC E(C+1) = two subscripts (parser + interp tests). Not cross-checked in Java: the Java harness parses without a dialect; the IR is shared.
- No unspecified point needed: every case settled by ISO/MF/IBM pages or cobc. Compatibility tables unchanged (no ✔/◐ change; Note 23 updated en/zh/ja).
- Golden: SM202A pp hash changed, explained in Log 10:28 and the commit message.
- Notes for PM: pre-existing GC defect outside my claims: 'A' & ZERO / 'A'-ZERO accepted by the IR, cobc refuses (category); relational characters right after a name (C=1) not reported in strict mode. todo.md also edited by T0451 (possible conflict, Separators section only).

## Notes for others
- 2026-12-25 09:38 pm: dispatched code-first (box down; user 09:36 "派").
- 2026-12-25 10:31 pm: aaa581dad verified (clean, 16 files, golden SM202A hash corrected). Review dispatched. Out-of-claims findings and 2 new GC todo cases -> T0480.
- 2026-12-25 10:35 pm: review (aabc62c9a3116b0ce) passed; doubts moved to T0480.
- 2026-12-25 10:44 pm: merged in batch 254 (main 70ef8562f).
