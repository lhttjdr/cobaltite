---
id: T0197
title: MF: format detection never picks tab length 4
owner: grammar-engineer
priority: high (downstream production directives, 2026-12-22)
size: S
estimate_h: 0.25
started: 2026-12-22 13:57
finished: 2026-12-22 14:47
actual_min: 18
progress: 100
state: merged
worktree: ../koopa-rs-t0197-mf-tab-detect
branch: t0197-mf-tab-detect
depends: [T0195]
claims: [detect.rs (~124) = apps/cobaltite-cli/src/detect.rs, docs/{,zh/,ja/}compatibility.md (SOURCETABSTOP section), docs/{,zh/,ja/}dialect-versions.md, apps/cobaltite-cli/src/main.rs, apps/cobaltite-cli/tests/mf_tabs.rs, README.md + docs/{zh,ja}/README.md (tab-length sentence)]
evidence: tasks/T0195-mf-production-directives-support.md (Result table, candidates)
commits: [2bf51b218, 9fbf92d16]
updated: 2026-12-22
---
## Brief
T0195 candidate D: SOURCETABSTOP default is 8 on the command line (HRCDRHCDIRCE); make sure format detection never picks tab length 4 for MF unless SOURCETABSTOP"4" is given (detect.rs:124). Test citing HRCDRHCDIRCE. Box down: write code/tests/docs (en/zh/ja, compatibility table), do not build or commit; report "ready for EC2" with exact commands.
## Time
- 2026-12-22 13:57 → 14:02 grammar-engineer (5 min)
- 2026-12-22 14:12 → 14:22 reviewer (shared with T0194 review, read-only)
- 2026-12-22 14:22 → 14:24 grammar-engineer (2 min, review fixes)
- 2026-12-22 14:25 → 14:30 grammar-engineer (4 min, main.rs refusal)
- 2026-12-22 14:43 → 14:47 grammar-engineer (4 min, EC2 round)
- 2026-12-22 14:48 → 14:51 reviewer (3 min, read-only review of 2bf51b218)
## Log
- 2026-12-22 13:57 grammar-engineer: started; reading detect.rs and T0195 candidate D
- 2026-12-22 13:59 grammar-engineer: found the code: OTHER_TABS is in apps/cobaltite-cli/src/detect.rs:124 (`cobaltite detect`), not crates/cobaltite-parser/src/detect.rs. Detect parses with dialect None, so a tab-4 parser (FIXED and VARIABLE) was tried for every source with a tab and won on +1% coverage; $SET SOURCETABSTOP in the source does not reach it. HRCDRHCDIRCE (VC 11.0/8.0 ja): default SOURCETABSTOP"4" IDE, "8" command line. check/run for MF already use Characters tabs Stops(8) (dialects.rs:997), ignoring --tab-length.
- 2026-12-22 14:01 grammar-engineer: code+tests+docs written, not built (box down, not approved). detect.rs: OTHER_TABS and the extra parsers removed; new tab_length(o): --tab-length (default 8), or for --dialect MF the SOURCETABSTOP of --directives/cobol.dir via o.syntax.characters() (default 8; NOSOURCETABSTOP -> 1). Unit tests in detect.rs: tab_length_is_only_the_given_one_hrcdrhcdirce, one_parser_for_each_format_hrcdrhcdirce. Docs en/zh/ja: compatibility.md SOURCETABSTOP section (one bullet), dialect-versions.md "How detect decides" (one paragraph). Version tables unchanged (no compiler support change: SOURCETABSTOP handling itself is the same). No .kg/core change -> no golden full needed.
- 2026-12-22 14:02 grammar-engineer: progress 80 (basis: code, tests, docs done; build/test/commit remain). State blocked: needs EC2 run, then commit.
- 2026-12-22 14:22 reviewer: pre-build review, verdict OK to build. detect.rs: one parser per format, tab length from --tab-length or MF SOURCETABSTOP (default 8); read() pattern of 4 is right; Tabs import and crate::parse_args reachable; no compile error found by reading. Doubts: detect.rs:305 --dialect MF silently ignores an explicit --tab-length 4 (same as check/run, but dialect-versions.md says 4 is used 'when given'); --tab-stops still applies under MF in detect though check/run use Stops(n); the test reads cobol.dir/COBDIR/COBOPT of the test environment (MF rows fail if EC2 sets them); dialect-versions.md names only --directives, not cobol.dir. Docs en/zh/ja, CJK spacing OK; no version table change needed.
- 2026-12-22 14:24 grammar-engineer: review fixes (still unbuilt). (1) tab_length(syntax, config) -> Result: with MF a --tab-length other than 8 or any --tab-stops is refused (exit 2, message names SOURCETABSTOP, HRCDRHCDIRCE, --directives/cobol.dir/COBOPT). check/run do not refuse: they ignore --tab-length for MF silently (Characters Stops override); flagged in Notes, main.rs not claimed. --tab-length 8 cannot be told from the default without an Options flag (main.rs), so it is accepted. (2) tests no longer use parse_args for MF: Dialect::with_outside(Directives{..}) given directly, so no cobol.dir/COBDIR/COBOPT counts; tests: tab_length_is_only_the_given_one_hrcdrhcdirce, micro_focus_refuses_the_tab_length_of_the_project_hrcdrhcdirce, one_parser_for_each_format_hrcdrhcdirce (IBM default, no gathering). (3) dialect-versions en/zh/ja: paragraph + 3 bullets naming cobol.dir, $COBDIR/etc/cobopt, COBOPT (UNIX), --directives, and the refusal; compatibility bullet mentions the refusal. progress 85.
- 2026-12-22 14:30 grammar-engineer: PM decision applied (still unbuilt): main.rs claimed. Options.tab_length_given: Option<i32>, tab_stops_given; parse_args refuses for every command with MF (after the directives are gathered) via micro_focus_tabs_problem(): a given --tab-length != SOURCETABSTOP stops (explicit 8 told apart; NOSOURCETABSTOP = 1) and any --tab-stops; one message "<given>: the tab stops of Micro Focus are those of SOURCETABSTOP (HRCDRHCDIRCE), here every n columns; give SOURCETABSTOP"n" with --directives, in cobol.dir or in COBOPT instead.", exit 2. detect.rs tab_length() infallible again. Tests: detect.rs unit (tab_length_is_only_the_given_one_hrcdrhcdirce, micro_focus_refuses_another_tab_length_hrcdrhcdirce, one_parser_for_each_format_hrcdrhcdirce); new apps/cobaltite-cli/tests/mf_tabs.rs runs check, run and detect in an empty temp dir with COBDIR/COBOPT removed (refused, taken, cobol.dir SOURCETABSTOP"4"). Docs: help text, README en/zh/ja, dialect-versions + compatibility en/zh/ja. Open (not in this task): project file tab-length/tab-stops with MF and the GUI/LSP backend settings are still ignored silently for MF; for MF with SOURCETABSTOP"n" and no --tab-length, check/run keep config.tab_length 8 for the LineSplitter column rule (tokens.rs:122) while tabs expand by n. progress 85.
- 2026-12-22 14:47 grammar-engineer: EC2: cargo check --workspace --tests clean (0 warnings); cargo test -p cobaltite-cli --bin cobaltite 8/8, --test mf_tabs 3/3, --test graph 33/33 (2 ignored), --test calls 1/1; cobaltite-rules manual_pages 2/2. Committed 2bf51b218 on t0197-mf-tab-detect. target/tmp and target/release deleted. progress 100, state review.
- 2026-12-22 14:50 reviewer: review of 2bf51b218 (main.rs, mf_tabs.rs, docs): verdict OK to merge, no confirmed bug. main.rs:856 runs after Directives::gather/with_outside, so SOURCETABSTOP of cobol.dir/COBOPT/--directives counts; explicit 8 told apart via tab_length_given (main.rs:651); non-MF untouched; no repo caller passes --tab-length/--tab-stops with MF (graph.rs uses the project file, not the CLI). Message cites HRCDRHCDIRCE and leads stderr. mf_tabs.rs removes COBDIR/COBOPT and uses an empty temp dir. Doubts: (1) --project with --dialect MF: directives not gathered, check uses default Stops(8) and says "here every 8 columns" though the project decides; low impact. (2) compatibility.md new bullet 2: zh/ja add "MF: SOURCETABSTOP, else --tab-length, default 8" which en lacks; en's link to dialect-versions#how-detect-decides missing in zh/ja. (3) NO-SOURCETABSTOP case only in detect.rs unit tests; fine.
- 2026-12-22 14:52 grammar-engineer: review docs fix: zh/ja detect bullet of compatibility.md aligned with en (link to dialect-versions, no extra clause); commit 9fbf92d16 (docs only, no build).
## Result
Committed 2bf51b218 (branch t0197-mf-tab-detect), tested green on EC2 (see Log 14:47): apps/cobaltite-cli/src/{detect,main}.rs, apps/cobaltite-cli/tests/mf_tabs.rs (new), README.md, docs/{zh,ja}/README.md, docs/{,zh/,ja/}compatibility.md, docs/{,zh/,ja/}dialect-versions.md.
Behaviour: detect reads with one tab length (--tab-length, default 8; MF: SOURCETABSTOP from cobol.dir/cobopt/COBOPT/--directives, default 8); tab length 4 never tried unless given. With MF every command (check, run, detect, ...) refuses a given --tab-length that differs from SOURCETABSTOP (explicit 8 included) and any --tab-stops, exit 2, same message.
Ready for EC2 (worktree t0197-mf-tab-detect):
  ec2.sh t0197-mf-tab-detect 'cargo test --locked --no-fail-fast -p cobaltite-cli --bin cobaltite --test mf_tabs --test graph --test calls 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"'
  ec2.sh t0197-mf-tab-detect 'cargo test --locked -p cobaltite-rules --test manual_pages 2>&1 | grep -E "test result|FAILED|panicked|error:"'
  ec2.sh t0197-mf-tab-detect 'cargo check --locked --workspace --tests 2>&1 | grep -E "^(warning|error)" -A5 | head -60'
Then commit all the files above with trailer Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>.
## Notes for others
- PM: claims widened to the docs this needs (compatibility.md SOURCETABSTOP section, dialect-versions.md "How detect decides", en/zh/ja); check no running task claims them. Needs an EC2 run (commands in Result), then commit.

- PM: doc claims OK; compatibility.md is also edited by T0192/T0193/T0196 in other sections, merge resolves. Blocked on EC2 approval.
- PM: check and run with --dialect MF ignore --tab-length/--tab-stops silently (MF Characters Tabs::Stops override, dialects.rs:997; option set at main.rs:636). detect now refuses them; a matching refusal for all commands needs main.rs (an Options flag for an explicit --tab-length) -> candidate follow-up task, not done here.
- PM: the silent ignore in check/run is fixed in this task (PM decision 14:25). Still open, outside the claims: cobaltite.toml tab-length/tab-stops with MF and the GUI/LSP backend tab settings stay ignored for MF (cobaltite-project, cobaltite-backend); MF with SOURCETABSTOP"n" keeps config.tab_length 8 for the LineSplitter column rule (cobaltite-parser tokens.rs:122). Candidate follow-up.

- 2026-12-22 15:32 pm: merged in batch 199 (main 16a7154cb, pushed).
