---
id: T0347
title: "DYNAMIC LENGTH on PIC X: check whether it is silently ignored; refuse or execute"
owner: runtime-engineer
priority: medium
size: S
estimate_h: 1.0
actual_min: 17
progress: 100
state: merged
worktree: ../koopa-rs-t0347-dynamic-length
branch: t0347-dynamic-length
depends: []
claims: [crates/cobaltite-semantics, crates/cobaltite-ir]
evidence: [IBM Enterprise COBOL 6.4 LR pp. 177 195-196, MF GUID-281996F7 (VC 7.0-12.0), ISO/IEC 1989:2014 13.18.19, cobc 3.2 measured]
commits: [27ebd1b5a, 2cc7abe0e]
updated: 2026-12-23 16:08
---

## Brief

T0336's design noticed that DYNAMIC LENGTH looks silently ignored for PIC X (IBM Enterprise COBOL 6.3+ LR). Confirm by a test; if ignored, refuse it with the LR page (executing it is a separate task), test naming the page, docs en/zh/ja, compatibility row.

## Time
- 2026-12-23 15:49 → 16:00 runtime-engineer (11 min)
- 2026-12-23 16:02 → 16:08 runtime-engineer (6 min)

## Log

- 2026-12-23 pm: created from T0336 Notes for others.
- 2026-12-23 15:55 runtime-engineer: confirmed on EC2 without the fix: dynamic_length tests 4/5 FAILED with "executed as" (IBM, MF, GC): PIC X DYNAMIC LENGTH was laid out by its picture and run as a fixed item.
- 2026-12-23 15:57 runtime-engineer: fix: semantics layout.rs place() gives items with dynamicLengthClause (and the groups holding them) no layout, issue check.layout.length; ir lower.rs dynamic_length_refused() names the page per dialect (IBM LR 6.4 pp. 195-196, group p. 177; MF GUID-281996F7; else ISO 2014 13.18.19). Interp, llvm/native and Java all lower through ir, so all refuse. cobc 3.2: syntax error with -std default/ibm/mf/cobol2014 (measured locally).
- 2026-12-23 15:58 runtime-engineer: EC2: -p cobaltite-semantics -p cobaltite-interp -p cobaltite-ir 1239 passed 0 failed (59 result lines); manual_pages 3/3; check --workspace --tests 0 warnings. typedef.rs::typedef_clause expects the extra layout issue now. Commit 27ebd1b5a. progress 100: all done criteria met.

- 2026-12-23 16:03 reviewer: review of 27ebd1b5a: approve, no blocking defect. Minor: zh row translates PICTURE as 图片; PIC U DYNAMIC elementary gets the PIC U message (refused, but the row's DYNAMIC LENGTH page for PIC U is untested); Hitachi (COBOL2002 22.6.2 has dynamic-length items) is refused with the ISO page; no semantics test pins offsets of sibling items (A kept, B/G none). MF gate MF<21 (6.0) predates this commit vs 7.0 in T0346.
- 2026-12-23 16:07 runtime-engineer: review follow-ups in 2cc7abe0e: (1) zh PICTURE; (2) PIC U DYNAMIC gets the DYNAMIC LENGTH refusal (dynamic arm first in lower.rs), test ibm_pic_u_dynamic_length_items_are_refused_pp_195_196; (3) Hitachi grammar parses the clause; refusal cites 言語 拡張仕様編 3021-3-605-60, 22.5.1, p. 435 (chapter 22 dynamic-length items), test for Hitachi/Hitachi64 (GC run rules borrowed, as national.rs does); docs rows en/zh/ja + todo; (4) model.rs::dynamic_length_items_leave_only_the_offsets_before_them: G ?, A 0+2, D ?, R (REDEFINES D) ?, B ?, other record K 0+3. EC2: model 37, typedef 18, dynamic_length 7, national 26 all ok; manual_pages 3/3; check --workspace --tests 0 warnings.

## Result
Done: DYNAMIC LENGTH items (PIC X and PIC U) and the groups holding them are refused in every dialect with the dialect's page, instead of running as fixed items (commit 27ebd1b5a on t0347-dynamic-length). Review follow-ups in 2cc7abe0e (PIC U DYNAMIC message, Hitachi 22.5.1 page, semantics offsets test, zh wording).
- Test: new crates/cobaltite-interp/tests/dynamic_length.rs (5 tests, IBM/MF/GC/ISO85 + fixed items still run); semantics tests/typedef.rs updated.
- Docs: compatibility.md en/zh/ja, row in "What can be executed"; todo.md open item: executing them.
- Outside claims (no other task claims them): crates/cobaltite-interp/tests/dynamic_length.rs, docs/compatibility.md x3, docs/todo.md.
- Not run: golden/NIST (no grammar change). evidence.md not touched (T0346 claims it); the cobc measurement is in the test comment and the compatibility row.

## Notes for others
- 2026-12-23 15:48 pm: dispatched from main 56b187d37.
- 2026-12-23 16:00 pm: 27ebd1b5a verified; review dispatched.
- 2026-12-23 16:03 pm: review approved; findings 1-4 (zh wording, PIC U message, Hitachi page, offsets test) sent back.
- 2026-12-23 16:07 pm: 2cc7abe0e verified; ready-to-merge.
- 2026-12-23 17:16 pm: merged in batch 232 (main 46873e273, pushed).
