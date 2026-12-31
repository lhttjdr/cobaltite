---
id: T1306
title: Graph: EXEC SQL INCLUDE makes no Copybook node and no COPIES edge
short: 流程图缺少 EXEC SQL INCLUDE 引入的 copybook
state: doing
priority: high
size: M
estimate_h: 6
owner: task-investigator
worktree: /home/demo/Workspaces/koopa-rs-t1306
branch: t1306
depends: [T1213]
claims: []
progress: 0
---

## Brief

Found 2026-12-31 beside the review of T1213, tried on the main binary of 12-30 (/home/demo/tmp/incl: src/P.cbl with EXEC SQL INCLUDE HVARS and COPY CVARS): graph.ndjson has a Copybook node and a COPIES edge for CVARS and none for HVARS, and says nothing of it; the DataItem HV has its file but no property copy, CV has one. find copybooks, find copies and the manifest (incremental) have both. The user's indexer reads the graph, and Pro*COBOL code uses INCLUDE everywhere. Also to settle: -INC and ++INCLUDE; an INCLUDE which was not found (found: false, as for COPY); SQLCA and SQLDA; nested INCLUDE and COPY; the line and column of the statement; schema and docs/ai/graph-export (en, zh, ja), changed ids in the incremental lists.

## Log

Decisions of the PM on section 8 of studies/T1306.md (2026-12-31 18:00):
- D1 (b): the edge tells the form (COPY, INCLUDE, -INC, ++INCLUDE), as Pro*COBOL reads their texts differently; one change of the format together with that of T1268 if that raises it too.
- D2 (a): a missing INCLUDE as a missing COPY, one vertex for one missing name.
- D3 (b): found: false for the one without a directive, nothing where the directive says to ignore it.
- D4 (a): an inclusion before a program belongs to the program behind it, one behind the last to the last; the edge says that it stands outside.
- D5 (a): the double id in slice 1. D6 (b): slice 4 (find copybooks, find copies) is a task of its own. D7 (b): a task of its own when A8 holds.
- Code starts on a tree with T1213 (delivery 307).

- 2026-12-31 17:56 task-investigator: study in studies/T1306.md (pages, programs tried in four runs of the pool, readers, neighbours, 9 assumptions, 4 slices, 7 decisions). Size is M, not S: about 6 h against 3. INCLUDE done leaves no node in the tree; -INC and ++INCLUDE leave one which the graph does not read. Beside the brief: wrong `copy` after a COPY of the same book, two COPIES edges with one id, COPY outside a program not told.
- 2026-12-31 17:56 task-investigator: one trial (places in messages of run, ir and Java) not run: the pool machine i-0cf5d474bea9efec0 has 5 GB free. Own folder there removed.
- 2026-12-31 18:13 feasibility-checker: study passed (section 9). A5 proved without a node in the tree; A8 proved and worse: Java refuses a member which is included twice. Cut: `copy` from the token first, then vertex and edge; D7 as a task of its own. Review points: selfcheck/T1306-points.md. Trial code taken out of the worktree, nothing committed.

## Time

- 2026-12-31 17:47 → 17:57 task-investigator (10 min)
- 2026-12-31 18:02 → 2026-12-31 18:13 feasibility-checker (from the first trial file; 11 min)

## Result

Study: studies/T1306.md. Trials: /home/demo/.cobaltite/scratch-moved/T1306/trials/.

## Notes for others
