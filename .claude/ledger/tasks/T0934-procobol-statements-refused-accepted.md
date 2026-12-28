---
id: T0934
title: Pro*COBOL statements - valid code refused, invalid code accepted
short: Pro*COBOL 语句误拒和误收
state: planned
priority: high
size: M
estimate_h: 4
owner: procobol-engineer
depends: [T0897]
claims: []
progress: 0
---

## Brief

Valid code refused: SELECT_ERROR inline (PST046); a place-holder twice in a dynamic block (PST086); Java, WHENEVER DO PERFORM of a section with several paragraphs (PST008). Invalid code accepted: PST063, 064, 067, 123, 142. Wrong message: PST035 (REPLACE VIEW with --preprocess; try other SQL with REPLACE or COPY too).

Details, programs and pages: "Defects" in tasks/T0897-audit-procobol-statements.md, rows of design/cases/procobol-statements.tsv (branch t0897-audit-procobol). Each row turns from `defect` to `ok` with its test in run, compiled and Java at Oracle Free; docs in three languages where users see it.

## Time

## Log

## Result

## Notes for others
