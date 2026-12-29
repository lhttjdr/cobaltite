---
id: T0031
title: "Bring zh and ja docs up to the English"
owner: docs-writer
state: dropped
priority: medium
size:
estimate_h:
actual_min: 0
progress: 0
started:
finished:
worktree:
branch:
depends: [T0001]
claims:
  - docs/zh/**
  - docs/ja/**
evidence: []
commits: []
updated: 2026-12-30 04:24
---

## Brief

todo.md "Translations of the documentation": each translation names the commit it is up to date with. Translate the English diff since then for every file; keep code blocks, tables and heading counts; check relative links and anchors; no line wraps inside CJK paragraphs; half-width spaces between CJK and Latin/digits/code, none next to full-width punctuation. After T0001, so the cleanup is translated once.

## Time

## Log

- 2026-12-21 pm: entered from docs/todo.md

## Result

## Notes for others
- 2026-12-30 04:24 pm: goes on inside T0874 (backlog check): no page of zh or ja is missing and the number of headings is equal in all (compared today); no page names a commit any more
