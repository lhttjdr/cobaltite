---
id: T0122
title: "MF COBSQL (a): rules parsing (own NAME=value splitter) and Settings::apply, 9 option tests"
owner: procobol-engineer
state: review
priority: high
size: L
estimate_h: 2.5
actual_min: 47
progress: 100
started: 2026-12-22 03:43
finished: 2026-12-22 08:28
worktree: ../koopa-rs-t0122-cobsql-impl
branch: t0122-cobsql-impl
depends: [T0070, T0123, T0119, T0167, T0169]
claims: [Pro*COBOL/COBSQL directive handling in crates/cobaltite-rules options, cobaltite-parser preprocessing of PREPROCESS(cobsql), docs compatibility.md#cobsql, todo.md COBSQL paragraph, crates/cobaltite-grammars/kg/Directives.kg ($SET NAME=value, empty ()), crates/cobaltite-semantics/src/options.rs COBSQL_NOT_YET]
  - crates/cobaltite-parser/** (directive) and the options code it needs
  - crates/cobaltite-interp/tests/sql/** or a cobsql test file
  - docs/{,zh/,ja/}compatibility.md: #cobsql-of-micro-focus
evidence: []
commits: [6d7c63965, 3b9e86e69]
updated: 2026-12-22 08:28
---

## Brief

Implement the plan approved after review in docs/todo.md (COBSQL paragraph, T0070 branch 029442b7f): tests cobsql_end_markers, cobsql_without_endp, cobsql_short_names, cobsql_type_chooses_oracle, cobsql_last_type_counts, cobsql_sybase_informix_refused, cobsql_options_reach_pro_cobol, cobsql_options_which_do_nothing, cobsql_cstop (refused until rollback proven on every path), cobsql_comp_to_comp5 (waits for COMP5 decisions), cobsql_refused_programs, cobsql_dir — each naming its page. Split if over 4 h. Done = tests naming page IDs where code changes; docs en/zh/ja; commit with trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`; never red. Report in the format of .claude/rules/handoffs.md.

## Time
- 2026-12-22 03:43 → 03:50 procobol-engineer (7 min)
- 2026-12-22 06:44 → 07:09 procobol-engineer (25 min)
- 2026-12-22 07:10 → 07:17 reviewer (7 min, review of 6d7c63965)
- 2026-12-22 07:16 → 07:21 procobol-engineer (5 min, fix round written, not tested)
- 2026-12-22 08:18 → 08:28 procobol-engineer (10 min)

## Log

- 2026-12-22 00:48 pm: created

- 2026-12-22 03:50 procobol-engineer: read the design only (no code, no EC2, nothing committed); handed back at the PM wrap-up. progress 5 (design done, 0 of 12 tests). Size: L is too small; about 7 h remain, split proposed under Result.
- 2026-12-22 06:58 procobol-engineer: new module crates/cobaltite-rules/src/cobsql.rs (find/split/take), Settings.cobsql, apply_cobsql in options.rs; semantics guard COBSQL_NOT_YET (program refused until T0162/T0163); pages read from reference/micro-focus/enterprise-developer-12.0-en (vso, qfm, pbg, xqe, kzt, ozg, ysj, fcx, vue, vcn, jpd, tql, lyg, oxs, wqe, tjc, ury, onn, rsu).
- 2026-12-22 07:01 procobol-engineer: EC2 rules --test cobsql 9/9 first run, rules lib 35/35. Found: Directives.kg setting had no NAME=value and no empty (), so `$SET P(cobsql) csqlt=ora ...` and any `$SET X=1` were silently dropped (no mf/set node). Grammar fixed (setting '=' value, parameter () allowed): grammar change -> golden full running.
- 2026-12-22 07:05 procobol-engineer: interp --test cobsql 2/2, options 24/24, parser+grammars all ok; docs en/zh/ja compatibility #cobsql, todo.md paragraph cut to open items. progress 75 (9 of 9 option tests + 2 interp tests; docs done; full-check pending).
- 2026-12-22 07:09 procobol-engineer: (times of the three lines above corrected; first written with guessed times.) EC2: workspace check 0 warnings; rules+semantics+interp all ok; cli --test input 27/27; golden full 3/3 and nist 4/4 (release, no Skipped); manual_pages 2/2. Commit 6d7c63965. progress 100 (brief (a): 9 option tests + 2 interp tests + docs). state review.
- 2026-12-22 07:17 reviewer: review 6d7c63965 → fix list. (1) Likely half-run hole: the new `'=' (parameter | _)` takes ONE token, and the tokenizer splits words at digits and `_` (cobaltite-core separation.rs word(): is_letter only), so `CSQLT=ORACLE8`, `CSQLT=ORA8`, `XAID=XAR1`, `END-C DECLARE_SECTION=YES` / `HOLD_CURSOR=YES`, `INAME=a.pco` leave tokens the set rule cannot take; %upto then fails the whole $SET → no mf/set node → line dropped as before → no COBSQL_NOT_YET, and with --sql oracle the program runs as plain Pro*COBOL. Interp test only uses ORA, SYBASE, XREF, MODE. Fix: value as `anything` (adjacent tokens), names with `_`, and refuse a $SET line the grammar cannot read instead of dropping it (source fix); interp tests for ORACLE8, ORA8, an `_` option, XAID=XAR1. (2) Doubt: ORA/ORA8 treated as valid though pbg1742952534367 lists only ORACLE, ORACLE8, SYBASE, INFORMIX-NEW (affects only the future CSQL-I-003 remark). (3) Doubt: GnuCOBOL `$SET X=1` now refused (was dropped); no test or cobc measurement. (4) Minor: LIST=x and WARNING=x accepted. Rest OK: END markers, ENDP, short and NO forms, last-wins, SYBASE/INFORMIX-NEW, XAID, CSTOP, == match the pages; precompiler options checked with OracleOptions::of + input_lines as session.rs and pro_cobol.rs do; plain Pro*COBOL untouched; docs en/zh/ja consistent, CJK spacing ok, todo keeps only open items, tables unchanged (still refused).
- 2026-12-22 07:21 procobol-engineer: fix round written in the worktree, UNCOMMITTED (untested; box down, user chose not to start one). (1) Directives.kg set: own optionName with '_' and '-', value after '=' is `parameter | anything` (adjacent tokens), `( ... )*` plus `[unreadable: _+]` so a $SET is never dropped; the text goes to rules, which refuse what they do not understand. (2) cobsql.rs: only ORACLE/ORACLE8 are clean; ORA/ORA8 get wrong_type (CSQL-I-003) and still choose Oracle; docs note csqlt=ora of qfm. (3) cobc 3.2 measured locally: `$SET X=1` and `$SET CSQLT=ORA NOSEG` -> 'syntax error, unexpected =' with -std=default and -std=mf, nothing compiled -> GC refusal kept; test name_equals_value_in_set_of_gnucobol; evidence.md en/zh/ja. (4) LIST=x/WARNING=x refused (ysj). New interp tests: cobsql_values_of_more_tokens (ORACLE8, ORA8, DECLARE_SECTION/HOLD_CURSOR, XAID=XAR1, END_OF_FETCH), unreadable_set_is_refused, name_equals_value_in_set_of_gnucobol; rules tests updated. Docs: compatibility #cobsql en/zh/ja, evidence mf-cobsql en/zh/ja. TO RUN when the box is up: rules --test cobsql; interp --test cobsql; -p cobaltite-parser -p cobaltite-grammars; -p cobaltite-semantics; cli --test input; COBALTITE_GOLDEN=full release golden (grammar changed: the unreadable fallback may change how failed $SET lines in the corpus are reported); workspace check 0 warnings; manual_pages. No NIST. Then commit on top of 6d7c63965 and set review. progress 85 (fixes and tests written; testing and commit left).
- 2026-12-22 08:28 procobol-engineer: EC2 run of the fix round. First run: parser --test reserved two_directives_on_one_line failed: with the unreadable fallback, `$SET ODOSLIDE $SET ADDRSV` became a directive and check_line (grammars/src/reserved.rs) missed the second `$`, because the indicator `$` is outside the directive tree. Fixed: skip leading sequence/blank tokens, take the indicator only if inside. Rerun: workspace check 0 warnings; parser, grammars, semantics, interp, rules all ok (rules cobsql 9/9, interp cobsql 5/5, manual_pages 2/2); cli input 27/27; golden full 3/3. Commit 3b9e86e69. progress 100, state review.

## Result
Session 2 (2026-12-22 06:44-07:09, worktree koopa-rs-t0122-cobsql-impl, branch t0122-cobsql-impl): commit 6d7c63965.
- Code: crates/cobaltite-rules/src/cobsql.rs (find, split, take; struct Cobsql {wrong_type, makesyn, keepcomp, precompiler_options}); Settings.cobsql and Settings::apply_cobsql in options.rs; the guard COBSQL_NOT_YET in crates/cobaltite-semantics/src/options.rs refuses every program with the directive (with or without --sql oracle) until T0162/T0163 are done.
- Outside the claims list: crates/cobaltite-grammars/kg/Directives.kg (not claimed by any running task). The MF `setting` rule had no `NAME=value` and no empty `()`, so `$SET P(cobsql) csqlt=ora ...` and any `$SET X=1` got no mf/set node and were dropped without a word. Now read; `$SET CSQLT=ORA` with no cobsql is refused as "not understood as options".
- Tests: rules --test cobsql 9/9 (cobsql_end_markers, _without_endp, _short_names, _type_chooses_oracle, _last_type_counts, _sybase_informix_refused, _options_reach_pro_cobol, _options_which_do_nothing, _cstop); interp --test cobsql 2/2 (cobsql_programs_are_refused_yet in fixed and free format, cobsql_options_with_values_are_read); check 0 warnings; rules, semantics, interp, parser, grammars all ok; cli input 27/27; golden full 3/3 and nist 4/4; manual_pages 2/2.
- Docs: compatibility.md #cobsql-of-micro-focus (en/zh/ja) "What is done" list; todo.md COBSQL paragraph now lists only open items. Version tables unchanged: programs are still refused, so support did not change.
- Left for T0162: choose sql=oracle from the directive before parsing (CLI, Project::settings_for); pass Cobsql.precompiler_options to Pro*COBOL (OracleOptions, input_lines, defines); then remove COBSQL_NOT_YET once T0163 is done too. For T0163: COMP to COMP-5 (makesyn/keepcomp are recorded), the refused programs, directive not on line 1, cobsql.dir, columns 73-80, the CSQL-I-003 remark from Cobsql.wrong_type (lint SQL007). Not done here: cobsql_comp_to_comp5, cobsql_refused_programs, cobsql_dir (T0163 scope). Copybooks: no COBSQL-specific behaviour yet (the directive in a copybook falls under the line-1 rule of T0163).
Handed back 2026-12-22 03:50, no commits, worktree clean (C:/Users/lhttjdr/Workspace/koopa-rs-t0122-cobsql at a72a10080). Design findings for the next session:
- `settings()` in crates/cobaltite-rules/src/options.rs cannot read `NAME=value` (e.g. `CSQLT=ORA8`, `mode=ansi`): it returns "not understood". So the PREPROCESS(cobsql) part needs its own split by whitespace before `settings()`. COBSQL options run until END-COBSQL, END-C or END; precompiler options run until ENDP; the rest goes back to `settings()` (qfm1742952511753).
- The precompiler is chosen before parsing (`o.sql` in apps/cobaltite-cli/src/main.rs; `ParserSettings.sql` from `Project::settings_for`, which the CLI, LSP projects.rs, GUI project.rs and workspace.rs use). So a pre-scan of the outside directives and line 1 must set sql=oracle and add the END-C..ENDP options as a level: in main.rs for single files, and in settings_for, with a `settings_with(path, command_line)` variant so that options named both there and in COBSQL can be refused (their order is not told).
- Settings needs a `cobsql` field. Semantics build.rs `programs()` (where `model.pro_cobol` is known) then refuses: cobsql without Pro*COBOL, nested and OO programs (qzy), WS COMP/COMP-4/BINARY unless KEEPCOMP or NOMAKESYN (fcx, vue, wsr), cobsql.dir in `Directives.folders` (vpw), and P(cobsql) not on line 1.
- Option forms from the pages: [NO]CSTART (ozg), [NO]CSTOP (kzt, default NOCSTOP), [NO]MAKESYN, [NO]KEEPCOMP (KEEPCOMP overrides MAKESYN), [NO]BELL/BRIEF/CONFIRM/LIST/WARNING (ysj). The pages of DEBUGFILE, DISPLAY and the others are not saved, so their NO forms are unknown.
- New fact for the plan: qzy1742952329320 says that an EXEC SQL statement with text in columns 73-80 and no period makes Pro*COBOL comment out the next line, so such programs should not run. Under COBSQL this conflicts with T0123 (ignored, with a remark); it should be refused.
- The CSQL-I-003 warning needs a lint rule (SQL007, cobaltite-lint plus docs/lint.md in en/zh/ja), or is left out as a listing message: PM to decide.
- Proposed split (about 7 h in all): (a) rules parsing, Settings::apply and its tests (end markers, without ENDP, short names, type, last type, Sybase/Informix, options which do nothing, CSTOP, options reaching Pro*COBOL), about 2.5 h; (b) the pre-scan in the CLI and the project, with cli input tests, about 2 h; (c) the semantics refusals (refused programs, COMP to COMP-5, cobsql.dir, columns 73-80), about 2 h; (d) docs en/zh/ja and the todo move, about 0.5 h.

## Notes for others
- 2026-12-22 07:09 procobol-engineer: commit 6d7c63965 changes the grammar crates/cobaltite-grammars/kg/Directives.kg (MF $SET setting: NAME=value and empty ()): a grammar change, so the merge batch needs golden full (passed in the worktree: 3/3, nist 4/4).
- 2026-12-22 PM: dispatched from T0123 tip a72a10080 (ready-to-merge, not yet in main).
- 2026-12-22 PM: handed back at wrap-up (design done). Split accepted: T0122 = (a) 2.5 h; T0162 = (b) pre-scan sql=oracle in CLI and Project::settings_for 2 h; T0163 = (c) semantics refusals (nested/OO, COMP->COMP-5, cobsql.dir, columns 73-80 without closing period refused under COBSQL per qzy1742952329320) + lint rule SQL007 for CSQL-I-003 (cobaltite-lint, docs/lint.md en/zh/ja) 2.5 h; docs/todo move go with each. Order a -> b -> c (same files).
