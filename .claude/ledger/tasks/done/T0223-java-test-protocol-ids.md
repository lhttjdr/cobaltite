---
id: T0223
title: Java test helpers (cobaltite-java tests/common/mod.rs, tests/sql.rs) - same id-less JVM line protocol as the NIST driver had
owner: java-engineer
priority: 3
size: S
estimate_h: 0.4
actual_min: 6
progress: 100
state: merged
worktree: ../koopa-rs-t0223-java-test-protocol
branch: t0223-java-test-protocol
depends: [T0133]
claims: [crates/cobaltite-java/tests/common/mod.rs, crates/cobaltite-java/tests/common/compiler.rs (new), crates/cobaltite-java/tests/sql.rs (protocol only)]
evidence: [tasks/T0133-nist-java-gc-javac-flake.md Result and Notes for others]
commits: [80aa00c2f]
updated: 2026-12-22 19:28
---

## Brief

T0133 found that the NIST Java driver's long-lived JVMs used a line protocol without request ids on a stdout that HotSpot also writes to; one stray line desynchronised every later answer. The cobaltite-java test helpers use the same protocol. Apply T0133's fix (numbered requests, VM output to stderr, ERR answers, replace a broken JVM, no retries) once T0133 is merged.

## Time

- 2026-12-22 19:22 → 19:28 java-engineer (6 min)

## Log

- 2026-12-22 pm: created from T0133 Notes for others.
- 2026-12-22 19:24 java-engineer: wrote shared tests/common/compiler.rs (TestCompiler: numbered answers, VM output to stderr, ERR never empty, broken JVM replaced, no retry); common/mod.rs and sql.rs use it (sql.rs via #[path]); test a_stray_line_fails_one_request in sql.rs. New file common/compiler.rs is outside the literal claims but under common/, claimed by no one
- 2026-12-22 19:27 java-engineer: EC2 cargo check --locked --workspace --tests 0 warnings; cargo test --locked -p cobaltite-java --no-fail-fast: 18 binaries all ok (sql 123/123 incl. stray test, objects 76, micro_focus 51, ...). progress 100%
- 2026-12-22 19:28 java-engineer: committed 80aa00c2f; target/tmp removed; ec2.md used line added; box left up per PM
- 2026-12-22 19:33 reviewer: PASS 80aa00c2f - ids checked both ways, replaced JVM killed+waited in Drop (stderr to file, no pipe), ERR never empty, no retry; no dead code (sql.rs uses all, common reaches pool/compile via allow-rooted callers); stray test runs, no skip path; trailer ok. Doubts only: an empty javac diagnostic would pass as text "\n"; stray test removes dir before its Server drops (Windows leaves the dir).

## Result

Commit 80aa00c2f on t0223-java-test-protocol (on top of T0133 556c792d9). New crates/cobaltite-java/tests/common/compiler.rs shared by common/mod.rs and sql.rs; −212/+21 in those two plus the new file. Tests: workspace check 0 warnings; -p cobaltite-java 18/18 binaries green, sql 123/123 with a_stray_line_fails_one_request. Docs: none (test helpers). Open: none; the read_line timeout is out of scope as in T0133.

## Notes for others
- 2026-12-22 19:22 pm: dispatched to the T0133 author while T0216/T0152 run serially (box up); branch from t0133 tip 556c792d9.
- 2026-12-22 19:29 pm: 80aa00c2f verified; claims widened to common/compiler.rs (approved, unclaimed elsewhere); review dispatched.
- 2026-12-22 19:30 pm: review PASS; ready-to-merge (contains T0133 556c792d9 as parent).
- 2026-12-22 20:33 pm: merged in batch 201, main ba4843f4d pushed.
