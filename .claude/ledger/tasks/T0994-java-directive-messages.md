---
id: T0994
title: Java - a stop by division by zero or a subscript has the message of run
short: Java 报错文字与 run 一致
state: review
priority: high
size: S
estimate_h: 2
owner: java-engineer
worktree: ../koopa-rs-t0994-java-error-texts
branch: t0994-java-error-texts
depends: [T0968]
claims: [crates/cobaltite-java]
progress: 80
batch: 294
---

## Brief

Defect 19 of T0896 (MDR-056 to 061, 131): division by zero and a subscript outside its table stop Java with the text of the Java library ("Division by zero", "Index 4 out of bounds for length 3"); place and status are right. The message of run in Java too, with a test which compares the ways. T0960 (place of errors in Java) is beside it.

## Log

- 2026-12-29 11:34 java-engineer: code, cases TABLE-500 to 504 and docs written; never compiled. Joined with T1058, T1077, T1097.

- 2026-12-29 11:40 java-engineer: the two doubts corrected in the joined tree (only there): numbers above an int, and a table in an area. Not compiled.

## Time

- 2026-12-29 11:13 → 2026-12-29 11:34 java-engineer
- 2026-12-29 11:35 → 2026-12-29 11:40 java-engineer

## Result

Written, never compiled or run. In /home/demo/Workspaces/koopa-rs-join-java-294 (branch join-java-294 on 569d9b11d, staged, not committed); alone: /home/demo/.cobaltite/patches/batch294/t0994-java-error-texts-on-569d9b11d.patch.

- A field COBOL_SUBSCRIPTS of each class has the items with a subscript or a part of each statement; Cobol.told makes the words of run of the exception of the Java library: division by zero, a subscript outside its table, a part outside its item.
- Where a statement has several tables of one size with different subscripts, Java names all of them ("a subscript of A or B is 4").
- Tests: TABLE-500 to 504 compare the three ways; the texts of Java's own are gone from the cases of directives and strings and from messages.tsv.

### The common run of T1058, T1077, T1097 and T0994

One command, about 25 to 30 minutes, most of it three_ways (629 s) (cargo check first; it stops there on an error):

    bash /home/demo/.cobaltite/scratch-moved/join-java-294.sh <machine>

Logs in /home/demo/.cobaltite/scratch-moved/join-java-294/. It runs, each with --locked --no-fail-fast and KOOPA_JAVA=$HOME/koopa, in the tree join-java-294:

1. cargo check --locked --workspace --tests
2. cargo test -p cobaltite-cli --test table_cases --test directive_cases --test strings_cases --test file_cases --test call_cases --test arithmetic_cases --test with_data --test check_for --test lint --test analyze_sources --test graph --test graph_cases --test compile
3. cargo test -p cobaltite-java
4. cargo test -p cobaltite-semantics -p cobaltite-ir -p cobaltite-graph -p cobaltite-lint -p cobaltite-interp -p cobaltite-rules
5. COBALTITE_GOLDEN=full cargo test -p cobaltite-cli --test three_ways

Then three commits (T1058; T1077 with T1097; T0994), and on the committed branch:

    /home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh <machine> /home/demo/Workspaces/koopa-rs-join-java-294 'tools/dev/precheck.sh 569d9b11d'

To expect: cases with `java wrong` which are right now have to become `yes`; lines of messages.tsv which no program needs any more.

### The two doubts, corrected in join-java-294 (not in the single patch of T0994)

- places.rs: `occurrence`, `checked_occurrence`, `reaching_occurrence`, `as_int`. A subscript which can be more than an int goes through `Cobol.occurrence` with the words of run, a position or length through `Cobol.position` with words of its own. Numbers of occurrences for JSON, XML and ALL are no longer cast either (markup.rs, functions.rs).
- areas.rs `area_of`: a table with one subscript is checked by itself. [MF] In a table of tables, and with NOBOUND and NOBOUNDOPT, a subscript may still leave its row within what the item is in (as before, right by HRCDRHCDIR1H); `Cobol.reachingOccurrence` keeps the place from overflowing an int.
- calls.rs `held_place`: a part before a CALL is told as `X(s:l) is not within its N characters`. `checkPart` and `checkPartOrNone` cannot overflow.
- Rows and tests: TABLE-510 to 517, STF-310 and 311; guide table-bounds.md, "In translated Java", with its example in file_cases.rs (`subscripts_outside_as_the_guide_tells_hrcdrhcdir1i`).

## Notes for others

- Batch 294, tip 569d9b11d: check_for json_after_a_variable_table_hrlhlhpdf40f fails (check_for.rs:566). It expects MOVE G TO D to be refused where items follow an OCCURS DEPENDING ON with NOODOSLIDE; `slides` in ir/src/lower.rs takes such a group whole now. By reading, not run: micro_focus.rs:465 and 469 of cobaltite-interp/tests/markup expect the same refusal, and the comment on `place_by_items` still tells it.
