---
id: T0373
title: "UB module: refusals carry their point code into check/run JSON (IR error code field, runtime failure.id)"
owner: runtime-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 0
progress: 0
started: 2026-12-24 07:20
state: running
worktree: ../koopa-rs-t0373-ub-diagnostic-codes
branch: t0373-ub-diagnostic-codes
depends: T0359
claims: cobaltite-ir error type (the struct/enum that carries IR refusals, not the area files), cobaltite-runtime/interp failure type, apps/cobaltite-cli JSON output of check/run (unspecified diagnostic and run list), docs/json.md (en/zh/ja)
updated: 2026-12-24 07:20
---

## Brief

Found by T0364 (tasks/T0364-ub-xml-json.md, Open): T0359 built the `unspecified` JSON diagnostic and run list, but nothing feeds them: an IR refusal has no code field, so it shows as kind `problem`; at run time there is no `failure.id`. This is the "one diagnostic path" of the design (docs/unspecified-behaviour.md) and every area task (T0360–T0370) needs it.

Do: give IR errors an optional UB point code (set by a helper the area tasks call, e.g. one taking the `decide` result), map it to `kind: "unspecified"` with the code as id in check JSON; give run-time failures `failure.id` with the code, and the accepted-with-warning points to the run list; Java runtime the same where it reports failures. Prove it with the three sample points T0359 registered (UDI006, URR035, UMQ001) or one existing refusal. Keep the change small and API-first so the area tasks can adopt it after merge.

NO BOX NOW: code, tests, docs; commit nothing untested; report "ready for box" with the EC2 commands in the Log.

## Time
- 2026-12-24 07:20 → (open) runtime-engineer

## Log

- 2026-12-24 pm: created from T0364's report; dispatched code-only.
- 2026-12-24 07:20 runtime-engineer: started; reading unspecified.rs, IR error type, CLI JSON.

## Result

## Notes for others
