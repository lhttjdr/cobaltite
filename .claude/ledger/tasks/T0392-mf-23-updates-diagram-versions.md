---
id: T0392
title: "MF diagrams: 2.3U1/2.3U2 as versions, settle their differs rows"
owner: grammar-engineer
priority: high
size: M
estimate_h: 2.5
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0392-mf-23-diagram-versions
branch: t0392-mf-23-diagram-versions
depends: T0389, T0386 merged
claims: crates/cobaltite-parser/tests/diagrams (mf, diagrams.rs)
---

## Brief

Add 2.3U1 and 2.3U2 to VERSIONS of tests/diagrams.rs (dialect versions come with T0389). Settle the 23+36+36 rows of mf-ja-editions-differs.tsv for them: @version files or image: lines for the SERVICE/JVM pictures missing in 2.3U2 and the three pictures with different bytes (GUID-5654E958, GUID-63DF25DD, HRLHLHPDF605IMG). Regenerate the overview.
Source: T0386 Result (tasks/T0386-mf-ja-editions-coverage.md, "Proposed split"), mf-ja-editions-differs.tsv, tools/mf-manuals/ja-editions-directives.tsv.

## Time
- 2026-12-25 00:34 → (open) grammar-engineer

## Log

- 2026-12-24 pm: created from T0386's proposed split.

## Result

## Notes for others
