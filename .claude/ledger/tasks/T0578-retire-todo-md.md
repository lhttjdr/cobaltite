---
id: T0578
title: "Delete docs/todo.md: every open item becomes a ledger task, conclusions go to the docs, doc links fixed"
owner: docs-writer
priority: high
size: M
estimate_h: 3.5
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0578-retire-todo
branch: t0578-retire-todo
depends:
claims: docs/todo.md, docs/zh/todo.md, docs/ja/todo.md, AGENTS.md, README*.md, docs/** links to todo.md, tools/docs-split
---

## Brief

User 2026-12-25: todo.md is abolished and is to be deleted; open work lives only in the ledger. Rules and agent definitions were changed by the PM the same day (.claude/rules/docs.md "Keeping docs current").

1. Go through all items of docs/todo.md (en; zh/ja mirror it). For each, one of:
   - covered by a ledger task (open or done) → note the id;
   - a conclusion or decision, not open work → move it into the proper doc (en/zh/ja), search record into docs/evidence/README.md if any;
   - open work with no task → a proposed task line for the PM (title, priority by .claude/rules/priorities.md, owner kind, evidence path). The PM creates the task files.
2. Write the mapping (item number and short title → task id or doc anchor) into Result first, (only in Result, no new file); T0579 uses it for the code and spec comments.
3. Delete docs/todo.md, docs/zh/todo.md, docs/ja/todo.md. Fix every link and mention of todo.md in docs/**, README*.md, AGENTS.md (lines 87-88: replace with the ledger rule) and tools/docs-split: point to the task id or the doc that now holds the point. `git grep -n 'todo\.md' -- docs README* AGENTS.md tools` must be empty at the end. Code, tests and diagram specs (crates/**, about 1500 references, mostly parser diagram specs) are T0579, not this task.
4. Items 39 and 40 ("待你决定") are decisions for the user: one plain question each for the PM; do not decide them.

Done: mapping in Result; files deleted; no dangling link (run the docs link check if one exists, and `cargo test -p cobaltite-rules --test manual_pages` on EC2); en/zh/ja; committed with the usual trailer, not red.

## Time

## Log

- 2026-12-25 pm: created after the user asked why todo.md and the board are kept in parallel; 22:20 user: abolish and delete. Waits for batch 272 (tips may edit todo.md); T0461 (claims docs/todo.md) will be merged over the deletion.

## Result

## Notes for others
- 2026-12-25 23:14 pm: dispatched, worktree ../koopa-rs-t0578-retire-todo from origin/main ea4d11447.
