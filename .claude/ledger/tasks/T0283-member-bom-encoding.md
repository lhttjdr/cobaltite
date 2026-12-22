---
id: T0283
title: "Copybook encoding: a member's own byte order mark sets its encoding (GUID-8D8BB85B); LSP warns on COBALTITE_ENCODING mismatch"
owner: grammar-engineer
priority: high (Japanese; raised 2026-12-23 by the user)
size: S
estimate_h: 1.0
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0283-member-bom
branch: t0283-member-bom
depends: [T0260, T0275]
claims: [cobaltite-cobol member reading, apps/cobaltite-lsp]
evidence: [tasks/T0260-project-encoding-per-copybook.md Result; MF GUID-8D8BB85B]
updated: 2026-12-23
---

## Brief

From T0260 Open: per GUID-8D8BB85B a file's byte order mark overrides SOURCE-ENCODING; a member's own UTF-8 BOM does not yet change its encoding. Implement with tests; and give the LSP the same COBALTITE_ENCODING warning the CLI has.

## Time

## Log

- 2026-12-23 pm: created from T0260 Open.

## Result

## Notes for others
- 2026-12-23 06:50 pm: raised to high (user).
- 2026-12-23 06:55 pm: dispatched from main 4bef3684a.
