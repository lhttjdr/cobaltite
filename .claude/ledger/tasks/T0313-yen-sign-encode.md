---
id: T0313
title: "Shift_JIS/EUC-JP encode of U+00A5, U+203E, U+2212: Rust core and Java disagree; refusal label spelling"
owner: runtime-engineer
priority: high
size: S
estimate_h: 0.8
actual_min: 0
progress: 0
state: planned
worktree: ../koopa-rs-t0313-yen-sign-encode
branch: t0313-yen-sign-encode
depends: T0311 (shares the bytesForPeople/text_in_encoding helpers)
claims: crates/cobaltite-core (encode_with), Java runtime encode helpers, tests
evidence: from T0311 Open (tasks/T0311-class-names-source-encoding.md)
updated: 2026-12-23
---

## Brief

T0311 found that core `encode_with` in Shift_JIS encodes U+00A5 (¥) as X'5C' (WHATWG encoder behaviour), while the Java side refuses it. Rust and Java must give the same bytes or the same refusal. Decide from the manuals/encoding standards which is right for Cobaltite (a character whose decoding never yields it back must not be produced silently: X'5C' decodes to U+005C, so encoding ¥ to 5C does not round-trip), check U+203E→X'7E' too, fix the side that is wrong, and test both (interp + Java cross-check, plus a core unit test). Docs en/zh/ja if behaviour is documented.

## Time

## Log

- 2026-12-23 pm: created from T0311 Open.

## Result

## Notes for others
- 2026-12-23 10:32 pm: from T0311 review: also U+2212 (-> X'817C', EUC-JP X'A1DD') and U+203E; check the encoding name in refusals when the label is not "Shift_JIS" (e.g. sjis): Rust uses the label as given, Java encoding[1].
