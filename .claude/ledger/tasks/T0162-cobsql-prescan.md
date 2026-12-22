---
id: T0162
title: "MF COBSQL (b): pre-scan that sets sql=oracle in the CLI and Project::settings_for"
owner: procobol-engineer
priority: high
size: M
estimate_h: 2
actual_min: 40
progress: 100
state: ready-to-merge
worktree: ../koopa-rs-t0162-cobsql-prescan
branch: t0162-cobsql-prescan
depends: [T0122]
claims: [apps/cobaltite-cli, Project::settings_for]
evidence: [tasks/T0122-cobsql-implementation.md Result (design, page IDs incl. qzy1742952329320); docs/todo.md COBSQL paragraph]
commits: [97fce1ac9, 6a15bd497, 101381c48]
updated: 2026-12-22 10:07
---

## Brief

Part of the T0122 split (see T0122 Log 2026-12-22 PM line and its Result for the design). Tests name the pages; docs en/zh/ja; todo.md loses what is done.

## Time
- 2026-12-22 09:19 → 09:41 procobol-engineer (22 min)
- 2026-12-22 09:41 → 09:46 reviewer (5 min, review only)
- 2026-12-22 10:01 → 10:03 reviewer (2 min, re-review only)
- 2026-12-22 09:46 → 10:00 procobol-engineer (14 min)
- 2026-12-22 10:03 → 10:07 procobol-engineer (4 min)

## Log

- 2026-12-22 pm: created from the T0122 split
- 2026-12-22 09:32 procobol-engineer: code written (uncommitted): cobaltite-rules cobsql.rs leading_sets/chosen/of_source/named_twice (outside my claims but unclaimed by running tasks; T0122 done); CLI main.rs pre-scan (cobsql_of_inputs, --sql conflict, named twice, mixed inputs refused); Project::settings_with + settings_for (dependency cobaltite-project -> cobaltite-rules, Cargo.lock edited); reading.rs/run.rs use settings_with; COBSQL_NOT_YET text (semantics, T0163 planned) updated. Tests: rules cobsql 3 new, project 2 new, cli input 1 new. progress 50 (code+tests written, untested, docs left).
- 2026-12-22 09:36 procobol-engineer: EC2 first run: workspace check 0 warnings; rules cobsql 12/12; project 27/27; interp cobsql 5/5; cli project 2/2; cli input 30/31: free-format case was refused by Pro*COBOL's FORMAT=ANSI line rule (which itself shows Pro*COBOL chosen), and plain MF run prints the assumed-rules remark; test assertions fixed.
- 2026-12-22 09:40 procobol-engineer: rerun cli input 31/31, manual_pages 2/2, backend --test project 15/15, cli check 0 warnings. Docs en/zh/ja compatibility #cobsql, todo.md item replaced. Commit 97fce1ac9. progress 100 (brief: pre-scan in CLI + project, options passed, edge cases tested, docs). state review.

- 2026-12-22 09:46 review (97fce1ac9): FIXES NEEDED. Cargo.lock consistent, no cycle (rules deps: core, serde, toml_edit). Tests cite qfm1742952511753/HHBUCHCOMP08/GUID-BC811861/14-14; docs en/zh/ja ok; version tables rightly unchanged; plain Pro*COBOL and non-COBSQL MF unchanged (moved option block commutes with with_outside).
  1. [bug] apps/cobaltite-cli/src/main.rs:940 cobsql_of_inputs chains o.inputs, which are the --input description TOML files (run.rs:315, sql.rs:36). `cobaltite run --dialect MF --input db.toml c.cob` with $SET P(cobsql) in c.cob -> exit 2 "PREPROCESS(cobsql) is in c.cob but not in db.toml". Scan only the source args; add a test with --input.
  2. [design.md] crates/cobaltite-project/src/lib.rs:110-113 settings_for swallows the Err of with_cobsql. Callers never see the reason: CLI format --project (main.rs:1551), shared grammars (reading.rs:56, 191), LSP projects.rs:169/334, GUI project.rs:38, workspace.rs:185 index. With sql="db2" or an option named twice, format formats with the configured grammar and says nothing; LSP shows the generic COBSQL_NOT_YET refusal (after T0163 a "found late" text) instead of "sql = Db2 and PREPROCESS(cobsql) disagree". Carry the problem out (Result, or a problem in the settings shown as a diagnostic); cobsql_conflicts pins the fallback and must change.
  3. [bug] lib.rs:136-140 the project layout ignores SOURCEFORMAT of the outside directives (project `directives`, cobol.dir): configured() takes s.format only from [source]/override. `directives = ['SOURCEFORMAT"FREE"']` + free source with $SET in col 1 -> scanned as Fixed, not found, refused for the wrong reason; the CLI honours it (main.rs:816-825). Start the layout from SOURCEFORMAT of `outside`; test.
  4. [docs/code] compatibility.md (en/zh/ja) says `sql` none "when given" is refused; the project cannot tell an explicit sql="none" from the default and overrides it to Oracle silently (lib.rs:146). Track that sql was given, or reword the docs; test.
  5. [risk LSP/GUI] the pre-scan reads the file on disk: remove `$SET P(cobsql)` in the editor unsaved -> settings stay Pro*COBOL with the END-C options, the buffer has no directive, nothing refuses (T0163 compares only when a directive is found) -> wrong diagnostics until save. Add a settings variant taking the buffer text for LSP/GUI, or record it open in todo.md.
  Doubts: NOPREPROCESS is Effect::None (rules options.rs:2687), so `$SET NOPREPROCESS` after P(cobsql) still chooses Pro*COBOL (consistent with semantics, unsourced); named_twice exempts only DEFINE, Pro*COBOL INCLUDE also accumulates (over-refusal only); source_format also matches SOURCEFORMAT inside quoted values; tabs and `$` after leading spaces in free format stop the scan (conservative, refused later); col 72 counted in chars of from_utf8_lossy, not bytes; settings_for now does file I/O + cobol.dir gather on every LSP call.

- 2026-12-22 10:00 procobol-engineer: fix round, commit 6a15bd497. (1) CLI scans only source args, not --input (test: run --input in.toml c.cob refused by the guard, not "but not in"). (2) settings_for/settings_with return ParserSettings with the reason in new ParserSettings::refused (cobaltite-api, serde default, skipped when empty); cobaltite-backend session::options and session::rules fail with it, so CLI (run.rs, reading.rs tell "file: reason"), format --project, LSP, GUI and workspace all see it; cobsql_conflicts rewritten. (3) of_source starts the layout from SOURCEFORMAT of the outside directives (project test cobsql_in_free_format_by_directives). (4) Tried tracking an explicit sql = "none": tests::proposals showed that proposed cobaltite.toml files always write sql = "none", so refusing it would break every proposed MF project; reworded docs instead (project: none is the default, directive chooses Oracle; CLI --sql none still refused), test pins it. (5) Unsaved editor text: open item added to docs/todo.md (cobsql_of_unsaved_text); todo.md is English only. Also: columns are bytes (leading_sets takes &[u8], test with 2-byte characters at col 72); SOURCEFORMAT inside literals ignored (words()); NOPREPROCESS with P(cobsql) refused: HRCDRHCDIR56 (VC 11.0 ja) and cyadir (SE 2.0) say "$SET: No (with NOPREPROCESS)", nothing on cancelling from outside (test cobsql_with_nopreprocess). Not done: INCLUDE in named_twice still over-refused (no page at hand saying it accumulates). Tests: workspace check 0 warnings; rules cobsql 14/14, manual_pages 2/2; project 28/28; interp cobsql 5/5; backend all ok; lsp 16 ok; cli input 31/31, project 2/2, format 35/35. progress 100, state review.
- 2026-12-22 10:03 re-review (97fce1ac9..6a15bd497): ONE FIX. (1) --input no longer scanned, test added: ok. (3) outside SOURCEFORMAT in of_source, test cobsql_in_free_format_by_directives: ok. (4) project sql="none" = default (detect writes it), CLI --sql none refused: sound, en/zh/ja consistent. (5) unsaved buffer in todo.md: ok. Byte columns, quoted SOURCEFORMAT (words()), NOPREPROCESS refusal with HRCDRHCDIR56/cyadir: ok, tested. (2) refused: settings_for/settings_with no longer swallow; session::options (session.rs:101) and session::rules (session.rs:154) refuse; every path checked goes through them (formatting -> parser_for_text -> options; parse_text/parse_again/parse_file/outcome/checking/detect_dialect; LSP analysis.rs:89 shows it as a failure diagnostic; backend lib.rs:267/424 index jobs; GUI via backend). Only GrammarCache (reading.rs:56) and LSP OnDisk (projects.rs:334) take refused settings, harmless (no parse). ParserSettings has #[serde(default)], so old JSON still loads.
  FIX: no test pins the new refusal in cobaltite-backend session::options/rules (nor through the CLI --project or LSP): add one (settings with `refused` -> Err with the reason, citing qfm1742952511753), e.g. in backend --test project or the CLI project tests.
  Doubts (no fix needed): "NOPREPROCESS P(cobsql) ..." on one outside line is refused although NOPREPROCESS before P(cobsql) on an earlier line is accepted (cobsql.rs chosen: checks the whole line after apply); stray double blank line before `fn configured` (lib.rs ~173).

- 2026-12-22 10:07 procobol-engineer: re-review (10:03) fixes, commit 101381c48: CLI test cobsql_refused_by_the_project (run/check/format --project fail with the ParserSettings::refused reason: sql = Db2, and MODE named twice; qfm1742952511753); NOPREPROCESS refused with P(cobsql) in either order, outside and in $SET (rules test extended, docs en/zh/ja); stray blank line removed. Tests: workspace check 0 warnings; rules cobsql 14/14, manual_pages 2/2; project 28/28; cli input 32/32. LSP diagnostic not tested (not cheap). state review.
## Result
Re-review fixes 10:03-10:07: commit 101381c48 (test of the refused-settings path in the CLI; NOPREPROCESS either order).
Fix round 2026-12-22 09:46-10:00: commit 6a15bd497 on top of 97fce1ac9 (see Log 10:00). New: ParserSettings::refused (cobaltite-api) checked in cobaltite-backend session::options/rules; Project::settings_with now returns ParserSettings; leading_sets takes bytes; NOPREPROCESS with P(cobsql) refused (HRCDRHCDIR56); project sql = "none" treated as the default (docs reworded, as proposed cobaltite.toml files write it). Open in docs/todo.md: unsaved editor text (cobsql_of_unsaved_text), late-found directive (T0163, cobsql_found_late).
Commit 97fce1ac9 in t0162-cobsql-prescan (worktree koopa-rs-t0162-cobsql-prescan).
- Code: cobaltite-rules cobsql.rs: Layout, leading_sets (the $SET lines at the start: col 7 fixed/variable, col 1 free, cols 73+ cut in fixed, `*>` cut, $DISPLAY/comments/blank passed over, SOURCEFORMAT switches layout; stops at the first other line, $IF and >>), chosen/of_source (outside directives first, then the start, through Settings::apply), named_twice (same option name in END-C..ENDP and elsewhere refused, DEFINE excepted). CLI main.rs: cobsql_of_inputs after the MF outside-directive gathering; sets o.sql Oracle and the Pro*COBOL version, puts the END-C options before --precompiler-option; refuses --sql of another precompiler (also an explicit none), an option named twice, and inputs of which only some have the directive or which pass other options. Project: settings_with(path, command_line) -> Result, settings_for = settings_with(path, []) falling back to the configuration alone on Err (program then refused by the semantics guard); cobaltite-project now depends on cobaltite-rules (Cargo.lock edited by hand, --locked check passed). reading.rs and run.rs use settings_with. COBSQL_NOT_YET text in cobaltite-semantics updated (guard kept).
- Outside claims: crates/cobaltite-rules/src/cobsql.rs and tests/cobsql.rs (T0122 done, unclaimed), crates/cobaltite-semantics/src/options.rs (message only; T0163 planned), crates/cobaltite-interp/tests/cobsql.rs (header comment only).
- Tests: rules cobsql 12/12 (new cobsql_pre_scan_of_the_start, cobsql_chosen_before_parsing, cobsql_options_named_twice); project lib 27/27 (new cobsql_chooses_pro_cobol, cobsql_conflicts); cli input 31/31 (new cobsql_chooses_pro_cobol); cli project 2/2; interp cobsql 5/5; backend --test project 15/15; manual_pages 2/2; workspace check 0 warnings. No grammar/core change, so no golden.
- Docs: compatibility.md #cobsql-of-micro-focus en/zh/ja (new bullet with where it is looked for, where the look ends, what is refused); todo.md: the "chooses sql=oracle" item replaced by the open T0163 part (cobsql_found_late). Version tables unchanged: programs still refused.
- Not tested: LSP and GUI (they call settings_for, which now pre-scans MF files; no test there). The LSP reads the file on disk, not the unsaved buffer, for the pre-scan.

## Notes for others
- 2026-12-22 09:41 procobol-engineer for T0163: with the guard gone, semantics must refuse a PREPROCESS(cobsql) it finds when pro_cobol is false (the pre-scan stops at COPY, $IF, >> and the first program line, so a directive in a copybook or after them is not chosen), and should compare Settings.cobsql.precompiler_options with what was passed (todo.md item cobsql_found_late).
