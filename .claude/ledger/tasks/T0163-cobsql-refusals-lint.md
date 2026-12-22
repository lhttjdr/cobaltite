---
id: T0163
title: "MF COBSQL (c): semantics refusals and lint SQL007 (CSQL-I-003)"
owner: procobol-engineer
priority: high
size: M
estimate_h: 2.5
actual_min: 56
progress: 87
state: blocked
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0163-cobsql-semantics
branch: t0163-cobsql-semantics
depends: [T0185, T0162]
claims: [cobaltite-semantics COBSQL checks, cobaltite-lint SQL007, docs/lint.md]
evidence: [tasks/T0122-cobsql-implementation.md Result (design, page IDs incl. qzy1742952329320); docs/todo.md COBSQL paragraph]
commits: [33f4f0236, 7e6155ec0, 43c9abdee, f15701a0d, 325bdb26d, 48bedd3bd]
updated: 2026-12-22
---

## Brief

Part of the T0122 split (see T0122 Log 2026-12-22 PM line and its Result for the design). Tests name the pages; docs en/zh/ja; todo.md loses what is done.

## Time

- 2026-12-22 09:41 → 10:07 procobol-engineer (26 min)
- 2026-12-22 10:07 → 10:13 reviewer (6 min, review)
- 2026-12-22 10:29 → 10:31 reviewer (2 min, re-review)
- 2026-12-22 10:07 → 10:29 procobol-engineer (22 min)
- 2026-12-22 10:31 → 10:39 procobol-engineer (8 min)

## Log

- 2026-12-22 pm: created from the T0122 split
- 2026-12-22 09:41 procobol-engineer: started in worktree koopa-rs-t0163-cobsql-semantics (base t0162 97fce1ac9).
- 2026-12-22 09:55 procobol-engineer: semantics OptionsSoFar gets pro_cobol and the leading $SET/$DISPLAY directives (same stop rules as cobsql::leading_sets: other text, COPY, $IF, >>); PREPROCESS(cobsql) outside them refused (COBSQL_LATE), at the start without Pro*COBOL refused (COBSQL_NOT_CHOSEN), else the guard; nested/OO with cobsql refused in build.rs; remark lint.sql.cobsql-type (SQL007, info, MF) at the directive which set the last wrong COBSQLTYPE.
- 2026-12-22 10:00 procobol-engineer: EC2: walker stopped at a `$` token and at the `*` indicator token in the compilation group; now skips `$` and tokens tagged COMMENT/INDICATOR/SEQUENCE/IDENTIFICATION/COMPILER_DIRECTIVE/SKIPPED. A $SET inside the program is already refused by HRCDRHCDIR56 (test accepts either reason).
- 2026-12-22 10:02 procobol-engineer: green: check 0 warnings, interp cobsql 8/8, rules manual_pages 2/2, cli input 31/31, lint 8/8 + all lint/semantics. Commit 33f4f0236.
- 2026-12-22 10:05 procobol-engineer: merged t0162 6a15bd497 (todo.md conflict: kept my item and T0162's LSP item, dropped the two items done here). Rerun: check 0 warnings, interp cobsql 8, rules cobsql 14 + manual_pages 2, lint 8, project lib 28, cli input 31 + project 2, backend project 15, semantics all ok. Commit 7e6155ec0. progress 60 (done: found late, not chosen, options compare by construction, nested/OO, SQL007; open: guard removal, which needs COMP->COMP-5 (waits for T0069) and the other COBSQL refusals). Remaining estimate ~2 h without COMP-5.
- 2026-12-22 10:13 reviewer: review of 33f4f0236 + merge 7e6155ec0: FIXES. (1) options.rs leading_sets is a second, tree-based walker with other rules than cobaltite_rules::cobsql::leading_sets: it skips COMPILER_DIRECTIVE-tagged and water tokens, and the reader takes a `$` past column 7 (program_area.rs:477-479) while the pre-scan needs column 7 (column 1 free) and stops at any other line; so a fixed `$SET P(cobsql)` with `$` in column 8 counts as leading for semantics but is not passed by the pre-scan, and after an earlier column-7 P(cobsql) with --sql oracle its changed options get no refusal (only the COBSQL_NOT_YET guard hides it). "Options compare by construction" does not hold: take `leading` from the pre-scan lines or compare the pre-scan options with settings.cobsql, with a test; until then keep "or other options than it passed" in todo.md. (2) build.rs:51 class/method refusal (is_object, methodDefinition) has no test though docs claim it. (3) `>>` before the $SET untested. Doubts: SQL007 text says COBSQL does not know ORA while qfm1742952511753 example writes csqlt=ora; COBSQL_NOT_CHOSEN text "give it on the first line" misleads in case (1). Merge todo.md resolution correct. Docs en/zh/ja, SQL007 code scheme, test placement OK.
- 2026-12-22 10:20 procobol-engineer: review fixes: cobaltite_rules::cobsql::dollar_column (column 7 fixed/variable, "the $ character must be in column 7", HHBUCHCOMP08 of Visual COBOL 11.0; column 1 free) used by the pre-scan and by the semantics walker (the `$` token's column); check in OptionsSoFar::new: chosen(outside, leading texts) must equal of_source(all_text) else refused; texts of SQL007 (page conflict ORA/ORA8), COBSQL_NOT_CHOSEN, COBSQL_LATE (column 7); zh 副本 / ja コピーブック. Tests cobsql_dollar_column (column 8 fixed refused as late; indented free $SET: parser gives no node, nothing chooses COBSQL, see Notes), cobsql_refuses_classes, cobsql_after_iso_directive. Commit 43c9abdee (subset of the tree, interp cobsql 11/11 and check run on it before committing).
- 2026-12-22 10:25 procobol-engineer: new crates/cobaltite-semantics/src/cobsql.rs: refuses FREE (zak), pointer/level-88/external-form/Local-Storage/Thread-Local-Storage outside copybooks (usv; copybook = token resource differs from the source's), `*>` and SQL without period in the Data Division (wsr), EXEC SQL with text in 73-80 and no period (qzy, CSQL-W-040), cobsql.dir in Directives.folders (vpw). Oracle stand-alone: Pro*COBOL 8.0.5 3-2 "columns 73 through 80 are ignored" (oracle.rs:260), so the next-line rule is COBSQL-only; no T0123 follow-up. Tests cobsql_refused_items_and_lines, cobsql_dir. Docs en/zh/ja compatibility bullet, todo.md. Commit f15701a0d.
- 2026-12-22 10:28 procobol-engineer: merged t0162 101381c48 (no conflict). check workspace 0 warnings; interp cobsql 13/13 + sql 116/116; rules cobsql 14 + manual_pages 2; lint 8 (+ all lint/semantics ok); project lib 28; cli input 32 + project 2; backend project 15. Commit 325bdb26d. progress 85 (all non-COMP-5 items done except "constants in a Value clause", whose meaning usv does not tell; guard kept as told).
- 2026-12-22 10:38 procobol-engineer: re-review fixes: exemption only for text of files that applied COPY/-INC/++INCLUDE statements note (Tree::copybook, collected over the tree; paths compared after canonicalize) — chosen independently of T0178 Replaced.by_precompiler: EXEC SQL INCLUDE sets no copybook, so its text is not exempt. Tests: CLI cobsql_items_in_copybooks (POINTER/88 in COPY copybook not refused, in INCLUDE file refused); interp cases PROCEDURE-POINTER, EXTERNAL-FORM, Thread-Local-Storage; *> ignores cols 73-80; cobsql_dir Drop guard. check 0 warnings, interp cobsql 13 + sql 116, rules 14 + manual_pages 2, cli input 33, semantics/lint ok. Commit 48bedd3bd.
- 2026-12-22 10:31 reviewer: re-review 33f4f0236..325bdb26d: FIXES (small). 10:13 points 1-3 resolved: dollar_column shared + of_source comparison (options.rs:53-63); fixed col-8 $SET now refused as late (test cobsql_dollar_column); free indented $SET gives no node and is dropped without refusal (test pins it, todo item open). New: (a) semantics/src/cobsql.rs:25-26 'copied' = any other resource, so EXEC SQL INCLUDE text (expanded into the tree with its own file, cf. pro_cobol.rs:183-188) is exempted too, but usv1742952511467 exempts only copybooks Pro*COBOL does not open; Pro*COBOL opens INCLUDE files: a pointer or 88 in an INCLUDE file is not refused. Exempt only COPY text. (b) no tests for external-form, Thread-Local-Storage, PROCEDURE-POINTER, nor for the outside-copybook scoping (pointer/88 in a COPY copybook not refused). Doubts: *> check counts tokens of columns 73-80 too; cobsql_dir temp folder left on panic. Docs en/zh/ja and todo (constants in VALUE, indented free $SET) OK.

## Result

Round 2 (after review): commits 43c9abdee (review fixes), f15701a0d (COBSQL refusals of cobsql.rs), 325bdb26d (merge of t0162 101381c48). The "Options compare by construction" claim above is replaced by an explicit check against of_source, with one $-column rule (dollar_column) for both sides.
- Open: COMP->COMP-5 (T0069), then the guard COBSQL_NOT_YET goes; "constants in a Value clause" (usv1742952511467) unclear, in todo.md; indented `$SET` in free format is dropped by the parser without a word (todo.md; parser, not in my claims).

Commits 33f4f0236 (work) and 7e6155ec0 (merge of t0162 6a15bd497) in t0163-cobsql-semantics. No .claude files in the branch.
- Code: crates/cobaltite-semantics/src/options.rs (OptionsSoFar::new(.., pro_cobol), fn leading_sets, wrong_type(), COBSQL_LATE, COBSQL_NOT_CHOSEN; guard COBSQL_NOT_YET kept, text "not all programs ... refused yet"); build.rs (nested/class/method refusal, SQL007 remark on the first top-level program); lib.rs remarks::COBSQL_TYPE; cobaltite-lint rule SQL007 (info, source MF, xqe1742952536056 / pbg1742952534367).
- Options compare: the semantics take the same leading directives as the pre-scan, so a P(cobsql) that changes the options anywhere else is refused as late; no separate list comparison needed.
- Tests: interp cobsql 8/8 (new cobsql_found_late: $IF, in program, after program, comment/$DISPLAY/NOSEG at start fixed+free, pro_cobol true/false, plain Pro*COBOL unchanged; cobsql_refused_programs: nested; cobsql_wrong_type_remark: ORA, ORA8, DB2 remark; ORACLE, ORACLE8, none, ORA then ORACLE8 none); cli input cobsql_chooses_pro_cobol + copybook case (with and without --sql oracle); lint codes_and_sources SQL007; check 0 warnings. No grammar/core change: no golden.
- Docs: compatibility.md #cobsql (en/zh/ja) three bullets; lint.md (en/zh/ja) SQL007 row; todo.md items found_late and CSQL-I-003 removed, nested/OO and "directive elsewhere" removed from the refused list. Version tables unchanged (programs still refused).
- Open (T0163 scope left): COMP->COMP-5 (waits for T0069), SOURCEFORMAT other than FIXED/VARIABLE/TERMINAL, Pro*COBOL 8 rejected items, `*>` in the Data Division, EXEC SQL with text in 73-80 and no period, cobsql.dir; then the guard goes. Not checked: whether Oracle's Pro*COBOL guide states the 73-80 next-line rule for standalone Pro*COBOL (Notes item). `>>` before the $SET is not in a test (same code path as $IF). If T0162 gets more re-review commits, merge them again.

## Notes for others
- 2026-12-22 PM: user asked whether COBSQL affects Pro*COBOL. Requirement: plain Pro*COBOL (no COBSQL) behaviour unchanged; all existing Pro*COBOL tests stay green. Also check: MF page qzy1742952329320 says Pro*COBOL comments out the next line when an EXEC SQL has text in 73-80 and no closing period; find whether the Oracle Pro*COBOL guide says the same for standalone Pro*COBOL (T0123 ignores 73-80 with a remark); if so, that is a T0123 follow-up, not a COBSQL-only rule.
- 2026-12-22 10:29 procobol-engineer: an indented `$SET` in free format gives no node in the parser and is dropped without a word (any $SET, not only COBSQL); needs a grammar/reader owner to refuse it (docs/todo.md COBSQL list).

- 2026-12-22 11:10 PM: commits up to 48bedd3bd merged in batch 197 (main 6b9ae43a3). Blocked on T0069 (COMP→COMP-5) before COBSQL_NOT_YET can go; other open items in Result/todo.
- 2026-12-22 11:52 PM: the remaining COBSQL work (guard) moves to T0186 after T0185; T0163 closes when T0186 merges.
