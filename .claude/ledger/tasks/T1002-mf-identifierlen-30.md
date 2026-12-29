---
id: T1002
title: Micro Focus - IDENTIFIERLEN 30: longer names are cut
short: MF：IDENTIFIERLEN 名字截断
state: running
priority: high
size: S
estimate_h: 3
owner: grammar-engineer
worktree:
branch:
depends: [T0993]
claims: [names in cobaltite-semantics, preprocessing]
progress: 0
batch: 294
---

## Brief

The rows are in design/cases/mf-directive-values.tsv (worktree koopa-rs-t0993-mf-points), corrected by the review in tasks/T0993. Evidence: docs/evidence/micro-focus.md in 9e6393163. Bytes in a UTF-8 source, characters otherwise (GUID-E0DE015B); names in CALL, PROGRAM-ID, EXTERNAL are a registered point.

## Log

## Time

## Result

## Notes for others

### Research, 2026-12-29

Rows: `design/cases/rules-to-code.tsv`, page `design/rules-to-code.md` (branch t0997-mf-research, 85765e506). A row moves with its id into the table of its area, with its case program, when it is coded. MDV-175 to 185; evidence `#mf-names-cut`. Words are cut also in PROGRAM-ID, EXTERNAL, ASSIGN and XML/JSON tags (COBCH1006), literals are not; that it holds for outside names follows, no page says it of them by name. MDV-040 and MDV-150 are too wide and are replaced. New point: only CALL or CANCEL with the whole name of a cut PROGRAM-ID (MDV-177).
