---
id: T0566
title: "GUID-0B8BD1F7 claims MF 9.0, but the Japanese 9.0 page draws the 12.0 picture: move 9.0 to the @12.0 spec"
owner: grammar-engineer
priority: medium
size: S
estimate_h: 1.5
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0566-gufid-spec
branch: t0566-gufid-spec
depends: T0394
claims: crates/cobaltite-parser/tests/diagrams/mf/*0B8BD1F7*, crates/cobaltite-parser/tests/diagrams/lists/old.tsv, crates/cobaltite-parser/tests/diagrams.rs (MF_COVERAGE 9.0, MF_STRICT MF:22), docs/{,zh/,ja/}dialects/compatibility/README.md, syntax-diagrams overview
---

## Brief

Found by T0394 (task log entry 20:07, tasks/T0394-mf-ja-2x-diagram-rows.md): the Japanese 9.0 page GUID-CF8F85BD draws GUID-CF0C407E (the 12.0 picture, arithmetic-expression after SIZE) where GUID-0B8BD1F7 claims 9.0. Do the fix described there: @12.0 spec gets `9.0 12.0` plus an `image:` line; main spec becomes 3.0-8.0 10.0-11.0; a row in lists/old.tsv; drop the 4 MF:22 known lines; update the pinned numbers in diagrams.rs; regenerate the overview (COBALTITE_WRITE_OVERVIEW=1) and the compatibility tables en/zh/ja. Parser behaviour does not change. Done: `cargo test -p cobaltite-parser --test diagrams` green, 0 warnings, committed.

## Time

- 2026-12-25 22:07 → (open) grammar-engineer

## Log

- 2026-12-25 pm: created from the T0394 report.

## Result

## Notes for others
- 2026-12-25 22:07 pm: dispatched, worktree ../koopa-rs-t0566-gufid-spec from origin/main.
