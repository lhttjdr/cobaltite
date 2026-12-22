---
id: T0194
title: Pro*COBOL feedback - multibyte/tab refusals only where grounded; COPY items not host candidates
owner: procobol-engineer
priority: high (user feedback 2026-12-22)
size: M
estimate_h: 0.75
actual_min: 26
progress: 80
started: 2026-12-22 13:47
state: blocked
worktree: ../koopa-rs-t0194-procobol-feedback
branch: t0194-procobol-feedback
depends: [T0189]
claims: [crates/cobaltite-rules/src/oracle.rs (or wherever oracle.rs:257-346 is), crates/cobaltite-cobol/src/compiler_directives.rs (~603), resolve.rs host_candidates (~925), crates/cobaltite-cobol/src/sources/program_area.rs (PM 2026-12-22), crates/cobaltite-grammars/src/dialects.rs, crates/cobaltite-parser/src/parser.rs and crates/cobaltite-backend/src/parser.rs (problems_but call only)]
evidence: tasks/T0189-feedback-procobol-mbcs-tab-host-whenever.md (Result, Notes): PCB-00403 (A96525-01 p.43-19; E17766-03 p.108-15), GUID-EA15DD4C, GUID-0499C071, GUID-11119814
commits: []
updated: 2026-12-22 14:13
---
## Brief
From T0189 Result: (1) multibyte char across an area boundary inside EXEC SQL: refuse only at 6/7, 7/8 and 72/73 inside a literal or word; comment lines in a block and text inside SQL comments are not checked. (2) Tab after col 7 of a comment line accepted; tab in SQL text stays refused. (3) host_candidates: items defined only in COPY members are not host-variable candidates (Pro*COBOL does not parse COPY, GUID-0499C071; consistent with T0178's refusal of host variables declared in COPY), so a name with one source definition plus COPY definitions is not ambiguous. WHENEVER DO PERFORM of a missing section stays refused (no change). Tests name pages; preprocessing change → golden full on EC2 later. Docs en/zh/ja (input.md, compatibility.md, evidence.md from T0189 draft). Box down: write, do not build or commit; report "ready for EC2" with commands.
## Time
- 2026-12-22 13:47 → 14:05 procobol-engineer (18 min)
- 2026-12-22 14:05 → 14:13 procobol-engineer (8 min)
## Log
- 2026-12-22 13:47 procobol-engineer: started; read T0189 Result, worktree on bb3aa4898.
- 2026-12-22 13:55 procobol-engineer: (1)(2) oracle.rs: area ends in a block only 6/7, 7/8, 72/73 (`straddle`); 72/73 exempt inside `--`, `*>`, `/*` opened on the same line outside a literal; comment lines (`*`/`/` alone in column 7 counted in bytes, `comment_line`) skip the straddle check and a tab after column 7. `InputLine.tab` and `PrecompilerLine.tab`: bool -> Option<usize> (index of the first tab character, `first_tab` in compiler_directives.rs). One-line change outside claims: crates/cobaltite-grammars/src/pro_cobol.rs test literal `tab: None` (no other running task claims it); dialects.rs passes the field through unchanged.
- 2026-12-22 13:58 procobol-engineer: (3) resolve.rs `host_candidates`: for Pro*COBOL host names, items whose entry (or a parent's) is in a copybook of COPY are tried last; order declared&read, declared, read, all. A name only in COPY still resolves to it, so T0178's refusal stays. The generated-code form of the reference (qualified or not) is undocumented (T0189 open point), written as open in docs.
- 2026-12-22 14:00 procobol-engineer: tests: oracle.rs `pro_cobol_comment_lines_of_a_block_have_no_area_check`, `pro_cobol_multibyte_across_72_in_an_sql_comment_is_read`; the 11/12 cases of `input_line_problems_by_counting` flipped to accepted. input.rs: new `pro_cobol_comment_lines_of_a_block_are_read`; 3 cases added to `pro_cobol_host_variables_in_a_copybook_of_copy` (source+COPY runs; two source entries still PCB-00224; DECLARE_SECTION=YES with only the COPY entry declared refused). Docs en/zh/ja: input.md (#procobol-block-area-ends, COPY-candidates bullet), compatibility.md footnote 17, evidence.md (#procobol-areas-tabs-host-whenever from the T0189 draft).
- 2026-12-22 14:03 procobol-engineer: scan/check.txt: the corpus is ASCII and its T0-* names are only in COPY REC04 of PGM0000, so expected unchanged; verify with `--test scan`. Found: program_area.rs (COBOL-side column check, input.md:105) still refuses a character across 72/73 outside comment lines, so the SQL-comment exemption has no end-to-end effect yet (documented in input.md). Nothing built (box down, not approved). progress 75% (code, tests, docs written; EC2 check/tests/golden and commit left).
- 2026-12-22 14:05 procobol-engineer: PM decision: finish end to end here; claimed program_area.rs, dialects.rs, both parser.rs (call of problems_but).
- 2026-12-22 14:10 procobol-engineer: one rule for block lines: CompilerDirectives records the lines of blocks in FIXED it checked (`precompiler_block_lines`); `ProgramArea::problems_but(refused, block, executing)` drops its own "across" problem on those lines unless Pro*COBOL refused the line (then Pro*COBOL's message, as before). `/* */` over lines: `InputLine.in_comment` / `PrecompilerLine.in_comment`; `oracle::input_line_check` returns (problems, open); LineCheck returns (Vec<LineProblem>, bool); state reset when the block ends; only columns 8-72 open/close; after END-EXEC no comment taken; `--` inside a word (`:A--B`) is no comment. Tests: new `pro_cobol_sql_comments_over_lines_of_a_block`; refused cases `:A--C`, END-EXEC + `*>`/`--`; input.rs `pro_cobol_comment_lines_of_a_block_are_read` gains `--` and `/* */` over lines (run, default and MF) and two refusals (closed comment, literal) checking only Pro*COBOL's message. Docs en/zh/ja input.md section and line 105 note updated. progress 80% (all code/tests/docs written; EC2 and commit left).
## Result
Not built, not committed (EC2 down, not approved). Uncommitted in C:/Users/lhttjdr/Workspace/koopa-rs-t0194-procobol-feedback.

Changed: crates/cobaltite-rules/src/oracle.rs, crates/cobaltite-cobol/src/sources/{compiler_directives,program_area}.rs, crates/cobaltite-grammars/src/{dialects,pro_cobol}.rs, crates/cobaltite-parser/src/parser.rs, crates/cobaltite-backend/src/parser.rs, crates/cobaltite-semantics/src/resolve.rs, apps/cobaltite-cli/tests/input.rs, docs/{,zh/,ja/}{input,compatibility,evidence}.md.

EC2 commands, each as `ec2.sh t0194-procobol-feedback "<cmd>"`:
1. `CARGO_INCREMENTAL=0 cargo check --locked --workspace --tests 2>&1 | grep -E "^(warning|error)" -A6`
2. `CARGO_INCREMENTAL=0 cargo test --locked --no-fail-fast -p cobaltite-rules -p cobaltite-grammars -p cobaltite-cobol -p cobaltite-semantics -p cobaltite-parser -p cobaltite-backend 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"` (includes `--test manual_pages`)
3. `CARGO_INCREMENTAL=0 cargo test --locked --no-fail-fast -p cobaltite-interp --test sql 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"`
4. `CARGO_INCREMENTAL=0 cargo test --locked --no-fail-fast -p cobaltite-cli --test input --test scan 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"`
5. `CARGO_INCREMENTAL=0 COBALTITE_GOLDEN=full cargo test --locked --release --no-fail-fast -p cobaltite-cli --test golden 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"`
Then commit on t0194-procobol-feedback (trailer Co-Authored-By: Claude Opus 5.5), and clean target/tmp.

Open: how generated code names host variables (qualified or not) is undocumented; END-EXEC inside an SQL comment still ends the block in exec_after (pre-existing, not changed).
## Notes for others
