---
id: T0425
title: "LSP hover and GUI inspector show layouts at versions whose storage rules are unchecked"
owner: runtime-engineer
priority: medium
size: S
estimate_h: 1.0
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0425-lsp-gui-storage-unchecked
branch: t0425-lsp-gui-storage-unchecked
depends: T0415
claims: apps/cobaltite-lsp/src/analysis.rs, apps/cobaltite-gui/src/inspector.ts
---

## Brief

After T0415, the CLI refuses layouts at versions not in cobaltite_rules::STORAGE_CHECKED and `check` warns (check.dialect.storage-unchecked). The LSP hover (apps/cobaltite-lsp/src/analysis.rs:338) and the GUI inspector (apps/cobaltite-gui/src/inspector.ts:217) still show layouts from the dialect's rules there. Mark or withhold them the same way, with tests; remove the todo.md item T0415 added.

## Time

## Log

- 2026-12-25 pm: created from T0415 re-review must-fix 3.

## Result

## Notes for others
- 2026-12-25 05:03 pm: dispatched (user: medium too, code first). Box is down; each start needs user approval via the PM. When only tests are left write "waiting for box" in the Log and report.
