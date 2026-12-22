---
id: T0246
title: "MF P64: execute RTNCODE-SIZE\"8\" and allow P64 runs"
owner: runtime-engineer
priority: high
size: M
estimate_h: 1.5
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0246-mf-p64
branch: t0246-mf-p64
depends: [T0242]
claims: [crates/cobaltite-rules/src/options.rs, crates/cobaltite-ir/src/rules.rs, crates/cobaltite-ir/src/calls.rs, crates/cobaltite-interp, crates/cobaltite-java (RETURN-CODE size), docs/compatibility.md, docs/semantic-rules.md]
evidence: [HRCDRHCDIR92 (ED 2.3 P64; cob64 sets P64), HRCDRHCDIR5S (RTNCODE-SIZE"8" = RETURN-CODE S9(18) COMP, 8 bytes)]
commits: []
updated: 2026-12-23 04:08
started: 2026-12-23 04:08
---

## Brief

Cobaltite refuses every MF run with P64. P64 sets RTNCODE-SIZE"8", INTLEVEL"5" and FCD3 (HRCDRHCDIR92); RTNCODE-SIZE"8" makes RETURN-CODE PIC S9(18) COMP, 8 bytes (HRCDRHCDIR5S). Execute RTNCODE-SIZE"8" in the interpreter, compiled code and Java (CALL RETURNING / RETURN-CODE size, STOP RUN status), check what else P64 implies (INTLEVEL"5", FCD3: execute what the manuals state, refuse the rest with the page), then accept P64. Start from options.rs (RTNCODE-TYPE near l.178), ir/rules.rs, ir/calls.rs. Tests name the page IDs; docs en/zh/ja; compatibility rows. Start after T0242 is committed (shared ir/rules.rs).

## Time
- 2026-12-23 04:08 → (open) runtime-engineer

## Log

- 2026-12-23 pm: created from T0244 Result.
- 2026-12-23 04:08 runtime-engineer: started; reading options.rs, ir/rules.rs, calls.rs

## Result

## Notes for others
- 2026-12-23 04:08 pm: dispatched (box down; write uncommitted, pre-review, test next round).
