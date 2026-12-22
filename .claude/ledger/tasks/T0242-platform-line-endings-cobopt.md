---
id: T0242
title: "LINE SEQUENTIAL line endings and COBOPT follow the configured platform, not the host machine"
owner: runtime-engineer
priority: high
size: S
estimate_h: 0.5
actual_min: 11
progress: 90
state: blocked
worktree: ../koopa-rs-t0242-platform-line-endings
branch: t0242-platform-line-endings
depends: [T0241]
claims: [runtime LINE SEQUENTIAL writer/reader line endings, COBOPT reading, docs semantic-rules.md (3.2J section)]
evidence: [tasks/T0241-solaris-settings.md Result/Needs]
commits: []
updated: 2026-12-23 03:01
---

## Brief

From T0241: two behaviours depend on the machine Cobaltite runs on instead of the rules' `platform`: LINE SEQUENTIAL lines end in CR LF on Windows, and COBOPT is read only on UNIX. Make both follow the configured platform (unix → LF, COBOPT read; windows → CR LF per the MF pages), with the page IDs, tests for both platforms on any host, docs en/zh/ja (drop the "run on Linux" note from the 3.2J section). Check interp, LLVM native and Java.

## Time
- 2026-12-23 02:50 → 03:01 runtime-engineer (11 min)

## Log

- 2026-12-23 pm: created from T0241 Needs.
- 2026-12-23 02:50 runtime-engineer: started. Host-dependent spots: runtime files.rs LINE_END and cfg!(windows) in line_of_micro_focus; Java CobolFile LINE_END = System.lineSeparator(); rules directives.rs cfg!(unix) for COBOPT and $COBDIR/etc/cobopt. Design: FileRules gets the platform (from the IR File); platform unset: refuse only what differs (as Mapping, devices and DBCS do): writing a MF line, reading CR LF, COBOPT or etc/cobopt present. progress 15 (analysis, of 6 steps: analysis, runtime, IR/native, Java, COBOPT, docs/tests).
- 2026-12-23 03:01 runtime-engineer: design changed for line ends with platform unset: refusing every MF line written then would refuse the AI-loop sample (tools/ai-loop/sample, dialect mf, ORD001 writes LINE SEQUENTIAL) and many interp/Java/compile tests, so unset keeps the host (as before) and is left as a decision for the PM; COBOPT unset + present = error (cheap, as the platform doc says). All 6 steps written, uncommitted, not compiled (box down). progress 90 (6/6 steps written; EC2 run and commit missing).

## Result

Written, uncommitted, in C:/Users/lhttjdr/Workspace/koopa-rs-t0242-platform-line-endings (24 changed + 8 new files). Not compiled or tested: the box is down.

- Runtime (crates/cobaltite-runtime/src/files.rs, line-end part only): `FileRules.windows: Option<bool>` (serde default); `line_end`/`ends_with_return` replace `LINE_END`/`cfg!(windows)`: Windows x"0D0A", UNIX x"0A" (BKFHFHORGSS005); reading CR LF on UNIX → LONE_CONTROL. Unset → host (open decision). Unit tests: `lines_of_micro_focus` now runs both platforms; new `line_ends_by_the_platform`.
- IR: `File.windows` (from rules.platform) → `shape` → `file_rules(rules, windows)`; native gets it through the serialized Shape (no LLVM code change). Java: `.ofMicroFocus(Boolean.TRUE|FALSE|null)`, CobolFile `lineEnd` per file.
- COBOPT (crates/cobaltite-rules/src/directives.rs): `Directives::gather(current, cobdir, platform, lines)`; unix reads `$COBDIR/etc/cobopt` + `COBOPT`, windows neither, unset + either present → error naming GUID-BC811861 and HOW_TO_SET. Callers: cobaltite-project `outside_directives` (rules_of(...).platform; cache key now includes rules_key), CLI main.rs (o.rules.platform); test callers pass None; speed.rs `source_format_from_outside_the_source` now sets Unix and runs its cobopt checks on any host. Unit test `cobopt_and_cobopt_of_the_system` no longer `#[cfg(unix)]`.
- New tests: interp + Java `line_ends_by_the_platform_bkfhfhorgss005` (micro_focus.rs each); compile tests `line-ends-{windows,unix}-mf.{cbl,args,shows}` + `rules/line-ends-*-mf.toml`.
- Docs en/zh/ja: semantic-rules.md (platform paragraph as a list, incl. line ends + COBOPT; 3.2J section: "run on Linux until T0242" dropped, unix bullet + tests bullet), compatibility.md (cobopt step 2; LS paragraph), input.md (cobopt step 2). No version-table change (behaviour fix, no support change).

EC2 commands (in order; worktree name t0242-platform-line-endings):
1. `ec2.sh t0242-platform-line-endings 'cargo check --locked --workspace --tests 2>&1 | grep -E "^(warning|error)" | sort | uniq -c'`
2. `ec2.sh t0242-platform-line-endings 'cargo test --locked --no-fail-fast -p cobaltite-runtime -p cobaltite-rules -p cobaltite-ir -p cobaltite-project 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"'`
3. `ec2.sh t0242-platform-line-endings 'cargo test --locked --no-fail-fast -p cobaltite-interp -p cobaltite-java -p cobaltite-semantics 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"'`
4. `ec2.sh t0242-platform-line-endings 'cargo test --locked --no-fail-fast -p cobaltite-parser --test speed --test dialects --test reserved 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"'`
5. `ec2.sh t0242-platform-line-endings 'cargo test --locked --no-fail-fast -p cobaltite-cli --test compile compiled_programs_do_what_run_does -- --nocapture 2>&1 | grep -E "test result|FAILED|panicked|Skipped|error:|overflow|signal|line-ends"'` (Skipped: = native not checked)
6. `ec2.sh t0242-platform-line-endings 'cargo test --locked -p cobaltite-rules --test manual_pages --test files 2>&1 | grep -E "test result|FAILED|panicked|error:"'`
7. Commit all 32 files: "LINE SEQUENTIAL line ends and COBOPT follow the platform of the rules, not the host (T0242)" + trailer.

## Notes for others
- 2026-12-23 pm: dispatched (box down; write uncommitted). T0242 and T0243 may both touch crates/cobaltite-runtime/src/files.rs: T0242 only line endings / COBOPT, T0243 only MappingVersion.
- 2026-12-23 03:01 runtime-engineer: decision for PM/user: MF LINE SEQUENTIAL with `platform` unset. Now: host decides (status quo, documented as the one exception). Alternative: refuse every line written (consistent with "without platform, what depends on it is refused") but breaks tools/ai-loop/sample and many MF tests unless they set platform. If kept open, add a docs/todo.md item (not in my claims). Also touched outside the literal claims, as the gather signature required: crates/cobaltite-project/src/lib.rs, apps/cobaltite-cli/src/main.rs, crates/cobaltite-ir (File.windows), parser/semantics/interp test callers, docs compatibility.md/input.md (cobopt + LS lines; T0243 may touch the file-handling section of compatibility.md: small, separate paragraphs).
- 2026-12-23 03:04 pm: decision (user leaning, PM recommendation): unset platform + MF LINE SEQUENTIAL write/read -> refuse with a message naming `platform`; give the AI-loop sample and MF tests a platform. No auto-detection: the host is not the target. Apply together with the pre-review fixes.
