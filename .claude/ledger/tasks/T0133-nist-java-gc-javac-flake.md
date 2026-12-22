---
id: T0133
title: NIST Java GC flake under load — "1 not compiled by javac", then "Could not find or load main class"
owner: java-engineer
priority: 3
size: S
estimate_h: 0.7
actual_min: 6
progress: 70
state: blocked
worktree: ../koopa-rs-t0133-nist-java-flake
branch: t0133-nist-java-flake
depends: []
claims: [apps/cobaltite-cli/tests/nist.rs Java driver]
evidence: []
commits: []
updated: 2026-12-22 19:06
---

## Brief

Batch 189's first full merge run (ec2.md log 2026-12-22 01:42 merge-189) failed NIST Java GC by_the_rules_of_gnucobol: "1 not compiled by javac", then 49 programs "Error: Could not find or load main class Ic201a" (and others). A rerun alone and the second full run were green (GC 383/383). Find why one javac failure takes 49 programs with it (shared output dir, batch compile, a timeout, memory under load?), make the driver report the javac error itself, and fix the cause so one failure cannot cascade. No hiding retries. Estimate raw 1 h × 0.26.

## Time

- 2026-12-22 18:59 → 19:02 java-engineer (3 min)
- 2026-12-22 19:03 → 19:06 java-engineer (3 min)

## Log

- 2026-12-22 01:43 pm: created from merge-189 report
- 2026-12-22 18:59 java-engineer: started; read nist.rs Java driver (compile_runtime, compiler_javac, COMPILER, execute, check)
- 2026-12-22 19:00 java-engineer: cause (from the code): 8 long-lived NistCompiler JVMs, round-robin, line protocol without request ids on the JVM stdout. One unexpected stdout line (HotSpot tty writes VM warnings to stdout by default) -> that request gets `the compiler said "..."` -> JAVAC with empty message (filter kept only ": error: " lines); its real OK stays in the pipe, so every later request to that server reads the previous OK before its own classes exist -> "Could not find or load main class". 383 GC programs / 8 servers = 48, matches 49. Rejected: shared output dir (one classes dir per program), batch compile (per program), timeout (none in compiler_javac)
- 2026-12-22 19:02 java-engineer: wrote fix in nist.rs (uncommitted, not built): request ids echoed in answers; VM output and System.out to stderr (-XX:+DisplayVMOutputToStderr, System.setOut(System.err)); javac exceptions answered as ERR; EOF/IO/out-of-step answer -> server replaced at once, program gets Err with the server stderr file; non-diagnostic lines kept whole; final assert prints the whole javac text. No retry. progress 70% (code written; build+NIST Java run pending)
- 2026-12-22 19:06 java-engineer: pre-review fixes: (1) javac false without diagnostic answers "javac failed without a diagnostic"; Rust treats an empty ERR as protocol breach. (2) committed-to-be test `a_stray_line_fails_one_program` in nist.rs (skips unless COBALTITE_NIST_JAVA=1): server started with -Dnist.stray=true writes one stray line; P0 fails with "it answered \"a stray line\"", P1-P3 compile with their class present, P4 syntax error comes back as javac text. Replacement logic moved to Server::request. read_line timeout left out (out of scope)
- 2026-12-22 19:04 reviewer: pre-build review PASS (by reading): Rust+Java should compile; ids pin answers, broken server replaced (old killed+waited in Drop), stderr to file so no pipe fill, no retry, failure reaches the javac assert. Minor: empty ERR gives a bare javac row; fault-injection check is by hand, not a committed test; read_line has no timeout (pre-existing)

## Result

State: written, NOT built, tested or committed (box down). Diff: worktree koopa-rs-t0133-nist-java-flake, apps/cobaltite-cli/tests/nist.rs (+219 −65).

Cause (supported by the code, not proven by a run): protocol desync of one of the 8 NistCompiler servers, see log 19:00. The stray line itself is unknown (the old driver dropped it); most likely a HotSpot warning on stdout under load.

Fix: numbered requests/answers; protocol channel carries only answers; a broken server is replaced and the one program gets the full error plus `runtime/compiler-N.err`; no retries.

EC2 commands (worktree t0133-nist-java-flake):
- `ec2.sh t0133-nist-java-flake 'cargo check --locked --workspace --tests 2>&1 | grep -E "warning|error" '`
- `ec2.sh t0133-nist-java-flake 'COBALTITE_NIST_JAVA=1 COBALTITE_GOLDEN=full cargo test --locked --release -p cobaltite-cli --test nist --no-fail-fast -- --nocapture 2>&1 | grep -E "in Java:|test result|FAILED|panicked|error:|overflow|signal"'` (expect GC 383/383 the same, 0 javac)
- `ec2.sh t0133-nist-java-flake 'COBALTITE_NIST_JAVA=1 cargo test --locked --release -p cobaltite-cli --test nist --no-fail-fast a_stray_line_fails_one_program -- --nocapture 2>&1 | grep -E "test result|skipped|FAILED|panicked|error:|overflow|signal"'` (the stray-line test; it is also inside the full NIST Java run above; must not print "skipped")

Commits: none yet.

## Notes for others

- 2026-12-22 19:02 java-engineer: crates/cobaltite-java/tests/common/mod.rs and tests/sql.rs have the same compiler-server protocol (no ids, JVM stdout shared); same desync risk. Outside my claims; suggest a follow-up task.

- 2026-12-22 18:59 pm: dispatched (user approved). Write with the box down, uncommitted; pre-review, then test in the next box round. 
- 2026-12-22 19:03 pm: written (nist.rs +143 -63, verified uncommitted); pre-review dispatched; then blocked on EC2.
- 2026-12-22 19:07 pm: pre-review fixes written (stray-line test added); blocked on EC2.
