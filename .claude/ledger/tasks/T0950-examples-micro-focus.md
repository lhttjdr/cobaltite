---
id: T0950
title: Unsettled points read again in the vendor's examples - Micro Focus
short: MF 未定点对照示例
state: ready-to-merge
priority: high
owner: manual-researcher
depends: []
claims: []
size: M
estimate_h: 3
progress: 100
actual_min: 62
---

## Brief

The user asked (2026-12-29) whether examples and program fragments were read where the text of the manuals is unclear. They were not read as a rule: few records in docs/evidence name any. Read the unsettled points again in the examples.

Points: the rows of docs/unspecified-inventory.tsv for Micro Focus (batch tree ../koopa-rs-batch292), not settled for want of a page: numbers, data, calls, files, screens, directives, run time

How: skill evidence-search, "Examples and programs". For each point: the examples found (page, version), what they show (result given, or only the form), and whether the point is settled, narrowed or unchanged. Points that stop valid code or give a wrong result first; group points which one example answers.

Read-only for the repository. Result: `~/.cobaltite/patches/examples/micro-focus.tsv`, one row for a point, with the page and the quoted code. No code, no docs: the PM makes the tasks. A settled point is told with the expected result, so that a test can be written from it.

## Log
- 2026-12-29 04:35 manual-researcher: started; sorting the inventory rows
- 2026-12-29 05:12 manual-researcher: points searched in the examples; second question added (what we refuse in an example): 184 whole programs and 1,298 fragments of the pages parsed, about 970 of them checked for run with the main checkout's binary of 00:53
- 2026-12-29 05:38 manual-researcher: round two: 235 more points; about 2,680 pages of Enterprise Developer 12.0 read from docs-be.rocketsoftware.com with curl (not in reference/); the browser (playwright) could not be started

## Time
- 2026-12-29 04:35 → 2026-12-29 05:12 manual-researcher (37 min)
- 2026-12-29 05:13 → 2026-12-29 05:38 manual-researcher (25 min)

## Result

`~/.cobaltite/patches/examples/micro-focus.tsv`: 455 points (22 settled, 57 narrowed, 376 unchanged) and 18 forms NEW-… (11 settled, 7 narrowed). Round two alone: 235 points (21, 38, 176) and 9 forms.

- Registered points: all covered but USR002, which is not a point of Micro Focus.
- Unregistered rows not covered, as they are about RM, IBM, GnuCOBOL, Pro*COBOL or internal messages: UCA008, UCA011-016, UDT017, UFI003-006, UFI013, URR003, URR004, USQ009-016, USQ018-026, USQ036, USQ040, USQ042, USQ045, USQ048, USQ049.
- "Unchanged" means that the examples searched do not answer the point; not every example of the corpus was read.
- New defect with a wrong result: NEW-JSON-HASH (prefix `#` of a data name in JSON and XML).
- The contents page of Enterprise Developer 12.0 lists 18,464 pages, 1,241 of them in reference/. Rows citing docs-be pages need these pages there before a test can cite them.
