---
id: T0335
title: "Rust nls.rs: make the trailing lead byte and X'8220' exact from the measured server behaviour (byte dropped; one U+FFFD)"
owner: procobol-engineer
priority: high
size: S
estimate_h: 1.0
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0335-nls-exact
branch: t0335-nls-exact
depends: [T0328]
claims: [crates/cobaltite-description/src/nls*.rs, oracle-sjis tests]
evidence: T0328 Result and Notes (tasks/T0328-ja16sjis-roundtrip-table.md); docs/evidence.md#ja16sjis-round-trip; GUID-B53EF51C
updated: 2026-12-23
---

## Brief

nls.rs refuses a first byte left at the end of a text, and X'8220', as not known. T0328 measured what the server does (first byte dropped on conversion to UTF-8; X'8220' gives one U+FFFD). Make the Rust side exact where the manual plus the measurement settle it, or keep the refusal with the page if a case still depends on undocumented layout. Tests on both containers; docs en/zh/ja.

## Time

## Log

- 2026-12-23 pm: created from T0328 Open; dispatched from t0328-ja16sjis-roundtrip ef15d7cb3.

## Result

## Notes for others
