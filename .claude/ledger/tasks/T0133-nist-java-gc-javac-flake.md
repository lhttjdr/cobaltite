---
id: T0133
title: NIST Java GC flake under load — "1 not compiled by javac", then "Could not find or load main class"
owner: java-engineer
priority: 3
size: S
estimate_h: 0.7
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0133-nist-java-flake
branch: t0133-nist-java-flake
depends: []
claims: [apps/cobaltite-cli/tests/nist.rs Java driver]
evidence: []
commits: []
updated: 2026-12-22 18:59
---

## Brief

Batch 189's first full merge run (ec2.md log 2026-12-22 01:42 merge-189) failed NIST Java GC by_the_rules_of_gnucobol: "1 not compiled by javac", then 49 programs "Error: Could not find or load main class Ic201a" (and others). A rerun alone and the second full run were green (GC 383/383). Find why one javac failure takes 49 programs with it (shared output dir, batch compile, a timeout, memory under load?), make the driver report the javac error itself, and fix the cause so one failure cannot cascade. No hiding retries. Estimate raw 1 h × 0.26.

## Time

## Log

- 2026-12-22 01:43 pm: created from merge-189 report

## Result

## Notes for others

- 2026-12-22 18:59 pm: dispatched (user approved). Write with the box down, uncommitted; pre-review, then test in the next box round. 
