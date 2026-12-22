---
id: T0255
title: "MF: skip a cobol.dir directive the compiler rejects, at levels up to ED 2.x / SE 4.0"
owner: runtime-engineer
priority: high
size: S
estimate_h: 0.8
actual_min: 17
progress: 100
state: merged
worktree: ../koopa-rs-t0255-mf-cobol-dir-skip
branch: t0255-mf-cobol-dir-skip
depends: [T0246, T0247]
claims: [crates/cobaltite-rules/src/options.rs, crates/cobaltite-rules/src/directives.rs, docs/semantic-rules.md]
evidence: [HHBUCHCOMP09 of ED 2.3 and SE 4.0 SP2 cycobc (continue without the rejected directive); HHBUCHCOMP09 of VC 3.0-11.0 and ED 3.0-11.0 (compilation ends) — fetched into reference/ by T0247]
commits: [b3d40a710, 126df43c1]
updated: 2026-12-23 05:25
finished: 2026-12-23 05:25
started: 2026-12-23 05:20
---

## Brief

From T0247 (tasks/T0247-…, Result): at MF levels up to ED 2.x / SE 4.0 SP2, a directive in cobol.dir that the compiler rejects is skipped and compilation continues; later versions end the compilation. Cobaltite refuses at every level. Make options.rs tell a compiler rejection (a directive or value the compiler itself does not take, per the manuals) apart from Cobaltite's own refusals (taken by the compiler but not executed by Cobaltite: those stay refusals), and skip the former from cobol.dir at those levels with a diagnostic. Also apply T0254's conclusion on apostrophe-quoted parameters in options.rs settings. Tests name the pages; docs en/zh/ja.

## Time
- 2026-12-23 05:07 → 05:23 runtime-engineer (16 min)
- 2026-12-23 05:24 → 05:25 runtime-engineer (1 min)

## Log

- 2026-12-23 pm: created from T0247 Notes.
- 2026-12-23 05:10 runtime-engineer: started. Plan: rejection = a directive which the books of the chosen level do not have (missing_at_level), skipped from cobol.dir (not from files it names) at levels 12 and 16-18 with a remark PRT002 (semantics + cobaltite-lint + docs/lint.md, unclaimed); values stay refused (their checks follow VC 11.0 pages, not per level); levels 13-15 and <12 stay refused (no page). Apostrophes: inner NAME'x' refused in all places per T0254 Result (it lists -C too; PM brief differs: only the outer quoting of a cob option takes apostrophes). input.md/compatibility.md claimed by T0252/T0259 -> Notes. Size: S is low; remaining ~2.5 h. progress 10 (plan).
- 2026-12-23 05:19 runtime-engineer: code done (options.rs apply_cobol_dir/passes_over_rejected_in_cobol_dir/APOSTROPHES; directives.rs cobol_dir mask, = mapping of cob; semantics remark PRT002; cobaltite-lint rule; tests in mf_directives.rs, directives.rs, semantics tests/options.rs; Directives literals in 4 test/cli files get cobol_dir: None); docs evidence.md (#mf-directive-quotes), semantic-rules.md, lint.md en/zh/ja. progress 70 (code+docs, tests pending).
- 2026-12-23 05:23 runtime-engineer: EC2: cargo check --locked --workspace --tests: 0 warnings; test -p cobaltite-rules -p cobaltite-project -p cobaltite-semantics -p cobaltite-lint: all 35 binaries ok (manual_pages 2/2, mf_directives 4/4, rules lib 65/65, semantics options 10/10, lint 8/8 …), interp --test cobsql 21/21 --test cics_options 17/17. Commit b3d40a710. target/tmp removed. progress 90 (all but input.md/compatibility.md, claimed by T0252/T0259; see Notes).
- 2026-12-23 05:25 runtime-engineer: PM answers (apply input/compatibility lines myself; apostrophe reading, out-of-claim edits, PRT002 accepted). docs/{,zh/,ja/}input.md and compatibility.md updated, commit 126df43c1; EC2 manual_pages 2/2 ok. progress 100.

## Result

Commits b3d40a710, 126df43c1 in t0255-mf-cobol-dir-skip; tests green (log above).

- options.rs: `Settings::apply_cobol_dir`, `passes_over_rejected_in_cobol_dir` (MF:2.1…2.3, levels 16-18, and MF:SX4.0SP2 only); a rejection = `missing_at_level` (directive not in the books of the level). Passed-over directives give remark PRT002 `lint.portability.cobol-dir-rejected` (semantics build.rs, cobaltite-lint rule, docs/lint.md en/zh/ja). Values, unknown names, directives from files that cobol.dir names, Cobaltite's own refusals: still refused. Other level-12 products, levels ≤11, 13-15, ≥19: refused.
- Apostrophes: `Setting::apostrophe`; MF directive with a parameter in apostrophes (also CONSTANT value) refused everywhere (APOSTROPHES const cites HRCDRHCDIR0X, HHBUCHCOMP08, cycomp 6.5.1). Note: PM brief said apostrophes are accepted in -C/COBOPT; T0254's Result lists -C as refused too. Implemented: outer quoting of the -C text in ' or " taken (as before), apostrophes inside the directive text refused.
- directives.rs: `Directives::cobol_dir` mask; `-C name=value` of cob → `name(value)` (cycomp 6.5.1). New field forced `cobol_dir: None` in 4 struct literals (cli detect.rs, semantics/interp tests).
- Tests: mf_directives.rs `rejected_directive_of_cobol_dir_hhbuchcomp09` (rewritten), `parameters_in_apostrophes_hrcdrhcdir0x`; directives.rs `equals_in_options_of_cob_cycomp`, `directives_of_cobol_dir_itself_hhbuchcomp09`; semantics tests/options.rs `rejected_directive_of_cobol_dir_hhbuchcomp09`.
- Docs: evidence.md #mf-directive-quotes (new) and #mf-directive-files (updated), semantic-rules.md, lint.md — en/zh/ja.
- Docs input.md and compatibility.md (en/zh/ja): commit 126df43c1. Open: none.


## Notes for others
- 2026-12-23 runtime-engineer → PM: docs/input.md (#mf files bullet "A directive of `cobol.dir` which the compiler rejects is refused at every level…", ~line 2679) and docs/compatibility.md ("Files of directives and the options of cob", ~line 3376-3380), en/zh/ja, are claimed by T0252/T0259, so not edited. They need: (1) the cobol.dir bullet → "A directive of `cobol.dir` which the books of the chosen level do not have is passed over with the remark PRT002 at Enterprise Developer 2.1 to 2.3 (MF:2.1 … MF:2.3, levels 16-18) and Server Express 4.0 SP2 (MF:SX4.0SP2), whose compilers go on without it (HHBUCHCOMP09; cycobc 10.2.6.2.1); at other levels it is refused, and so are wrong values and directives of files that cobol.dir names. Details: evidence.md#mf-directive-files." (2) the single-quote bullet + "; so is any parameter in apostrophes, as OOCTRL'-W', in $SET, files of directives and -C of cob; -C name=value of cob (cobopt, COBOPT) is taken as name(value) (cycomp 6.5.1). Details: evidence.md#mf-directive-quotes." (3) compatibility version table: no cell change needed unless the PM keeps a cobol.dir row. Text in evidence.md of branch t0255-mf-cobol-dir-skip.
- 2026-12-23 pm: from T0254 (tasks/done/T0254-…, Result): apostrophes accepted as quotes only in options that pass through cob (-C, COBOPT, cobopt; BKCYCYCOBCUSCO), refused in $SET, DIRECTIVES files and cobol.dir (cyadir/HRCDRHCDIR0X, HHBUCHCOMP08, cycomp 6.5.1); "=" only on the cob command line; APOST/QUOTE do not change directive parsing. Write docs/evidence.md#mf-directive-quotes (en/zh/ja) from T0254 Result; tests per its list.
- 2026-12-23 05:24 pm: verified b3d40a710. Answers: apply input.md/compatibility.md lines in a second commit; apostrophe reading confirmed per T0254; out-of-claim edits and PRT002 accepted.
- 2026-12-23 05:26 pm: verified 126df43c1; ready-to-merge (batch 211).
- 2026-12-23 05:39 pm: merged in batch 211 (main e9025b7b1), pushed.
