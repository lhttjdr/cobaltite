---
id: T0950
title: Unsettled points read again in the vendor's examples - Micro Focus
short: MF 未定点对照示例
state: running
priority: high
owner: manual-researcher
depends: []
claims: []
size: M
estimate_h: 3
progress: 65
actual_min: 37
---

## Brief

The user asked (2026-12-29) whether examples and program fragments were read where the text of the manuals is unclear. They were not read as a rule: few records in docs/evidence name any. Read the unsettled points again in the examples.

Points: the rows of docs/unspecified-inventory.tsv for Micro Focus (batch tree ../koopa-rs-batch292), not settled for want of a page: numbers, data, calls, files, screens, directives, run time

How: skill evidence-search, "Examples and programs". For each point: the examples found (page, version), what they show (result given, or only the form), and whether the point is settled, narrowed or unchanged. Points that stop valid code or give a wrong result first; group points which one example answers.

Read-only for the repository. Result: `~/.cobaltite/patches/examples/micro-focus.tsv`, one row for a point, with the page and the quoted code. No code, no docs: the PM makes the tasks. A settled point is told with the expected result, so that a test can be written from it.

## Log
- 2026-12-29 04:35 manual-researcher: started; sorting the inventory rows
- 2026-12-29 05:12 manual-researcher: points searched in the examples; second question added (what we refuse in an example): 184 whole programs and 1,298 fragments of the pages parsed, about 970 of them checked for run with the main checkout's binary of 00:53

## Time
- 2026-12-29 04:35 → 2026-12-29 05:12 manual-researcher (37 min)
- 2026-12-29 05:13 → (open) manual-researcher

## Result

`~/.cobaltite/patches/examples/micro-focus.tsv`: 220 rows for points (1 settled, 19 narrowed, 200 unchanged) and 11 rows NEW-… for forms of the examples which we refuse (5 with the result given, 6 narrowed). Not a full pass: 112 registered points and part of the unregistered rows were not searched. "Unchanged" means a search by words in the code blocks, not a reading of every example.
