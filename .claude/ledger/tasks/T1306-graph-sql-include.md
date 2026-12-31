---
id: T1306
title: Graph: EXEC SQL INCLUDE makes no Copybook node and no COPIES edge
short: 流程图缺少 EXEC SQL INCLUDE 引入的 copybook
state: todo
priority: high
size: S
estimate_h: 3
owner: -
worktree:
branch:
depends: []
claims: []
progress: 0
---

## Brief

Found 2026-12-31 beside the review of T1213, tried on the main binary of 12-30 (/home/demo/tmp/incl: src/P.cbl with EXEC SQL INCLUDE HVARS and COPY CVARS): graph.ndjson has a Copybook node and a COPIES edge for CVARS and none for HVARS, and says nothing of it; the DataItem HV has its file but no property copy, CV has one. find copybooks, find copies and the manifest (incremental) have both. The user's indexer reads the graph, and Pro*COBOL code uses INCLUDE everywhere. Also to settle: -INC and ++INCLUDE; an INCLUDE which was not found (found: false, as for COPY); SQLCA and SQLDA; nested INCLUDE and COPY; the line and column of the statement; schema and docs/ai/graph-export (en, zh, ja), changed ids in the incremental lists.

## Log

## Time

## Result

## Notes for others
