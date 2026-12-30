---
id: T1261
title: "RM/COBOL and Micro Focus DIALECT"RM": the size of a group's USAGE also goes to items with a USAGE of their own: wrong layout"
short: "RM 与 DIALECT"RM"：组的 USAGE 长度误用到有自己 USAGE 的项目"
state: running
priority: high
size: S
estimate_h: 1
depends: []
branch: t1261-rm
claims: []
batch: 304
progress: 70
updated: 2026-12-30 20:00
---

## Brief

build.rs:2338; LRM 12 p. 141, HRLHLHDRMF01U909. Slice E of studies/T1256.md.

## Time
- 2026-12-30 19:18 → 2026-12-30 20:00 feasibility-checker (0 min, counted in T1270)
- 2026-12-30 18:44 → 2026-12-30 19:09 feasibility-checker (0 min, counted in T1256; study check and designs of T1261, T1256, T1253)
- 2026-12-30 19:26 → (open) semantics engineer (code)

## Log
- 2026-12-30 18:54 feasibility-checker: study passed with corrections (studies/T1256.md section 11); points written; design begun in koopa-rs-t1256-usage
- 2026-12-30 19:09 feasibility-checker: design handed over: 11c87d919, design/usage-bytes.md, UBY-001 to 011, proof whole; docs tests green. MF with DIALECT"RM" does not run: only layout, check and graph are wrong there. Progress 30 % = study passed, design handed over
- 2026-12-30 19:27 code started in koopa-rs-t1261-rm (branch t1261-rm from fe5a7847c); no pool today
- 2026-12-30 19:49 code, tests and docs written, not committed. New key `storage.binary.group-bytes` (MF binary-items, RM and DIALECT"RM" items-without-usage), one condition in build.rs. Rows UBY-001 to 019 (017 to 019 are new ids: P12 d, no directive, files with --dialect RM; to be put into row-ids.md). Every program tried with the binary of main in the layout of then (numbers at the items), run, compiled and Java: selfcheck/T1261-logs/new-layout.log
- 2026-12-30 19:49 three cells of the design were read, not run, and are otherwise: a COMP-5 item in a statement does not run with RM (no rule run.comp-5), so UBY-003 shows the lengths of the groups and the graph those of the items; Java refuses DIALECT"MF" behind DIALECT"RM" (DEFAULTCALLS"1024" stays), so UBY-009 is Java no and UBY-018 has the program without a directive; `check --for` is no where Java is. No rule of the design changes
- 2026-12-30 19:49 beside the rows: an item COMP-1 in a group BINARY (4) had no length with DIALECT"RM" (it became "COMP-1(4)"), now 2: in the unit test

## Pool run (after midnight, UTC+9)

W=/home/demo/Workspaces/koopa-rs-t1261-rm; P=/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh

1. `$P any $W 'cargo test --locked --no-fail-fast -p cobaltite-cli --test data_cases -- --nocapture usage_bytes_cases rows_and_programs dialect_rm_and_the_number_of_a_group a_rule_file_with_group_bytes guide_on_the_number_of_a_group'` (5 tests; grep `kipped`: compiled programs must not be skipped)
2. `$P any $W 'cargo test --locked --no-fail-fast -p cobaltite-semantics --lib rm_dialect && cargo test --locked --no-fail-fast -p cobaltite-semantics --test model && cargo test --locked --no-fail-fast -p cobaltite-interp --test micro_focus_dialects dialect_rm && cargo test --locked --no-fail-fast -p cobaltite-java --test micro_focus rm && cargo test --locked --no-fail-fast -p cobaltite-cli --test graph layout_of_dialect_rm'`
3. `$P any $W 'tools/dev/precheck.sh fe5a7847c'` (whole, once, on the commit; has the changed test files, the rules tests and results of run)
- 2026-12-30 20:00 feasibility-checker: design round 2 handed over: P9 to P11; --dialect RM runs no file, guide corrected; UBY-012 to 016
