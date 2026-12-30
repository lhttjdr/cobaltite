---
id: T1287
title: T1156 slice 2a: shared-storage rest, first slice
short: 共享存储重叠判定：第 2a 片
state: running
priority: high
size: S
estimate_h: 4.5
actual_min: 43
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1287
branch: t1287
depends: [T1156]
claims: []
progress: 85
commits: [5fe8e5db4, 6f7d9ed70, 8e8799fe0, cba3b2a78, 3e6c5ad06]
batch: 306
---

## Brief

First slice of T1156 (root: one overlap judgement everywhere). Brief: studies/T1156.md section 7 slice 2a and Checked; design page design/shared-storage.md section 12; PM decisions D1(a) all remaining slices, D2 split, D3(a) as cobc by the rule, D4 follow the run (IBM keyed SAME AREA one storage), D5 SHS rows from 151, D6 RM TRAILING is T1204. Neighbours merged in batch 302 (T0048, T1242/T1203, T0948, T1070/T1196/T1211); T1268/T1187/T1271 in items 2b/3/4/5/7/8 wait for their merges.

## Log
- 2026-12-31 08:25 committed 3cdf3e9c0; selected SHS cases green (66/67 then SHS-159 after probe fix 2/2); precheck running in pool.
- 2026-12-31 08:33 precheck1: check/clippy/rules ok; results FAILED only because Changed-results line began with "- " (not parsed); 68 IBM programs messages changed (URR061 what text). Amended message 3e6c5ad06 (line at column 0, names IBM, MF); precheck2 running.
- 2026-12-31 08:22 design probe fix: design/probes/shared-storage/subpat.cbl had VALUE on redefining CC, refused on current tree (4d176f269); removed VALUE (row SHS-159 expected unchanged). First pool runs: uses.rs ok, design_cases+unspecified ok, guide test ok (79 s), 66/67 selected cases ok, shs-159 rerun queued.
- 2026-12-31 08:25 code written: shared.rs Tally cross-phrase + IBM item-region + dedup, overlaps.rs IBM check branch, texts (ids/run.toml/Unspecified/java/overlaps), docs en/zh/ja (overlapping-operands new section + title/opening/Which, unspecified 1130, json, compat README/execution, README index), cases shs-015..170 (67 added), tsv rows ok, uses.rs 3 check cases, arithmetic guide test extended; docs 11/11 local; pool build/test started.
- 2026-12-31 08:01 round 2 return fixed: model.py rewritten for patterns + BEFORE/AFTER regions (SHS-166/167 PP-CC, SHS-168 QQ-DD then PP-SS, SHS-170 no pair), full warning reached 1 times line in log, header 015..170; SHS-157/158/159/161 compiled/java read; design/shared-storage.md line 3 guide link new title and uses.rs three cases wording; cause line in design.tsv; docs 11/11; commit cba3b2a78; gate resubmitted.
- 2026-12-31 07:55 design review returned 8 findings; fixed: told corrections (overlapping-operands title/opening/Which, unspecified-behaviour:1130 en/zh/ja, ids.rs:124, overlaps.rs doc, run.toml/Unspecified, json, compatibility), IBM p.387 wording/6.5 p.394, Tally-only dedup, function item skip, rows SHS-162/163 check read + semantics test cases named, SHS-164 removed (NUM-569/570), new probes and rows SHS-165..170, matrix/log/design.tsv redone; docs 11/11; commit 8e8799fe0; gate design resubmitted.
- 2026-12-31 07:35 PM correction: read IBM 6.4 LR PDF p.387 exact sentence, checked 6.5 PDF p.394 unchanged; added IBM-only TALLYING identifier-4 vs identifier-1 pair, check branch, rows SHS-162..164 and probes ibm-before/ibm-same/ibm-conv/ibm-conv6; MF stays without that pair.
- 2026-12-31 07:40 committed 6f7d9ed70 on t1287; gate design resubmitted; docs tests 11/11; proof whole.
- 2026-12-31 07:18 internal-designer: began loop 1 (design only, slice 2a); read T1156 study/points, design/shared-storage.md section 8/12, cases 015-019/072-090, code shared.rs/held.rs/semantics overlaps.rs, engines and guide; re-measured in1/ins3/ga1/in4/in5 and 10 new probes on main 3355bb4ed.
- 2026-12-31 07:30 internal-designer: design/shared-storage.md section 8/12 extended for slice 2a; cases/shared-storage.tsv rows SHS-015/016/079/088/089 updated and SHS-151..161 added; 12 probe programs added; selfcheck matrix 62 lines, T1287-points (derived P1-P2 from T1156-points), design.tsv proof whole, rule-against-rows.log model and today runs; docs tests 11/11.
- 2026-12-31 07:35 internal-designer: committed 5fe8e5db4 on t1287; gate design submitted (submitted as small because study is open).

## Time
- 2026-12-31 08:04 → (open) runtime-engineer
- 2026-12-31 07:18 → 08:01 internal-designer (43 min)

## Result
Design of slice 2a: commits 5fe8e5db4, 6f7d9ed70, 8e8799fe0 on t1287 (design/shared-storage.md, design/cases/shared-storage.tsv, design/probes/shared-storage). Rows SHS-015,016,079,088,089,151-163,165-170; matrix selfcheck/T1287-matrix.tsv; proof whole; rule-against-rows.log model and today runs; docs 11/11. No product code. Affected by design: MF/IBM programs where a pattern or BEFORE/AFTER text of one phrase shares storage with a counter of another phrase stop URR061 (in1/ins3 40, ga1 44, new probes); unguaranteed warns and keeps old value; valid distinct items, two counters sharing storage, GC/ISO/RM unchanged; check already tells, lint/graph unchanged. Guide changes specified (overlapping-operands en/zh/ja).

## Notes for others
