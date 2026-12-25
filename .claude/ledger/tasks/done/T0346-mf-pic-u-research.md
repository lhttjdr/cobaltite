---
id: T0346
title: "Micro Focus PIC U: what the MF manuals say (grammar accepts it for MF>=21, DISPLAY-PICU directive), versus T0333's IBM-only refusal"
owner: manual-researcher
priority: high
size: S
estimate_h: 1.0
actual_min: 14
progress: 100
started: 2026-12-23 15:46
finished: 2026-12-23 16:00
state: merged
worktree: ../koopa-rs-t0346-mf-pic-u
branch: t0346-mf-pic-u
depends: []
claims: [docs/evidence.md]
evidence: tasks/T0336-ibm-pic-u.md (Notes for others)
commits: [a43759492]
updated: 2026-12-23 16:00
---

## Brief

Find in the Micro Focus manuals (Visual COBOL / COBOL Server / Enterprise Developer; amc.rocketsoftware.co.jp Japanese manuals; reference/micro-focus) whether and since which version MF has PIC U (UTF-8) data items, its rules (length in bytes or characters, MOVE, compare, VALUE), the DISPLAY-PICU directive, and the U functions. Record page IDs; search record to docs/evidence.md (en/zh/ja). Conclude: implement for MF (which version), or refuse with the pages.

## Time
- 2026-12-23 15:46 → 16:00 manual-researcher (14 min)

## Log

- 2026-12-23 pm: created from T0336 Notes for others.
- 2026-12-23 15:46 manual-researcher: started; read T0333 Result, T0336 notes; grep of reference/micro-focus (main checkout; the worktree has only README/SHA256SUMS of reference/).
- 2026-12-23 15:50 manual-researcher: PICTURE page HRLHLHPDF40G has "UTF-8 データの規則" in VC/ED 6.0-11.0, not in 3.0-5.0 or ED 2.1-5.0; MF level 21 = 6.0 (HRCDRHCDIR4E of 11.0). progress 40 (steps: versions found).
- 2026-12-23 15:54 manual-researcher: amc: UTF-8 データ GUID-ED574236 (VC60-110), DISPLAY-PICU GUID-D7ABC936 (VC80-110; VC60/70/ED60/VC120 404), What's New 6.0/7.0/8.0 confirm PIC U 6.0, DYNAMIC LENGTH 7.0, DISPLAY-PICU 8.0; ULENGTH 404 in ED21/22/22U1, present ED22U2. progress 70.
- 2026-12-23 15:59 manual-researcher: commit a43759492 (evidence.md en/zh/ja section #mf-pic-u, reference/README row, 10 SHA256SUMS lines; files in main reference/micro-focus/t0346/). evidence.md is NOT_CITING in manual_pages.rs, so no test needed for this commit. progress 100.

## Result

Commit a43759492 in t0346-mf-pic-u (from 67d6bd88a). Docs only; no code, no box.

Conclusion: Micro Focus HAS PIC U. Implement for MF>=21 (Visual COBOL / ED 6.0); the T0333 message "IBM only" is wrong for MF>=21. COBOL Server 2.3J (MF"18") has no PIC U, but has the U functions on alphanumeric UTF-8 text.

- Versions: U functions (ULENGTH, UPOS, USUBSTR, USUPPLEMENTARY, UVALID, UWIDTH) on alphabetic/alphanumeric args from ED 2.2 Update 2 = level 18 (GUID-B1074B5A); PIC U, BYTE-LENGTH, U"…"/UX"…", GROUP-USAGE UTF-8, U functions on national/UTF-8 args from 6.0 = level 21 (What's New GUID-60E2DD1E, HRLHLHPDF40G); DYNAMIC LENGTH and JVM PIC U 7.0 (GUID-08188A1C, GUID-281996F7); DISPLAY-PICU 8.0 = level 22 (GUID-44E3F22D, GUID-D7ABC936); levels HRCDRHCDIR4E.
- Rules (VC 11.0): PIC U(n) = 4 bytes a character, padding x'20', truncation on a character boundary (GUID-ED574236); LENGTH of PIC U(n) = n (HRLHLHPDF70O); BYTE-LENGTH n = exactly n bytes, one U, not with DYNAMIC LENGTH (HRLHLHPDF40G); GROUP-USAGE UTF-8 only BYTE-LENGTH members (HRLHLHPDF40V); VALUE: UTF-8, alphanumeric (converted) or figurative (HRLHLHPDF40R); literals with \uhhhh/\U00hhhhhh, UX validated, native only (GUID-03D75585); SPACE UX'20', HIGH-VALUE UX'F48FBFBF', LOW-VALUE UX'00' (HRLHLHCLANU014F004); MOVE converts non-UTF-8 senders, no conversion UTF-8→UTF-8 (HRLHLHPDFA02); compare: convert to UTF-8, pad with UTF-8 blanks, hex order, collating sequence ignored (HRLHLHPDF60C); DISPLAY-PICU"ANSI" (default) converts to cp1252 for display, "UTF8" direct (GUID-D7ABC936).
- Unclear (for the implementing task): BYTE-LENGTH reserved at level 22 but in the 6.0 PICTURE page; DISPLAY-PICU"ANSI" on UNIX with a Shift_JIS locale; UTF-8 → alphanumeric MOVE (table vs overview).
- Tests that should pin it (implementing/refusing task, each naming its page): HRLHLHPDF40G, GUID-ED574236, GUID-03D75585, HRLHLHPDF40R, HRLHLHPDFA02, HRLHLHPDF60C, HRLHLHPDF40V, HRLHLHPDF70O, GUID-D7ABC936, HRCDRHCDIR4E (PIC U refused below MF"21", accepted from it); GUID-B1074B5A for U functions from level 18. GUID-ED574236 is not yet named by any test or code.
- Docs: docs/evidence.md, docs/zh/evidence.md, docs/ja/evidence.md (#mf-pic-u); reference/README.md row; reference/SHA256SUMS 10 lines; pages in reference/micro-focus/t0346/ (main checkout).
- Tests run: none (docs only; evidence.md is not scanned by cited_pages_are_tested).

## Notes for others
- 2026-12-23 15:45 pm: dispatched from main 67d6bd88a.
- 2026-12-23 16:00 manual-researcher → PM: docs/compatibility.md (en/zh/ja) is outside my claims and now wrong in two places: line ~1294 "PIC U is in Enterprise COBOL 6.4 alone among the manuals in reference/" and ~1295 "Other dialects refuse them as items of IBM alone"; ~4690 "DISPLAY-PICU ... as PIC U items are not supported". The task that implements MF PIC U (or rewords the refusal with MF pages for MF>=21) should fix these, the utf8_refused message in crates/cobaltite-ir/src/national.rs, and the version table row "PIC U" (MF 6.0+). Suggest a new task: MF PIC U execution, shared with T0336's IBM design (same 4-byte storage, padding, compare); MF differences: VALUE alphanumeric converted, DISPLAY-PICU.
- 2026-12-23 16:00 pm: a43759492 verified (docs only); ready-to-merge. Follow-up T0349.
- 2026-12-23 17:01 pm: in batch 232.
- 2026-12-23 17:16 pm: merged in batch 232 (main 46873e273, pushed).
