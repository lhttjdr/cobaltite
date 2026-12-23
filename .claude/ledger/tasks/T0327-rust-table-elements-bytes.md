---
id: T0327
title: "Rust: PL/SQL host-table elements set by a block at an exact database come as characters (X'FF' -> U+FFFD silently)"
owner: procobol-engineer
priority: high
size: S
estimate_h: 1.0
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0327-table-elements-bytes
branch: t0327-table-elements-bytes
depends: [T0282, T0314]
claims: [crates/cobaltite-description sql oracle.rs (Bound::Table elements), sql receive of table elements, apps/cobaltite-cli tests/oracle samples and lists, docs input.md compatibility.md en/zh/ja]
evidence: [GUID-372A5104; Pro*COBOL 12.2 4-33, 4-34]
updated: 2026-12-23
---

## Brief

From T0314 Open (tasks/T0314-sql-bytes-s4c-fetch.md, Result "Review round 1"): at a database whose set equals NLS_LANG (`exact`), PL/SQL host-table elements set by a block are taken as characters in Rust, so X'FF' silently becomes U+FFFD. Take them as the bytes OCI gives (like the other CHAR data since T0271), or refuse when the bytes are unknown. Java already refuses (tableTexts); once Rust is right, restore a common test (run/compiled/Java the same or both refuse). Branch from main after T0282 and T0314 merge. Done: Oracle tests on EC2, 0 warnings, docs en/zh/ja, committed.

## Time

## Log

- 2026-12-23 pm: created from T0314 Open.

## Result

## Notes for others
- 2026-12-23 12:37 pm: dispatched from t0293-sql-bytes-s5 1f934bdaa (+ merge of t0282 8cd112b19 as first step).
