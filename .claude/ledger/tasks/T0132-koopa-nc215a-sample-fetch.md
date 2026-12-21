---
id: T0132
title: Koopa grammar test sample All.NC215A.sample out of the repo, read from the NIST suite at test time
owner: grammar-engineer
priority: 1
size: S
estimate_h: 0.4
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0132-nc215a-sample
branch: t0132-nc215a-sample
depends: []
claims: [testdata/koopa/test/cobol/koopa/cobol/sources/test/All.NC215A.sample, the Koopa sample test harness that reads it]
evidence: [docs/evidence.md#nist-suite-and-copybooks-licence (branch t0111-nist-licence)]
commits: []
updated: 2026-12-22 01:42
---

## Brief

User decision 2026-12-22: move testdata/koopa/test/cobol/koopa/cobol/sources/test/All.NC215A.sample out of the repo and read it at test time. The sample is an excerpt of NIST NC215A, and its licence is unknown (T0111). Do it the way T0112 did for the two cobaltite-cobol programs (tasks/T0112-nist-data-fetched-at-test-time.md; branch t0112-nist-fetch c333069d4): find the suite as nist.rs does (KOOPA_JAVA, or a koopa folder next to a parent directory); rebuild the excerpt from NC215A.CBL at test time (same lines and line ends) and keep the comparison exactly as strong as before; print Skipped and pass when the suite is absent. Extend the licence test of T0112 (crates/cobaltite-cobol/tests/licence.rs or a sibling) to cover testdata/koopa too, if it fits. Keep the Koopa attribution. EC2 approved for the round. Estimate: raw 1.5 h × 0.26.

## Time
- 2026-12-22 01:42 → (open) grammar-engineer

## Log


- 2026-12-22 01:42 pm: created and dispatched (user decision)

## Result

## Notes for others
