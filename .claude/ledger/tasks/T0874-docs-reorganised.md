---
id: T0874
title: Docs reorganised - user docs apart from design and evidence, long pages split, the long paragraphs broken up
short: 文档整理
state: todo
priority: high
owner: docs-writer
size: L
estimate_h: 5.0
actual_min: 0
progress: 0
depends: [T0717, T0718, T0873]
kind: docs
phases: [research, write, review]
---

## Brief

Raised by the user on 2026-12-29. Measured that day (English): 66 pages, 646 000 words, each also in zh and ja: dialects 237 000, evidence 161 000, using 120 000, execution 45 000, ai 27 000, translation 26 000. Nine pages have over 20 000 words. unspecified-behaviour.md has 160 task ids, evidence/micro-focus.md 141, the inventory 317.

1. Plan first: a table page by page: reader (user, developer, evidence), keep, split, move to design/, merge, shorten. No text changes yet.
2. T0717 and T0718 (conclusions only, no ids) as part of the same passage over each page, so that a page is touched once.
3. A user page answers what to do in the first screen; tables per version stay the single source and are not repeated in prose.
4. Links, anchors, manual_pages and the tests that read docs stay green; a script checks links.

Runs alone, right after a batch is merged and before new worktrees, as nearly every branch edits docs.
Decided by the user on 2026-12-29: the evidence is kept in English only. Remove docs/zh/evidence and docs/ja/evidence; about 60 zh and ja pages link there: point them to docs/evidence and its English anchors; tests/docs_contents.rs asks for the same list of pages in each language: except evidence.

## Time

## Log

## Result

## Notes for others

Places where the docs disagree with the code (T0873, 2026-12-29): docs/unspecified-behaviour.md says that translated Java carries `Policy::resolved`, which no product code calls, and has task ids and lists of open work; docs/execution/semantic-rules.md, "When rules are missing", is out of date for `run` and `java`; `compile` refuses an accepted UCA001 "as they cannot give its warning", though compiled programs tell such warnings when they end (look at the code first: this may be a refusal to lift).

What the user docs do not name yet (docs check of batch 292, 2026-12-29); each is a `defect` or `unsettled` row of design/cases/files.tsv, so the page says "not yet" until it is corrected:

- `OPEN INPUT ... REVERSED` (FILES-033, 034), `DELETE FILE` (FILES-051), `START ... WITH SIZE` (FILES-158), `SUPPRESS WHEN` of an alternate key (FILES-166).
- Status 9/009, a folder which is not there: FILES-039, 282, 283; unsettled beside 35: FILES-281.
- Status 9/021, a folder in place of a file: FILES-037; a file which may only be read, unsettled beside 37: FILES-296, 299, 300; indexed: FILES-301 (defect).

## Added by the PM

docs/ai/graph-export/units.md: the example of the manifest has format 9 and the text says 12; `FORMAT` is 21 after batch 291.
- 2026-12-30 04:24 pm: takes over T0031 (tasks/done/T0031-docs-translations.md): Its method is obsolete (translations go with each commit); what is behind in content is met when T0874 rewrites the docs.
- 2026-12-30 04:28 pm: takes over T0717 (tasks/done): grep of task ids in docs/dialects, using, execution, translation, ai, unspecified-behaviour.md: 0
- 2026-12-30 04:28 pm: takes over T0718 (tasks/done): docs/evidence 416 ids, inventory 309, reference/README.md 182; no test for ids in rules/tests
- 2026-12-30 04:28 pm: takes over a line of found.md: C | 2026-12-30 | docs, wording and history | about 350 lines with task ids or dates in docs/evidence (5 files) and docs/unspecified-inventory.tsv; zh uses 图像, 图片 and PICTURE, 组项 and 集团项 side by side; two old anchors in the frozen zh and ja evidence README | docs check of 297a | 1 | with the reorganisation of the docs
