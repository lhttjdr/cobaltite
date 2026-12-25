---
id: T0578
title: "Retire docs/todo.md: every open item becomes a ledger task, the rest goes to the docs"
owner: docs-writer
priority: high
size: M
estimate_h: 3
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: batch 272 merged
claims: docs/todo.md, docs/zh/todo.md, docs/ja/todo.md, AGENTS.md, README links to todo.md
---

## Brief

User 2026-12-25: open work lives only in the ledger; todo.md and the board must not be kept in parallel. Rules and agent definitions were changed by the PM the same day (.claude/rules/docs.md "Keeping docs current").

1. Go through all 77 items of docs/todo.md (en; zh/ja mirror it). For each, one of:
   - already covered by a ledger task (open or done) → note the id;
   - a conclusion or decision, not open work → move it into the proper doc (en/zh/ja), with its search record in docs/evidence/README.md if any;
   - open work with no task → write a proposed task line for the PM (title, priority by .claude/rules/priorities.md, owner kind, evidence path). The PM creates the task files; do not create them yourself.
2. Replace docs/todo.md (and zh, ja) by a two-line stub that says open work is tracked in the ledger (.claude/ledger/board.md); keep the file so links do not break. Update AGENTS.md lines 87-88 the same way, and any other doc that tells people to add items to todo.md (grep).
3. Items 39 and 40 ("待你决定") are decisions for the user: list them for the PM with one plain question each; do not decide them.

Done: the mapping table (item → task id / doc / proposed task) in Result; stubs in three languages; no conclusion lost (each moved paragraph findable by grep); `cargo test -p cobaltite-rules --test manual_pages` green on EC2 if any page ID moved; committed with the usual trailer, not red.

## Time

## Log

- 2026-12-25 pm: created after the user asked why todo.md and the board are still kept in parallel. Waits for batch 272 (tips may edit todo.md); T0461 (claims docs/todo.md) will be merged over the stub.

## Result

## Notes for others
