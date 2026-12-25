---
id: T0217
title: MF directives B3: RWHARDPAGE, DIRECTIVES-IN-COMMENTS, SPZERO, DBSPACE"MIXED", late no-op Initial directives
owner: runtime-engineer
priority: 1
size: M
estimate_h: 1.3
actual_min: 38
progress: 100
state: merged
worktree: ../koopa-rs-t0217-mf-directives-b3
branch: t0217-mf-directives-b3-late-initial
depends: [T0205, T0216]
claims: [crates/cobaltite-rules/src/options.rs, crates/cobaltite-rules/tests/mf_directives.rs, crates/cobaltite-ir/src/reports.rs, crates/cobaltite-interp/tests/reports.rs, crates/cobaltite-interp/tests/options.rs, docs/compatibility.md, docs/evidence.md (en/zh/ja)]
evidence: [tasks/T0198-audit-mf-directives-1.md and tasks/T0199-audit-mf-directives-2.md (rows and pages), tasks/T0205-mf-directives-runtime-refusals.md Result]
commits: [6449447c0]
updated: 2026-12-22
---

## Brief
Split from T0205 (its Result lists what is left). Implement each directive per its audit row and page in T0198/T0199: accept and execute what the page defines, refuse at run time or compile time what it leaves undefined, with reason + page. Tests name pages; docs en/zh/ja, compatibility counts and tables. Serial with T0206 and the other options.rs tasks.

## Time
- 2026-12-22 20:58 → 21:18 runtime-engineer (20 min)
- 2026-12-22 21:27 → 21:37 runtime-engineer (10 min, pre-review fixes)
- 2026-12-22 21:40 → 21:48 runtime-engineer (8 min, EC2 run and commit)

## Log
- 2026-12-22 21:00 scope: 4 named directives + 135 Initial names (scan of 337 HRCDRHCDIR pages: 125 "最初の行", 10 "初期"); more than ~6, so group 1 = RWHARDPAGE + generic late-Initial refusal; DIRECTIVES-IN-COMMENTS, SPZERO, DBSPACE"MIXED" left.
- 2026-12-22 21:08 options.rs: Flag RwHardPage (5T); table INITIAL (135) and a refusal of any late Initial directive, default and NO forms too (0X); old late-refusal test messages updated; 4 test lists moved from InProgram to BeforeAll; new test micro_focus_late_initial_directives_t0217. mf_directives.rs counts 66/33/178.
- 2026-12-22 21:10 ir reports.rs: RWHARDPAGE writes PrintPage (form feed) in place of the fill; next page after a full page = run-time Fail (5T); TERMPAGE+RWHARDPAGE with PAGE = compile refusal (6Y, 5T). interp tests/reports.rs hard_pages_of_micro_focus; tests/options.rs NOTRUNC message.
- 2026-12-22 21:17 docs compatibility + evidence en/zh/ja. Nothing committed, nothing built (box down). progress 70: code+docs done, EC2 run and commit left.
- 2026-12-22 21:29 reviewer: CHANGES (minor, logic ok). 135-name INITIAL list matches the $SET row of the 337 VC 11.0 ja pages (125 最初の行 + 10 初期), no 任意/どこでも可 member; 0X makes a late Initial $SET not allowed (not "ignored"), so refusing is right; RWHARDPAGE FF output exact. Fix: options.rs:1402 quotes "$SET: 最初の行" also for the 10 初期 pages (1F 1G 1M 1U 2F 2P 3M 5H 5I 7Z); zh compatibility.md:2610,2612 spaces next to “”. Doubts: 5T full-page refusal and TERMPAGE+RWHARDPAGE compile refusal (ir reports.rs:1278) are cautious readings; plain $SET RWHARDPAGE is refused for any PAGE report with TERMINATE.

- 2026-12-22 21:37 pre-review fixes: (1) message quotes each page's own word: INITIAL_EARLY = 10 "初期" pages (1F 1G 1M 1U 2F 2P 3M 5H 5I 7Z), test adds BELL (1G) and NOREENTRANT (5I). (2) zh spacing next to “ ” fixed (compatibility + evidence). (3) 5T reread: first sentence unconditional, second gives the purpose (next page); 6Y is about the last page of the file. Both refusals dropped: RWHARDPAGE always writes PrintPage at a page turn (full page too), TERMPAGE still fills the last page. Test hard_pages_of_micro_focus now expects the full-page output and the TERMPAGE fill; quotes and reasoning in evidence.md (en/zh/ja). Still uncommitted, not built.
- 2026-12-22 21:47 EC2: check --workspace --tests clean (no warnings); rules lib 56 + mf_directives 2 + manual_pages 2, semantics options 9, interp reports 11 / options 32 / micro_focus 150 (4 ignored) / probes 2 / mf_run_time_directives 5, java micro_focus 53, cli compile 10: all ok. Golden full: cobol85 510/510, pp 459/459, koopa 1+1, 0 differ; no golden source has $SET (parse only), the $SET compile fixtures pass. Committed 6449447c0; target/tmp and target/release deleted. progress 100.
- 2026-12-22 21:55 reviewer (delta 6449447c0): PASS. 5T/6Y reading sound, evidence.md quotes match the pages as cited; new_page (ir reports.rs:1302) serves every page turn incl. mid-group overflow (via r.turn) and RH NEXT PAGE; TERMINATE fill kept (1274); PAGE without TERMINATE = no fill, as before; LLVM/Java consume the same IR PrintPage. INITIAL_EARLY (options.rs:2426) 10 pages, word per page (1402), test 5141. zh/ja spacing ok. Nits: commit title says RWHARDPAGE refused; no Java/LLVM test of RWHARDPAGE output.
## Result
Commit 6449447c0 (green on EC2, see log 21:47). Done: RWHARDPAGE accepted and executed (form feed instead of the fill, HRCDRHCDIR5T), also after a full page; with TERMPAGE the last page is still filled (HRCDRHCDIR6Y), no refusals left; every Initial directive (135, table INITIAL in options.rs) refused when set after the first line of COBOL code, also defaults and NO forms (HRCDRHCDIR0X). Left: DIRECTIVES-IN-COMMENTS (2S, source reading in cobaltite-cobol preprocessing, needs golden full, outside claims), SPZERO (64, page lists no operations; per-program $SET 任意 vs the run-unit invalid-zoned rule), DBSPACE"MIXED" (2J, new SPACE comparisons in interp/LLVM/Java, EBCDIC refused).

EC2 commands (ec2.sh t0217-mf-directives-b3 ...), all --locked --no-fail-fast:
- cargo check --locked --workspace --tests
- cargo test -p cobaltite-rules --lib --test mf_directives --test manual_pages
- cargo test -p cobaltite-semantics --test options
- cargo test -p cobaltite-ir --lib
- cargo test -p cobaltite-interp --test reports --test options --test micro_focus --test micro_focus_probes --test mf_run_time_directives
- cargo test -p cobaltite-java --test micro_focus
- cargo test -p cobaltite-cli --test compile
- COBALTITE_GOLDEN=full cargo test --release -p cobaltite-cli --test golden (late Initial $SETs that passed before are now refused)
Then commit (trailer Claude Opus 5.5).

## Notes for others
- 2026-12-22 20:58 pm: dispatched to the T0216 author (warm on options.rs). Code with the box down, pre-review, then the next box round. T0206 waits for this one (options.rs).

- 2026-12-22 21:18 runtime-engineer: behaviour change: a late $SET of an Initial directive (e.g. NOTRUNC, TERMPAGE, ALTER between programs) is now refused even when it changes nothing; watch MF sources in golden/NIST. options.rs edits are done in the worktree; T0206 can follow once T0217 is committed.- 2026-12-22 21:19 pm: first group written (RWHARDPAGE, 135 late Initial directives); pre-review dispatched. DIRECTIVES-IN-COMMENTS, SPZERO, DBSPACE"MIXED" to follow-up tasks.
- 2026-12-22 21:30 pm: pre-review CHANGES (初期 wording, zh quotes, recheck two RWHARDPAGE refusals against 5T/6Y); sent back.
- 2026-12-22 21:37 pm: pre-review fixes done (初期 wording, both RWHARDPAGE refusals dropped with evidence); blocked on the box round. Follow-ups T0226-T0228 created.
- 2026-12-22 21:48 pm: 6449447c0 verified; delta review (RWHARDPAGE rework) in parallel with the batch 202 merge.
- 2026-12-22 21:49 pm: delta review PASS; ready-to-merge. Gap noted: no Java/LLVM test of RWHARDPAGE output (same IR PrintPage); add with T0228.
- 2026-12-22 21:55 pm: merged in batch 202, main 9b151333f pushed.
