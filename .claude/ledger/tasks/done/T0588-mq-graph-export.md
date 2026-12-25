---
id: T0588
title: "CFG/DFD export of the remaining MQ calls and MQOD fields"
owner: runtime-engineer
priority: high
size: S
estimate_h: 3
actual_min: 17
progress: 100
state: merged
worktree: ../koopa-rs-t0588-mq-graph-export
branch: t0588-mq-graph-export
depends: 
started: 2026-12-26 00:20
finished: 2026-12-26 00:37
updated: 2026-12-26 00:44
commits: [09cfa48eb]
claims: graph export (CFG/DFD) for MQ calls
---

## Brief

AI-loop graph export: CFG/DFD of MQCTL, MQDLTMH, MQDLTMP, MQINQMP, MQSETMP, MQSTAT, MQSUBRQ, MQCB_FUNCTION and the MQOD fields in the data flow. Evidence: docs/evidence/cics-mq.md#ibm-mq-calls, T0149 Result. High: AI-loop need (priorities item 1).

## Time
- 2026-12-26 00:20 → 00:37 runtime-engineer (17 min)
- 2026-12-26 00:40 → 2026-12-26 00:44 reviewer (4 min, review of 09cfa48eb)

## Log

- 2026-12-25 pm: created from T0578's todo mapping (tasks/T0578-retire-todo-md.md, Result).
- 2026-12-26 00:26 runtime-engineer: started; graph/src/mq.rs knows 18 calls; the 7 of T0149 (pages read, extracts in main checkout reference/ibm-mq/) not added; MQCB_FUNCTION page not read; MQOD fields not split in the DFD (ObjDesc used whole).
- 2026-12-26 00:30 runtime-engineer (time corrected from a guessed 00:50; the 00:26 line was also written before `date`): MQCB_FUNCTION read in reference/ibm-mq/mq94.refdev.pdf pp. 622-623 ("No entry point called MQCB_FUNCTION is provided by the queue manager") -> not a call. Code: graph mq.rs CALLS 18->25 (7 from T0149 extracts), MQOD_FIELDS (StrucId..ResponseRecOffset, q098100_/q098105_, pointer-dependent fields left out), fields_passed; data.rs USES + REACHES reads per field (mq_parameters "ObjDesc.<field>"). description mq.rs: param counts of the 7 (0 -> page counts; still refused), MQCB message no longer "q101730_ not read" (consistency test mq_calls_are_those_of_the_graph forces the counts). Tests: 7 unit + MQOD fields + MQCB_FUNCTION; cli graph fixture mq-fields. Docs en/zh/ja: ai/graph-export, evidence/cics-mq, execution/communication. FORMAT not bumped (schema unchanged; unit key includes exe hash). progress 70 (code+docs done, tests running).
- 2026-12-26 00:37 runtime-engineer: EC2: check --workspace --tests 0 warnings; graph lib 29/29; cli --test graph 47/47 (2 ignored); description --test mq 13/13; cli mq_mode 6/6; rules manual_pages 3/3. Commit 09cfa48eb. progress 100 (all brief items done and tested).
- 2026-12-26 00:44 reviewer: review 09cfa48eb: PASS. Checked: the 7 calls' parameters and directions equal reference/ibm-mq/mq-9.4-q101790_/q101810_/q101820_/q101850_/q101910_/q101920_/q101940_ (Type lines and COBOL invocations; counts 5/5/6/11/10/5/6 in description mq.rs too); the MQCB_FUNCTION quote is on printed p. 622 of mq94.refdev.pdf (pdftotext), which is in SHA256SUMS; MQOD offsets 0..192 match the q098100_ declaration (X(n)=n, S9(9) BINARY=4, no SYNC, all 4-aligned, so equal to C); directions match q098105_, incl. ObjectQMgrName input/output on MQOPEN of a model queue (refdev text). fields_passed: offsets relative to the argument, RENAMES skipped, moving layouts and unknown storage rules give no field edge, items across two fields skipped (the old mq fixture's OD-OBJECTNAME at 0-47 rightly gets none, so its expected.jsonl is unchanged). No new refusal; refused_before returns the refusal before the count check, so the new counts change no refusal; the MQCB text change is tested at its place (description mqcb_refusal_names_q101730_ through mq::execute). Tests name their pages (one unit test per call, mqod_fields_q098105, mq_calls_q101640_not_mqcb_function_q101730, cli mq_object_descriptor_fields_q098105_q101790_q101730). Docs en/zh/ja in step (graph-export, evidence/cics-mq, execution/communication), CJK spacing fine, no todo.md; the compatibility table has no graph-export row and run support is unchanged. FORMAT 14 acceptable: no new label or property (schema.sql unaffected), and a unit key includes the exe hash (index_cache::tool), so an upper layer never mixes units of the old and new binary. Doubts (not must-fix): (a) field USES edges carry implicit=false although the item is not named in the CALL (the docs define implicit only for FILE STATUS, SQLCA, keys); consider implicit:true or document it; (b) RecsPresent..ResponseRecOffset exist only from MQOD version 2: on a version-1 MQOD the KnownDestCount write and RecsPresent read edges overstate; (c) under the same format number CALL 'MQCTL' is now routine:MQCTL instead of program:MQCTL found:false (T0138 bumped 10->11 for a comparable change); harmless for cobaltite's own layers, a note for external consumers that key on the format.

## Result

- Commit 09cfa48eb on t0588-mq-graph-export.
- Graph export: 25 MQI calls known (+MQCTL, MQDLTMH, MQDLTMP, MQINQMP, MQSETMP, MQSTAT, MQSUBRQ, each with its page); MQCB_FUNCTION is no call (q101730_, refdev pdf pp. 622-623, no entry point), so `CALL 'MQCB_FUNCTION'` stays a program call (found: false).
- MQOD fields in the DFD: items of the ObjDesc argument (MQOPEN, MQPUT1) lying inside one of StrucId..ResponseRecOffset (q098100_ offsets, q098105_ directions) get USES with the field access and mq_parameters "ObjDesc.<field>", plus REACHES reads for the fields read. ObjectName/ObjectQMgrName `update` on MQOPEN (model queue not decidable), `read` on MQPUT1. The group keeps its ObjDesc update edge.
- cobaltite-description: parameter counts of the 7 calls set from their pages (they stay refused in the mode "ibm-mq"); MQCB refusal text updated (no longer "q101730_ is not read").
- Tests: graph mq.rs unit tests per new call, mqod_fields_q098105, mq_calls_q101640_not_mqcb_function_q101730; cli graph.rs mq_object_descriptor_fields_q098105_q101790_q101730 (fixture tests/graph/mq-fields); description mq tests updated.
- Docs en/zh/ja: docs/ai/graph-export/README.md (IBM MQ), docs/evidence/cics-mq.md, docs/execution/communication.md (MQCB row). Compatibility tables unchanged (no run-mode support change). FORMAT not bumped: properties unchanged, unit key already includes the exe hash.
- Open: MQOD fields from ObjectRecPtr on (pointer-size dependent offsets, the pages give no size); option structures of the 7 calls (MQCTLO, MQDMHO, ...) not read, so their fields are not split either.

## Notes for others
- 2026-12-26 00:20 pm: dispatched (runtime-engineer) from origin/main 321bf9908; box is up.
- 2026-12-26 00:38 pm: 09cfa48eb verified; review dispatched. Follow-ups -> T0602.
- 2026-12-26 00:44 pm: review PASS; ready-to-merge (batch 276).
- 2026-12-26 01:06 pm: merged in batch 276 (main a480da89b).
