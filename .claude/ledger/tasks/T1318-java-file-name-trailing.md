---
id: T1318
title: Java keeps spaces and a null at the end of a file name
short: Java：文件名末尾的空格和空字符没去掉
state: merge-queue
priority: high
size: S
estimate_h: 1.5
owner: -
worktree: /home/demo/Workspaces/koopa-rs-t1318
branch: t1318
depends: []
claims: []
progress: 100
batch: 309
---

## Brief

Found by T1298 (FILES-1371q, 1371u, branch t1298). ASSIGN to a literal or item 'stdout ' becomes a file of that name and z'stdout' stops at OPEN in Java, where run writes to the standard output. Look at every place where Java takes a file name (OPEN, DELETE FILE, CBL_ routines, SORT).

## Log

- 2026-12-31 23:44 after return 1, words only: 4ce95ca0f6. Hitachi is not affected; the rows of the table name their dialects, tried with Java of main (selfcheck/T1318-logs/earlier-java-of-main.log). With 308 and after-t1298.patch FILES-1219, 1232, 1233, 1460, 1462, 1488, 1489 are green (on-308.log). At that join append the ends of file_cases.txt, files.tsv and evidence README one behind the other: a union merge mixes the cases.

- 2026-12-31 22:03 code of slice b: 288f72a7ee, precheck ok (808 s: 46, 73, 56 passed). Where it stands: slice b submitted for review; slice c (graph) and T1317 not begun. At the join with 308: union of the ends of file_cases.txt, files.tsv and evidence README; then selfcheck/T1318-logs/after-t1298.patch (the cut for LPT1). Trial of that in koopa-rs-t1318-on308.

- 2026-12-31 21:16 code of slice b in koopa-rs-t1318 (main with 307): constructor, 55 programs of FILES-1460 to 1489, guide, evidence, design written; the cut of LPT1 is only in t1298 (308), not on this tree.

- 2026-12-31 20:44 design, after return 1: 8db33565f2, submitted: mv -n, the rule of Hitachi in the graph (GRF-154, tried on the tree of main), no N literal in GRF-148, the probe names FILES-1460. Slice b is unchanged. Guide: selfcheck/T1318-logs/guide.patch and guide-graph.patch.

- 2026-12-31 20:18 design: 6d2fa91f8e, submitted, two slices. Slice 1: design/files.md "The end of the name of a file in Java", FILES-1460 to 1489, one cut in the private constructor of CobolFile; closes T1210. Slice 2: design/graph-and-dataflow.md "The name of a file in a literal", GRF-147 to 155, one function file_name_in in semantics, asked by the graph and FIL003. The search on the end of a name is in docs/evidence/README.md, without a web search (no tool, no browser). Against D13 of the study: DD_MYF is not found for "myf" by run either.
- Where it stands: committed in t1317: design only. Guide text not applied: en2, zh2, ja2.md and guide-graph.patch in selfcheck/T1318-logs. FILES-1488 (Hitachi) needs a tree with main, where cutAsWritten is; shown equal by a model (hitachi-model.log). Next: design-reviewer.

- 2026-12-31 19:25 pm: study passed. Yes: IBM and ISO 1985 change with T1317 (a constant which is taken must have its value everywhere). Three slices: (a) T1317 with VARYING TO n; (b) T1318 slice 1 with T1210; (c) T1318 slice 2, the graph. Branch t1317 is at the tip of t1298 (a42f9715c); it goes into the delivery after 308 or, when ready, with it.

- 2026-12-31 19:21 feasibility: PASS, section 9 of the study; points in selfcheck. Programs and trial: ~/.cobaltite/scratch-moved/T1317/feas.

- Decisions of the PM (2026-12-31 18:41): D1: the graph is slice 2, EXTERNAL in found.md; D2 yes: T1210 is closed with it; D3: Java follows run now; the end-of-name rule by the pages is searched as a point of the design (evidence-search), what is not settled is told.

- 2026-12-31 18:40 study: studies/T1318.md. One root, the literal at java/src/files.rs:458; an item is right today. T1210 is the same root. Graph and EXTERNAL read the literal uncut too. Programs: ~/.cobaltite/scratch-moved/T1317.

## Time

- 2026-12-31 18:21 → 2026-12-31 18:40 task-investigator, study of T1317 and T1318 together
- 2026-12-31 19:25 → 2026-12-31 20:18 internal-designer, design of T1317 and T1318 together

- 2026-12-31 21:16 → 2026-12-31 22:03 java engineer, code of slice b (47 min, much of it waiting for machines)

## Result

Slice b: one cut in the private constructor of CobolFile (`Cobol.trimmedEnd`). FILES-1460 to 1489 (55 programs) run in run, compiled and Java; FILES-1486 stays a defect, refused. T1210 is closed by FILES-1465, 1467, 1470.
Affected: translated Java programs with spaces or x"00" at the end of a literal in ASSIGN or VALUE OF FILE-ID; docs/using/other-results.md, "Spaces at the end of a file name in Java".

## Notes for others
- 2027-01-01 00:09 pm: unit passed; slices a and b go with delivery 309, slice c is T1382. T1210 is closed with it.
