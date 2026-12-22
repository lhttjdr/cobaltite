---
id: T0162
title: "MF COBSQL (b): pre-scan that sets sql=oracle in the CLI and Project::settings_for"
owner: procobol-engineer
priority: high
size: M
estimate_h: 2
actual_min: 22
progress: 100
state: review
worktree: ../koopa-rs-t0162-cobsql-prescan
branch: t0162-cobsql-prescan
depends: [T0122]
claims: [apps/cobaltite-cli, Project::settings_for]
evidence: [tasks/T0122-cobsql-implementation.md Result (design, page IDs incl. qzy1742952329320); docs/todo.md COBSQL paragraph]
commits: [97fce1ac9]
updated: 2026-12-22 09:41
---

## Brief

Part of the T0122 split (see T0122 Log 2026-12-22 PM line and its Result for the design). Tests name the pages; docs en/zh/ja; todo.md loses what is done.

## Time
- 2026-12-22 09:19 → 09:41 procobol-engineer (22 min)

## Log

- 2026-12-22 pm: created from the T0122 split
- 2026-12-22 09:32 procobol-engineer: code written (uncommitted): cobaltite-rules cobsql.rs leading_sets/chosen/of_source/named_twice (outside my claims but unclaimed by running tasks; T0122 done); CLI main.rs pre-scan (cobsql_of_inputs, --sql conflict, named twice, mixed inputs refused); Project::settings_with + settings_for (dependency cobaltite-project -> cobaltite-rules, Cargo.lock edited); reading.rs/run.rs use settings_with; COBSQL_NOT_YET text (semantics, T0163 planned) updated. Tests: rules cobsql 3 new, project 2 new, cli input 1 new. progress 50 (code+tests written, untested, docs left).
- 2026-12-22 09:36 procobol-engineer: EC2 first run: workspace check 0 warnings; rules cobsql 12/12; project 27/27; interp cobsql 5/5; cli project 2/2; cli input 30/31: free-format case was refused by Pro*COBOL's FORMAT=ANSI line rule (which itself shows Pro*COBOL chosen), and plain MF run prints the assumed-rules remark; test assertions fixed.
- 2026-12-22 09:40 procobol-engineer: rerun cli input 31/31, manual_pages 2/2, backend --test project 15/15, cli check 0 warnings. Docs en/zh/ja compatibility #cobsql, todo.md item replaced. Commit 97fce1ac9. progress 100 (brief: pre-scan in CLI + project, options passed, edge cases tested, docs). state review.

## Result
Commit 97fce1ac9 in t0162-cobsql-prescan (worktree koopa-rs-t0162-cobsql-prescan).
- Code: cobaltite-rules cobsql.rs: Layout, leading_sets (the $SET lines at the start: col 7 fixed/variable, col 1 free, cols 73+ cut in fixed, `*>` cut, $DISPLAY/comments/blank passed over, SOURCEFORMAT switches layout; stops at the first other line, $IF and >>), chosen/of_source (outside directives first, then the start, through Settings::apply), named_twice (same option name in END-C..ENDP and elsewhere refused, DEFINE excepted). CLI main.rs: cobsql_of_inputs after the MF outside-directive gathering; sets o.sql Oracle and the Pro*COBOL version, puts the END-C options before --precompiler-option; refuses --sql of another precompiler (also an explicit none), an option named twice, and inputs of which only some have the directive or which pass other options. Project: settings_with(path, command_line) -> Result, settings_for = settings_with(path, []) falling back to the configuration alone on Err (program then refused by the semantics guard); cobaltite-project now depends on cobaltite-rules (Cargo.lock edited by hand, --locked check passed). reading.rs and run.rs use settings_with. COBSQL_NOT_YET text in cobaltite-semantics updated (guard kept).
- Outside claims: crates/cobaltite-rules/src/cobsql.rs and tests/cobsql.rs (T0122 done, unclaimed), crates/cobaltite-semantics/src/options.rs (message only; T0163 planned), crates/cobaltite-interp/tests/cobsql.rs (header comment only).
- Tests: rules cobsql 12/12 (new cobsql_pre_scan_of_the_start, cobsql_chosen_before_parsing, cobsql_options_named_twice); project lib 27/27 (new cobsql_chooses_pro_cobol, cobsql_conflicts); cli input 31/31 (new cobsql_chooses_pro_cobol); cli project 2/2; interp cobsql 5/5; backend --test project 15/15; manual_pages 2/2; workspace check 0 warnings. No grammar/core change, so no golden.
- Docs: compatibility.md #cobsql-of-micro-focus en/zh/ja (new bullet with where it is looked for, where the look ends, what is refused); todo.md: the "chooses sql=oracle" item replaced by the open T0163 part (cobsql_found_late). Version tables unchanged: programs still refused.
- Not tested: LSP and GUI (they call settings_for, which now pre-scans MF files; no test there). The LSP reads the file on disk, not the unsaved buffer, for the pre-scan.

## Notes for others
- 2026-12-22 09:41 procobol-engineer for T0163: with the guard gone, semantics must refuse a PREPROCESS(cobsql) it finds when pro_cobol is false (the pre-scan stops at COPY, $IF, >> and the first program line, so a directive in a copybook or after them is not chosen), and should compare Settings.cobsql.precompiler_options with what was passed (todo.md item cobsql_found_late).
