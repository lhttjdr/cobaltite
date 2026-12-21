---
id: T0113
title: "Measure the AI edit loop at real size: is reparsing the bottleneck? (red-green tree decision; includes C6 memory)"
owner: grammar-engineer
state: running
priority: high
size: L
estimate_h: 4
actual_min: 0
progress: 0
started: 2026-12-22 01:42
finished:
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0113-reparse-measure
branch: t0113-reparse-measure
depends: []
claims:
  - tools/ai-loop/**
  - docs/{,zh/,ja/}ai-loop.md: a measurement section
  - docs/{,zh/,ja/}performance.md: a section
  - docs/todo.md: Language server (red-green tree) item
evidence: []
commits: []
updated: 2026-12-22 01:42
---

## Brief

User decision 2026-12-22 (relayed): decide the red-green tree from measurements. Use the drill in tools/ai-loop (docs/ai-loop.md) on Micro Focus and Pro*COBOL programs of real size; simulate frequent edits (small patches to whole-paragraph replacements) on several files, as many agents would. Time each cycle split into: lexing + copybook expansion; parsing, with how much cobaltite_core::kept reuses; the semantic model; CFG/DFD export and the incremental index (changed/removed); check/run/test. Also measure parser memory at real size (absorbs T0005, C6). Done: a table of where the time goes and a recommendation: red-green tree, incremental semantics/export, or nothing; conclusion in todo.md "Language server" (then moved to docs once decided). EC2 needed: ASK THE PM FIRST — the user must approve the start for this task. Done = tests naming page IDs where code changes; docs en/zh/ja; commit with trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`; never red. Report in the format of .claude/rules/handoffs.md.

## Time
- 2026-12-22 01:42 → (open) grammar-engineer

## Log

- 2026-12-22 00:48 pm: created

- 2026-12-22 01:42 pm: user approved the EC2 measurement; dispatched (agent creates its worktree)

- 2026-12-22 01:42 grammar-engineer: started; worktree created from main 32e6d1643; reading tools/ai-loop, docs/ai-loop.md

## Result

## Notes for others
