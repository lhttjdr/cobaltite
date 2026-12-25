---
id: T0373
title: "UB module: refusals carry their point code into check/run JSON (IR error code field, runtime failure.id)"
owner: runtime-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 28
progress: 100
started: 2026-12-24 07:20
state: merged
worktree: ../koopa-rs-t0373-ub-diagnostic-codes
branch: t0373-ub-diagnostic-codes
depends: T0359
claims: cobaltite-ir error type (the struct/enum that carries IR refusals, not the area files), cobaltite-runtime/interp failure type, apps/cobaltite-cli JSON output of check/run (unspecified diagnostic and run list), docs/json.md (en/zh/ja), docs/unspecified-behaviour.md JSON last bullet (en/zh/ja; PM 2026-12-24)
commits: [4f13c3901, c1b388026]
updated: 2026-12-24 09:38
---

## Brief

Found by T0364 (tasks/T0364-ub-xml-json.md, Open): T0359 built the `unspecified` JSON diagnostic and run list, but nothing feeds them: an IR refusal has no code field, so it shows as kind `problem`; at run time there is no `failure.id`. This is the "one diagnostic path" of the design (docs/unspecified-behaviour.md) and every area task (T0360–T0370) needs it.

Do: give IR errors an optional UB point code (set by a helper the area tasks call, e.g. one taking the `decide` result), map it to `kind: "unspecified"` with the code as id in check JSON; give run-time failures `failure.id` with the code, and the accepted-with-warning points to the run list; Java runtime the same where it reports failures. Prove it with the three sample points T0359 registered (UDI006, URR035, UMQ001) or one existing refusal. Keep the change small and API-first so the area tasks can adopt it after merge.

NO BOX NOW: code, tests, docs; commit nothing untested; report "ready for box" with the EC2 commands in the Log.

## Time
- 2026-12-24 07:20 → 07:33 runtime-engineer (13 min)
- 2026-12-24 09:27 → 09:34 runtime-engineer (7 min)
- 2026-12-24 09:36 → 09:38 runtime-engineer review fixes (8 min)

## Log

- 2026-12-24 pm: created from T0364's report; dispatched code-only.
- 2026-12-24 07:20 runtime-engineer: started; reading unspecified.rs, IR error type, CLI JSON.
- 2026-12-24 07:25 runtime-engineer: decision: no new field on `cobaltite_ir::Error` / `Failure::Program` / `World` — they are built as struct literals in ~50 IR sites (lower.rs, sql.rs, cics.rs, objects.rs … = files of T0360/T0362/T0363/T0368) and ~40 interp test files; a field would force edits there. Instead the code travels in the refusal text that `Refusal::with` already writes ("<place> (UDI006 <name>, <class>: …)"); `Registry::named_in(text)` recognises only that exact head of a registered point. Same channel works for Java and compiled-program failure texts.
- 2026-12-24 07:30 runtime-engineer: code done (uncommitted in worktree):
  - rules unspecified.rs (appended): thread-local notice sink `note`/`any_reached`/`take_reached`, `Decision::noted()` (Accept → note + value, Refuse → Err), `Registry::named_in`, `Notices::record_times`; 2 unit tests (UDI006, URR035/UMQ001).
  - ir lib.rs: `Error::refused(position, place, &Refusal)`, `Error::code()`; test `refused_point_keeps_its_code_hrcdrhcdir2j`.
  - interp: new src/unspecified.rs (`begin`, `place`, pub `reached()`), lib.rs: `Failure::id()`, `begin()` at start, `place()` after each operation and block end (also before a failure); 2 tests.
  - cli: unspecified.rs `noticed`, `refusal_of`, `refused` (+2 tests); json.rs `Sink::made`; run.rs: lowering refusals with a code → kind `unspecified` (else `not-executable`), lowering notices → file warnings, run doc `failure.id` + `unspecified` list (always, `[]` when none), text mode notice lines after the output; main.rs check: analysis notices → warnings; unit_test.rs: test `error.id` (also --java/--compiled, from the text); tests/json.rs expectations (`id: null`, `unspecified: []`).
  - docs/json.md en/zh/ja: kind row, "Behaviour no manual settles" section, run failure/unspecified, test error.
- 2026-12-24 07:33 runtime-engineer: progress 80% (code+tests+docs done; EC2 run, check warnings, commit left). Ready for box. EC2 commands (worktree name t0373-ub-diagnostic-codes):
  - `ec2.sh t0373-ub-diagnostic-codes 'cargo check --locked --workspace --tests 2>&1 | grep -E "^(warning|error)" -A6 | head -100'`
  - `ec2.sh t0373-ub-diagnostic-codes 'cargo test --locked --no-fail-fast -p cobaltite-rules -p cobaltite-ir -p cobaltite-interp 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"'`
  - `ec2.sh t0373-ub-diagnostic-codes 'cargo test --locked --no-fail-fast -p cobaltite-cli --lib unspecified 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"; cargo test --locked --no-fail-fast -p cobaltite-cli --test json --test unspecified --test unit_test 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"'`
  - then delete target/tmp; commit on t0373-ub-diagnostic-codes with the trailer.

- 2026-12-24 09:27 runtime-engineer: resumed on the box (approved 09:24).
- 2026-12-24 09:34 runtime-engineer: cargo check --locked --workspace --tests: 0 warnings, 0 errors. Tests (--locked --no-fail-fast): -p cobaltite-rules -p cobaltite-ir -p cobaltite-interp, -p cobaltite-cli --lib unspecified, --test json/unspecified/unit_test, -p cobaltite-java --test unspecified: 61 binaries, 1240 passed, 0 failed. Registry unchanged (Java unspecified test passes), so no Unspecified.java regeneration. No page IDs cited in changed docs, manual_pages not run. Fixed the stale last bullet of the JSON section of docs/unspecified-behaviour.md (en/zh/ja). Committed 4f13c3901; target/tmp deleted on EC2. progress 100%.

- 2026-12-24 09:38 runtime-engineer: PM review fixes: json.md (en/zh/ja) no longer claims Java/compiled give the code (read from the text, null today, untested); doc comments on the two UMQ001 tests say why no manual page. cargo check --tests -p cobaltite-cli -p cobaltite-interp: 0 warnings; the two tests pass (2/2). Committed c1b388026; target/tmp deleted.

## Result

Committed 4f13c3901 (tests green, see Log). Also the stale JSON bullet of docs/unspecified-behaviour.md is replaced (list always present; only the interpreter fills it). API for the area tasks:
- refuse at lowering: `registry().decide(CODE, &rules.unspecified).noted().map_err(|r| cobaltite_ir::Error::refused(position, "<place text>", &r))?`
- refuse at run time: put `refusal.with("<place text>")` into the failure text (Problem::Text / Failed in Java); `failure.id` follows.
- accept: `.noted()` returns the value and records the notice; lowering/analysis notices become file warnings, run-time ones the run list with the statement position.
Open: compiled programs and Java do not list run-time notices yet (no run list from them; no place asks yet); check JSON of semantics issues (`json_finding`) maps no code yet (no semantics place refuses a point yet).

## Notes for others

- PM: the stale "JSON" bullet of docs/unspecified-behaviour.md is fixed in 4f13c3901 (claims extended by PM).
- Area tasks T0360–T0370: use the API in Result; do not add code fields to error types. Tests must not write a literal `decide("U…")` outside ASKING_EVERY_POINT files unless the point is really asked (crates/cobaltite-rules/tests/unspecified.rs scanner).
- 2026-12-24 07:43 pm: ready for box (uncommitted). blocked: needs box.
- 2026-12-24 09:27 pm: box i-02654fcefdec8f109 up (user approved 09:24); re-dispatched to test and commit.
- 2026-12-24 09:35 pm: verified 4f13c3901 (clean, trailer, 0 forbidden words); review dispatched.
- 2026-12-24 09:36 pm: review pass (no must-fix). Sent back 2 small fixes: soften untested Java claim in docs/json.md; doc comments on tests without page. Other nits to Notes for others.
- PM review nits, not fixed (for a follow-up or the area tasks): (1) no CLI end-to-end test with a real refused code yet; (2) interp `begin()` drops notices noted before the run starts; (3) notices from initialisation are credited to the first operation's position; (4) cli `refusal_of` recomputes the level instead of taking it from the refusal.
- 2026-12-24 09:39 pm: fix commit c1b388026 verified (clean, trailer) -> ready-to-merge. Open nits (from review): CLI end-to-end test with a real code when first refusing point lands; interp begin() drops notices before start(); init notices credited to first op; cli refusal_of recomputes level.
- 2026-12-24 10:56 pm: merged in batch 237 (main fb30b8096, pushed).
