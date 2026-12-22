---
id: T0152
title: "Java: INITIALIZE REPLACING of an OCCURS item translates to code javac rejects (no index)"
owner: java-engineer
priority: 2
size: S
estimate_h: 0.4
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0152-java-init-occurs
branch: t0152-java-init-occurs
depends: [T0143]
claims: [crates/cobaltite-java INITIALIZE translation]
evidence: [T0143 Result (b): INITIALIZE TB REPLACING ALPHANUMERIC BY W produces tb.setTe(w()) with no index]
commits: []
updated: 2026-12-22 18:59
---
## Brief

INITIALIZE REPLACING of an OCCURS item inside an area emits `tb.setTe(w())` without an index; javac rejects it, so Java gives no refusal message at all. Translate it per element (as run does), or refuse with a message; add the case to the Java cross-check. Branch from T0143's final tip.

## Time
- 2026-12-22 18:59 → (open) java-engineer

## Log
- 2026-12-22 18:59 java-engineer: started; reading INITIALIZE translation in cobaltite-java

## Result

## Notes for others

- 2026-12-22 18:59 pm: dispatched (user approved). Write with the box down, uncommitted; pre-review, then test in the next box round. Overlap: T0216 (uncommitted) edits cobaltite-java statements.rs and lowers INITIALIZE REPLACING under COMP as MOVEs in ir; merge its commit first in the test round.
