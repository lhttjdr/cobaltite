---
id: T0428
title: "MF 16-18: a quoted literal of DBCS characters only (no N/G) is alphanumeric, not NCHAR (AMC white paper 6.1-2)"
owner: runtime-engineer
priority: high
size: S
estimate_h: 1.0
actual_min: 0
progress: 70
started: 2026-12-25 03:49
state: running
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0428-dbcs-literal
branch: t0428-dbcs-literal
depends:
claims: national/DBCS literal classification (semantics/ir), tests, docs/execution/national-dbcs.md (en/zh/ja)
---

## Brief

T0424 found (tasks/T0424-browser-research-sweep.md, Result; reference row "Visual COBOL アプリケーション互換性ガイド", updated 2025-12-11): section 6.1 item 2 says the old products took a quoted literal of DBCS characters only (no N/G) as a 2-byte-character literal, a defect fixed in Visual COBOL; example `IF A-WK = "あいう"` is true in Visual COBOL, false in the old products. Cobaltite takes it as NCHAR in VALUE at levels 16-18 (national-dbcs.md, test nchar2_value_by_version_hrlhlhedbc01_s012). Change: alphanumeric from VC 2.1 (levels 16+; HRLHLHDBCS01S015 agrees from 3.0), NCHAR reading only up to level 15. Tests name the white paper section 6.1-2 and the example; docs en/zh/ja; compatibility rows.

## Time
- 2026-12-25 03:49 → (open) runtime-engineer

## Log

- 2026-12-25 pm: created from T0424 item 1 (later source; PM decision: follow it).

- 2026-12-25 04:05 runtime-engineer: white paper 6.1-2 read (pdftotext p.22). Classification lives in IR literal lowering: new `old_nchar_literal` (national.rs) makes a quoted DBCS-only literal an NCHAR literal with NCHAR at levels <=15 wherever a DBCS literal can be (VALUE of NCHAR item, MOVE, comparisons, STRING...); from 16 alphanumeric (nchar_value text arm removed, message names the white paper). Concatenation parts never taken. Comparison with alnum item at <=15 refused (as N"..."), message names 6.1-2. Figuratives keep <=18 (white paper silent). Java works on IR: same classification, NCHAR items refused there anyway.
- 2026-12-25 04:05 runtime-engineer: tests: micro_focus_dbcs 45/45 (before adding ALL case); new nchar2_quoted_dbcs_literal_white_paper_6_1_2; docs en/zh/ja national-dbcs.md, compatibility README note, evidence/micro-focus.md line. progress 70% (code+tests+docs done; check/related tests running).
## Result

## Notes for others
- 2026-12-25 03:49 pm: dispatched from main 518d98092+.
