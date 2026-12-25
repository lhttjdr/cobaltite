---
id: T0579
title: "Replace the ~1500 docs/todo.md references in code, tests and diagram specs by ledger task ids"
owner: grammar-engineer
priority: high
size: M
estimate_h: 3
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0579-todo-refs
branch: t0579-todo-refs
depends: T0578
claims: crates/cobaltite-parser/tests/diagrams/** (comments only), crates/**/tests and src comments citing todo.md, crates/cobaltite-grammars/kg/Cobol.kg (comment), generated syntax-diagram overview
---

## Brief

docs/todo.md is deleted by T0578 (user 2026-12-25). About 1500 references remain in crates/** (1492 in crates/cobaltite-parser/tests, mostly "docs/todo.md; the grammar lacks it: …" in diagram specs; a few in cobaltite-rules tests, interp tests, ir/semantics/plsql src, java tests, copybooks licence test, Cobol.kg).

- Replace each with the ledger task id from T0578's mapping (tasks/T0578-…md, Result), e.g. "grammar gap T0464; the grammar lacks it: …". Where no task exists, list the gap for the PM in Result instead of inventing an id.
- If a test asserts the text "todo.md" (check diagrams.rs and rules tests), change the assertion to the new form.
- Regenerate the syntax-diagram overview (.claude/rules/docs.md) and commit the pages.
- `git grep -n 'todo\.md' -- crates apps` empty at the end.

Done: tests of the touched crates green on EC2 (`-p cobaltite-parser --test diagrams`, `-p cobaltite-rules`, the touched test files), no new warnings, committed with the usual trailer.

## Time

## Log

- 2026-12-25 pm: created with T0578.

## Result

## Notes for others
- 2026-12-25 23:35 pm: dispatched from origin/main; mapping in tasks/T0578-retire-todo-md.md Result.
