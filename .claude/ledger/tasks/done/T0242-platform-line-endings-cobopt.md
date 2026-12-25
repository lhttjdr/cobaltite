---
id: T0242
title: "LINE SEQUENTIAL line endings and COBOPT follow the configured platform, not the host machine"
owner: runtime-engineer
priority: high
size: S
estimate_h: 0.5
actual_min: 38
progress: 100
state: merged
worktree: ../koopa-rs-t0242-platform-line-endings
branch: t0242-platform-line-endings
depends: [T0241]
claims: [runtime LINE SEQUENTIAL writer/reader line endings, COBOPT reading, docs semantic-rules.md (3.2J section)]
evidence: [tasks/T0241-solaris-settings.md Result/Needs]
commits: [5b0c3c16a]
updated: 2026-12-23 03:51
---

## Brief

From T0241: two behaviours depend on the machine Cobaltite runs on instead of the rules' `platform`: LINE SEQUENTIAL lines end in CR LF on Windows, and COBOPT is read only on UNIX. Make both follow the configured platform (unix → LF, COBOPT read; windows → CR LF per the MF pages), with the page IDs, tests for both platforms on any host, docs en/zh/ja (drop the "run on Linux" note from the 3.2J section). Check interp, LLVM native and Java.

## Time
- 2026-12-23 02:50 → 03:01 runtime-engineer (11 min)
- 2026-12-23 03:06 → 03:17 runtime-engineer (11 min)
- 2026-12-23 03:17 → 03:20 runtime-engineer (3 min)
- 2026-12-23 03:30 → 03:51 runtime-engineer (8 min; 13 min waiting for box setup not counted)
- 2026-12-23 03:02 → 03:07 reviewer (5 min)

## Log

- 2026-12-23 pm: created from T0241 Needs.
- 2026-12-23 02:50 runtime-engineer: started. Host-dependent spots: runtime files.rs LINE_END and cfg!(windows) in line_of_micro_focus; Java CobolFile LINE_END = System.lineSeparator(); rules directives.rs cfg!(unix) for COBOPT and $COBDIR/etc/cobopt. Design: FileRules gets the platform (from the IR File); platform unset: refuse only what differs (as Mapping, devices and DBCS do): writing a MF line, reading CR LF, COBOPT or etc/cobopt present. progress 15 (analysis, of 6 steps: analysis, runtime, IR/native, Java, COBOPT, docs/tests).
- 2026-12-23 03:01 runtime-engineer: design changed for line ends with platform unset: refusing every MF line written then would refuse the AI-loop sample (tools/ai-loop/sample, dialect mf, ORD001 writes LINE SEQUENTIAL) and many interp/Java/compile tests, so unset keeps the host (as before) and is left as a decision for the PM; COBOPT unset + present = error (cheap, as the platform doc says). All 6 steps written, uncommitted, not compiled (box down). progress 90 (6/6 steps written; EC2 run and commit missing).
- 2026-12-23 03:07 reviewer: pre-review (read only, not built): changes needed — zh/ja semantic-rules.md lost the Solaris tests bullet (stray &), project directives cache key misses rule-file content (platform), unset-platform reading still host-dependent; callers complete, no stolen #[test]. See Result/Review.
- 2026-12-23 03:17 runtime-engineer: review round applied (zh/ja bullet, cache key + platform_cache test, COBOPT message names file/variable, Java UNIX CR LF cross-check) and the decision (unset platform → MF LS read/write refused, no host fallback): platform given to the AI-loop sample (windows, platform.toml), interp/Java tests and 4 compile tests; new refusal tests interp/Java/compile/runtime; docs list the 2 visible changes. Still uncommitted and unbuilt (box down). progress 90 (all written; EC2 run + commit missing).
- 2026-12-23 03:20 runtime-engineer: PM change on line ends of checked-out data: git stores tools/ai-loop/sample/data/orders.dat and the 3 compile inputs read by :CI: under the new unix rules (charset-ebcdic-mf.in, command-line-read-mf.in, devices-mf.in) as LF; only a Windows autocrlf checkout gave CR LF. .gitattributes: `text eol=lf` for them; working copies renormalised (git ls-files --eol: i/lf w/lf); sample platform.toml and gen.py PLATFORM_TOML now unix; gen.py write() asserts no CR (bytes written as they are). No other LS data file was given a platform by its checkout bytes (interp/Java tests build their data inline; line-ends-*-mf compile tests write their own file). progress 90.
- 2026-12-23 03:45 runtime-engineer: box i-09240bbef0001a41b (first box stopped during setup). EC2 1: cargo check --locked --workspace --tests → no warnings, no errors. Running 2,3,4,6.
- 2026-12-23 03:48 runtime-engineer: EC2 2 (runtime, rules, ir, project): 19 binaries 284 passed 0 failed; 3 (interp, java, semantics): 66 binaries 1529 passed 0 failed; 4 (parser speed/dialects/reserved): 3 binaries 141 passed; 6 (rules manual_pages, files): 2 binaries 17 passed. Running 5 (compile) and 7 (AI-loop sample).
- 2026-12-23 03:51 runtime-engineer: EC2 5 (cobaltite-cli --test compile, native): 1 binary 12 passed 0 failed, no Skipped; 7: gen.py --check ok (38 files), sample run under unix: return_code 0, "ORDERS 006 REJECTED 001", 57 SQL. target/tmp deleted. Committed 5b0c3c16a on t0242-platform-line-endings (all green; tree clean). progress 100 (all steps written, tested, committed).

## Result

Committed 5b0c3c16a on branch t0242-platform-line-endings (worktree C:/Users/lhttjdr/Workspace/koopa-rs-t0242-platform-line-endings; 51 files). EC2 2026-12-23 on i-09240bbef0001a41b: check --workspace --tests 0 warnings; tests 2: 284/284 (19 binaries), 3: 1529/1529 (66), 4: 141/141 (3), 5: 12/12 compile incl. native, 6: 17/17 (2), 7: sample gen --check ok, run rc 0. Not run: golden, NIST (no grammar or core change; batch only).

- Runtime (crates/cobaltite-runtime/src/files.rs, line-end part only): `FileRules.windows: Option<bool>` (serde default); `line_end(windows)`: Windows x"0D0A", UNIX x"0A" (BKFHFHORGSS005); reading CR LF on UNIX → LONE_CONTROL. Platform unset (decision 2026-12-23): MF lines are neither read nor written → `NO_PLATFORM` ("!P"), text "as Micro Focus ends lines … (BKFHFHORGSS005), and the rules do not tell the platform: " + Platform::HOW_TO_SET. No host fallback. Unit tests: `lines_of_micro_focus` (both platforms), `line_ends_by_the_platform`, `lines_without_platform_are_refused`.
- IR: `File.windows` (from rules.platform) → `shape` → `file_rules(rules, windows)`; native gets it through the serialized Shape. Java: `.ofMicroFocus(Boolean.TRUE|FALSE|null)`, CobolFile `lineEnd` per file; null → `noPlatform("reading"|"writing")` with the same text.
- COBOPT (crates/cobaltite-rules/src/directives.rs): `Directives::gather(current, cobdir, platform, lines)`; unix reads `$COBDIR/etc/cobopt` + `COBOPT`, windows neither; unset + either present (COBOPT even empty) → error naming the file and/or "the environment variable COBOPT", GUID-BC811861 and HOW_TO_SET. Callers: cobaltite-project `outside_directives` (cache key now `{platform:?} directives_key`), CLI main.rs, test callers. speed.rs sets Unix.
- Platform given to what reads/writes MF lines: interp micro_focus.rs (new helper `lowered_unix`: lines_of_micro_focus, record_cleared_after_write, rm calls, sequential_advancing; devices None case now pins the refusal), ebcdic.rs helper (Unix); Java micro_focus.rs (`on_unix`: mf-lines, mf-fdclear, mf-rm, mf-devices), objects.rs filename uses `check_fixture` (rules file); compile tests: new rules/{charset-ebcdic,command-line-read,devices,oo-filename}-mf.toml (unix); AI-loop sample: `platform.toml` (unix; data/*.dat pinned to LF by .gitattributes, gen.py asserts no CR; the 3 compile `.in` files read by :CI: pinned to LF too) named by `rules` in its cobaltite.toml, and gen.py writes both.
- New tests: interp + Java `line_ends_by_the_platform_bkfhfhorgss005` (Java now also cross-checks the UNIX CR LF refusal) and `lines_without_platform_refused_bkfhfhorgss005`; compile `line-ends-{windows,unix,unset}-mf`; crates/cobaltite-project/tests/platform_cache.rs (rule file rewritten windows → unix → none → windows; its own binary because it sets COBDIR for the process, which a unit test in cache.rs would race with the other cache tests).
- Docs en/zh/ja: semantic-rules.md (platform paragraph: refusal, no host; "Two changes are visible" list: LS refused, COBOPT/cobopt error; 3.2J section; zh/ja stray "&" fixed, Solaris tests bullet restored), compatibility.md (cobopt step 2; LS paragraph), input.md (cobopt step 2). No version-table change. No todo item (decided).

EC2 commands (in order; worktree name t0242-platform-line-endings):
1. `ec2.sh t0242-platform-line-endings 'cargo check --locked --workspace --tests 2>&1 | grep -E "^(warning|error)" | sort | uniq -c'`
2. `ec2.sh t0242-platform-line-endings 'cargo test --locked --no-fail-fast -p cobaltite-runtime -p cobaltite-rules -p cobaltite-ir -p cobaltite-project 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"'`
3. `ec2.sh t0242-platform-line-endings 'cargo test --locked --no-fail-fast -p cobaltite-interp -p cobaltite-java -p cobaltite-semantics 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"'` (all MF tests that touch LS; any further MF LS test without a platform shows up here as "not supported: … BKFHFHORGSS005")
4. `ec2.sh t0242-platform-line-endings 'cargo test --locked --no-fail-fast -p cobaltite-parser --test speed --test dialects --test reserved 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"'`
5. `ec2.sh t0242-platform-line-endings 'cargo test --locked --no-fail-fast -p cobaltite-cli --test compile compiled_programs_do_what_run_does -- --nocapture 2>&1 | grep -E "test result|FAILED|panicked|Skipped|error:|overflow|signal|line-ends|-mf:"'` (Skipped: = native not checked)
6. `ec2.sh t0242-platform-line-endings 'cargo test --locked -p cobaltite-rules --test manual_pages --test files 2>&1 | grep -E "test result|FAILED|panicked|error:"'`
7. AI-loop sample: `ec2.sh t0242-platform-line-endings 'cd tools/ai-loop && python3 gen.py --check && cd sample && mkdir -p out && cargo run --locked -q -p cobaltite-cli -- run --json --project . --input input/ORD001.toml $(find src -name "*.cbl" | sort) | tail -c 600'` (expects the batch to run, report written; no "BKFHFHORGSS005" refusal)
8. Commit all changed and new files (incl. .gitattributes, renormalised orders.dat and 3 compile .in files): "LINE SEQUENTIAL line ends and COBOPT follow the platform of the rules; refused without it (T0242)" + trailer.

### Review (2026-12-23 03:06, reviewer, pre-review of the uncommitted diff, not built)

Verdict: changes needed.

Confirmed:
1. docs/zh/semantic-rules.md:448 and docs/ja/semantic-rules.md:448: the bullet "Tests: micro_focus_solaris.rs … mf-solaris in tests/inline" was replaced by a line holding only "&" (a sed `&` slip). en keeps it (docs/semantic-rules.md:672). Restore the bullet in zh/ja and delete the "&".
2. crates/cobaltite-project/src/lib.rs:448-449: `platform` comes from `rules_of` outside the `KEPT.get` closure, and the key adds `rules_key`, which holds the rule file paths, not their content. Editing the rule file in place (adding `platform = "unix"`) changes `rules_of` (its own cache sees the file) but `outside_directives` keeps returning the value found with the old platform (e.g. the "rules do not tell the platform" error, or COBOPT ignored) until cobol.dir/cobopt change. LSP, indexer, export/find hit it. Fix: key on the platform itself, `format!("{platform:?} {}", directives_key(..))` (exact; rules_key not needed), and add a cache.rs test: rule file rewritten with another platform → other directives.
3. Open point, line ends with platform unset (runtime files.rs:943-945, CobolFile.java:206): the host fallback is inconsistent with "refuse what is unknown" and with the precedent in the same file (Mapping: "Without the platform, only where both give the same", files.rs:1569). Reading can be fixed now without breaking anything: a line ending in x"0A" alone is the same on both platforms, only CR LF differs. Unset → accept LF, refuse CR before LF (what UNIX does today, so EC2/Linux results do not change; only Windows hosts with CR LF input and no platform get refused). Writing always differs: refusing breaks tools/ai-loop/sample (ORD001) and every MF LS test without platform unless those set platform (sample rules, test helpers). That part is a PM/user decision; the docs sentence "whether to refuse … is still open" (semantic-rules.md en/zh/ja) then needs a docs/todo.md item (open items live in todo.md).

Doubts / minor:
4. directives.rs:69: unset platform + COBDIR whose etc/cobopt exists is now an error for every MF parse (CLI main.rs:824, project, LSP). On a Linux host with Micro Focus installed etc/cobopt exists by default, so all MF work without `platform` fails where it used to read cobopt. Consistent with the refusal principle, but a visible behaviour change worth one line to the user. COBOPT set but empty also counts as present.
5. crates/cobaltite-java/tests/micro_focus.rs:234: the UNIX iteration does not read CR LF, so Java's refusal on UNIX is not cross-checked; only the interpreter test pins it. Optional.
6. directives.rs:375: COBOPT is now read on every host; tests passing platform None error if the test machine has COBOPT set (EC2 has none today).

Checked, fine: all callers of `Directives::gather` (CLI, project, 7 test sites), `file_rules` (only ir/rules.rs) and `ofMicroFocus` (only java/files.rs) updated; the single IR `File` literal (ir/files.rs:491) sets `windows`, nested.rs copies by `..`; native gets it through the serde `Shape` (`#[serde(default)]`); cobaltite-rules is a dev-dep of interp, `Platform` re-exported by semantics and grammars; no stolen `#[test]` (helper `lines_of_micro_focus_on` deliberately unattributed, called by the attributed test); page IDs in test names/comments (BKFHFHORGSS005, GUID-BC811861); compile tests use the existing rules/<name>.toml and `!` lines; no vendor-compiler comparison; no Cargo.toml change.

## Notes for others
- 2026-12-23 pm: dispatched (box down; write uncommitted). T0242 and T0243 may both touch crates/cobaltite-runtime/src/files.rs: T0242 only line endings / COBOPT, T0243 only MappingVersion.
- 2026-12-23 03:01 runtime-engineer: decision for PM/user: MF LINE SEQUENTIAL with `platform` unset. Now: host decides (status quo, documented as the one exception). Alternative: refuse every line written (consistent with "without platform, what depends on it is refused") but breaks tools/ai-loop/sample and many MF tests unless they set platform. If kept open, add a docs/todo.md item (not in my claims). Also touched outside the literal claims, as the gather signature required: crates/cobaltite-project/src/lib.rs, apps/cobaltite-cli/src/main.rs, crates/cobaltite-ir (File.windows), parser/semantics/interp test callers, docs compatibility.md/input.md (cobopt + LS lines; T0243 may touch the file-handling section of compatibility.md: small, separate paragraphs).
- 2026-12-23 03:04 pm: decision (user leaning, PM recommendation): unset platform + MF LINE SEQUENTIAL write/read -> refuse with a message naming `platform`; give the AI-loop sample and MF tests a platform. No auto-detection: the host is not the target. Apply together with the pre-review fixes.
- 2026-12-23 03:51 pm: verified 5b0c3c16a (trailer, clean tree, no ledger files); ready-to-merge.
- 2026-12-23 04:07 pm: merged in batch 209 (main c10451df3, 2711 passed, golden full, NIST same, oracle 30/30).
