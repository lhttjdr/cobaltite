---
id: T0411
title: "Core: a lone LF in a CRLF file is not its own line (sticky line endings) — wrong line numbers, maybe merged comment lines"
owner: runtime-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 0
progress: 0
state: running
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0411-mixed-line-endings
branch: t0411-mixed-line-endings
depends: none
claims: crates/cobaltite-core/src/sources/line_endings.rs and its tests; positions consumers only if needed (state them in the Log first)
---

## Brief

Found by T0407 (tasks/T0407-diag-line-after-copy.md, "Notes for others"): core keeps the first line ending it sees (Koopa behaviour), so in a CRLF file a line ended by a lone LF is not counted as a line; later lines are reported one short, and a comment line may be merged with the next (not yet verified). Source files moved between Windows and UNIX often mix endings. Goal: every line terminator the vendor treats as one ends a line, so line numbers, comment handling and fixed-format columns are right in mixed files. Evidence: what MF (2.3 / later) says about record terminators in source (LF, CR LF; CR alone?) and what ISO says; cite pages, refuse what no page settles under the unspecified policy if needed. Tests: a mixed-ending program whose diagnostic lines and comment lines are right, through check/run/--json. Core change → also COBALTITE_GOLDEN=full golden and -p cobaltite-semantics -p cobaltite-interp; any Koopa-comparison test that relied on the sticky behaviour must be understood, not weakened. Docs if behaviour is documented (en/zh/ja). EC2: ec2.sh t0411-mixed-line-endings '<cmd>' (box up, approved). Commit green with trailer; summary-format report.

## Time

## Log

- 2026-12-25 pm: created from T0407 Notes; dispatched.

## Result

## Notes for others
