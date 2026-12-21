---
id: T0106
title: "reference/: README rows and SHA256SUMS lines for the PDFs saved by this round's research tasks"
owner: manual-researcher
state: running
priority: high
size: S
estimate_h: 0.5
actual_min: 0
progress: 0
started:
finished:
worktree: ../koopa-rs-t0106-reference-registration
branch: t0106-reference-registration
depends: []
claims: [reference/README.md, reference/SHA256SUMS]
  - reference/README.md
  - reference/SHA256SUMS
evidence: []
commits: []
updated: 2026-12-22 01:03
---

## Brief

Research tasks save manuals into the main checkout's reference/ (git-ignored) but may not touch README.md/SHA256SUMS while others do. After batch 188 is pushed, on a branch from main: add README rows and SHA256SUMS lines (sorted, same format) for every file listed under "Notes for others" of T0066 (reference/hitachi/3000-3-d55-a0.pdf, 3000-3-d70-50.pdf; hashes and URLs there), and of T0063 (reference/micro-focus: visual-cobol-11.0-ja 7 pages, visual-cobol-12.0-en 26, enterprise-developer-12.0-en 236, new folder vcedmessages-12.0-en; each folder has a sources.tsv), T0069 if any. T0070 registered its own 13 pages in its branch. Verify each hash against the file; recompute the line of reference/micro-focus/visual-cobol-12.0-en/sources.tsv (extended by T0063 after T0070 hashed it). T0071/T0072 (other session) register their own files; T0104 later. One commit, trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`. No EC2. Report in the format of .claude/rules/handoffs.md.

## Time

## Log

- 2026-12-22 00:04 pm: created; waits for batch 188 and the end of T0063/T0069/T0070

- 2026-12-22 00:51 pm: also register the reference pages fetched by T0063 (see tasks/T0063-openesql-odbc.md)

- 2026-12-22 01:03 pm: dispatched; worktree from main 86b95394a. Also register T0107's 12 files in reference/ibm (tasks/done/T0107-*.md Notes) and T0071's 22 ED 11.0 ja pages in reference/micro-focus/enterprise-developer-11.0-ja/ (tasks/done/T0071-*.md). T0104 waits for this.

## Result

## Notes for others
