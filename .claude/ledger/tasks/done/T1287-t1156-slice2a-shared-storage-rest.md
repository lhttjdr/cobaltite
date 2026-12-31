---
id: T1287
title: T1156 slice 2a: shared-storage rest, first slice
short: 共享存储重叠判定：第 2a 片
state: merged
priority: high
size: S
estimate_h: 4.5
actual_min: 131
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1287
branch: t1287
parent: T1156
depends: [T1156]
claims: []
progress: 100
commits: [5fe8e5db4, 6f7d9ed70, 8e8799fe0, cba3b2a78, 3e6c5ad06]
batch: 306
kind: code
phases: [study, design, code, unit]
updated: 2026-12-31 18:02
---

## Brief

First slice of T1156 (root: one overlap judgement everywhere). Brief: studies/T1156.md section 7 slice 2a and Checked; design page design/shared-storage.md section 12; PM decisions D1(a) all remaining slices, D2 split, D3(a) as cobc by the rule, D4 follow the run (IBM keyed SAME AREA one storage), D5 SHS rows from 151, D6 RM TRAILING is T1204. Neighbours merged in batch 302 (T0048, T1242/T1203, T0948, T1070/T1196/T1211); T1268/T1187/T1271 in items 2b/3/4/5/7/8 wait for their merges.

## Log

- 2026-12-31 18:02 pushed with delivery 306 (main 73113778d).
- 2026-12-31 09:33 unit loop on 3e6c5ad06 in pool: selected shared_storage_cases 67/67 (3 ways), guide 1/1, arithmetic_cases 18/18, semantics uses 53/53, cobaltite-rules full crate all pass (incl docs_contents/manual_pages/design_cases 11), precheck log 08:54 ok 525 s; distinct logs tests.log, unit.log, suites.log, unit-cases/guide/arithmetic/uses/rules.log; branch not rebased (origin/next 18 ledger commits ahead, no diff on touched files).
- 2026-12-31 08:59 precheck2 on 3e6c5ad06: ok (525 s), block `commit ok, text ok, check ok, clippy ok, rules ok, results ok, tests ok`; logs in selfcheck/T1287-logs (tests.log selected SHS cases 67/67, unit.log semantics uses + rules, suites.log docs 11/11, precheck.log).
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
- 2026-12-31 08:04 → 08:59 runtime-engineer (55 min)
- 2026-12-31 08:59 → 09:32 runtime-engineer (33 min)
- 2026-12-31 07:18 → 08:01 internal-designer (43 min)

## Result
Code of slice 2a: design commits 5fe8e5db4, 6f7d9ed70, 8e8799fe0, cba3b2a78 and code commit 3e6c5ad06 on t1287. IR pairs for INSPECT TALLYING: item, every pattern, BEFORE and AFTER text of every phrase with every counter of the statement, asked once; IBM only item with BEFORE/AFTER text (p. 387); check IBM pair in semantics/overlaps.rs; texts and docs en/zh/ja (overlapping-operands new section + title/opening/Which, unspecified 1130, json, compatibility README/execution, README index); cases SHS-015,016,079,088,089,151-163,165-170; probe subpat.cbl without VALUE on redefining CC. Precheck 3e6c5ad06: ok (525 s), all steps ok; selected cases 67/67, guide test ok, uses.rs ok, docs 11/11. Affected: MF/IBM programs where a pattern or BEFORE/AFTER text of one phrase shares storage with a counter of another phrase stop with URR061 (old results 40/44/01/41/6010 etc); on IBM also an inspected item sharing storage with a BEFORE/AFTER text stops; URR061=unguaranteed warns and keeps old result; URR061 message words add the IBM clause; distinct items, two counters sharing storage, GC/ISO/RM unchanged. Guide: docs/using/overlapping-operands.md (en/zh/ja) and docs/unspecified-behaviour.md tell who, old/new and what to set. Unit loop: tests.log (67 cases), unit-guide.log (1), unit-arithmetic.log (18), unit-uses.log (53), unit-rules.log (full crate, docs 11), unit.log; precheck.log ok on 3e6c5ad06; branch not rebased (origin/next has 18 ledger commits, no diff on touched files).

## Notes for others
