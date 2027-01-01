---
id: T1285
title: "Graph: CBL_READ_FILE with the literal flags 128 does not write the buffer"
short: "流程图：标志 128 的 CBL_READ_FILE 被当成写了缓冲区"
state: merge-queue
priority: high
size: S
estimate_h: 1
batch: 311
depends: [T1269, T1236]
claims: []
progress: 100
actual_min: 76
started: 2026-12-31 13:18
updated: 2027-01-01 07:12
kind: code
phases: [study, design, code, unit]
sprint: 2027-01-01
---

## Brief

semantics/src/calls.rs:2424; P14 of T1269: the MOVE before the CALL still reaches the DISPLAY, but the CALL is told as a write too. A wrong edge for the indexer. Not begun: no new tasks (user, 2026-12-30).

## Time

- 2026-12-31 13:18 → 13:30 task-investigator (12 min, study)
- 2026-12-31 13:30 → 13:58 feasibility-checker (28 min, study feasibility check, PASS with corrections)
- 2026-12-31 14:00 → 14:31 internal-designer (31 min)
- 2026-12-31 14:45 → 14:50 internal-designer (5 min, round 2 after design return)

## Log

- 2026-12-31 13:18 task-investigator: started study in koopa-rs-t1285 (bf24e61ef).
- 2026-12-31 13:30 task-investigator: study written (studies/T1285.md, 70 lines); tried with the existing binary: graph CALL X"80" gives USES BUF write and DEFINES_INTO to the MOVE's set; check gives [] for VALUE-less BUF after the CALL, DAT002 before it; BY CONTENT BUF X"80" gives a false CAL002; BY CONTENT OFF X"80" misses CAL002; level-78 constant `VALUE X"80"` asks size at run (OFF=5) but static sees an item; `VALUE 128` numeric is ordinary read (OFF=0). Estimate 1 h S holds (slice 1 1 h; D1/D2 extras 0.3-0.5 h). No build made; 4 decisions for the PM (scope of literal, BY CONTENT remark, new DAT003 info, claims conflict T1268/T1203/T1242 on calls.rs and data.rs). Progress 15% (study loop only).
- 2026-12-31 13:58 feasibility-checker: base t1285 bf24e61ef (origin/main f96520568 only ledger; nothing to resolve). No build trial (both named machines no free place 20 min; killed). Proved by reading + main-binary trials on the byte-count argument (already `Does::default()` under `asks_size`): A1 (readers; extra ProgramFlow dataflow transfer becomes Way::None; `uses` CLI still shows CALL line as set or used), A2 check/graph outputs as written (DAT003 at DISPLAY, DISPLAY before CALL -> DAT003 only, DAT001 at MOVE, DAT003 for A through SUB, no USES/DEFINES_INTO from CALL, MOVE REACHES stays), A3, A4, A5, A6, A7 (BY CONTENT outputs today), A8. A2 refuted for PASSES: graph PASSES back edge is structural (graph/calls.rs:720-735) and stays; only USES SUB/P and CALL DEFINES_INTO disappear. Claims correction: T1268 does not claim design/cases or docs broadly; design/rows/guide library-routines.md free, only calls.rs waits (D4). Cut PASS; 1-1.5 h holds (1.5 realistic). Checked in studies/T1285.md §9; points in selfcheck/T1285-points.md.
- 2026-12-31 14:27 internal-designer: design written and committed c5c3e704c on t1285 (base origin/main bed10cfb0); 4 design files: design/mf-library-byte-streams.md decisions for first_byte literal X"80"/X'80'/X"8000" (buffer Does::default, file-offset writes true, byte-count nothing), all readers (graph library_direction/DEFINES_INTO/REACHES/PASSES structural, check/lint DAT003/DAT002->DAT003/DAT001, calls::passed Done false,false, ProgramFlow direct Both and through SUB Way::None, sql Passed::default, uses CLI Access::Any, IR/LLVM/Java none), misused CAL002 by same flags (is_changed per parameter, stale comment replaced), Programs which change table, guide en/zh/ja bullet and SIZE example with 3 blocks (indices 14-16) and tests in existing functions; design/mf-library-memory.md:237; rows MLM-136/MLB-020/MLB-042 updated, MLB-081/082/083 added. selfcheck/T1285-matrix.tsv 108 rows; selfcheck/T1285-design.tsv proof whole; logs selfcheck/T1285-logs/{today,rule-against-rows}.log (main binary 12-30 12:41; byte-count neutral models cnt*/sub_cnt/gcnt; BY CONTENT & ProgramFlow rows read and code loop tests them, why in log). P8 premise corrected in design: direct ProgramFlow CBL_READ_FILE stays reads+writes; change is through SUB (Way::None) and calls::passed Done for BUF. Progress 40%: study+design done of 4 loops. Docs local-run green on the design: design_cases 5/5, docs_contents 3/3, manual_pages 3/3; design_pages_name_what_is_there_and_no_tasks ok on final commit c5c3e704c. Gate submit design.
- 2026-12-31 14:50 internal-designer: design return fixed in 381677e4b on t1285 (base c5c3e704c): (1) memory:237 file-offset always update (Changed), UTF-8 "é" offset update; (2) Programs which change now names check, lint, graph, calls::passed (public) and ProgramFlow (backend semantics/dataflow), plus Done sentence after table; (3) proof reader search redone with word boundaries; actual hits in selfcheck/T1285-logs/search.log: of_routine/asks_size/keeps_offset only calls.rs, of_executed_routine calls.rs:2757 + graph data.rs:518 + tests, end_uses_of_routine (ir/undefined.rs:1038 etc) parameter-table undefined checks not flags, number_of_routine EBCDIC, addresses_of_routines SET/ADDRESS OF PROGRAM, looks_of_routine Java places, is_of_routine local/memory address, first_byte ir/held.rs offset in record; (4) keeps_offset comment false for UTF-8 "é" (first_byte None -> keeps_offset false -> file-offset Changed/update) design updated; (5) MLM-136 and MLB-042 sources add ours: follow settled run result (MLB-020); (6) guide bullet adds read-before-CALL DAT002->DAT003 and caller-through-SUB DAT003 + no USES SUB/P, change-history wording removed (present state); (7) test plan states helper declarations/options: library_byte_files project+items, calls.rs MF items H/OFF/CNT/BUF/NAME/FL/K, wrong_calls local source no type remarks, dataflow way_of_an_argument with Options::of(MicroFocus) (programs() default IBM gives unsure) and MLB-042 test column drops programs(); (8) matrix regenerated 124 rows, one way per row (ways check 49, lint 31, graph 31, ProgramFlow 4, calls::passed 2, run/compiled/Java/uses/sql/guide/docs 1 each). Proof whole; docs local-run on 381677e4b: design_cases 5/5, docs_contents 3/3, manual_pages 3/3. Gate resubmit.
- 2027-01-01 07:40 runtime-engineer: code committed 67a61fee4 on t1285 (tips merged in 13a7bfdb4). Tests and precheck green (selfcheck/T1285-logs/precheck.log); design fitted the new uses.rs without change. Submitted at gate.
- 2027-01-01 09:29 runtime-engineer: code 7e8003c3d on t1285: return points 1-4 fixed; all tests of tests-for.py and precheck green; submitted; check +0.0001 %.

## Result

Code 67a61fee4: of_routine gives the buffer Does::default() with a literal first byte X"80"; CAL002 by the same flags; guide en/zh/ja; rows as designed. Affected: check, lint, graph, data flow of Micro Focus programs with that literal; no program stops.

Feasibility-checker loop 0: PASS with corrections (study §9 Checked): A1-A8 proved by reading and existing-binary trials on the byte-count analogue; A2's PASSES-back prediction refuted (edge stays); direct post-fix build open (pool full), not needed; claims narrower than §4 (design/docs can start, calls.rs waits per D4); 1-1.5 h holds. Review points: `selfcheck/T1285-points.md` (P1-P14). Study handed over: `studies/T1285.md`. Page IDs: HRCLRHCALL3K (ED 7.0 / VC 12.0), HRLHLHPDF804 (VC 11.0 ja); buffer settled by published results recorded in docs/evidence/micro-focus.md:2542-2545; no new search. Cut: slice 1 `of_routine` (`crates/cobaltite-semantics/src/calls.rs:2946-2977`) with tests, rows MLM-136/MLB-020, design pages and guide en/zh/ja (1 h); optional 1b `misused` BY CONTENT remark (D2, 0.3 h), optional 1c level-78 constant X"80" (D1, 0.5 h).

Internal-designer loop 1: design committed c5c3e704c on t1285 (base origin/main bed10cfb0), files design/mf-library-byte-streams.md, design/mf-library-memory.md, design/cases/mf-library-byte-streams.tsv, design/cases/mf-library-memory.tsv: of_routine buffer Does::default() for literal first byte X"80" (X"80"/X'80'/X"8000"), all readers named (graph USES/DEFINES_INTO/REACHES gone, PASSES structural stays; check/lint DAT003/DAT002->DAT003/DAT001, silent VALUE/MOVE+use; calls::passed Done false,false; ProgramFlow direct Both and through SUB Way::None; sql Passed::default; uses CLI Access::Any unchanged; IR/LLVM/Java none), CAL002 by same flags in misused (is_changed per buffer/file-offset, stale comment replaced), programs which change table, guide en/zh/ja bullet + SIZE example blocks 14-16 with remedy and tests in existing functions. Rows MLM-136, MLB-020, MLB-042 updated; MLB-081, MLB-082, MLB-083 added. Matrix 108 lines; proof whole; logs today.log, rule-against-rows.log. Docs local-run green. Open: P8 corrected (direct ProgramFlow stays reads+writes; through SUB Way::None), row-ids MLB 081-083 for PM; code loop waits D4.

Internal-designer loop 1 round 2: design fixes committed 381677e4b on t1285: 8 return points fixed (memory:237 offset update; ProgramFlow/calls::passed named; proof reader search actual hits + search.log; keeps_offset comment; row sources ours; guide bullet read-before/through-SUB no history; test helpers declarations and way_of_an_argument instead of programs(); matrix 124 rows one way per row). Docs local-run green (design_cases 5, docs_contents 3, manual_pages 3); proof whole; resubmitted at gate.

## Notes for others

- Claims: T1268 (doing) claims `crates/cobaltite-semantics/src/`, `crates/cobaltite-graph/src/data.rs`, `design/cases/`, `docs/`; T1203 and T1242 (doing) claim `crates/cobaltite-semantics/src/calls.rs` (other functions). T1285 cannot edit those paths until the PM sequences it after them or narrows the claims.
- 2026-12-31 13:36 pm: study PM decisions: D1 keep X"80"/first-byte literals only (no level-78); D2 include both (buffer reminder removed, file-offset remark added for X"80"); D3 accept new DAT003 warnings and document in docs/using/library-routines.md en/zh/ja; D4 code waits T1268 merge into next and T1203/T1242 done; estimate 1 -> keep 1-1.5 h after check.
- 2026-12-31 14:27 internal-designer: design commit c5c3e704c on t1285 (base origin/main bed10cfb0); new row ids used: MLB-081, MLB-082, MLB-083 (next free after MLB-080); existing MLM-136, MLB-020, MLB-042 updated. Need row-ids.md entry for MLB 081-083 (PM) and claim paths `design/cases/mf-library-byte-streams.tsv`, `design/cases/mf-library-memory.tsv`, `design/mf-library-byte-streams.md`, `design/mf-library-memory.md` (done); code loop still waits D4 (calls.rs). Design corrects P8 of the points: ProgramFlow direct CALL CBL_READ_FILE stays reads=true,writes=true (H read, OFF write); the ProgramFlow change is MAIN→SUB Way::None and calls::passed buffer Done (false,false); sql Passed::default unaffected. Docs tests local-run green (design_cases 5, docs_contents 3, manual_pages 3); no product code or tests touched.
- 2026-12-31 15:47 pm: design PASSED (381677e4b). Code waits for T1268, T1203 and T1242 in main (calls.rs). Note for it: DATA in library_byte_files.rs has `nm` pic x(20) already.
