---
id: T0349
title: "Micro Focus PIC U (MF>=21): correct the IBM-only refusal and docs; refuse with the MF pages until executed (T0336 design)"
owner: runtime-engineer
priority: high
size: S
estimate_h: 1.0
actual_min: 8
progress: 100
state: merged
worktree: ../koopa-rs-t0349-mf-pic-u
branch: t0349-mf-pic-u
depends: [T0346]
claims: [crates/cobaltite-ir/src/national.rs, docs/compatibility.md]
commits: [ca1b09b0a, 6c5331a54]
evidence: tasks/T0346-mf-pic-u-research.md (Result, Notes for others)
updated: 2026-12-23 16:10
started: 2026-12-23 16:02
finished: 2026-12-23 16:10
---

## Brief

T0346 found MF has PIC U from Visual COBOL / ED 6.0 (MF"21"), DISPLAY-PICU from 8.0, U functions on alphanumeric UTF-8 from 2.2U2 (level 18). Fix the `utf8_refused` message in crates/cobaltite-ir/src/national.rs (no longer "IBM only"), docs/compatibility.md en/zh/ja (~1294-1295, ~4690 DISPLAY-PICU, PIC U version row) with the MF pages. Keep refusing execution (until the T0336 steps run) but with a correct MF message and tests naming the pages listed in T0346 Open. Whether the U functions on alphanumeric data are executed is T0336 S3.

## Time

- 2026-12-23 16:02 → 16:10 runtime-engineer (8 min)

## Log

- 2026-12-23 pm: created from T0346 Needs.

- 2026-12-23 16:03 runtime-engineer: merged a43759492 (evidence.md conflicts en/zh/ja, kept both sections) → ca1b09b0a (docs only).
- 2026-12-23 16:06 runtime-engineer: utf8_refused → String with MF branch (level<21: not in version, HRLHLHPDF40G/HRCDRHCDIR4E; >=21 or MF alone: the 8 rule pages + not executed yet); other dialects: IBM 6.4 and MF 6.0. Tests in crates/cobaltite-interp/tests/national.rs (outside claims, no other running/review task claims it). compatibility.md en/zh/ja: 1306-1307, new MF UTF-8 paragraph + level table (anchor utf-8-items-of-micro-focus), DISPLAY-PICU line, PIC U row.
- 2026-12-23 16:09 runtime-engineer: EC2 national 28/28, manual_pages 3/3, check --workspace --tests 0 warnings; commit 6c5331a54. progress 100 (all brief steps).

## Result

Commits ca1b09b0a (merge of T0346 a43759492, docs only) and 6c5331a54 in t0349-mf-pic-u.
- Code: crates/cobaltite-ir/src/national.rs utf8_refused (MF branch by mf_level). Tests: national.rs utf8_items_are_refused_with_the_reason (GC text updated), micro_focus_utf8_items_from_level_21_are_refused_with_their_pages (MF, MF:21/22/23; no "IBM" in errors), micro_focus_utf8_items_below_level_21_are_refused_as_not_in_the_version (MF:18, MF:20). Pages named: HRLHLHPDF40G GUID-ED574236 GUID-03D75585 HRLHLHPDF40R HRLHLHPDFA02 HRLHLHPDF60C HRLHLHPDF40V HRLHLHPDF70O GUID-D7ABC936 HRCDRHCDIR4E GUID-60E2DD1E GUID-44E3F22D GUID-B1074B5A.
- Tests (EC2): -p cobaltite-interp --test national 28/28; -p cobaltite-rules --test manual_pages 3/3; cargo check --locked --workspace --tests 0 warnings.
- Docs: docs/{,zh/,ja/}compatibility.md.
- Open: compatibility.md ~1575 says the U functions came with 5.0 (level 20), T0346 found ED 2.2U2 = level 18 for alphanumeric args (GUID-B1074B5A); OF_MF in functions.rs likely the same; belongs to T0336 S3. Execution of PIC U: T0336.

## Notes for others
- 2026-12-23 16:01 pm: dispatched from main 445a59191; test at the next batched box start.
- 2026-12-23 16:10 pm: 6c5331a54 verified (contains T0346 a43759492); small targeted change accepted without second review; ready-to-merge. U function level -> T0351.
- 2026-12-23 17:01 pm: in batch 232.
- 2026-12-23 17:16 pm: merged in batch 232 (main 46873e273, pushed).
