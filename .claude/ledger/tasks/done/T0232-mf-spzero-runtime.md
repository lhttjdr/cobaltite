---
id: T0232
title: MF SPZERO at run time - spaces as 0 in numeric DISPLAY items for statements compiled under it; refuse the uncovered cases
owner: runtime-engineer
priority: 1
size: M
estimate_h: 0.8
actual_min: 33
progress: 100
state: merged
worktree: ../koopa-rs-t0227-mf-spzero
branch: t0227-mf-spzero
depends: [T0227]
claims: [crates/cobaltite-rules/src/options.rs (SPZERO entry), interp/runtime numeric DISPLAY reads (error 163 rule), ir per-statement directive flag, Java/LLVM same or refuse, tests micro_focus.rs:3067 and options.rs:4906, docs compatibility.md:1811 and :3555]
evidence: [tasks/T0227-mf-spzero.md Result: rules, 10 tests with page IDs; docs/evidence.md#mf-spzero (uncommitted in this worktree)]
commits: [e153575ea]
updated: 2026-12-22 22:55
---

## Brief

Implement T0227's Result: SPZERO is a per-statement flag from its $SET to NOSPZERO; for numeric USAGE DISPLAY items used by value (arithmetic, numeric comparison incl. ZERO, MOVE to numeric) spaces count as 0, bytes unchanged; packed/other usages keep error 163; NOSPZERO statements keep 163 also for Linkage data from an SPZERO program; refuse MOVE to alphanumeric, comparison with alphanumeric/figurative, space in a SIGN SEPARATE position; JVM rejects SPZERO with HOST-NUMMOVE/HOST-NUMCOMPARE. The 10 tests of T0227's Result replace the current refusal tests. Java and LLVM: same rule or refuse. Docs en/zh/ja, compatibility tables. Commit T0227's staged docs with it.

## Time
- 2026-12-22 22:14 → 22:36 runtime-engineer (22 min)
- 2026-12-22 22:44 → 22:55 runtime-engineer (11 min)

## Log

- 2026-12-22 pm: created from T0227 Result.
- 2026-12-22 22:14 runtime-engineer: started; read T0227 Result, options.rs SPZERO, interp and runtime zoned reads, IR block lowering.
- 2026-12-22 22:33 runtime-engineer: code and tests written (uncommitted), see Result. Size: M is right but above 0.8 h; remaining about 0.5 h (EC2 run and fixes, commit).
- 2026-12-22 22:36 runtime-engineer: docs en/zh/ja (compatibility.md: 3 places and a new SPZERO paragraph); Result with EC2 commands. progress 85 (code, tests and docs written; nothing compiled or run, box down). state blocked: needs EC2, then commit.
- 2026-12-22 22:44 runtime-engineer: pre-review fixes: SPZERO flag reset also at run end (Machine::run, finish); HOST-NUMMOVE/HOST-NUMCOMPARE under SPZERO with spaces get their own refusal (conditions::has_space via Condition::Characters), tested in spzero_uncovered_uses_refused; a $SET that is the leading child of a statement node now counts before that statement (semantics leading()). Box up (batch 203), waiting for setup.
- 2026-12-22 22:55 runtime-engineer: EC2: check 0 warnings; runtime+rules+semantics+ir all ok (runtime 117, rules lib 56, semantics 14+suites); interp micro_focus 159/159 (4 ignored), options 32, gnucobol 74; java micro_focus 54; cli compile spzero 1 (not skipped); manual_pages 2. One fix on the way: Machine::number dropped the fault kind of Number::get (SIGN SEPARATE refusal showed as 163). spzero_set_mid_program_from_that_statement passed. Committed e153575ea (with T0227 docs). target/tmp and release deleted.
- 2026-12-22 22:43 reviewer: pre-build review PASS (by reading, nothing built). Minor: HOST-NUMMOVE/NUMCOMPARE checks (ir statements.rs:821, conditions.rs:524) lower to Class NUMERIC, so with SPZERO and spaces the message is "tested for the class NUMERIC" (interp lib.rs:1857), not the HOST-NUM one; SPACES_ZERO flag not reset at run end (interp lib.rs:216 resets only at start). Doubt for EC2: statements_with_spaces_zero (semantics options.rs:208) flags a statement before descending, so a $SET parsed inside the next statement node would apply one statement late; spzero_set_mid_program_from_that_statement covers it.

## Result

Commit e153575ea in branch t0227-mf-spzero (code, tests, docs, T0227 evidence). EC2 results in the Log (2026-12-22 22:55). Also after pre-review: flag reset at run end, own HOST-NUMMOVE/HOST-NUMCOMPARE refusal texts, leading $SET in a statement node, Machine::number keeps the fault kind.

Design: SPZERO is per statement. Semantics `Program::spaces_zero` = set of statement nodes (Rc::as_ptr) after a $SET SPZERO up to NOSPZERO, from the change list that `OptionsSoFar::of_unit` now returns (third tuple item); nested programs share it. IR: `Block::spaces_zero`; `Lowerer::spaces_zero: Option<bool>` set in `statement()`; `add`/`end` split the block (End::Jump) where the flag changes. Interp sets `cobaltite_runtime::set_spaces_zero(block.spaces_zero)` before every operation and the block end (reset at run start). Runtime `Number::get`: in zoned items a space is digit 0 when the flag is on; national items and alphanumeric sources read as numbers are exempt (`without_spaces_zero`). Refusals (Fault::SpacesWithSpzero, only when the bytes have a space): move_to a non-numeric receiver, moves::compare (characters/figurative), class NUMERIC (interp), space in a SIGN SEPARATE position, XML/JSON GENERATE. Packed etc. untouched (163). Rules: Effect::SpacesZero, SPZERO/NOSPZERO in ANYWHERE and exempt from the late-$SET refusal; NOSPZERO left MF_DEFAULTS. Java (rules.rs) and LLVM (check_program) refuse any program with a spaces_zero block (`cobaltite_ir::SPACES_ZERO`).
Decision to review: NORM kept as HRCDRHCDIR5R lists it (no NOSPZERO); cgrmsc of SE 4.0 SP2 adds NOSPZERO, which differs only after SPZERO + RM (documented). Extra refusal beyond T0227: class NUMERIC and XML/JSON GENERATE with spaces.

Tests written: interp micro_focus.rs directive_pages (refusal replaced), spzero_all_spaces_add_is_zero, spzero_if_equal_zero_true, spzero_move_to_numeric_gives_zero, spzero_display_string_show_spaces, spzero_space_among_digits_is_zero_digit, spzero_comp3_spaces_still_163, spzero_set_mid_program_from_that_statement, spzero_mixed_run_unit_callee_nospzero_163, spzero_uncovered_uses_refused; options.rs micro_focus_directive_pages (old refusal replaced; in-program/between allowed, RM, DIALECT); cobaltite-java micro_focus.rs spzero_refused_hrcdrhcdir64; cobaltite-cli compile.rs spzero_is_not_supported. mf_directives.rs has no SPZERO row, counts unchanged.
Docs: compatibility.md en/zh/ja (:1811 bullet, :3515, :3555, new "SPZERO" paragraph after the T0216 section). Evidence (T0227) unchanged.

EC2 commands (in order, via ec2.sh t0227-mf-spzero '...'):
1. cargo check --locked --workspace --tests 2>&1 | grep -E "^(warning|error)" -A5
2. cargo test --locked --no-fail-fast -p cobaltite-runtime -p cobaltite-rules -p cobaltite-semantics -p cobaltite-ir 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"
3. cargo test --locked --no-fail-fast -p cobaltite-interp --test micro_focus --test options --test gnucobol 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"
4. cargo test --locked --no-fail-fast -p cobaltite-java --test micro_focus 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"
5. cargo test --locked --no-fail-fast -p cobaltite-cli --test compile spzero 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal|Skipped"
6. cargo test --locked -p cobaltite-rules --test manual_pages 2>&1 | grep -E "test result|FAILED|panicked"
Then commit all of the worktree diff (code, tests, T0227 docs, reference/README.md, SHA256SUMS) in one commit.

## Notes for others
- 2026-12-22 22:36 runtime-engineer: also edited apps/cobaltite-cli/tests/compile.rs (one test appended at the end, LLVM refusal) and crates/cobaltite-semantics (Program::spaces_zero, of_unit return), which the claims name only implicitly. options.rs: only the SPZERO lines (field, Effect, entry, ANYWHERE, late exemption, MF_DEFAULTS, test).
- 2026-12-22 22:37 pm: written; PM decision: RM not resetting SPZERO per VC 11.0 HRCDRHCDIR5R is right (later manual wins, evidence.md rule). Pre-review dispatched.
- 2026-12-22 22:44 pm: pre-review PASS; two small fixes sent (flag reset at run end, HOST-NUM message).
- 2026-12-22 22:55 pm: e153575ea verified (includes T0227 docs); ready-to-merge (batch 203). Test-round extras: $SET as first child, Machine::number passes non-163 faults.
- 2026-12-22 23:06 pm: merged in batch 203, main 227b88e88 pushed.
