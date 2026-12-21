---
id: T0112
title: "Tests: fetch the two NIST programs of cobaltite-cobol at test time instead of shipping them"
owner: grammar-engineer
state: running
priority: high
size: M
estimate_h: 1.5
actual_min: 0
progress: 0
started:
finished:
worktree: ../koopa-rs-t0112-nist-fetch
branch: t0112-nist-fetch
depends: []
claims: [crates/cobaltite-cobol/tests (NIST programs fetched at test time), crates/cobaltite-copybooks/Cargo.toml license, new licence tests]
  - crates/cobaltite-cobol/tests/**
  - crates/cobaltite-cobol/tests/data/** (removal of the two NIST programs)
  - docs/{,zh/,ja/}* where the test data is described
evidence: []
commits: []
updated: 2026-12-22 01:25
---

## Brief

User decision 2026-12-22 (relayed): do not ship the two NIST programs ("NOT FOR DISTRIBUTION") in crates/cobaltite-cobol/tests/data. Their tests fetch them at test time from outside, as the other NIST programs are (see how apps/cobaltite-cli/tests/nist.rs gets them), and skip with a printed 'Skipped' when unavailable. Remove the files from the repo (git rm). Keep the Koopa attribution. Whether they come back depends on T0111. EC2 needed (approved for the round). Done = tests naming page IDs where code changes; docs en/zh/ja; commit with trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`; never red. Report in the format of .claude/rules/handoffs.md.

Added 2026-12-22 01:23 from T0111 (tasks/T0111-nist-copybooks-licence-research.md, Result; docs/evidence.md#nist-suite-and-copybooks-licence): CCVS85 is not a US Government work and has no licence; the programs say NOT FOR DISTRIBUTION. Pin it with tests citing that anchor: tests/data holds no CCVS85 program (no file containing "NOT FOR DISTRIBUTION"); every builtin copybook header names its source; the set allowed for publishing is exactly the 6 own-text copybooks plus mq/CMQV.cpy with LICENSE-APACHE present. Also set crates/cobaltite-copybooks/Cargo.toml license to "BSD-3-Clause AND Apache-2.0" (CMQV.cpy).

## Time

## Log

- 2026-12-22 00:48 pm: created

- 2026-12-22 01:25 pm: dispatched; EC2 approved by the user for this round; worktree from main

## Result

## Notes for others
