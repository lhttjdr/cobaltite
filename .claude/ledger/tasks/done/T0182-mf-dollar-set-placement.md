---
id: T0182
title: "MF $SET placement: reader accepts `$` after column 7 in fixed format; an indented `$SET` in free format is silently dropped by the parser"
owner: grammar-engineer
priority: high
size: M
estimate_h: 0.8
actual_min: 45
progress: 100
state: merged
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0182-dollar-set
branch: t0182-dollar-set
depends: [T0177, T0163]
claims: [crates/cobaltite-cobol/src/sources/program_area.rs ($ indicator), crates/cobaltite-grammars/kg directive lines, docs/{,zh/,ja/}input.md]
evidence: [tasks/T0163-cobsql-refusals-lint.md Result/Notes: HHBUCHCOMP08 "$ must be in column 7" (fixed); free format indented $SET produces no node and is dropped for every $SET; T0163 review 10:13: reader accepts `$` after col 7 (program_area.rs:477-479)]
commits: [9553f308f, 7fc39d360]
updated: 2026-12-22 12:29
---

## Brief

Two defects in how Micro Focus `$SET` lines are read, found in T0163: (1) fixed format: the reader takes `$` after column 7 as a directive line (program_area.rs:477-479) while HHBUCHCOMP08 says `$` must be in column 7 — find what each MF version says (VC, SE, NE; also free/variable rules) and either refuse or follow the manual; (2) free format: an indented `$SET` yields no parse node and is silently dropped — every directive in it is lost (silent wrong result). Fix at the source, both directions tested (col 7/8, free col 1/indented, variable), for all dialects that use `$`. Grammar/reader change: golden full + semantics/interp.

## Time

- 2026-12-22 11:39 → 12:17 grammar-engineer (38 min)
- 2026-12-22 12:22 → 12:29 grammar-engineer (7 min, fix round)

## Log

- 2026-12-22 11:39 grammar-engineer: start; reading program_area.rs, cobsql::dollar_column, MF manuals.
- 2026-12-22 11:50 evidence: `$` in column 7 fixed/variable (HHBUCHCOMP08 VC 8.0/11.0 ja, ED 2.3 ja; vpw1742952351254), conditional compilation col 7 / free col 1 (HRLHLHCOMP0J ED 2.1, dWJcfTu5q8~Ds0KaT3rEyw VC 11.0, AKAY0qIL~GWOgN13Eu~kiQ VC 12.0, lhcomp0j NE 5.1/SE 5.1, lrcomp NE 3.0/OC 4.1), free col 1 = indicator, `$` = special line (qEqyn_rdUHZxTI1S~ofKyA); variable = fixed areas (OBGYGeKWSP4ZyaeXvNcpBQ). cobc 3.2 measured (default, mf): `$` col 8/12, after tab, free indented all taken and done. Recorded in docs/evidence.md#mf-dollar-column.
- 2026-12-22 11:58 EC2 probe (release cli, main code): MF col 8/12 read and applied without a word (marks do not change parsing, strict only); free indented `$SET` is water, no node, no remark; MF tab before `$` -> Incomplete parse; `000100$IF` ignored (both branches compiled).
- 2026-12-22 12:05 fix: ProgramArea::with_dollar_column (MF via Dialect::with_comments -> cobaltite_rules::cobsql::dollar_column, one rule) refuses a directive with its `$` elsewhere (kind `dollar`; error when executing, warning otherwise); ConditionalCompilation::saw skips sequenceNumber; CompilerDirectives::extract_parsed_prefix cuts by character places (tab padded by SOURCETABSTOP left "NOTRUNC" to be read again).
- 2026-12-22 12:08 first try `%except(MF) @FREE <2.._>` in Directives.kg: 3 failures (grammars stages free_directives_stages: Koopa's free Directives.stage has `-[ $display ...]`; parser plsql conditional_compilation and dialects versions_of_pro_cobol: PL/SQL `$IF` indented in EXEC SQL). Reverted the grammar; instead CompilerDirectives::indented_directives refuses indented free `$SET/$IF/$ELSE/$ELSE-IF/$ELIF/$END/$DISPLAY/$REGION/$END-REGION` lines outside EXEC SQL/ORACLE/TOOLS/IAF blocks, every dialect (wired in cobaltite-parser and cobaltite-backend parser unclear lists). No grammar change in the end, so no diagram overview change.
- 2026-12-22 12:15 EC2: check workspace 0 warnings; cobol/parser/grammars/semantics/interp/rules/backend 87 binaries 1455 passed, 1 failed (mf_dollar_column asserted r.valid for the indented case, whose lines are program text then; fixed); cli input 37/37, copybooks 5/5; COBALTITE_GOLDEN=full release golden 3/3: cobol85 510/510, cobol85_pp 459/459, koopa 1/1, koopa_free 1/1, 0 differ.
- 2026-12-22 12:17 commit 9553f308f; on it: check 0 warnings, parser micro_focus 20/20, rules manual_pages, interp cobsql 14/14. target/tmp and release removed.
- 2026-12-22 12:32 reviewer: review 9553f308f: FIXES (small). Code correct for MF fixed/variable/free, tabs, sequence area, copybooks, GC fixed; tests and docs en/zh/ja OK. Needed: (1) docs/todo.md: GC indented free directives refused although cobc 3.2 executes them is an open gap; the commit removed the only todo entry; add it, and mark the GC free part ◐ with reason in compatibility.md:677 (en/zh/ja). (2) compiler_directives.rs:245 lists ELSE-IF, ELIF, REGION, END-REGION but mf_dollar_column (micro_focus.rs) tests only SET/IF/ELSE/END/DISPLAY: add indented cases. Doubts: indented $ lines inside EXEC SQL exempted for every dialect/precompiler (compiler_directives.rs:447), so with OpenESQL or no precompiler they pass into the SQL text unrefused; `$END.` or `$SET"x"` (no blank after the word) not caught by check_indented.
- 2026-12-22 12:28 grammar-engineer: fix round 7fc39d360: (1) todo.md "Directive lines of GnuCOBOL" item; compatibility row GC ◐ with reason (en/zh/ja). (2)+(3) check_indented takes word + any non-word char ($END., $SET"x"); mf_dollar_column tests ELSE-IF, ELIF, REGION, END-REGION, END., SET"x", lower-case display, and $ENDX not refused. (4) EXEC SQL exemption kept for every precompiler and documented (doc of indented_directives, evidence.md en/zh/ja): MF indented line = "normal source line" (qEqyn_rdUHZxTI1S~ofKyA) so SQL text; cobc 3.2 compiles no EXEC SQL (syntax error, measured), precompiler takes the block first; tested MF without Pro*COBOL and GC. EC2: check 0 warnings; cobol/parser/rules/interp 61 binaries 1203 passed 0 failed; cli input 37/37. No golden (batch 198).

## Result

Commits 9553f308f and 7fc39d360 (review fixes) on t0182-dollar-set (from 6b9ae43a3).

- MF: a `$SET`/`$IF`/`$ELSE`/`$END`/`$DISPLAY` with its `$` not in column 7 (fixed, variable) or 1 (free) is refused (not executed; warning in analysis), in source and copybooks, after a tab too. Before: read and applied silently. Rule: `cobaltite_rules::cobsql::dollar_column`, now used by reader, pre-scan and semantics.
- Free format, any dialect: an indented directive-looking line stays no directive (Koopa stage tests, PL/SQL `$` in EXEC SQL) and is refused outside EXEC SQL blocks; never dropped silently.
- GC: `$` further right in fixed/variable read as before (cobc 3.2 measured).
- Found on the way, fixed: `$IF` after a sequence number ignored (both branches compiled); tab padded before a directive -> tail read again (Incomplete parse).
- Tests: `mf_dollar_column` (cobaltite-parser/tests/micro_focus.rs); interp `cobsql_dollar_column` comment updated (behaviour unchanged).
- Docs en/zh/ja: input.md (Directives of Micro Focus, "Where the `$` goes"), compatibility.md (row in Source formats; directive-writing bullet), evidence.md#mf-dollar-column; todo.md indented-$SET item removed.
- Not tested: NIST (per brief); golden not rerun after 7fc39d360 (batch 198). Open: GC indented free directives refused although cobc 3.2 runs them (todo.md "Directive lines of GnuCOBOL", compatibility ◐).

## Notes for others

- T0163: the indented free `$SET` in `cobsql_dollar_column` is now refused by the reader (warning when not executing); the test still passes unchanged in behaviour.
- Touched outside claims (no running task claims them): cobaltite-cobol compiler_directives.rs and conditional_compilation.rs, cobaltite-parser/src/parser.rs, cobaltite-backend/src/parser.rs, cobaltite-grammars/src/dialects.rs, cobaltite-rules/src/cobsql.rs (doc), interp tests/cobsql.rs (comment), docs compatibility/evidence/todo.
