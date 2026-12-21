---
id: T0112
title: "Tests: fetch the two NIST programs of cobaltite-cobol at test time instead of shipping them"
owner: grammar-engineer
state: planned
priority: high
size: M
estimate_h: 1.5
actual_min: 0
progress: 0
started:
finished:
worktree:
branch:
depends: []
claims:
  - crates/cobaltite-cobol/tests/**
  - crates/cobaltite-cobol/tests/data/** (removal of the two NIST programs)
  - docs/{,zh/,ja/}* where the test data is described
evidence: []
commits: []
updated: 2026-12-22 00:48
---

## Brief

User decision 2026-12-22 (relayed): do not ship the two NIST programs ("NOT FOR DISTRIBUTION") in crates/cobaltite-cobol/tests/data. Their tests fetch them at test time from outside, as the other NIST programs are (see how apps/cobaltite-cli/tests/nist.rs gets them), and skip with a printed 'Skipped' when unavailable. Remove the files from the repo (git rm). Keep the Koopa attribution. Whether they come back depends on T0111. EC2 needed (approved for the round). Done = tests naming page IDs where code changes; docs en/zh/ja; commit with trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`; never red. Report in the format of .claude/rules/handoffs.md.

## Time

## Log

- 2026-12-22 00:48 pm: created

## Result

## Notes for others
