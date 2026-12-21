---
id: T0110
title: "IBM rest of record area: refusal names the search; RL207A use-check false positive; examine the other NIST stops"
owner: runtime-engineer
state: running
priority: medium
size: M
estimate_h: 2
actual_min: 0
progress: 0
started:
finished:
worktree: ../koopa-rs-t0110-ibm-rest-of-area
branch: t0110-ibm-rest-of-area
depends: [T0107]
claims: [crates/cobaltite-ir/src/undefined.rs, refusal message of the IBM rest-of-area, apps/cobaltite-cli/tests/nist.rs expectations, compatibility.md ~1487 paragraph, todo.md IBM rest-of-area item]
  - crates/cobaltite-ir/src/undefined.rs
  - crates/cobaltite-rules/rules/IBM-run.toml (message only)
  - apps/cobaltite-cli/tests/nist.rs (expected lists)
  - docs/{,zh/,ja/}compatibility.md: rest-of-area paragraph
  - docs/todo.md: The COBOL 85 test suite
evidence: []
commits: []
updated: 2026-12-22 01:25
---

## Brief

From T0107 (tasks/T0107-ibm-rest-of-area-research.md, Result and Notes): no IBM source defines the bytes, so the refusal stays. (1) Make the refusal message name the search and link docs/evidence.md#ibm-rest-of-area; link it from todo.md and compatibility.md (~line 1487). (2) RL207A looks like a false positive of the use check: a group MOVE of 140 bytes into 120 truncates bytes 121–140 (6.4 LR p.405, p.403) and REWRITE writes WRK-SIZE = 120 bytes (p.188); check `uses` in crates/cobaltite-ir/src/undefined.rs, fix with a test naming the pages; RL208A follows. (3) Examine RL209A, IX105A, IX121A, IX217A, RL106A, SQ224A the same way and report which really read undefined bytes. SQ107A and SQ218A–SQ223A really read them inside INFO tests (a user decision is pending: do not change them). EC2 needed (approved for the round). Done = tests naming page IDs where code changes; docs en/zh/ja; commit with trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`; never red. Report in the format of .claude/rules/handoffs.md.

## Time

## Log

- 2026-12-22 00:48 pm: created

- 2026-12-22 01:25 pm: dispatched; EC2 approved by the user for this round; worktree from main

## Result

## Notes for others
