---
id: T0277
title: "T0273 S3: native and Java tests, docs"
owner: java-engineer
priority: high (Japanese)
size: S
estimate_h: 1.5
actual_min: 19
progress: 100
state: merged
worktree: ../koopa-rs-t0277-literal-bytes-backends
branch: t0277-literal-bytes-backends
depends: [T0276]
claims: [native/java tests, docs input.md compatibility.md]
evidence: [tasks/T0273-source-literals-keep-bytes.md Result (design, step table)]
commits: [7d44a71a5]
started: 2026-12-23 06:55
finished: 2026-12-23 07:14
updated: 2026-12-23 07:14
---

## Brief

Step of T0273; the design and this step's scope, claims and tests are in tasks/T0273-source-literals-keep-bytes.md, Result, step S3. Keep scratch files in your own scratchpad subfolder.

## Time
- 2026-12-23 06:55 → 07:14 java-engineer (19 min)

## Log

- 2026-12-23 pm: created from the T0273 design.
- 2026-12-23 06:55 java-engineer: started; read T0273 design S3 and T0276 Result.
- 2026-12-23 07:00 java-engineer: compile case two-codes-mf (+ .bytes expected bytes, {programs} in .args, raw stdout compare in compile.rs); Java harness with_source_files (sources parsed from files, source_bytes into Options) + tests/two_code_literals.rs (2 tests). Running on EC2.
- 2026-12-23 07:14 java-engineer: fixes: --preprocess + rules unix for the compile case; Java harness preprocessing on, X'40' vs @. EC2: compile 12/12, java 20 binaries green, check 0 warnings, manual_pages 2/2. Commit 7d44a71a5; progress 100 (all steps of the brief).

## Result

Done. Commit 7d44a71a5 on t0277-literal-bytes-backends (on t0276 cf3b7dc19).

- Native: new compile case apps/cobaltite-cli/tests/compile/two-codes-mf.cbl (+ .args, .bytes, rules/two-codes-mf.toml, two-codes/TWOCODE1.cpy, TWOCODE2.cpy): ≒ X'8790'/X'81E0', 纊 X'ED40'/X'FA5C' in VALUE, 88, MOVE, ALL, comparison, 78, DISPLAY, WRITE, literal continued from col 72, COPY, COPY REPLACING. Run and compiled agree; run's stdout and file match the expected bytes.
- Harness compile.rs: stdout now compared byte for byte (was only via from_utf8_lossy text); new `<name>.bytes` (expected bytes of `out` or a file, hex); `{programs}` in .args. All 264 compile programs still pass with the raw compare.
- Java: common/mod.rs `with_source_files(what, encoding, format, copybooks, f)` parses sources from files (preprocessing on) so the reader's source_bytes reach Options; X'40' bytes go as U+0140 because check_groups replaces `@`. New crates/cobaltite-java/tests/two_code_literals.rs (2 tests, the interp programs): Java == interpreter, and output + OUT.TXT bytes pinned. No product code change needed: native and Java already take the IR bytes.
- Tests (EC2): cli --test compile release 12/12 (no Skipped); cobaltite-java all 20 binaries green (two_code_literals 2/2); check --workspace --tests 0 warnings; manual_pages 2/2.
- Docs: input.md and compatibility.md (en/zh/ja): row ✔ for interpreter, compiled and Java; EXEC SQL text stays ◐ (S5).
- Not done: cobc oracle test from the T0273 S3 table (the brief for this task did not list it); NIST not run (batch).

## Notes for others
- 2026-12-23 06:54 pm: dispatched on top of t0276-literal-bytes-ir cf3b7dc19.
- 2026-12-23 07:16 pm: verified 7d44a71a5 (trailer, clean tree, no ledger files); ready for batch 215 after T0276 (batch 214). cobc oracle step left out: GnuCOBOL passing bytes through is no evidence for MF; byte-exact compile + Java tests cover it.
- 2026-12-23 08:22 pm: merged in batch 215 (main 2871605c0, pushed).
