---
id: T0874
title: Docs reorganised - user docs apart from design and evidence, long pages split, the long paragraphs broken up
short: 文档整理
state: planned
priority: high
owner: docs-writer
size: L
estimate_h: 5.0
actual_min: 0
progress: 0
depends: [T0717, T0718, T0873]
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

## Added by the PM

docs/ai/graph-export/units.md: the example of the manifest has format 9 and the text says 12; `FORMAT` is 21 after batch 291.
