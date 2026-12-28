---
id: T0999
title: Graph - the warnings which check gives about reading the source are missing in manifest.json
short: 图：清单里缺少读取源码的警告
state: planned
priority: high
size: S
estimate_h: 2
owner: runtime-engineer
worktree:
branch:
depends: [T0996]
claims: [crates/cobaltite-graph manifest]
progress: 0
batch: 294
---

## Brief

A source with x"00" is warned about by check ("not supported", with its line), and the graph's manifest.json has warnings: [] (T0996). The graph passes on every warning and error which reading, preprocessing and options give; compare the list of check with that of the manifest over tests/compile and testdata in one test. FDCLEAR refused as an option (T0959, point 3) is the same gap on the side of options.

## Log

## Time

## Result

## Notes for others
- 2026-12-29 06:56 pm: refused options are done in T0959 (refused_options of each Program in the manifest, uncommitted). T0999 does the warnings of reading and preprocessing only, and follows that form.
