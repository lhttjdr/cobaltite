---
id: T0431
title: "Quoted DBCS literal: LENGTH/BYTE-LENGTH at MF <=15; operand flag for the 6.1 note"
owner: runtime-engineer
priority: medium
size: S
estimate_h: 0.5
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: [T0428]
claims: []
---

## Brief

After T0428 merges: test FUNCTION LENGTH and BYTE-LENGTH of a quoted DBCS-only literal at MF levels <=15 and from 2.1 (white paper 6.1). Replace the source-text scan has_quoted_dbcs_literal (crates/cobaltite-ir/src/national.rs) with a flag set by old_nchar_literal on the operand, so the note does not appear for abbreviated/concatenated relations (IF A = N"x" OR "日本", "日" & "本"). Source: tasks/T0428-dbcs-quoted-literal-alnum.md (Log 04:29).

## Time

## Log

- 2026-12-25 04:25 pm: created from the T0428 re-review.

## Result

## Notes for others
