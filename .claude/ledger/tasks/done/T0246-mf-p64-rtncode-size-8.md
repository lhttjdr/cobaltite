---
id: T0246
title: "MF P64: execute RTNCODE-SIZE\"8\" and allow P64 runs"
owner: runtime-engineer
priority: high
size: M
estimate_h: 1.5
actual_min: 46
progress: 100
state: merged
worktree: ../koopa-rs-t0246-mf-p64
branch: t0246-mf-p64
depends: [T0242]
claims: [crates/cobaltite-rules/src/options.rs, crates/cobaltite-ir/src/rules.rs, crates/cobaltite-ir/src/calls.rs, crates/cobaltite-interp, crates/cobaltite-java (RETURN-CODE size), docs/compatibility.md, docs/semantic-rules.md]
evidence: [HRCDRHCDIR92 (ED 2.3 P64; cob64 sets P64), HRCDRHCDIR5S (RTNCODE-SIZE"8" = RETURN-CODE S9(18) COMP, 8 bytes)]
commits: [9d141f38e, 98072b8bd]
updated: 2026-12-23 05:00
started: 2026-12-23 04:08
---

## Brief

Cobaltite refuses every MF run with P64. P64 sets RTNCODE-SIZE"8", INTLEVEL"5" and FCD3 (HRCDRHCDIR92); RTNCODE-SIZE"8" makes RETURN-CODE PIC S9(18) COMP, 8 bytes (HRCDRHCDIR5S). Execute RTNCODE-SIZE"8" in the interpreter, compiled code and Java (CALL RETURNING / RETURN-CODE size, STOP RUN status), check what else P64 implies (INTLEVEL"5", FCD3: execute what the manuals state, refuse the rest with the page), then accept P64. Start from options.rs (RTNCODE-TYPE near l.178), ir/rules.rs, ir/calls.rs. Tests name the page IDs; docs en/zh/ja; compatibility rows. Start after T0242 is committed (shared ir/rules.rs).

## Time
- 2026-12-23 04:08 → 04:22 runtime-engineer (14 min)
- 2026-12-23 04:29 → 04:39 runtime-engineer (10 min)
- 2026-12-23 04:41 → 04:51 runtime-engineer (10 min)
- 2026-12-23 04:56 → 05:00 runtime-engineer (4 min)
- 2026-12-23 04:22 → 04:30 reviewer (8 min)

## Log

- 2026-12-23 pm: created from T0244 Result.
- 2026-12-23 04:08 runtime-engineer: started; reading options.rs, ir/rules.rs, calls.rs
- 2026-12-23 04:16 runtime-engineer: evidence: HRCDRHCDIR5S (VC 5.0-11.0, ED 5.0-11.0) lists "8" = S9(18) COMP 8 bytes, and P64 sets it "on UNIX alone"; HRCDRHCDIR92 (VC 11.0) has P64 set RTNCODE-SIZE"8" and FCD3 without that limit; FCD3 is the default already and INTLEVEL changes nothing (options.rs). SORT-RETURN is S9(4) COMP whatever RTNCODE-SIZE (HRLHLHCLANU020 note 5). Decision: RTNCODE-SIZE"8" executed on any platform; P64 gives it with platform=unix, run.return-code unknown on Windows (pages disagree) or without platform. Code written (uncommitted): run.rs ReturnCode::Integer18, ir rules.rs/lower.rs (sort_return keeps 4 bytes), options.rs, Java long returnCode + check_return_codes. Also touched run.rs and ir/lower.rs (outside claims, unclaimed by others). Needs T0247's mf_directives.rs: RTNCODE-SIZE"8" moves from NOT_VALUES to accepted (see Notes). progress 40% (code 4 of 7 steps: rules, ir, java, interp tests, docs, notes, report)
- 2026-12-23 04:22 runtime-engineer: tests and docs written (uncommitted, box down): options.rs micro_focus_run_time_directives (P64 by platform, order, RTNCODE-SIZE"8", XOPEN); interp return_code_of_eight_bytes_hrcdrhcdir5s; java return_code_of_eight_bytes_hrcdrhcdir5s; compile case return-code-8-mf (run vs native). Docs en/zh/ja compatibility.md (note 20, P64 bullet, RTNCODE-SIZE bullet, 51->50 not-value forms) and semantic-rules.md (platform list). progress 80% (all but EC2 test and commit).

- 2026-12-23 04:22 runtime-engineer: PM allowed it: mf_directives.rs l.174 accepts RTNCODE-SIZE"8", removed from NOT_VALUES l.304 (now 50); uncommitted.

- 2026-12-23 04:30 reviewer: pre-review of uncommitted diff: changes requested; 1 bug (Java does not cut 8-byte RETURN-CODE through a 4-byte system area, calls.rs:1073-1075), 1 missing Java refusal test, 5 doubts (see Result > Review)
- 2026-12-23 04:39 runtime-engineer: review items 1-7 done (uncommitted): Java 4-byte area cut + CALL cross-check case (interp/java/native), Java refusal test, run-time throw at CALL and INVOKE via cannot_call, P64 message names pages and HOW_TO_SET, run-status paragraph in semantic-rules en/zh/ja, levels MF:16+ (pages saved for ED 2.1-2.3, VC/ED 3.0/4.0; <=15 refused), SORT-RETURN reverted. progress 85% (all written; EC2 test and commit left). state review.
- 2026-12-23 04:51 runtime-engineer: EC2 round: fixes: options.rs test type annotation (Arc<Rules> inference), interp test expectation (message lists other missing rules before ': P64 ...' without platform), Java redundant (long) cast on an 8-byte returnCode (javac -Werror). Results: check workspace --tests 0 warnings; rules lib micro_focus_run_time_directives 2/2; mf_directives 2/2; manual_pages 2/2; interp micro_focus return_code 2/2; java micro_focus return_code 2/2; java objects 76/76; cli compile compiled_programs_do_what_run_does 1/1 (no Skipped); semantics model micro_focus_64_bits 1/1. Committed 9d141f38e. target/tmp deleted, box left up. progress 100%. state review.
- 2026-12-23 05:00 runtime-engineer: batch 210 red from 9d141f38e: javac -Werror redundant cast `(int) program.returnCode` when returnCode is int (procedures.rs:939, unit.rs:95). Cast now only when RETURN-CODE has 8 bytes; no other returnCode casts are redundant. All of -p cobaltite-java: 18 result lines, 425 passed, 0 failed; check -p cobaltite-java --tests 0 warnings. Fix commit 98072b8bd. Lesson: run the whole -p cobaltite-java, not filters, when the generator changes.

## Result

Committed 9d141f38e on t0246-mf-p64 (27 files, +445/-46), tested on EC2 04:51: all 9 commands green, cargo check 0 warnings. Review items 1-7 handled.

- RTNCODE-SIZE"8" executed: `ReturnCode::Integer18` (`run.return-code = "s9(18)-comp-5"`, run.rs), RETURN-CODE 8 bytes 18 digits (ir/rules.rs); INDEX unchanged. SORT-RETURN unchanged (follows RETURN-CODE as before; separate PM task for S9(4) COMP); note-5 citation removed.
- Levels: RTNCODE-SIZE"8" and P64 run at MF:16 (ED 2.1) and later; HRCDRHCDIR5S has "8" = S9(18) COMP in ED 2.1-11.0 and VC 3.0-11.0. MF:15 and below refused (cyadir SE 2.0/2.2 SP1/4.0 SP2 give S9(16) COMP; OC 4.1, SE 1.0 lack "8"). Pages for ED 2.1-2.3 and VC/ED 3.0/4.0 saved to reference/ (README row, SHA256SUMS).
- P64: MF:16-19 any platform (HRCDRHCDIR92 names no platform there); MF:20+ and `MF` 8 bytes with `platform = "unix"`; Windows/no platform: run.return-code unknown, refusal names P64, HRCDRHCDIR92, HRCDRHCDIR5S and Platform::HOW_TO_SET (`Settings::return_code_unknown`, lower.rs). FCD3 already default; INTLEVEL changes nothing.
- Java: `long returnCode` when 8 bytes; through a 4-byte system area cut as `(long)(int)` (`return_code_in_area`, calls.rs, data.rs systemArea), as interp/native (HRLHLHPDF804); size mismatch refused at run time by a throw at the CALL, and INVOKE through `cannot_call` (objects.rs).
- Native: no code change; compile cases return-code-8-mf (P64) and return-code-8-area-4-mf (cut).
- Run status / `run --json` "returned" = low 32 bits of an 8-byte RETURN-CODE in all back ends; documented in semantic-rules.md en/zh/ja (no page states what the system receives).
- Files outside claims: crates/cobaltite-rules/src/run.rs, crates/cobaltite-ir/src/lower.rs, crates/cobaltite-rules/tests/mf_directives.rs (PM-approved 2 edits), apps/cobaltite-cli/tests/compile/return-code-8*.
- Risks to check at compile: type of `to` in objects.rs cannot_call; `known(&*p.settings)` in lower.rs; closures in options.rs test; expected display strings.

EC2 commands (worktree t0246-mf-p64, `ec2.sh t0246-mf-p64 '<cmd>'`):
- `cargo check --locked --workspace --tests`
- `cargo test --locked --no-fail-fast -p cobaltite-rules --lib micro_focus_run_time_directives`
- `cargo test --locked --no-fail-fast -p cobaltite-rules --test mf_directives`
- `cargo test --locked --no-fail-fast -p cobaltite-rules --test manual_pages`
- `cargo test --locked --no-fail-fast -p cobaltite-interp --test micro_focus return_code`
- `cargo test --locked --no-fail-fast -p cobaltite-java --test micro_focus return_code`
- `cargo test --locked --no-fail-fast -p cobaltite-java --test objects`
- `cargo test --locked --no-fail-fast -p cobaltite-cli --test compile compiled_programs_do_what_run_does`
- `cargo test --locked --no-fail-fast -p cobaltite-semantics --test model micro_focus_64_bits`

### Review (reviewer, 2026-12-23 04:30, uncommitted diff vs c10451df3, read only)

Verdict: changes requested (1 confirmed bug, 1 missing test; rest doubts).

Confirmed:
1. Java differs from interpreter and native for RTNCODE-SIZE"8" without P64 (system area 4 bytes): interp `given_back` (interp lib.rs:1083-1085, :1036-1041) and native (llvm emit.rs:2848-2852, :3645-3654) pass RETURN-CODE through the area as a MOVE to COMP-5 of 4 bytes (HRLHLHPDF804), so the high bytes are cut; Java copies the long whole (java calls.rs:1073-1075 `returnCode = obj.returnCode`; also data.rs:795 `systemArea()` returns `returnCode` uncut, used at calls.rs:1062-1064). Scenario: `$SET RTNCODE-SIZE"8"` in MAIN and SUB (any platform, no P64), SUB `MOVE 5000000000 TO RETURN-CODE GOBACK`, MAIN `CALL 'SUB' DISPLAY RETURN-CODE`: Java shows 5000000000, interp/native the 4-byte value. Before T0246 unreachable (sizes <= area). Java test `mf-rtncode-size-8` has no CALL, so it does not catch it. Fix: cut in Java to the area size (or refuse in all three), plus a cross-check case with a CALL.
2. New Java refusal (java calls.rs:860-863, check_return_codes) has no Java test; only the interpreter refusal is tested. Add a Java case (e.g. MAIN P64, SUB P64 RTNCODE-SIZE"4" -> refused) naming HRCDRHCDIR5S.

Doubts:
3. SORT-RETURN: HRLHLHCLANU020 lists SORT-RETURN as S9(4) COMP and note 5 is on RETURN-CODE only (MF-run.toml:23 says the same). New `sort_return` (ir rules.rs:27-32) gives it the RTNCODE-SIZE"4" form, S9(9) in 4 bytes, and the test pins size 4 citing note 5; the page does not give 4 bytes. Pre-existing coupling (with "4" it is 4 bytes too), but the new comment/docs claim a page that says otherwise. Suggest: S9(4) COMP whatever RTNCODE-SIZE, or a separate task.
4. Refusal text for P64 on Windows / without platform is the generic "there is no rule for run.return-code" (lower.rs:229); it names neither P64 nor how to set `platform` (Platform::HOW_TO_SET as LINE SEQUENTIAL does). cob64 users without platform hit it first.
5. `run --json` "returned" and exit status are `value as i32` (interp lib.rs:543, native lib.rs:504, unit.rs:66, Java `(int)`): equal across back ends, but "returned" shows a wrapped number for RETURN-CODE beyond 32 bits with no marker. Author already lists it as open.
6. Java refuses at translation (whole program) while the interpreter refuses only when the CALL executes; with the CALL on a path never taken, interp runs and Java refuses. Matches other Java call refusals; for INVOKE (objects.rs:499 -> call_one) a mismatching candidate method now refuses the class translation even if not dispatched, where `cannot_call` (objects.rs:587) would give a run-time throw.
7. RTNCODE-SIZE"8" is accepted at every `--dialect MF:n` level; the pages cited are VC/ED 5.0-11.0 only.

OK: options.rs P64/RTNCODE-SIZE/XOPEN order and platform cases tested; IR sizes (hidden() 18 digits -> 8 bytes); INDEX unchanged; native generic by size; Java long field, RETURNING typed by callee size, exit casts; mf_directives.rs edits present (NOT_VALUES 50, docs say 50); docs en/zh/ja consistent, CJK spacing fine; compatibility row "64-bit" stays ✔ with note 20 updated; no todo item; no Cargo change; no stolen #[test] (new fns end with own #[test], helper in options.rs is non-test); no vendor comparison. markup.rs:203 uses return_code() only for exact rules (GC), so 18 digits cannot reach JSON-CODE today (latent).

## Notes for others
- 2026-12-23 04:22 runtime-engineer → PM/T0247: crates/cobaltite-rules/tests/mf_directives.rs (T0247 claim) needs two edits for T0246: remove `r#"RTNCODE-SIZE"8""#` from NOT_VALUES (l.304), and add it to the accepted forms of HRCDRHCDIR5S (l.174: `&[r#"RTNCODE-SIZE"4""#, r#"RTNCODE-SIZE"2""#, r#"RTNCODE-SIZE"8""#]`). Without them `each_directive_of_the_list`/`what_is_no_value` fail. docs/compatibility.md now says 50 such forms (was 51).
- 2026-12-23 04:08 pm: dispatched (box down; write uncommitted, pre-review, test next round).
- 2026-12-23 04:51 pm: verified 9d141f38e; ready-to-merge.
- 2026-12-23 04:57 pm: batch 210 red: 9d141f38e procedures.rs:939 always emits (int) program.returnCode → javac -Werror redundant cast in 11 java tests; sent back for a fix commit; run all cobaltite-java binaries.
- 2026-12-23 05:01 pm: fix 98072b8bd verified (all cobaltite-java 425/425); ready-to-merge; batch 210 rerun.
- 2026-12-23 05:07 pm: merged in batch 210 (main 08dd8b250, 2721 passed, golden full, NIST same, oracle 30/30, vendor char_bytes 7/7).
