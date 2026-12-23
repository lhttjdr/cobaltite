---
id: T0002
title: "analyze: try the programs that tests build with format!"
owner: runtime-engineer
state: running
priority: low
size: M
estimate_h: 1.5
actual_min: 0
progress: 0
started: 2026-12-23 14:16
finished:
worktree: ../koopa-rs-t0002-analyze-test-sources
branch: t0002-analyze-test-sources
depends: []
claims: [apps/cobaltite-cli/tests/analyze_sources.rs (new), tools/, docs/todo.md, docs/ai-loop.md, crates/cobaltite-parser/src/parser.rs (dump hook; unclaimed)]
  - crates/cobaltite-graph/**
evidence: []
commits: []
updated: 2026-12-23 14:16
---

## Brief

todo.md "Analyze on the test sources and on 1,000 programs": the texts that crates/cobaltite-interp/tests and crates/cobaltite-java/tests build with format! from fragments were not analyzed. Assemble them into complete programs (e.g. dump them from the tests) and run `cobaltite analyze` on them; fix any crash or error found, with a test.

## Time
- 2026-12-23 14:16 → (open) runtime-engineer

## Log

- 2026-12-21 pm: entered from docs/todo.md
- 2026-12-23 14:16 runtime-engineer: started in worktree koopa-rs-t0002-analyze-test-sources
- 2026-12-23 14:20 runtime-engineer: dump hook COBALTITE_DUMP_SOURCES in CobolParser::parse (cobaltite-parser/src/parser.rs, claimed by nobody: added to claims); tools/analyze-test-sources.sh written; first EC2 run

## Result

## Notes for others
- 2026-12-23 14:16 pm: dispatched from main 10d348720 (free slot after T0160).
