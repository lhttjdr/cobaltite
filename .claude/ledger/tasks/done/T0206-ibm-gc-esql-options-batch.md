---
id: T0206
title: IBM/GnuCOBOL option defects - MDECK in PROCESS, CURRENCY(A), CBL DEFINE (cobc ignores), NUMCHECK reason, NOJAVAIOP default
owner: runtime-engineer
priority: medium
size: M
estimate_h: 0.8
actual_min: 18
progress: 100
state: merged
worktree: ../koopa-rs-t0206-ibm-gc-option-defects
branch: t0206-ibm-gc-option-defects
depends: [T0204]
claims: [crates/cobaltite-rules/src/options.rs (IBM/GC entries), crates/cobaltite-cobol (conditional_compilation.rs:94, compiler_directives.rs DEFINE skip), crates/cobaltite-grammars dialects.rs (2 lines), crates/cobaltite-interp/tests/options.rs, docs compatibility/todo]
evidence: tasks/T0200-audit-ibm-gc-esql-directives.md (batches A-F, Notes)
commits: [04b486e22]
updated: 2026-12-22 22:53
---
## Brief
First the defects: MDECK over-accepted (not allowed in PROCESS, PG 6.4), CURRENCY(A), CBL DEFINE counted although cobc ignores it (conditional_compilation.rs:94), wrong NUMCHECK reason (+ compatibility.md:4497), NOJAVAIOP default rejected; then OpenESQL (MF, priority 2) narrower refusals and GEN-SQLCA; CICS NOLENGTH/CICSECM per command; evidence.md records from T0200 Notes. Starts after its dependency merges (same file options.rs).
## Time
- 2026-12-22 21:56 → 22:08 runtime-engineer (12 min)
- 2026-12-22 22:47 → 22:53 runtime-engineer (6 min)
## Log
- 2026-12-22 21:56 runtime-engineer: started; box down, code only, no commits
- 2026-12-22 21:59 runtime-engineer: measured cobc 3.2 (-std=default/ibm/mf): `CBL DEFINE(X=1)` and `CBL DEFINE(X)` give "ignoring unknown directive"; with `>>DEFINE X AS PARAMETER` + `>>IF X DEFINED` → NOX; with -DX=1 → X
- 2026-12-22 22:02 runtime-engineer: GC CBL DEFINE: ConditionalCompilation::ignores_process_defines (conditional_compilation.rs:94), CompilerDirectives::ignoring_process_defines, Dialect::with_formats sets it for GC; options.rs by_process GC → Effect::None
- 2026-12-22 22:04 runtime-engineer: options.rs ibm(): MDECK/MD refused (PG 6.4 SC27-8714-03 p. 386), NOMDECK/NOMD taken like NOADATA; NOJAVAIOP/NOJIOP taken (p. 379), JIOP added to the refused JAVAIOP list; CURRENCY forbidden characters refused (p. 358); NUMCHECK zoned/packed reason rewritten (const NUMCHECK_ZONED, pp. 388-390); existing CURR("E") test changed to "F" (E is forbidden)
- 2026-12-22 22:06 runtime-engineer: tests: options.rs ibm_mdeck_javaiop_currency_sc27_8714_03_pages_358_379_386, NUMCHECK assertion updated; interp tests/options.rs gnucobol_ignores_define_in_cbl_cobc_3_2_measured (GC → NOX, IBM → X, parser dialect set via new helper lowered_read_as); docs en/zh/ja compatibility.md (IBM options bullets, NUMCHECK sentence, cobc paragraph), todo.md NUMCHECK reason. Not built or tested (box down). progress 80% (code+tests+docs done; EC2 run left)
- 2026-12-22 22:13 reviewer: pre-build review PASS (by reading; cobc 3.2 rerun: CBL DEFINE ignored for default/ibm/mf, -DX=1 → X). GC skip only in the CBL/PROCESS branch (conditional_compilation.rs:103), >>DEFINE and IBM untouched; p.358/379/386/388-390 checked in the PDF; CURR("E")→"F" justified (E forbidden, p.358); '"' and ' ' parse to one char and are refused. Doubts, not blocking: parser dialect None + Rules GC (lowered(GC,…), library callers) now counts CBL DEFINE and accepts it silently (CLI safe: rules.syntax follows --dialect); CURRENCY('f')→'F' and unquoted CURRENCY(F) are pre-existing over-accepts → follow-up task.
- 2026-12-22 22:50 runtime-engineer: EC2 run 1: interp options ibm_others FAILED (CBL CURRENCY('E'), now refused by p. 358) → changed to 'F'; rerun green (counts in Result). Committed 04b486e22; target/tmp and target/release deleted; progress 100%

## Result
Commit 04b486e22 on t0206-ibm-gc-option-defects (green on EC2, batch 203 box). EC2: rules --lib 57/57 (options filter 37/37, new test 1/1), rules --test manual_pages 2/2, interp --test options 33/33, cobol+grammars --lib 13/13 + 3/3, cargo check --workspace --tests 0 warnings, COBALTITE_GOLDEN=full golden 3/3. The CURRENCY('"') and CURRENCY(' ') cases pass. The commands below were the plan.

Changed (git diff --stat: 9 files, +137 -19):
- crates/cobaltite-cobol/src/sources/conditional_compilation.rs (flag `ignores_process_defines`, skip `define_options`), compiler_directives.rs (builder `ignoring_process_defines`), crates/cobaltite-grammars/src/dialects.rs (`with_formats`: set for "GC")
- crates/cobaltite-rules/src/options.rs: GC `by_process` → Effect::None; IBM MDECK/MD refused (p. 386), NOMDECK/NOMD taken; NOJAVAIOP/NOJIOP taken (p. 379), JIOP refused as JAVAIOP; CURRENCY forbidden characters refused (fn `is_ibm_currency_refused`, p. 358); NUMCHECK zoned/packed reason = const `NUMCHECK_ZONED` (pp. 388-390); test `ibm_mdeck_javaiop_currency_sc27_8714_03_pages_358_379_386`; `ibm_options` CURR("E") → "F", NUMCHECK message assertion
- crates/cobaltite-interp/tests/options.rs: helper `lowered_read_as`, test `gnucobol_ignores_define_in_cbl_cobc_3_2_measured`
- docs/{,zh/,ja/}compatibility.md: IBM options bullets (MDECK, NOJAVAIOP, CURRENCY), NUMCHECK sentence, cobc paragraph (DEFINE in CBL); docs/todo.md NUMCHECK reason. No MF directive count lines touched (T0230).

EC2 commands (worktree t0206-ibm-gc-option-defects):
1. `ec2.sh t0206-ibm-gc-option-defects 'F="test result|FAILED|panicked|error:|overflow|signal"; cargo test --locked --no-fail-fast -p cobaltite-rules --lib options 2>&1 | grep -E "$F"; cargo test --locked --no-fail-fast -p cobaltite-rules --test manual_pages 2>&1 | grep -E "$F"; cargo test --locked --no-fail-fast -p cobaltite-interp --test options 2>&1 | grep -E "$F"; cargo test --locked --no-fail-fast -p cobaltite-cobol -p cobaltite-grammars --lib 2>&1 | grep -E "$F"; cargo check --locked --workspace --tests 2>&1 | grep -E "^(warning|error)" | sort | uniq -c'`
2. Preprocessing touched (GC only): `COBALTITE_GOLDEN=full cargo test --locked --release --no-fail-fast -p cobaltite-cli --test golden` in the next batch rather than per task.
Expected risks to look at: the CURRENCY('"') / CURRENCY(' ') cases of the new test (quote parsing in `parts`), and `>>IF X DEFINED` for IBM after `CBL DEFINE(X)` (value B'1').

Open (not in scope, for the PM): CURRENCY(X'nn') still refused (audit #23); `parts()` uppercases the literal, so CURRENCY('f') would be 'F'; an unquoted CURRENCY(F) is accepted though the page asks for a literal. NOADATA/NOEXIT are accepted although the same "cannot be in PROCESS" sentence covers the option; NOMDECK follows them for consistency.
## Notes for others
- 2026-12-22 21:55 pm: split (brief had 7+ items): this task keeps the IBM/GC defects; OpenESQL narrower refusals, GEN-SQLCA and CICS NOLENGTH/CICSECM moved to T0229. Dispatched. Overlap: T0226 adds one directive entry to options.rs.
- 2026-12-22 22:08 runtime-engineer → pm: blocked only on EC2 (commands in Result). Outside claims but needed for CBL DEFINE: crates/cobaltite-cobol/src/sources/compiler_directives.rs (+7 lines after `with_parameters`), crates/cobaltite-grammars/src/dialects.rs (+2 lines in `with_formats`), crates/cobaltite-interp/tests/options.rs, docs compatibility/todo. T0226 claims cobaltite-cobol preprocessing: possible small merge overlap in compiler_directives.rs / conditional_compilation.rs.
- 2026-12-22 22:08 pm: written (9 files); claims widened to the cobol/grammars lines it touched; pre-review dispatched.
- 2026-12-22 22:13 pm: pre-review PASS; blocked on the next box round (golden full: GC preprocessing). Follow-up T0231.
- 2026-12-22 22:52 pm: 04b486e22 verified; ready-to-merge (batch 203). Test-round change: one test CURRENCY E→F (p.358).
- 2026-12-22 23:06 pm: merged in batch 203, main 227b88e88 pushed.
