---
id: T0122
title: "MF COBSQL (a): rules parsing (own NAME=value splitter) and Settings::apply, 9 option tests"
owner: procobol-engineer
state: running
priority: high
size: L
estimate_h: 2.5
actual_min: 7
progress: 75
started: 2026-12-22 03:43
finished:
worktree: ../koopa-rs-t0122-cobsql-impl
branch: t0122-cobsql-impl
depends: [T0070, T0123, T0119, T0167, T0169]
claims: [Pro*COBOL/COBSQL directive handling in crates/cobaltite-rules options, cobaltite-parser preprocessing of PREPROCESS(cobsql), docs compatibility.md#cobsql, todo.md COBSQL paragraph]
  - crates/cobaltite-parser/** (directive) and the options code it needs
  - crates/cobaltite-interp/tests/sql/** or a cobsql test file
  - docs/{,zh/,ja/}compatibility.md: #cobsql-of-micro-focus
evidence: []
commits: []
updated: 2026-12-22 07:20
---

## Brief

Implement the plan approved after review in docs/todo.md (COBSQL paragraph, T0070 branch 029442b7f): tests cobsql_end_markers, cobsql_without_endp, cobsql_short_names, cobsql_type_chooses_oracle, cobsql_last_type_counts, cobsql_sybase_informix_refused, cobsql_options_reach_pro_cobol, cobsql_options_which_do_nothing, cobsql_cstop (refused until rollback proven on every path), cobsql_comp_to_comp5 (waits for COMP5 decisions), cobsql_refused_programs, cobsql_dir — each naming its page. Split if over 4 h. Done = tests naming page IDs where code changes; docs en/zh/ja; commit with trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`; never red. Report in the format of .claude/rules/handoffs.md.

## Time
- 2026-12-22 03:43 → 03:50 procobol-engineer (7 min)
- 2026-12-22 06:44 → (open) procobol-engineer

## Log

- 2026-12-22 00:48 pm: created

- 2026-12-22 03:50 procobol-engineer: read the design only (no code, no EC2, nothing committed); handed back at the PM wrap-up. progress 5 (design done, 0 of 12 tests). Size: L is too small; about 7 h remain, split proposed under Result.
- 2026-12-22 07:00 procobol-engineer: new module crates/cobaltite-rules/src/cobsql.rs (find/split/take), Settings.cobsql, apply_cobsql in options.rs; semantics guard COBSQL_NOT_YET (program refused until T0162/T0163); pages read from reference/micro-focus/enterprise-developer-12.0-en (vso, qfm, pbg, xqe, kzt, ozg, ysj, fcx, vue, vcn, jpd, tql, lyg, oxs, wqe, tjc, ury, onn, rsu).
- 2026-12-22 07:10 procobol-engineer: EC2 rules --test cobsql 9/9 first run, rules lib 35/35. Found: Directives.kg setting had no NAME=value and no empty (), so `$SET P(cobsql) csqlt=ora ...` and any `$SET X=1` were silently dropped (no mf/set node). Grammar fixed (setting '=' value, parameter () allowed): grammar change -> golden full running.
- 2026-12-22 07:20 procobol-engineer: interp --test cobsql 2/2, options 24/24, parser+grammars all ok; docs en/zh/ja compatibility #cobsql, todo.md paragraph cut to open items. progress 75 (9 of 9 option tests + 2 interp tests; docs done; full-check pending).

## Result
Handed back 2026-12-22 03:50, no commits, worktree clean (C:/Users/lhttjdr/Workspace/koopa-rs-t0122-cobsql at a72a10080). Design findings for the next session:
- `settings()` in crates/cobaltite-rules/src/options.rs cannot read `NAME=value` (e.g. `CSQLT=ORA8`, `mode=ansi`): it returns "not understood". So the PREPROCESS(cobsql) part needs its own split by whitespace before `settings()`. COBSQL options run until END-COBSQL, END-C or END; precompiler options run until ENDP; the rest goes back to `settings()` (qfm1742952511753).
- The precompiler is chosen before parsing (`o.sql` in apps/cobaltite-cli/src/main.rs; `ParserSettings.sql` from `Project::settings_for`, which the CLI, LSP projects.rs, GUI project.rs and workspace.rs use). So a pre-scan of the outside directives and line 1 must set sql=oracle and add the END-C..ENDP options as a level: in main.rs for single files, and in settings_for, with a `settings_with(path, command_line)` variant so that options named both there and in COBSQL can be refused (their order is not told).
- Settings needs a `cobsql` field. Semantics build.rs `programs()` (where `model.pro_cobol` is known) then refuses: cobsql without Pro*COBOL, nested and OO programs (qzy), WS COMP/COMP-4/BINARY unless KEEPCOMP or NOMAKESYN (fcx, vue, wsr), cobsql.dir in `Directives.folders` (vpw), and P(cobsql) not on line 1.
- Option forms from the pages: [NO]CSTART (ozg), [NO]CSTOP (kzt, default NOCSTOP), [NO]MAKESYN, [NO]KEEPCOMP (KEEPCOMP overrides MAKESYN), [NO]BELL/BRIEF/CONFIRM/LIST/WARNING (ysj). The pages of DEBUGFILE, DISPLAY and the others are not saved, so their NO forms are unknown.
- New fact for the plan: qzy1742952329320 says that an EXEC SQL statement with text in columns 73-80 and no period makes Pro*COBOL comment out the next line, so such programs should not run. Under COBSQL this conflicts with T0123 (ignored, with a remark); it should be refused.
- The CSQL-I-003 warning needs a lint rule (SQL007, cobaltite-lint plus docs/lint.md in en/zh/ja), or is left out as a listing message: PM to decide.
- Proposed split (about 7 h in all): (a) rules parsing, Settings::apply and its tests (end markers, without ENDP, short names, type, last type, Sybase/Informix, options which do nothing, CSTOP, options reaching Pro*COBOL), about 2.5 h; (b) the pre-scan in the CLI and the project, with cli input tests, about 2 h; (c) the semantics refusals (refused programs, COMP to COMP-5, cobsql.dir, columns 73-80), about 2 h; (d) docs en/zh/ja and the todo move, about 0.5 h.

## Notes for others
- 2026-12-22 PM: dispatched from T0123 tip a72a10080 (ready-to-merge, not yet in main).
- 2026-12-22 PM: handed back at wrap-up (design done). Split accepted: T0122 = (a) 2.5 h; T0162 = (b) pre-scan sql=oracle in CLI and Project::settings_for 2 h; T0163 = (c) semantics refusals (nested/OO, COMP->COMP-5, cobsql.dir, columns 73-80 without closing period refused under COBSQL per qzy1742952329320) + lint rule SQL007 for CSQL-I-003 (cobaltite-lint, docs/lint.md en/zh/ja) 2.5 h; docs/todo move go with each. Order a -> b -> c (same files).
