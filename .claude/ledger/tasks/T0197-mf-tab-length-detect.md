---
id: T0197
title: MF: format detection never picks tab length 4
owner: grammar-engineer
priority: high (downstream production directives, 2026-12-22)
size: S
estimate_h: 0.25
started: 2026-12-22 13:57
actual_min: 5
progress: 80
state: blocked
worktree: ../koopa-rs-t0197-mf-tab-detect
branch: t0197-mf-tab-detect
depends: [T0195]
claims: [detect.rs (~124) = apps/cobaltite-cli/src/detect.rs, docs/{,zh/,ja/}compatibility.md (SOURCETABSTOP section), docs/{,zh/,ja/}dialect-versions.md]
evidence: tasks/T0195-mf-production-directives-support.md (Result table, candidates)
commits: []
updated: 2026-12-22 14:02
---
## Brief
T0195 candidate D: SOURCETABSTOP default is 8 on the command line (HRCDRHCDIRCE); make sure format detection never picks tab length 4 for MF unless SOURCETABSTOP"4" is given (detect.rs:124). Test citing HRCDRHCDIRCE. Box down: write code/tests/docs (en/zh/ja, compatibility table), do not build or commit; report "ready for EC2" with exact commands.
## Time
- 2026-12-22 13:57 → 14:02 grammar-engineer (5 min)
## Log
- 2026-12-22 13:57 grammar-engineer: started; reading detect.rs and T0195 candidate D
- 2026-12-22 13:59 grammar-engineer: found the code: OTHER_TABS is in apps/cobaltite-cli/src/detect.rs:124 (`cobaltite detect`), not crates/cobaltite-parser/src/detect.rs. Detect parses with dialect None, so a tab-4 parser (FIXED and VARIABLE) was tried for every source with a tab and won on +1% coverage; $SET SOURCETABSTOP in the source does not reach it. HRCDRHCDIRCE (VC 11.0/8.0 ja): default SOURCETABSTOP"4" IDE, "8" command line. check/run for MF already use Characters tabs Stops(8) (dialects.rs:997), ignoring --tab-length.
- 2026-12-22 14:01 grammar-engineer: code+tests+docs written, not built (box down, not approved). detect.rs: OTHER_TABS and the extra parsers removed; new tab_length(o): --tab-length (default 8), or for --dialect MF the SOURCETABSTOP of --directives/cobol.dir via o.syntax.characters() (default 8; NOSOURCETABSTOP -> 1). Unit tests in detect.rs: tab_length_is_only_the_given_one_hrcdrhcdirce, one_parser_for_each_format_hrcdrhcdirce. Docs en/zh/ja: compatibility.md SOURCETABSTOP section (one bullet), dialect-versions.md "How detect decides" (one paragraph). Version tables unchanged (no compiler support change: SOURCETABSTOP handling itself is the same). No .kg/core change -> no golden full needed.
- 2026-12-22 14:02 grammar-engineer: progress 80 (basis: code, tests, docs done; build/test/commit remain). State blocked: needs EC2 run, then commit.
## Result
Not committed, not built (box down). Uncommitted in worktree koopa-rs-t0197-mf-tab-detect: apps/cobaltite-cli/src/detect.rs, docs/{,zh/,ja/}compatibility.md, docs/{,zh/,ja/}dialect-versions.md.
Behaviour: `cobaltite detect` reads with one tab length only: --tab-length (default 8); with --dialect MF the SOURCETABSTOP from outside the source (default "8", HRCDRHCDIRCE). Tab length 4 is never tried unless given (--tab-length 4, or --dialect MF with SOURCETABSTOP"4"). Not assumed for folders with IDE project files (.cblproj/.project): explicit only.
Ready for EC2 (worktree t0197-mf-tab-detect):
  ec2.sh t0197-mf-tab-detect 'cargo test --locked --no-fail-fast -p cobaltite-cli --bin cobaltite 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"'
  ec2.sh t0197-mf-tab-detect 'cargo test --locked -p cobaltite-rules --test manual_pages 2>&1 | grep -E "test result|FAILED|panicked|error:"'
  ec2.sh t0197-mf-tab-detect 'cargo check --locked --workspace --tests 2>&1 | grep -E "^(warning|error)" -A5 | head -60'
Then commit (detect.rs + 6 docs) with trailer Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>.
## Notes for others
- PM: claims widened to the docs this needs (compatibility.md SOURCETABSTOP section, dialect-versions.md "How detect decides", en/zh/ja); check no running task claims them. Needs an EC2 run (commands in Result), then commit.

- PM: doc claims OK; compatibility.md is also edited by T0192/T0193/T0196 in other sections, merge resolves. Blocked on EC2 approval.
