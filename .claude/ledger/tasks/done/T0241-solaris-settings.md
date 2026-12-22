---
id: T0241
title: "Solaris/SPARC settings for MF 3.2J programs: big-endian native binary (COMP-5, POINTER), platform unix; documented and tested"
owner: runtime-engineer
priority: high (MF 3.2J downstream, user 2026-12-23)
size: S
estimate_h: 0.4
actual_min: 19
progress: 100
state: merged
worktree: ../koopa-rs-t0241-solaris-settings
branch: t0241-solaris-settings
depends: []
claims: [docs for project settings (byte order/platform), cobaltite-interp tests for byte order, apps/cobaltite-cli/tests/inline/rules (mf-solaris)]
evidence: [tasks/T0238-mf-3-2j-research.md Result (gap 4); docs/dialect-versions.md#cobol-32-and-32j and docs/evidence.md#mf-cobol-32j on branch t0238-mf-3-2j-research]
commits: [907e7ee1c, 35196ea36]
updated: 2026-12-23
---

## Brief

COMP-5 and POINTER are native (HP reprint user-guide-23.htm), so programs from Solaris/SPARC store them big-endian. Check that Cobaltite's existing settings (byte order, platform) cover this, add tests that pin COMP-5/POINTER layout and file data under big-endian, and document a recipe for 3.2J on Solaris (en/zh/ja). Code only if a setting is missing.

## Time

- 2026-12-23 02:13 → 02:18 (5 min) runtime-engineer
- 2026-12-23 02:18 → 02:20 (2 min) runtime-engineer (PM decisions)
- 2026-12-23 02:20 → 02:22 (2 min) runtime-engineer (pre-review fixes)
- 2026-12-23 02:29 → 02:36 (7 min) runtime-engineer (EC2 tests, fix, commit)
- 2026-12-23 02:41 → 02:44 (3 min) runtime-engineer (batch 208 red fix)

## Log

- 2026-12-23 pm: created from T0238 gaps; dispatched (box down: write uncommitted, pre-review, test in the next round).
- 2026-12-23 02:13 runtime-engineer: start; worktree clean at ccd4a6c37.
- 2026-12-23 02:15 checked settings: `platform = "unix"` (rules/src/file.rs:297) and `[run] byte-order = "big-endian"` (run.rs:724, is_little_endian) already exist; COMP-5 (ir lower.rs Repr::Native/Wrapped), POINTER (run.rs has_little_pointers = is_little_endian), RETURN-CODE, LINAGE-COUNTER and indexes follow it; COMP/BINARY/COMP-X always big-endian; MF storage.address = 4 (32-bit, as user-guide-23). File headers (runtime files.rs, headed.rs) are big-endian by the file format, independent of the rule. No code needed.
- 2026-12-23 02:16 host-dependent gaps found (not settings): LINE SEQUENTIAL line ends follow the host (CR LF on Windows, as micro_focus.rs lines_of_micro_focus pins), COBOPT read only if cfg!(unix) (rules/src/directives.rs:34). Documented, not coded (outside claims).
- 2026-12-23 02:17 new crates/cobaltite-interp/tests/micro_focus_solaris.rs (5 tests: rule file loads to Unix/big-endian/address 4/not assumed; COMP-5 of 2/4/8 bytes, signed, MOVE into the bytes and ADD; COMP/BINARY/COMP-X; POINTER 4 bytes and which byte SET UP BY 1 changes; COMP-5/COMP/COMP-X in a written and re-read record), each also run under default MF (little-endian) for contrast. Recipe in docs/{,zh/,ja/}semantic-rules.md "Micro Focus COBOL 3.2J on Solaris". Uncommitted, not built (box down). progress 80% (basis: code and docs written; EC2 test and commit remain).
- 2026-12-23 02:19 PM decisions applied: new apps/cobaltite-cli/tests/inline/rules/mf-solaris.toml, listed in big-endian.rules and comp-x.rules (native compile vs run under MF big-endian, test compile.rs numbers_in_the_code_are_what_run_has); docs en/zh/ja: run on Linux "until T0242", Tests line names the inline check.
- 2026-12-23 02:25 reviewer: pre-review: changes needed (1). zh/ja semantic-rules.md:438 link `dialect-versions.md#cobol-32-and-32j` does not match the translated headings on t0238 (`COBOL 3.2 和 3.2J` gives `#cobol-32-和-32j`, `COBOL 3.2 と 3.2J` gives `#cobol-32-と-32j`); en anchor valid only once T0238 merges. Rest passes: quotes match user-guide-23.htm Data Types; expected bytes correct by hand; keys exist (file.rs:297, run.rs:724); APIs used compile by reading; inline toml matches mf-by-bytes format; HRLHLHCLANU943/944 already cited by other tests. Doubt: pointer test fails if the address of A ends in xFF (carry into byte 3).

- 2026-12-23 02:22 pre-review fixes: zh/ja links now #cobol-32-和-32j and #cobol-32-と-32j (T0238 headings); pointer test reads P through a 9(9) COMP-X redefinition (always big-endian) and checks X = M + 1 after SET UP BY 1, so it no longer depends on the address (carries included); default MF gives LITTLE.

- 2026-12-23 02:36 EC2: micro_focus_solaris 5/5, manual_pages 2/2 green; compile numbers_in_the_code_are_what_run_has FAILED: comp-x with mf-solaris not compiled, "DISPLAY of N3 ... not known what is shown of COMP-X". Defect: under big-endian COMP-5 is Repr::Wrapped{is_little:false}, the same as COMP-X, and ir statements.rs can_show refused it as COMP-X. Fix: is_comp_5(place) by the item's usage (NativeBinary); new test solaris_display_comp5_not_taken_for_comp_x_hrlhlhclanu943; docs bullet en/zh/ja.
- 2026-12-23 02:36 after fix: interp micro_focus_solaris 6/6, micro_focus, micro_focus_probes, objects all ok; compile inline test 1/1 (no Skipped); cobaltite-ir ok; cargo check --workspace --tests 0 warnings. target/tmp deleted. Commit 907e7ee1c.

- 2026-12-23 02:43 integrator: batch 208 (merge-208 = main ff715a555 + f3d668eea + ea06577e5 + 907e7ee1c) red, main untouched; evidence.md en/zh/ja conflict resolved (both sections kept). From this task: cobaltite-rules tests/files.rs example_in_the_documentation (line 275) fails: docs/semantic-rules.md now has a fourth `format = ` toml block (mf-solaris.toml); the expected list has three. Fix: add mf-solaris.toml to the list (and load it).

- 2026-12-23 02:44 batch 208 red: rules tests/files.rs example_in_the_documentation expected 3 toml blocks in docs/semantic-rules.md, the recipe made 4. Added mf-solaris.toml to the list and an assertion that it loads as Unix/big-endian; -p cobaltite-rules --test files 15/15, no warnings. Commit 35196ea36. target/tmp deleted.

- 2026-12-23 02:49 integrator: batch 208 rerun (with e571f9b81, 35196ea36) green: check 0 warnings, 213 binaries 2697 passed 0 failed, golden full 3/3, NIST Java 380/383/382 0 different, compiled 392/403/403; overview unchanged; main fast-forwarded to d007f8ec3 and pushed.

## Result

- No setting was missing: the recipe rule file (`extends = ["MF"]`, `platform = "unix"`, `[run] byte-order = "big-endian"`) gives big-endian COMP-5 and POINTER (4 bytes) in storage and file records; COMP/BINARY/COMP-X are big-endian anyway. One defect found by the native check and fixed (907e7ee1c): DISPLAY of big-endian COMP-5 was refused as COMP-X (cobaltite-ir statements.rs, outside the original claims; small).
- Committed 907e7ee1c in t0241-solaris-settings: crates/cobaltite-interp/tests/micro_focus_solaris.rs (new, 5 tests citing user-guide-23, HRLHLHCLANU943/944, HRLHLHPDFC03, changes.1); docs/{,zh/,ja/}semantic-rules.md new section. compatibility.md unchanged (no change of support).
- The doc links dialect-versions.md#cobol-32-and-32j, which exists only on t0238-mf-3-2j-research (848d97602): merge T0238 in the same batch or before.
- Line ends and COBOPT follow the host, not `platform`: a defect, moved to T0242 (PM); docs say "run on Linux until T0242".
- Done on PM decision: apps/cobaltite-cli/tests/inline/rules/mf-solaris.toml, listed in big-endian.rules and comp-x.rules.
- EC2 commands (run 2026-12-23, all green after the fix):
  - `ec2.sh t0241-solaris-settings 'cargo test --locked --no-fail-fast -p cobaltite-interp --test micro_focus_solaris 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"'`
  - `ec2.sh t0241-solaris-settings 'cargo test --locked -p cobaltite-rules --test manual_pages 2>&1 | grep -E "test result|FAILED|panicked|error:"'`
  - `ec2.sh t0241-solaris-settings 'cargo check --locked --workspace --tests 2>&1 | grep -E "^(warning|error)" | sort | uniq -c'`
  - `ec2.sh t0241-solaris-settings 'cargo test --locked --no-fail-fast -p cobaltite-cli --test compile numbers_in_the_code_are_what_run_has -- --nocapture 2>&1 | grep -E "test result|FAILED|panicked|Skipped|error:|overflow|signal"'` (needs the native options on the box; `Skipped:` means not checked)
  - then commit the 7 files (test file, mf-solaris.toml, big-endian.rules, comp-x.rules, 3 docs): "MF 3.2J on Solaris: big-endian COMP-5/POINTER recipe and tests (T0241)" + trailer.

## Notes for others
- 2026-12-23 pm: decisions: add mf-solaris inline rule here; line endings/COBOPT by platform split to T0242. Merges with/after T0238 (doc link).
- 2026-12-23 pm: 907e7ee1c verified; post-review change in cobaltite-ir/src/statements.rs (COMP-5 vs COMP-X by declared usage under big-endian, 5 lines) read by the PM: correct, covered by the compile test. ready-to-merge, batch 208.
