---
id: T0363
title: "UB module: OO runtime (UOO)"
owner: runtime-engineer
priority: medium
size: M
estimate_h: 4.0
actual_min: 51
started: 2026-12-24 07:00
updated: 2026-12-24 09:55
progress: 100
state: merged
worktree: ../koopa-rs-t0363-ub-objects
branch: t0363-ub-objects
depends: T0359
commits: 3c559507b c212a5658
claims: see item 5 of the split list in tasks/T0356-unspecified-behaviour-policy.md (Result)
---

## Brief

Item 5 of the split list in tasks/T0356-unspecified-behaviour-policy.md (Result); design in docs/unspecified-behaviour.md, rows in docs/unspecified-inventory.tsv (after T0356 merges).

User decisions 2026-12-24: one central module (registry, resolver, one diagnostic path); global default `refuse` plus per-rule overrides by code/name/prefix; `measured` only from GnuCOBOL (GC), Oracle Free, IBM MQ developer queue manager, else still refused; the 14 rules accepted today as open/assumed join the registry and are refused by default too (tests and examples that need them get an explicit override).

Every entry: test naming the manual pages searched; Rust/Java/native equal; docs en/zh/ja; compatibility.md where support changes.

## Time
- 2026-12-24 07:00 → 07:27 (27 min) runtime-engineer
- 2026-12-24 09:27 → 09:38 (11 min) runtime-engineer
- 2026-12-24 09:42 → 09:55 (13 min) runtime-engineer

## Log

- 2026-12-24 pm: created from T0356 split list.
- 2026-12-24 07:06 runtime-engineer: started in koopa-rs-t0363-ub-objects (525ce317d). Read unspecified.rs, registry tests, design doc, 130 UOO rows. Findings: (1) the OO runtime has no policy at run time: ir::Program carries RunRules (Copy, no policy), native ProgramMeta the same; the policy must cross lowering (ir lib.rs field filled in lower.rs:617, which T0360 claims), and native Meta (llvm emit.rs:572, native meta.rs); (2) Java has its own class library in Cobol.java (crates/cobaltite-java/** claimed by T0029) and Unspecified.java is not wired into translated programs yet; (3) the 130 rows collapse to about 90 points (interp/native duplicates, same question at several methods).
- 2026-12-24 07:27 runtime-engineer: code, tests and docs written, NOT compiled (no box). Registry crates/cobaltite-rules/unspecified/objects.toml: 85 points (UOO001-012, 026, 028-031, 033, 036-060, 064-073, 075, 077-080, 083, 084, 086-088, 093, 099, 101, 105, 108, 110, 114-116, 118, 120, 121, 124-133), scope MF, no values, so refused at every level. UOO131-133 added beyond the inventory (same lists in not_executed/not_understood); UOO061 merged into UOO001; UOO122 dropped (an unreachable!, not a refusal). The policy travels: Policy/Class/Level/Layer get serde derives; ir::Program.unspecified; native ProgramMeta.unspecified (meta VERSION 31→32), filled in llvm emit.rs. Runtime objects.rs: `pub fn decide(code, policy, place)` gives the old text + " (registry text)", as the T0364/T0373 note asks; `Objects::unspecified()` = policy of the run unit (programs[0]) in interp and native; 96 decide sites across runtime/interp/native objects*.rs, callbacks.rs, sorted.rs and ir objects.rs (UOO012). Tests crates/cobaltite-interp/tests/objects.rs: ~72 expected texts wrapped with `unsettled(code, place)`; new tests micro_focus_class_library_points_are_refused_at_every_level and micro_focus_class_library_points_by_the_policy (UOO131 at every level). Docs: 85 rows + one bullet in docs/{,zh/,ja/}unspecified-behaviour.md. Progress 75% (basis: code/tests/docs done; build, test run, fixes and commit left; remaining estimate 1-1.5 h incl. box time).
- 2026-12-24 07:27 runtime-engineer: blocked on (a) the box; (b) crates/cobaltite-ir/src/lower.rs:675 (T0360's claim) needs `unspecified: l.program.settings.rules.unspecified.clone(),` in the Program literal, without which cobaltite-ir does not compile. Not migrated (open): ~140 further "no page tells" refusals in the OO files that the inventory does not list; the Java class library (Cobol.java, java objects.rs:497 = UOO013, same question as UOO002) under T0029's claim.
- 2026-12-24 07:27 EC2 commands (worktree t0363-ub-objects, once the lower.rs line is in): (1) `ec2.sh t0363-ub-objects 'cargo check --locked --workspace --tests'` (read warnings); (2) `COBALTITE_WRITE_UNSPECIFIED=1 cargo test --locked -p cobaltite-java --test unspecified`, copy Unspecified.java back (or leave to the merge, per PM); (3) `cargo test --locked --no-fail-fast -p cobaltite-rules --test unspecified --test manual_pages -p cobaltite-interp --test objects --test pcw`; (4) `cargo test --locked --no-fail-fast -p cobaltite-cli --test compile -- oo`; (5) `cargo test --locked --no-fail-fast -p cobaltite-java --test objects --test unspecified`; filter `test result|FAILED|panicked|error:|overflow|signal`; then `rm -rf target/tmp`.
- 2026-12-24 09:30 runtime-engineer: added the lower.rs:678 line locally; cargo check --workspace --tests: 0 warnings, 0 errors first time.
- 2026-12-24 09:33 runtime-engineer: interp objects 84/88: four tables still expected the old texts (isat, removeAtIndex, insertAllAfter = UOO086; copyReplaceAll empty = UOO088; concat = UOO087; asIdentitySet = UOO029); wrapped with unsettled() (found by scanning test literals against decide sites). Java unspecified failed only because the file was stale; regenerated and copied back (md5 matches EC2).
- 2026-12-24 09:37 runtime-engineer: green: interp objects 88/88, pcw ok; java unspecified 2/2, java objects 76/76; cli compile 14/14 (133 oo-* programs, run = compiled); rules unspecified + manual_pages ok; runtime/native/ir/rules lib ok (130, 67, ...); check 0 warnings. target/tmp removed. Commit 3c559507b (includes the lower.rs line).
- 2026-12-24 09:50 runtime-engineer: PM review must-fix: tests now reach the place and pin the code of 22 points (UOO006 008 009 010 028 037 038 044 056 057 069 070 071 072 073 083 099 108 114 120 125 126; new tests micro_focus_text_points_at_their_places, micro_focus_collection_points_at_their_places, micro_focus_class_name_and_file_name_differ, micro_focus_duplicates_not_ok_at_its_place, plus asserts in callbacks, dependent, exception_manager, intrinsic tests; helper reached()). UOO121 unreachable (element_in makes every part of a template; iteration refuses unstored Array elements as UOO026): arm is now unreachable!, code moved to [retired] in objects.toml with UOO061 and UOO122; 84 points. UOO012 kept at lowering (no run unit exists then; all sources of a run share the rules): comment in ir objects.rs and docs en/zh/ja. unspecified-inventory.tsv: 061 merged, 121 retired, 122 dropped, 131-133 added.
- 2026-12-24 09:55 runtime-engineer: green: interp objects 92/92, pcw 4/4; java unspecified 2/2 (regenerated), java objects 76/76; cli compile 14/14; rules unspecified 3/3, manual_pages 14/14, lib tests ok; check --workspace --tests 0 warnings. target/tmp removed. Commit c212a5658.

## Result

Done, commits 3c559507b c212a5658 on t0363-ub-objects: 84 UOO points (UOO061, UOO121, UOO122 retired), each tested at its refusing place, in crates/cobaltite-rules/unspecified/objects.toml, refused at every level, decided through the central resolver in runtime, interp and native (policy in ir::Program and native ProgramMeta, meta VERSION 32; serde derives on Policy/Class/Level/Layer); tests wrap the expected texts with the registry text; Unspecified.java regenerated; docs/unspecified-behaviour.md en/zh/ja. The commit INCLUDES the one-line crates/cobaltite-ir/src/lower.rs change (`unspecified: l.program.settings.rules.unspecified.clone(),` in the Program literal), since without it cobaltite-ir does not compile; PM resolves it against T0360 in the batch. Open (not in this task): ~140 further "no page tells" refusals in the OO files not in the inventory; Java class library (Cobol.java, java objects.rs:497 = UOO013) under T0029. compatibility.md unchanged: no support change (points were already refused; only texts and policy routing changed).

## Notes for others
- 2026-12-24 06:59 pm: dispatched from main 525ce317d, code-only until the next box (user: start the box only when every task is blocked).
- 2026-12-24 07:27 runtime-engineer → PM: (1) T0360 owns crates/cobaltite-ir/src/lower.rs: please add `unspecified: l.program.settings.rules.unspecified.clone(),` to the `Program { .. }` literal (~line 675), or allow T0363 to add it; (2) T0029/merge: regenerate Unspecified.java; make Cobol.java and java objects.rs:497 ask Unspecified (UOO002 etc.); (3) native meta VERSION 32 and the serde derives on Policy may collide with other UB tasks at merge.
- 2026-12-24 07:43 pm: ready for box (uncommitted). blocked: needs box.
- 2026-12-24 07:43 pm: needs lower.rs:675 `unspecified:` line (T0360 claim): add it in the batch merge after T0360.
- 2026-12-24 09:27 pm: box i-02654fcefdec8f109 up (user approved 09:24); re-dispatched to test and commit.
- 2026-12-24 09:38 pm: verified 3c559507b (includes lower.rs line of T0360; resolve in batch); review dispatched. ~140 unregistered OO refusals -> T0379.
- 2026-12-24 09:42 pm: review: must-fix 23 points without place test; plus UOO012 policy source, inventory notes. Sent back.
- 2026-12-24 09:56 pm: fixes c212a5658 verified -> ready-to-merge (UOO121 retired as unreachable).
- 2026-12-24 10:56 pm: merged in batch 237 (main fb30b8096, pushed).
