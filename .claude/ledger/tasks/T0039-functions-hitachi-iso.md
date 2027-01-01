---
id: T0039
title: "Intrinsic functions of Hitachi COBOL2002 and ISO 2023/1985/2002/2014"
short: "内部函数：日立 COBOL2002 与 ISO 2023"
owner: manual-researcher
state: blocked
wait_reason: "日立和 ISO 2023 的手册找不到"
priority: low
size:
estimate_h:
actual_min: 13
progress: 50
started: 2026-12-25 18:14
finished:
worktree:
branch:
sprint: 306
depends: []
claims:
evidence: []
commits: [5ebd6c7f3]
updated: 2026-12-25 18:46
kind: docs
phases: [research, write, review]
---

## Brief

Blocked: Hitachi 標準仕様編 is only on CD-ROM; ISO texts only as drafts/contents.
todo.md "Execute more of COBOL" 1.

## Time
- 2026-12-25 18:14 → 18:46 manual-researcher (7 min, shared with the other tasks of this session)
- 2026-12-25 18:14 → 18:33 manual-researcher-r0009 (6 min)

## Log

- 2026-12-21 pm: entered from docs/todo.md; blocked: Hitachi 標準仕様編 is only on CD-ROM; ISO texts only as drafts/contents.
- 2026-12-25 18:28 manual-researcher-r0009 (Hitachi part): itpfdoc COBOL manual list: 標準仕様編 (its chapter 11 組み込み関数) only as product HTML help / CD-ROM; Yahoo queries for 組み込み関数 一覧 gave only 拡張仕様編/使用の手引 pages already searched; commit 03837f87e. Progress 50 = Hitachi half done, ISO half with the other researcher.
- 2026-12-25 18:46 manual-researcher: ISO part: 1985 functions found (FIPS 21-3 = ANSI X3.23a-1989, 42 functions); 2014 FCD 1.0 of 2010 (SC22 N4561), 86 functions same as CD 1.2; 2023 not found. Committed 5ebd6c7f3; ISO part progress 100 (Hitachi part is r0009's). State left to the Hitachi part (r0009); progress 50 = ISO part done of 2 parts; actual_min 13 = 7 (ISO) + 6 (r0009)

## Result

- ISO part only (this session; the Hitachi part is on branch r0009-fuj-acu-hitachi). Commit 5ebd6c7f3 (branch r0015-versions-iso); record docs/evidence/README.md#versions-and-iso-t0015.
- 1985: intrinsic functions from FIPS PUB 21-3 = ANSI X3.23a-1989 "Intrinsic Function Module for COBOL" (whole text, NIST; = ISO 1989:1985/Amd 1:1992), reference/iso/fips-21-3-ansi-x3.23a-1989.pdf: 42 functions, sections 2.5 ACOS to 2.46 WHEN-COMPILED, Table 1 pp. A-30 to A-32 (OCR text).
- 2002: FCD of 2001 (already here): 75 functions (clause 15 headings).
- 2014: ISO/IEC FCD 1989 FCD 1.0 2010-07-13, SC22 N4561 (open-std.org), reference/iso/iso-iec-fcd-1989-2010-sc22-n4561.pdf: 86 functions, same list as CD 1.2 2009; vs 2002 adds COMBINED-DATETIME, FORMATTED-CURRENT-DATE, FORMATTED-DATE, FORMATTED-DATETIME, FORMATTED-TIME, INTEGER-OF-FORMATTED-DATE, LOCALE-TIME-FROM-SECONDS, SECONDS-FROM-FORMATTED-TIME, SECONDS-PAST-MIDNIGHT, TEST-FORMATTED-DATETIME, TRIM. The published 2014 text is not open.
- 2023: not found (see T0010); the only feature list found leaves out the functions.
- Tests to pin (when used): ISO:1985 function set = X3.23a 2.5-2.46; ISO:2014 set = FCD 1.0 clause 15 (N4561).

**2026-12-25 manual-researcher-r0009, Hitachi part only (commit 03837f87e, branch r0009-fuj-acu-hitachi; about 6 min):**
- Conclusion: the COBOL2002 intrinsic function list (標準仕様編 chapter 11 and 付録 D.8, cited by 拡張仕様編 3021-3-605-60) is not online. Hitachi itpfdoc COBOL manual list (reference/hitachi/itpfdoc-cobol-manual-list.html): 標準仕様編 3021-3-604-40 / 3020-3-D44-Q0 only as product HTML help (Windows) or CD-ROM (UNIX); 4010-1J-804-10 CD-ROM only. No new function name found; the current HITACHI function set and its refusals stay as they are.
- Search record: docs/evidence/README.md#netcobol-acu-hitachi-t0009. No tests (no change).

- 2026-12-25 18:14 manual-researcher: started re-search (Playwright MCP); ISO part only of T0039

## Notes for others
- 2026-12-25 18:14 pm: re-searched with Playwright MCP (user 18:13), branch r0009-fuj-acu-hitachi.
- 2026-12-25 18:47 pm: ISO 1985 (FIPS 21-3, 42 functions) and 2014 (N4561, 86 functions) found; Hitachi 標準仕様編 product media only; 2023 none. Blocked on Hitachi/2023; ISO 1985/2014 function work -> T0555.
- 2026-12-25 pm: from T0578 mapping: Hitachi COBOL2002 reserved words as names (標準仕様編 4.8) belongs here too (same manual, product-only); evidence/README.md#netcobol-acu-hitachi-t0009.
