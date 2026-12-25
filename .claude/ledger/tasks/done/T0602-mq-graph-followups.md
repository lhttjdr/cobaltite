---
id: T0602
title: "MQ graph: MQOD fields from ObjectRecPtr on; option structures of the 7 added calls"
owner: runtime-engineer
priority: high
size: M
estimate_h: 3
actual_min: 28
progress: 100
state: merged
worktree: ../koopa-rs-t0602-mq-graph-followups
branch: t0602-mq-graph-followups
depends: T0588
claims: graph export MQ (crates/cobaltite-graph MQ tables), crates/cobaltite-description/src/mq.rs
updated: 2026-12-26 01:51
commits: f044d5ab8 e67628377
---

## Brief

Follow-ups from T0588 (tasks/T0588-mq-graph-export.md, Result):
1. The MQOD fields from ObjectRecPtr onward: their offsets depend on the POINTER size, which q098100_ does not give. Search the manual (MQOD version 2+, platform notes, the COBOL copybook pages) and settle it, or emit the whole-argument edge only and say why in docs/ai.
2. The option structures of MQCTL, MQDLTMH, MQDLTMP, MQINQMP, MQSETMP, MQSTAT, MQSUBRQ: read their pages and add per-field edges as for MQOD.
Tests name the q-page IDs; docs en/zh/ja.

3. From the T0588 review: per-field USES edges have `implicit: false` though the CALL does not name those items (decide and document); fields from RecsPresent on exist only in MQOD version 2 (emit them only when the Version field can be 2, or say so); `CALL 'MQCTL'` changed from program-not-found to routine:MQCTL under the same FORMAT 14: decide whether FORMAT must rise (T0138 precedent), per docs/ai/ai-loop.md.

## Time

- 2026-12-26 01:07 → 01:28 runtime-engineer (21 min)
- 2026-12-26 01:44 → 01:51 runtime-engineer (7 min)

## Log

- 2026-12-26 pm: created from T0588's Open.
- 2026-12-26 01:10 runtime-engineer: read refdev pdf (pdftotext): pointer size platform-dependent (p. 100 MQOD_CURRENT_LENGTH, p. 182 MQPTR, p. 972 4/8 bytes); decision: POINTER as long as the program's own (Rules storage.address, P64 included); MQOD version notes (table: 2/3/4); option structures MQCTLO/MQDMHO/MQDMPO/MQIMPO/MQSMPO/MQSRO/MQSTS COBOL decls + directions. IBM docs 403 in browser, Wayback offline: field-details child page IDs not obtained; cite parent IDs (q093560_ extract) + refdev pages.
- 2026-12-26 01:18 runtime-engineer: code: mq.rs Size/Field/placed, 8 structures, fields_passed with pointer size; data.rs Found{implicit,parameters,version}, field uses implicit true, mq_version; FORMAT 14 -> 15. EC2 graph --lib mq 34/34 pass.
- 2026-12-26 01:25 runtime-engineer: cli --test graph first run 47/48 (implicit false is omitted from JSON; test fixed), rerun 48/48 (2 ignored); manual_pages 3/3; cargo check --workspace --tests no warnings. Docs en/zh/ja graph-export + evidence/cics-mq.md. Commit f044d5ab8. Progress 100% (all 3 brief items done, tested, committed).
- 2026-12-26 01:44 runtime-engineer: review fixes started (4 MUST-FIX and doubts).
- 2026-12-26 01:51 runtime-engineer: review fixes committed e67628377; EC2: graph --lib mq 35/35, cli --test graph 51/51 (2 ignored), manual_pages 3/3, check --workspace --tests 0 warnings. Progress 100% (4 MUST-FIX and all doubts done).

## Result

Review fixes, e67628377 (where it differs from f044d5ab8 below, this holds):
- MUST-FIX 1: output MQCHARV (MQOD ResObjectString, MQSTS ObjectString/SubName): VSPtr, VSOffset, VSBufSize read, VSLength write, VSCCSID update (pages silent whether read or returned), whole MQCHARV update (`Field::direction_of`). Analyze test mq_option_structures_q096320_q096430_q097210_q100270_q094690 (new fixture tests/graph/mq-options): MOVE to VSBUFSIZE reaches MQOPEN and MQSTAT, MOVE to VSLENGTH does not; unit test mqcharv_members_q094690_q098105.
- MUST-FIX 2: text corrected (no POINTER size: no field edge at all for a structure with a POINTER, only the argument); analyze test mq_fields_without_the_size_of_a_pointer_q098100_q096320 with a rule file without storage.address.
- MUST-FIX 3: SelectionString, ResObjectString, ResolvedType kept and said to be inferred from the wording. By the same rule MQSRO Options (inferred) and MQIMPO RequestedEncoding/RequestedCCSID ("input value", p. 371) now have read edges: beyond the review's request, for consistency.
- MUST-FIX 4: page ranges 291-294, 310-312, 312-315, 555-559, 562-571 in code, tests, README, evidence (en/zh/ja).
- Doubts: MQDMHO/MQDMPO/MQIMPO/MQSMPO run through analyze; MF:3.0 said in the README and tested (same edges as 11.0, no offsets); CALL 'MQCTL' in the format 15 status line; byte strings for POINTER (p. 238): from the first pointer on, fields only while an item lies exactly where each pointer or whole MQCHARV is expected, test mq_pointer_fields_as_byte_strings_q094690.
- Limit: a program that covers a pointer's place with an item of another shape (e.g. one FILLER over both pointers) also gets no field edges from there on; the argument's edge stays.

First version, f044d5ab8:

- Commit f044d5ab8 on t0602-mq-graph-followups.
- 1 (pointer size): no page gives one size (refdev p. 100 MQOD_CURRENT_LENGTH "differs by platform or version", p. 182, p. 972: 4 bytes in 32-bit, 8 in 64-bit). Settled: the copybook declares POINTER, so the field is as long as a POINTER in the program's storage rules (`size_of(Usage::Pointer, settings.rules)`: IBM 4, MF 4 / 8 with P64). If the rules give no size, the fields stop before the first POINTER (only the whole-argument edge after that). All 22 MQOD fields now; MQCHARV = POINTER + 16 (q094690_).
- 2 (option structures): MQCTLO q095800_, MQDMHO q096320_, MQDMPO q096430_, MQIMPO q097210_, MQSMPO q100270_, MQSRO q100400_, MQSTS q100520_ split. Fields without a direction on their page get no edge (MQCTLO Reserved, ConnectionArea; MQIMPO RequestedEncoding/CCSID; MQSRO Options). MQIMPO stops at ReturnedCCSID: its COBOL declaration (refdev p. 368) is incomplete from Reserved1.
- 3 (review): per-field USES are `implicit: true`; `mq_version` = least Version from which the field is used (MQOD 2/3/4 from the field table, MQSTS 2), the edge is kept since the graph does not follow the Version value; FORMAT 14 -> 15 (T0138 precedent; covers T0588's MQCTL change too); old_base_format_is_refused includes 14.
- Tests: graph --lib mq 34/34 (new: mqod_fields_past_the_pointers_q098100_q098105_q094690, mqctlo_fields_q095800, mqdmho_q096320_mqdmpo_q096430_fields, mqimpo_fields_q097210, mqsmpo_fields_q100270, mqsro_fields_q100400, mqsts_fields_q100520); cli --test graph 48/48 (mq_object_descriptor_fields_q098105_q101790_q101730 extended; new mq_object_descriptor_fields_p64_q098100_q098105, fixture tests/graph/mq-fields-p64); manual_pages 3/3; check --workspace --tests no warnings.
- Docs en/zh/ja: docs/ai/graph-export/README.md (status, USES row, IBM MQ section with table of the 7 structures), format headings in units/speed/arcadedb, docs/evidence/cics-mq.md (reading record). Compatibility tables unchanged (graph export only, no run support change).
- Open: field-details child page IDs of the 7 structures not obtained (ibm.com/docs 403, Wayback offline); cited parent IDs + refdev pages. MQPD (PropDesc) and MQCHARV Name parameters not split.

## Notes for others
- 2026-12-26 01:06 pm: dispatched from origin/main a480da89b.
- 2026-12-26 01:28 pm: f044d5ab8 verified; review dispatched. FORMAT 14->15. Left: MQPD, MQCHARV Name -> T0617 (medium).
- 2026-12-26 01:41 pm: first reviewer interrupted, no verdict recorded; review dispatched again.

## Review

- 2026-12-26 01:44 rules-reviewer: MUST-FIX for f044d5ab8 (checked against reference/ibm-mq/mq94.refdev.pdf).
  1. crates/cobaltite-graph/src/mq.rs:365 (ResObjectString), :460-461 (MQSTS ObjectString, SubName): the whole MQCHARV is Output, so its sub-items get write only. refdev p. 240: VSBufSize must be initialised by the caller; p. 451: the call tests ResObjectString.VSBufSize; VSPtr/VSOffset address the buffer. Failing: MOVE 100 TO MQOD-RESOBJECTSTRING-VSBUFSIZE, CALL "MQOPEN": USES write, no REACHES (data.rs:530 skips Output); same for MQSTAT. Give the MQCHARV members their own directions (or update); graph test on the sub-items.
  2. docs/ai/graph-export/README.md:539 and docs/evidence/cics-mq.md Conclusion (en/zh/ja): "fields stop at ResponseRecOffset" without a POINTER size is false for the IBM copybook: the group has no layout (layout.rs:194-197), fields_passed returns early, no field gets an edge. Only custom rule files without storage.address reach it. Correct text or code; test through analyze.
  3. mq.rs:364-366 and evidence "Directions from the field details": refdev states no direction for SelectionString (p. 451), ResObjectString (pp. 451-452), ResolvedType (p. 452). Say they are inferred from the wording, or drop the edges (as MQSRO Options).
  4. Page ranges too short in mq.rs comments/tests, README table, evidence (en/zh/ja): MQCTLO p. 294; MQDMHO p. 312; MQDMPO Options p. 315; MQSMPO ValueEncoding/ValueCCSID p. 559; MQSTS pp. 569-571.
  Doubts (not blocking): MF:3.0 (storage_unknown) still makes edges past the pointers with 4 bytes, README does not say so; p. 238 byte strings in place of POINTER may shift later fields silently; MQDMHO/MQDMPO/MQIMPO/MQSMPO have no analyze run; format 15 status line omits CALL 'MQCTL' -> routine:MQCTL.
- 2026-12-26 01:44 pm: sent back to runtime-engineer.
- 2026-12-26 01:52 pm: e67628377 verified; re-review dispatched.
- 2026-12-26 01:52 rules-reviewer: re-review of e67628377 PASS. pm: ready-to-merge.
- 2026-12-26 02:40 pm: merged in batch 277 (main c89bf5c76).
