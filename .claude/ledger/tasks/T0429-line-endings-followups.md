---
id: T0429
title: "Line endings: export test; accepted-point warnings in the analyze/export graph"
owner: runtime-engineer
priority: medium
size: S
estimate_h: 0.5
actual_min: 25
progress: 85
state: running
worktree: ../koopa-rs-t0429-line-endings-followups
branch: t0429-line-endings-followups
depends: [T0411]
commits: [a78deac33]
claims: [apps/cobaltite-cli/src/main.rs, apps/cobaltite-cli/src/analyze.rs, apps/cobaltite-cli/src/project.rs, apps/cobaltite-cli/tests/line_endings.rs, apps/cobaltite-lsp/src/text.rs, apps/cobaltite-lsp/src/analysis.rs, crates/cobaltite-backend/src/session.rs, crates/cobaltite-backend/src/lib.rs, crates/cobaltite-backend/tests/backend.rs, crates/cobaltite-graph/src/lib.rs, crates/cobaltite-core/src/sources/line_endings.rs, crates/cobaltite-semantics/src/line_endings.rs, docs/{,zh/,ja/}using/input/README.md, docs/{,zh/,ja/}ai/graph-export/units.md]
---

## Brief

After T0411 merges: add an export test of the line-endings decision (refused file: only the error, no graph); decide where an accepted unspecified point's warning appears in analyze/export JSON (graph has no warnings field). Source: tasks/T0411-mixed-line-endings.md (Result/Log 2026-12-25).

## Time

- 2026-12-25 05:05 → 05:17 (12 min) runtime-engineer
- 2026-12-25 06:19 → 06:32 (13 min) runtime-engineer
- 2026-12-25 06:38 → (open) runtime-engineer

## Log

- 2026-12-25 04:22 pm: created from the review of T0411.

- 2026-12-25 05:17 runtime-engineer: code, tests and docs written (uncommitted, worktree). Decision: an accepted point and the lone-CR warning go to the analyze manifest, unit field `warnings` ({file,line,column,id,kind,name,level,text}, as check --json names it) and to stderr; export/find (no document) tell them on stderr. Session::parse_read now decides (so GUI parse too; parse_file delegates; directives error no longer swallowed: ?), accepted warnings into result.messages + Parsed::endings -> cobaltite_graph::Unit::warnings. CLI parse/query/batch/unknown/dialects decide via line_endings_taken (refused: only the refusal). LSP Text::new(text, cr_ends_lines) from backend session::cr_ends_lines(settings), not the thread-local (core source_endings_for). Tests: cli analyze_decides_the_line_endings_usr001 (extended: refused/accepted/GC), export_decides_the_line_endings_usr001 (export+find), parse_and_query_decide_the_line_endings_usr001_usr002; backend the_parse_of_a_file_decides_the_line_endings_usr001_usr002; lsp places_of_the_parser_where_a_cr_ends_a_line_usr001_guid_69ac447d. Docs en/zh/ja input README #line-endings, ai/graph-export/units.md. progress 70% (code+docs done; build/tests not run). Waiting for box (stopped). To run: check --workspace --tests; -p cobaltite-backend --test backend the_parse_of_a_file; -p cobaltite-lsp; -p cobaltite-cli --test line_endings --test graph --test bad_bytes --test json; -p cobaltite-core line_endings; -p cobaltite-rules --test manual_pages.
- 2026-12-25 05:17 runtime-engineer: waiting for box.
- 2026-12-25 06:32 runtime-engineer: EC2: check --workspace --tests 0 warnings; backend all ok (incl. the_parse_of_a_file_decides...), lsp all ok, core, graph ok; cli line_endings 15/15 (first run 13/15: find unresolved lists no plain unknown CALL -> find callees MIX; query takes no --unspecified -> accepted case done with --dialect GC lone-CR warning), graph 20, bad_bytes 4, json 43 (+2 ignored), analyze_sources, project ok; rules manual_pages 3/3. target/tmp removed. Commit a78deac33.

- 2026-12-25 06:37 reviewer: a78deac33 RETURNED (3 must-fix). (1) main.rs cmd_batch: with --expected a refused file is skipped by `continue` before the comparison, so it is neither DIFF nor `?` and the run exits 0 (exit only checks differing/unknown); count it as failing (exit 1) and test it; drop the `|| command == "batch"` exemption in parse_and_query_decide_the_line_endings_usr001_usr002 (batch without --expected already exits 1). (2) The LSP still depends on the thread-local on the parse side: Session::parse -> options() takes line_endings::cobol_source() (thread-local of the backend worker) before anything sets it; parse_again/parse_text (LSP buffer, no read_source_checked) with preprocessing=false (GrammarParser uses opts.line_endings) read with a stale value, so with MF+USR001 accepted Text (now from settings) and the parser disagree on lines. Fix in session.rs options(): cobol_source_with(cr_ends_lines(settings)) (or set the thread in Session::parse); test with backend parse_text/parse_again after a parse of another dialect on the same backend. Pre-existing since T0411 but in this task's scope. (3) Manifest `warnings` shape is not check --json's: flat file/line/column instead of position{file,line,column,copy}, no class/source/severity, while docs say "as check --json names it". Align (position with copy chain, class, source) or state the differences in units.md and input README en/zh/ja. Doubts: accepted-notice branch of line_endings_taken (main.rs ~1151) unreachable/untested (those commands reject --unspecified); GUI batch_row (lib.rs:633) and top_program_ids refusals not tested at place; write_upper (incremental analyze) does not tell warnings on stderr though docs say analyze does; export/find classify warnings by text (is_warning) though Parsed.endings exists; cached export/find path untested (--no-cache only). OK: refused paths print only the refusal (parse/query/unknown/dialects/batch, analyze, export/find, GUI parse; nothing kept in w.parses); directives `?` cannot newly fail (parse already calls it); LSP Text independent of the thread-local (test flips it); test changes (find callees, query under GC) legitimate; docs en/zh/ja consistent, CJK spacing ok. Conflicts: T0425 (c61865725) edits Analysis::new next to the Text::new line (lsp analysis.rs ~86: textual conflict) and appends tests at the end of backend/tests/backend.rs (keep the union of fn names); lib.rs hunks disjoint. T0436 (no commits yet): any new cobaltite_graph::Unit literal needs the `warnings` field; graph_shared lib.rs ~285-320 is in its claim.

## Result

Commit a78deac33 (branch t0429-line-endings-followups). When a USR001/USR002 point is accepted, its warning goes to the unit list `warnings` of the analyze manifest ({file,line,column,id,kind,name,level,text}, named as check --json names them) and to stderr; `check.source.lone-cr` goes there too. export and find print them on stderr. Session::parse_read makes the decision, so the GUI parse decides as well; a directives error is no longer swallowed. CLI parse, query, batch, unknown and dialects print only the refusal of a refused file; they take no --unspecified, so a file can only be accepted under GC (lone-CR warning). LSP Text gets the CR reading from the settings (session::cr_ends_lines). Docs en/zh/ja: using/input #line-endings, ai/graph-export/units.md. Not covered: formatter and LSP diagnostics do not decide USR001/USR002.

## Notes for others

- 2026-12-25: from T0411 re-review 2 (tasks/T0411-mixed-line-endings.md Log 04:34): GUI parse request (backend lib.rs:557), cmd_parse, query, batch never decide line endings; LSP Text::new uses the thread-local of its own thread; Session::parse_file swallows directives errors with unwrap_or_default when testing for TERMINAL.
- 2026-12-25 05:03 pm: dispatched (user: medium too, code first). Box is down; each start needs user approval via the PM. When only tests are left write "waiting for box" in the Log and report.
- 2026-12-25 05:18 pm: waiting for box. Note: T0425 also edits crates/cobaltite-backend (lib.rs/semantics.rs); expect a merge conflict at batch time. Formatter and LSP diagnostics not deciding USR001/USR002: later follow-up.
- 2026-12-25 06:33 pm: a78deac33 checked; review dispatched.
- 2026-12-25 06:38 pm: review 3 must-fix sent back (batch exit code; LSP parse thread-local; warnings shape = check --json) + optional items; merge main after batch 248.
