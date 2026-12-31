---
id: T0593
title: "CICS DOCUMENT SYMBOLLIST unescape at kanji bytes in ISO-2022-JP; compiled case for UCI001/UCI002"
owner: runtime-engineer
priority: medium
size: S
estimate_h: 1.5
actual_min: 0
progress: 0
state: todo
worktree:
branch:
depends: T0581
claims: crates/cobaltite-description/src/cics/documents.rs (unescape), apps/cobaltite-cli/tests/compile.rs harness, docs/execution/cics.md
kind: code
phases: [study, design, code, unit]
---

## Brief

From T0581 (tasks/T0581-bms-shown-iso2022.md, Result/Open): (1) documents.rs `unescape` of SYMBOLLIST may split or unescape at kanji bytes & and % in ISO-2022-JP, as web.rs did before T0581 fixed it; check and fix the same way, with a test. (2) No compiled case for UCI001/UCI002: run refuses the mapset while reading the description before printing the "only assumed" rules line, compile prints it first, so the harness sees a difference although both refuse. Make run and compile print the same before the refusal (or nothing before it), then add the case. Docs en/zh/ja.

## Time

## Log

- 2026-12-26 pm: created from T0581's report.

## Result

## Notes for others
- 2026-12-26 00:09 pm: from T0581 review: rename screen_shown_character_across_lines_dfhp3cf (bms.rs:1363): dfhp3cf does not cover screen display; name it as our own display convention (commit bf1938246) and say so in the doc bullet (en/zh/ja).
