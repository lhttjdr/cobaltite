---
id: T0184
title: "IBM rest of area: INVOKE … USING and EXEC CICS LINK COMMAREA arguments are not checked at the call (call_uses handles only End::Call)"
owner: runtime-engineer
priority: 2
size: S
estimate_h: 0.5
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: [T0181]
claims: [crates/cobaltite-ir/src/undefined.rs call_uses/refused_call, interp/native/java]
evidence: [tasks/T0181-undefined-reads-through-pointer-global.md Log 10:55 review: pre-existing]
commits: []
updated: 2026-12-22
---

## Brief

Found in the T0181 review (pre-existing): arguments of INVOKE … USING and EXEC CICS LINK COMMAREA carrying undefined bytes of a short record are not checked at the call, and undefined::refused_call does not see them. Treat them like CALL (check at the call, forget per mode, include in refused_call), interp/native/Java, tests citing the IBM pages of T0155/T0181; NIST unchanged.

## Time

## Log

## Result

## Notes for others
