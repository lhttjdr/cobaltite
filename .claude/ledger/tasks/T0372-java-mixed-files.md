---
id: T0372
title: "Java: translate files with different dialects, rules or encodings together (per-class runtime settings)"
owner: java-engineer
priority: medium
size: M
estimate_h: 4.0
actual_min: 29
progress: 85
started: 2026-12-25 05:05
updated: 2026-12-25 06:32
state: running
finished: 2026-12-25 06:32
commits: [52958dab6]
worktree: ../koopa-rs-t0372-java-mixed-files
branch: t0372-java-mixed-files
depends: T0029
claims: apps/cobaltite-cli/src/java.rs, crates/cobaltite-java runtime settings (readsLowBits, stopsWith163, ...)
---

## Brief

Split from T0029 (see tasks/T0029-java-statements.md Result and Log 07:16 for what was found). Runtime settings such as readsLowBits/stopsWith163 become per class, so files with different dialects, rules or encodings translate together; cross-check equal to the interpreter.

## Time
- 2026-12-25 05:05 → 05:21 java-engineer (16 min)
- 2026-12-25 06:19 → 06:32 java-engineer (13 min)
- 2026-12-25 06:36 → (open) java-engineer

## Log

- 2026-12-24 pm: split from T0029.
- 2026-12-25 05:10 java-engineer: found: the interpreter takes run.invalid-zoned and run.zoned-moves from the FIRST program of the run for all programs (cobaltite-interp lib.rs:252-253, run-unit thread-locals of cobaltite-runtime), everything else per program from ir::Program.rules. So "per class" readsLowBits would differ from the interpreter; kept them run-wide (main of the starting class sets them, as before) and made the translation-time uses follow the run rule of each program instead of its own. Also: java.rs analysed all files with the first file's rules and translate lowered all models in the thread encoding of the LAST file read (Reader sets it per file, persistently).
- 2026-12-25 05:16 java-engineer: coded (uncommitted, worktree): cobaltite-java Options.encodings (SourceEncoding per model; translate lowers each with the thread encoding set to its own, restored after); new src/run_unit.rs: RunRules (invalid_zoned, zoned_moves) per program = rules of the starts reaching it (World::starts + reached, program 0 for a unit test), refused when two such starts differ; World.run; areas.rs set_invalid_zoned, main_method and zoned_move_guard use it; in_force before each translation phase. CLI java.rs: each file analysed with its own rules, refusal "have different settings in the project" removed, per-file notices. Tests: new tests/mixed_sources.rs (6: dialects MF+IBM, encodings Shift_JIS+UTF-8, run.invalid-zoned GC/MF starts, run.zoned-moves guard follows run rule, refusal + same-rules case, unknown encoding), common/mod.rs interpreted_lowered + java_displayed; terminal.rs settings_of_the_project now expects success and the Shift_JIS bytes in Sub.java. Docs en/zh/ja: compatibility Java section, translation/java.md Programs and calls; todo.md item removed. Outside the literal claims but implied by the task: terminal.rs, tests, docs (no running task claims them).
- 2026-12-25 05:19 java-engineer: waiting for box (stopped). Progress 75% (code+docs done; build, tests, commit left). EC2 commands (worktree t0372-java-mixed-files): cargo check --locked --workspace --tests (0 new warnings); cargo test --locked -p cobaltite-java --no-fail-fast (all binaries: common/mod.rs and translate changed); cargo test --locked -p cobaltite-cli --test terminal settings_of_the_project; cargo test --locked -p cobaltite-rules --test manual_pages. NIST Java left to the batch. Then commit with trailer.

- 2026-12-25 06:27 java-engineer: EC2: cargo check --workspace --tests: no warnings/errors. mixed_sources 5/6: each_source_by_its_dialect got "0001\nFAILED" in both Java and interpreter (equal): the interpreter refuses an IBM program called from MF ("the size of the system area of SUB is not known, as that of addresses is not"). Test changed to IBM main calling MF sub (0002/0001). Running all cobaltite-java + terminal settings_of_the_project + manual_pages.

- 2026-12-25 06:32 java-engineer: EC2: cobaltite-java all 24 test results ok (22 integration binaries incl. mixed_sources 6/6, lib, doc), terminal settings_of_the_project 1/1, manual_pages 3/3; check --workspace --tests clean. Commit 52958dab6. target/tmp deleted, ec2.md line removed. Progress 100% (brief done, tests green).

- 2026-12-25 06:50 reviewer: verdict MUST-FIX (52958dab6). (1) run_unit.rs:292-296: a program no start reaches keeps its own run.invalid-zoned/run.zoned-moves; two such programs that call each other can get different ones, which no run can have. Scenario: `cobaltite java b.cbl a.cbl`, A (GC, PROCEDURE DIVISION USING, so no main) calls B (MF): A gets the zoned_move_guard (by-characters), B not; any run reaching A reaches B under one rule. Refuse (or unify) when programs connected by calls but reached by no start differ, with a test at the place. OK: refusal tested at its place with full message (a_program_of_runs_with_different_rules_is_refused, via translate); dynamic CALL by literal (find is_dynamic) and by item/pointer (by_item = all seen) are in `reached`, covered conservatively; encodings per file in lowering (lowered_in), ir source_encoding per program carries them to every emitter; IBM->MF swap justified (ir calls.rs:126 system_area refusal of an MF caller for an IBM callee, both sides FAILED alike), purpose kept; cross-checks compare interpreter and Java bytes; docs en/zh/ja consistent, anchors exist, todo item removed. Doubts: classes reached only by INVOKE are not in `reached` (keep own rules; differs only with GC or overridden rules, likely unreachable today); CLI test lost the two-non-UTF-8 (GBK+Shift_JIS) case, mixed_sources has only Shift_JIS+UTF-8; each_source_by_its_dialect and the refusal test name no page ID.

## Result

- Session 1 (2026-12-25 05:05-05:21, no box): code, tests and docs written, UNCOMMITTED in the worktree (14 files changed + new crates/cobaltite-java/src/run_unit.rs and tests/mixed_sources.rs). Not built or tested yet: waiting for the box (commands in Log 05:19). Design note for review: run.invalid-zoned / run.zoned-moves stay run-wide (not per class) because the interpreter takes them from the first program; a called program reachable from starts with different values is refused.

- Session 2 (06:19-, box): 52958dab6 on t0372-java-mixed-files. Tests: cargo check --locked --workspace --tests clean; cargo test -p cobaltite-java 24/24 results ok (mixed_sources 6/6); terminal settings_of_the_project 1/1; manual_pages 3/3. NIST Java left to the batch. each_source_by_its_dialect uses IBM main -> MF sub: MF -> IBM sub is refused by the interpreter itself (system area size of an IBM program unknown), and Java fails the same.

## Notes for others
- 2026-12-25 05:03 pm: dispatched (user: medium too, code first). Box is down; each start needs user approval via the PM. When only tests are left write "waiting for box" in the Log and report.
- 2026-12-25 05:19 pm: waiting for box. Design change accepted pending review (run-wide readsLowBits/stopsWith163 like the interpreter; called program refused when its starting programs differ).
- 2026-12-25 06:32 pm: 52958dab6 checked; review dispatched.
- 2026-12-25 06:36 pm: review must-fix (unreached programs keep own run rules) + INVOKE classes, GBK/SJIS CLI case, page IDs sent back.
