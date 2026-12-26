---
id: T0693
title: Micro Focus - FILETYPE"21" accepted; only indexed files of RM format are refused, at OPEN (split a)
state: planned
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.6
actual_min: 0
progress: 0
depends: [T0690]
---

## Brief

By GUID-8F9ACEE9 and GUID-D5474B13, DIALECT"RM" makes only indexed files RM format; sequential, line sequential and relative files keep the formats of the File Handler unless extfh.cfg has INTEROP=RM. sjz1742952238557 is worded for all files: record the conflict. Brings the evidence text and the pages of T0687 into the repo.

Evidence: tasks/T0687-rm-file-formats-research.md, Result. Tests name the page IDs; docs in three languages.

## Time

## Log

- 2026-12-26 17:26 pm: created from the split of T0598.
