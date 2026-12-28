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
progress: 0
---

## Brief

The user asked (2026-12-29) whether examples and program fragments were read where the text of the manuals is unclear. They were not read as a rule: few records in docs/evidence name any. Read the unsettled points again in the examples.

Points: the rows of docs/unspecified-inventory.tsv for Micro Focus (batch tree ../koopa-rs-batch292), not settled for want of a page: numbers, data, calls, files, screens, directives, run time

How: skill evidence-search, "Examples and programs". For each point: the examples found (page, version), what they show (result given, or only the form), and whether the point is settled, narrowed or unchanged. Points that stop valid code or give a wrong result first; group points which one example answers.

Read-only for the repository. Result: `~/.cobaltite/patches/examples/micro-focus.tsv`, one row for a point, with the page and the quoted code. No code, no docs: the PM makes the tasks. A settled point is told with the expected result, so that a test can be written from it.

## Log
- 2026-12-29 04:35 manual-researcher: started; sorting the inventory rows

## Time
- 2026-12-29 04:35 → (open) manual-researcher

## Result
