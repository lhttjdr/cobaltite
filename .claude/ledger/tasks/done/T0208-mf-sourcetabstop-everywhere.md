---
id: T0208
title: MF SOURCETABSTOP everywhere - column split with n, project/GUI/LSP tab settings not silently ignored
owner: grammar-engineer
priority: high
size: S
estimate_h: 0.5
actual_min: 28
progress: 100
started: 2026-12-22 15:33
state: merged
worktree: ../koopa-rs-t0208-mf-sourcetabstop
branch: t0208-mf-sourcetabstop
depends: [T0197]
claims: [crates/cobaltite-parser/src/tokens.rs (~122), crates/cobaltite-project config tab settings, backend session tab settings, apps/cobaltite-cli/src/main.rs (~856, PM note), crates/cobaltite-grammars/src/dialects.rs (own_tab_length, new method), apps/cobaltite-gui/src/{api,projectsettings}.ts (tab-length optional), crates/cobaltite-backend/tests/backend.rs, docs/{,zh/,ja/}{compatibility,gui-features}.md]
evidence: tasks/T0197-mf-tab-length-detect.md (Notes for others); HRCDRHCDIRCE
commits: [5e1814974]
updated: 2026-12-22
finished: 2026-12-22 17:00
---
## Brief
Defect: with SOURCETABSTOP"n" and no --tab-length, check/run split lines counting tab length 8 (tokens.rs:122) while tabs expand by n — columns wrong. Also with MF, tab-length/tab-stops in cobaltite.toml and the GUI/LSP backend tab settings are silently ignored: refuse like the CLI (micro_focus_tabs_problem) or derive from SOURCETABSTOP. Tests citing HRCDRHCDIRCE; docs en/zh/ja.
## Time
- 2026-12-22 15:33 → 15:46 grammar-engineer (13 min)
- 2026-12-22 15:59 → 16:04 grammar-engineer (5 min)
- 2026-12-22 16:50 → 17:00 grammar-engineer (10 min)
## Log
- 2026-12-22 15:33 grammar-engineer: started; read T0197 Result/Notes; box down, code only.
- 2026-12-22 15:38 grammar-engineer: analysis of tokens.rs:122: for MF SourceCharacters pads every tab (Tabs::Stops/OneColumn, never AsTheProject) and tokens::with_tab_stops (core data.rs:822) rebuilds the columns of each line with a tab, so the LineSplitter rule (tab length 8) is overwritten before ProgramArea, which has tabs in one column for MF (dialects.rs with_tabs_in_one_column). No wrong area split found from it; fixed anyway at the source (columns_for takes the dialect's tabs) so the splitter columns agree. Found a different real column defect, not fixed (see Notes).
- 2026-12-22 15:42 grammar-engineer: --project path: main.rs READING refuses --dialect/--tab-length/--tab-stops with --project before main.rs:856, so the Stops(8) message is unreachable; guarded with o.project.is_none() + comment. Project: config Source.tab_length -> Option<u32> (skip when None) so "not set" is told apart; Project::configured: with dialect mf (syntax MF) a not-set tab-length becomes SOURCETABSTOP n of cobol.dir/directives (1 with NOSOURCETABSTOP), a set one that differs (also via override) or any tab-stops -> settings.refused. Backend session::options refuses MF settings whose tab length/stops differ (GUI direct settings, LSP), so ParseResult.tab_length (editor columns) is right. Shared Dialect::own_tab_length in dialects.rs. GUI TS: "tab-length" optional, form shows 8 when unset.
- 2026-12-22 15:46 grammar-engineer: tests + docs written, not built (box down). progress 80 = code+tests+docs done, EC2 run and commit left.
- 2026-12-22 16:04 grammar-engineer: review doubt fixed (still uncommitted): one shared syntax decision. New pub fns in cobaltite-project lib.rs: rules_of (moved from backend), outside_directives (moved from backend directives), syntax_of (syntax or rules' syntax + with_rules + with_outside). Project micro_focus_tabs and backend session::syntax_of/micro_focus_tabs_problem both use it; the dialect==mf guard is gone, the syntax decides (rules naming IBM with mf keep the tab length; rules naming MF with ibm refuse another, stops 8). Tests extended: project test (rules ["IBM"], rule file extends MF with syntax IBM, syntax = "IBM", dialect ibm + rules ["MF"]); backend test (mf + rules IBM kept; ibm + rules MF refused). compatibility.md bullet en/zh/ja says "syntax of Micro Focus". Caching cobol.dir not done: LSP/GUI need to see edits of cobol.dir, so a cache needs invalidation (Workspace refresh); with_outside already dedups. Same EC2 list.
- 2026-12-22 17:00 grammar-engineer: EC2 green: check --workspace --tests 0 warnings; parser tokens 1/1; project+backend+grammars all ok (project lib 31, backend 20+15+...); cli bin/graph/input/mf_tabs 8/33(2 ign)/45/3; lsp ok; manual_pages 2/2; golden full cobol85 510/510, cobol85_pp 459/459, koopa 1+1, 0 differ; semantics+interp 43 binaries, 1031 passed, exit 0; GUI tsc --noEmit OK. Committed 5e1814974 (branch t0208-mf-sourcetabstop). target/tmp and target/release deleted. progress 100.
## Result
Committed 5e1814974 (branch t0208-mf-sourcetabstop), EC2 green (Log 17:00). Changed files (worktree koopa-rs-t0208-mf-sourcetabstop):
- crates/cobaltite-parser/src/tokens.rs: columns_for uses the dialect's tabs (MF SOURCETABSTOP n / 1) instead of the project tab length; unit test columns_of_micro_focus_follow_sourcetabstop_hrcdrhcdirce.
- crates/cobaltite-grammars/src/dialects.rs: Dialect::own_tab_length() -> Option<(u32, String)>.
- crates/cobaltite-project/src/{config.rs,lib.rs,tests.rs}: Source.tab_length Option<u32>; micro_focus_tabs() derive/refuse; test micro_focus_tabs_are_those_of_sourcetabstop_hrcdrhcdirce.
- crates/cobaltite-backend/src/session.rs: micro_focus_tabs_problem() in options(); test crates/cobaltite-backend/tests/backend.rs micro_focus_tabs_of_the_settings_hrcdrhcdirce.
- apps/cobaltite-cli/src/main.rs: tab check only without --project (comment why).
- apps/cobaltite-gui/src/api.ts, projectsettings.ts: "tab-length" optional (?? 8).
- docs/{,zh/,ja/}compatibility.md (SOURCETABSTOP section, one bullet), docs/{,zh/,ja/}gui-features.md (tab row note). Version tables unchanged: no compiler support changed, only how settings are taken (as T0197).
EC2 (worktree t0208-mf-sourcetabstop), all --locked --no-fail-fast, grep "test result|FAILED|panicked|error:|overflow|signal":
  ec2.sh t0208-mf-sourcetabstop 'cargo test --locked --no-fail-fast -p cobaltite-parser --lib tokens'
  ec2.sh t0208-mf-sourcetabstop 'cargo test --locked --no-fail-fast -p cobaltite-project -p cobaltite-backend -p cobaltite-grammars'
  ec2.sh t0208-mf-sourcetabstop 'cargo test --locked --no-fail-fast -p cobaltite-cli --bin cobaltite --test mf_tabs --test graph --test input'
  ec2.sh t0208-mf-sourcetabstop 'cargo test --locked --no-fail-fast -p cobaltite-lsp'
  ec2.sh t0208-mf-sourcetabstop 'COBALTITE_GOLDEN=full cargo test --locked --release --no-fail-fast -p cobaltite-cli --test golden' (tokens.rs is the token pipeline)
  ec2.sh t0208-mf-sourcetabstop 'cargo test --locked --no-fail-fast -p cobaltite-semantics -p cobaltite-interp'
  ec2.sh t0208-mf-sourcetabstop 'cargo test --locked -p cobaltite-rules --test manual_pages'
  ec2.sh t0208-mf-sourcetabstop '. ~/standard-85/w/gui/env.sh; cd apps/cobaltite-gui && npm ci && ./node_modules/.bin/tsc --noEmit'
  ec2.sh t0208-mf-sourcetabstop 'cargo check --locked --workspace --tests 2>&1 | grep -E "^(warning|error)" -A5 | head -60'
Then commit all files above, trailer Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>.
## Notes for others

- PM: --project + --dialect MF message falls back to Stops(8) (main.rs:856, review doubt 1) -> handle with project tab settings.

- 2026-12-22 15:40 pm: dispatched (code only, box down; tests in the next approved round).
- PM (grammar-engineer 15:46): claims widened (main.rs:856 per your note, dialects.rs new method, GUI api.ts/projectsettings.ts, backend tests, docs gui-features); no running task claims them. Blocked only on EC2 approval.
- PM: candidate follow-up, a real column defect not in this brief: tokens::with_tab_stops (crates/cobaltite-core/src/data.rs:822) gives every non-tab character width 1 when it pads tabs, so with MF (columns are bytes, HRCDRHCDIRCH) a tab after a multibyte character on the same line stops at the wrong column (UTF-8 "あ\t" after column 7: X at byte column 19 instead of 17), and ProgramArea then cuts areas (72/73) at shifted places. Fix: pass a width function (source_columns with byte_encoding when the dialect counts bytes) from SourceCharacters; needs core + golden full.
- PM: open small point: the GUI project form shows 8 for an unset tab-length even where SOURCETABSTOP"4" applies (display only; the parse and ParseResult use 4).

- 2026-12-22 15:47 pm: wider claims accepted. blocked: waiting for EC2 round (runs in Result, golden full included). Byte-column tab defect split off to T0215.

- 2026-12-22 15:55 pm: pre-build review dispatched.
- 2026-12-22 15:58 reviewer: pre-build review of uncommitted diff: OK to build. No compile errors seen (Dialect is Copy, Directives: Default, update re-exported, no stolen #[test]); tests fail without the fix; docs en/zh/ja ok. Doubts only: project derive uses Dialect::from_name(syntax or "MF") without with_rules while backend uses syntax_of (rules' syntax); every settings_for/options now re-reads cobol.dir; GUI form shows 8 when unset (known).

- 2026-12-22 16:02 pm: syntax doubt fixed (shared syntax_of in cobaltite-project). blocked: EC2 (list in Result, golden full). Quick re-look of the backend change at test time. Multibyte tab defect is T0215 (running). cobol.dir caching not needed now.

- 2026-12-22 16:50 pm: box up (approved); EC2 tests + commit, target 17:40.

- 2026-12-22 17:01 pm: 5e1814974 verified, tests green incl. golden full and GUI tsc. Quick review of the syntax_of fix dispatched (17:25).

- 2026-12-22 17:02 reviewer: syntax_of fix in 5e1814974 OK. Backend syntax_of same result (refused check, rules_of+with_syntax, with_rules, with_outside, then Pro*COBOL/OpenESQL, which do not touch tabs); characters() gives tabs only for name MF, so IBM/GC/other syntax keeps its tabs; new cases (mf+IBM rules/syntax keep 8/4; ibm+MF rules refuse 4, every 8 as no directives gathered off mf) are right; no unused imports, deps present, docs en/zh/ja, HRCDRHCDIRCE named.

- 2026-12-22 17:02 pm: syntax_of quick review OK -> ready-to-merge. Per-file rules/cobol.dir loading cost -> T0219.

- 2026-12-22 17:50 pm: merged in batch 200 (main 6b0d4db83, pushed).
