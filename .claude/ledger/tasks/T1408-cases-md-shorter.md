---
id: T1408
title: "Docs: cases.md as about 120 questions grouped by dimension"
short: "文档：漏掉的情况清单从 700 行缩到约 120 个问题"
state: running
updated: 2027-01-01 13:22
priority: high
size: S
estimate_h: 2
owner: -
depends: []
after: []
claims: []
kind: docs
batch: -
phases: [tool]
sprint: 2027-01-01
commits: [740a39f859848b774fede312756d1739fcf1acea]
actual_min: 3
progress: 100
---

## Brief

- Retrospective of 2026-12-31, "Remove": 705 lines and 108 KB which every agent reads; first passes did not rise with its length. Single cases stay in returns.tsv. The bar of the review stays.

## Log
- 2027-01-01 13:19 docs-writer: started; read cases.md whole (707 lines, 108 KB), review.py and references; worktree /home/demo/Workspaces/koopa-rs-t1408 on branch t1408
- 2027-01-01 13:21 docs-writer: rewrote cases.md (707 lines, 108.9 KB → 176 lines, 34.6 KB, 121 questions) in the five existing section headings, questions grouped by dimension (###); no T id or date kept; dropped one-off examples (remain in returns.tsv and task Logs); kept every general question and all missed-twice themes (main's value beside each row, all callers of shared code, remedies tried exactly, guide with tested example, refusal at its place, control that turns a row red); commit 740a39f859 on t1408
- 2027-01-01 13:22 docs-writer: local-run.sh docs → docs_contents 3/3, manual_pages 3/3 (no doc cites cases.md; design/README only names the path; review.py inserts by the five headings, kept unchanged)

## Time
- 2027-01-01 13:19 → 13:22 docs-writer (3 min)

## Result

Done: `.claude/skills/task-work/cases.md` cut from 707 lines / 108.9 KB to 176 lines / 34.6 KB (121 questions) by dimension, in the five existing section headings (Common, Files and locks, SQL and PL/SQL, Rules, directives, grammar, Tools and tests) with `###` groups.

Kept as questions: every general question of the old lines and all themes missed twice — main's binary result beside each row and in both directions; every caller of a shared predicate/helper/field/list; every dimension (dialect, release, format, section, statement form, operand kind, ways run/compiled/Java/check/lint/graph); refusals tested at their place with their own words; remedies tried exactly as written in each refused form and each way; a rule switched off once turning a row red (control), old binary on valid look-alikes; the guide's words with a tested example and all tables/messages/ids updated; pages opened before cited and the search before "no page tells".

Dropped on purpose: all ledger task ids and dates, and one-off concrete examples tied to single returns (they stay in `.claude/ledger/returns.tsv` and task Logs). Some short generic examples remain (WRITE beside WRITE FROM, IN/BETWEEN/CASE/LIKE, PERFORM VARYING, DFHEIBLK, etc.).

Tests: `tools/dev/local-run.sh /home/demo/Workspaces/koopa-rs-t1408 docs` → docs_contents 3/3, manual_pages 3/3.
Docs: `.claude/skills/task-work/cases.md` only; section headings unchanged so `review.py "Section: line"` still works; no doc or agent file cited a removed section name.

## Notes for others
