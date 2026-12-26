---
id: T0653
title: Description answers above 9223372036854775807 lose digits; message names the group instead of its length field
state: planned
priority: high
owner: procobol-engineer
size: S
estimate_h: 0.4
depends: [T0649]
---

## Brief

Two leftovers of the re-review of 0eb39a925 (T0649, end of Review).

1. A number in an [[sql]] answer above TOML's largest integer is read as an f64 (crates/cobaltite-description/src/lib.rs:1537): 9223372036854775808 becomes 9223372036854776000, silently. Keep the digits of the text, or refuse it with a message that says to write it as a text. The same in Java; a test for each; docs/using/input en/zh/ja. Older than batch 280; a real database is not affected.
2. The message for a length field that is too short names the group `W`; it should name `W-L` or "the length field of W", run and Java.

High: a wrong value given silently, and a misleading message, in Pro*COBOL.

## Log

- 2026-12-26 10:13 pm: created.
