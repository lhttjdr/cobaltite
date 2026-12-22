---
id: T0177
title: "Variable format not cut at column 250; IBM 'literal with multibyte characters cannot be continued' not enforced"
owner: runtime-engineer
priority: medium
size: S
estimate_h: 0.8
actual_min: 0
progress: 0
state: running
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0177-varfmt-col250
branch: t0177-varfmt-col250
depends: [T0175]
claims: [crates/cobaltite-cobol/src/sources/program_area.rs]
evidence: [SC28-3117-01 p. 48; cobc 3.2 measurement (T0172 Result)]
commits: []
updated: 2026-12-22
---

## Brief

From T0175 Notes: (1) variable format is not truncated at column 250 (cobc ignores text after it; check MF/IBM manuals for variable-format line length per dialect, then apply per dialect with tests); (2) IBM SC28-3117-01 p. 48: a literal containing multibyte characters cannot be continued — refuse with that page (check Enterprise COBOL SC27-8713-03 too). Start after T0175 merges.

## Time

## Log

## Result

## Notes for others
