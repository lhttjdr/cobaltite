---
id: T0285
title: "Names follow-up: component signal/socket/method names strict (interp components.rs); Callback getMessage returns the program's bytes; two-code env keys Java vs interp"
owner: runtime-engineer
priority: high (Japanese)
size: S
estimate_h: 1.2
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0285-component-names
branch: t0285-component-names
depends: [T0268]
claims: [crates/cobaltite-interp/src/components.rs, interp Callback getMessage, cobaltite-java Callback getMessage and env keys]
evidence: [tasks/T0268-java-names-followup.md Result (Open)]
started: 2026-12-23 06:38
updated: 2026-12-23 06:38
---

## Brief

From T0268 Open: (1) interp components.rs name_in reads component signal, socket and method names as lossy UTF-8: decode strictly in the source encoding, refuse invalid bytes. (2) Callback "getMessage" returns the UTF-8 bytes of the decoded name in interp and Java: return the program's own bytes. (3) Java keys program-set environment variables by decoded characters, the interpreter by bytes: they differ for two-code characters; make Java refuse such names (or key by bytes) so the two never disagree silently. (4) Java refuses a Shift_JIS ASSIGN with a Japanese dd_ element on a UTF-8 JVM even when it maps to an ASCII path: check the mapped path, not the assigned name. Tests in Shift_JIS, interp and Java cross-checked; docs en/zh/ja.

## Time
- 2026-12-23 06:38 → (open) runtime-engineer

## Log

- 2026-12-23 pm: created from T0268 Open.

## Result

## Notes for others
- 2026-12-23 06:38 pm: dispatched from t0268-java-names-followup 16d9f47e1.
