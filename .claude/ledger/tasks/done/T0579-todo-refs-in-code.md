---
id: T0579
title: "Replace the ~1500 docs/todo.md references in code, tests and diagram specs by ledger task ids"
owner: grammar-engineer
priority: high
size: M
estimate_h: 3
actual_min: 9
progress: 100
state: merged
worktree: ../koopa-rs-t0579-todo-refs
branch: t0579-todo-refs
depends: T0578
commits: [28232469c, 688982378, 90f297e5a]
updated: 2026-12-25 23:45
finished: 2026-12-25 23:45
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
- 2026-12-25 23:48 reviewer: PASS on 28232469c..90f297e5a. Word diff of specs: exactly 1944 docs/todo.md→T0019 (all acucobol, all "the grammar lacks it"), 576 DIALECT todo item→compatibility-notes/diagrams.md (RM/BS2000 refused, lines 193/198), 13→T0487, 2→strict-mode.md (82 images, line 102); all cited tasks exist (T0103 in done/, matches the PARTIAL_OPEN history comment); doc targets hold the points (diagrams.md:342 format 21, coverage.md, oo-micro-focus.md); rules-test change only drops the todo.md exception (file gone in en/zh/ja); comment/reason-string only, no behaviour change; git grep todo.md -- crates apps empty; no (#nn) left.

## Result

Commits in t0579-todo-refs: 28232469c (merge of t0578-retire-todo; the branch depends on it), 688982378 (todo.md refs), 90f297e5a ((#40) -> T0007). `git grep todo.md -- crates apps` empty; no "(#nn)", "todo item" or "todo 40" left in crates/apps.

Mapping: ACU specs T0019; MF 16-18 gaps (POSITION after AT, NOT before >=, PERFORM USING, SET CONTENT) T0487, also dialects.rs; MF 12.0 redrawn images -> compatibility-notes/strict-mode.md; 2.x partial T0488; PARTIAL_OPEN T0103; SET format 21 (Cobol.kg comment) -> compatibility-notes/diagrams.md; coverage -> execution/coverage.md; PCW T0452 + oo-micro-focus.md; Java loop analysis T0030; copybook licence T0583; GnuCOBOL lower-case currency T0022; plsql q T0475/T0008; oracle.rs ORA-01405 T0008; Java PL/SQL interpreter T0007.

Tests (EC2): parser --test diagrams 12/12; cobaltite-rules 191/191; copybooks --test licence 3/3; java --test sql not_yet_are_tests 1/1; cargo check --locked --workspace --tests 0 warnings. Overview regenerated: no content change. Not run: golden full (the only .kg change is one comment line), semantics/interp/NIST (comment-only changes there, compiled by check).

Gap without a task: DIALECT"RM" / "BS2000" support. 574 MF spec reasons cited "the todo item of DIALECT with another value than MF and ANS85", already gone from todo.md before ea4d11447; they now cite compatibility-notes/diagrams.md (refused). A task is needed only if support is wanted.

## Notes for others
- 2026-12-25 23:45 grammar-engineer: for T0578 (docs owner): docs/translation/java.md:161 and docs/{zh,ja}/translation/java.md:79 still say "(#40)" for the PL/SQL interpreter in Java; should be T0007.
- 2026-12-25 23:35 pm: dispatched from origin/main; mapping in tasks/T0578-retire-todo-md.md Result.
- 2026-12-25 23:43 pm: note from T0578 review: crates/cobaltite-java/src/CobolDatabase.java:446 says "(#40)", an old todo item number (not caught by the todo.md grep): replace with T0007. Also grep crates for other "(#nn)" todo numbers.
- 2026-12-25 23:46 pm: 90f297e5a verified (clean, no todo.md left in crates/apps); review dispatched. DIALECT RM/BS2000 → T0592.
- 2026-12-25 23:48 pm: review PASS (ad23cd147881ba532); ready-to-merge at 90f297e5a (batch 274 with T0551, T0578).
- 2026-12-26 00:19 pm: merged in batch 274 (main 321bf9908).
