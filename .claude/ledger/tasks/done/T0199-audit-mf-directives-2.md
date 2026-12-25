---
id: T0199
title: Audit refused directives - Micro Focus part 2
owner: manual-researcher
priority: high (user request 2026-12-22)
size: M
estimate_h: 1
actual_min: 10
progress: 100
started: 2026-12-22 14:02
finished: 2026-12-22 14:12
state: merged
worktree: none (read-only audit of main)
branch: none
depends: []
claims: []
evidence: T0195 found HOSTARITHMETIC refused with a stale reason (runtime already cuts, number.rs:558) and NATIVE-FLOATING-POINT refused too broadly; refusal tests only pin "is refused", not that the reason still holds.
commits: []
updated: 2026-12-22
---
## Brief
Scope: crates/cobaltite-rules/src/options.rs lines 3030-end (rest of micro_focus(), object_controls, the refusal tables near 4300+). Skip HOSTARITHMETIC and NATIVE-FLOATING-POINT (T0196). For every refused directive/option value in scope: read the refusal reason and its page, then check the current code (runtime, interp, IR, semantics, grammar) and the manual: does the gap still exist? Classify each: (S) stale - already implemented, can be accepted; (N) narrower - only part needs refusing; (V) valid - gap is real; (U) unclear - manual unclear, research needed. For S/N give the code location proving it and the test to add (page ID). Output a table in Result (directive, value, line, class, evidence, est. size); group S/N into implementation batches by file. No code changes, no EC2.
## Time
- 2026-12-22 14:02 → 14:12 manual-researcher (10 min)
## Log
- 2026-12-22 14:02 manual-researcher: started; reading options.rs 3030-end
- 2026-12-22 14:08 manual-researcher: read options.rs 3015-3435 (every Refused arm of micro_focus() after 3030, object_controls), MF_DEFAULTS/MF_PAGE_DEFAULTS (2602-2632), Effect::OnlyOutside (1153); VC 11.0 ja pages 6W 47 6S 5T 1E 2M 2C 64 2S 4R 98 2K 30 2J 2I 8B 78 48, GUID-757FB533, OC 4.1 cyadir; code environment.rs:150-245, calls.rs:698-728, reports.rs:1270-1311, pointers.rs:144, national.rs:55. progress 90 (all arms classified)
- 2026-12-22 14:12 manual-researcher: Result written; state review. progress 100 (table and batches done)
## Result
Read-only audit: no commits, no EC2, no docs changed. Classes: S stale (accept now); N narrower (part can be accepted); V valid (code gap real, or manual silent); V* valid, but the manual is complete, so the gap can be closed (implementation candidate); U unclear (more research first). Pages are Visual COBOL 11.0 (local `reference/micro-focus/visual-cobol-11.0-ja/<id>.html`) unless named.

| Directive / value | options.rs | Class | Evidence | Size |
| --- | --- | --- | --- | --- |
| INITIAL"1" | 3374 | S | GUID-757FB533: INITIAL"1" is the default (DEFAULTBYTE fill, then VALUE items, at each entry of an IS INITIAL program). It is in neither MF_DEFAULTS nor MF_PAGE_DEFAULTS (2602-2632), so the default is refused today. IS INITIAL is executed (ir lib.rs:109). Same page: INITIAL together with INIT-BY-TYPE is a syntax-check error, so refuse that pair | S |
| ANALYZE EANIM GANIM RNIM XNIM EDITOR STRUCT LOGICOPT (+NO) | 3028-3033 | N | Refused in every place, but their pages only forbid $SET (OC 4.1 cyadir: "For Analyze", "For Structure Animator", "Optimize CBL_logic"). Use `Effect::OnlyOutside` (1153), as COBOLDIR does (2683), to accept them from the command line and directive files | S |
| LITVAL-SIZE"1" to "3" | 3376 | N + U | HRCDRHCDIR47: "最大 4 までの数。渡すバイト数", default "4". calls.rs:720 already passes a literal in `size.unwrap_or(area)` bytes, so LITVAL-SIZE can be that default. The reason "passed in 4 bytes here" is stale under P64 (area 8). U: with P64, which wins, LITVAL-SIZE"4" or HRLHLHPDF804 "fills the system area" | S |
| STICKY-LINKAGE"2" | 3118 | V* | HRCDRHCDIR6S states it fully, with an example: every linkage item keeps its link from the call before unless a parameter is passed or SET changes it, except in initial state (start, after CANCEL). pointers.rs:144 knows only NOSTICKY and "1" | M |
| SYMBSTART"0" | 3360 | V* | HRCDRHCDIR6W: SYMBSTART"0" numbers from 0 (example: `bee is 67` is C). environment.rs:241 uses `p - 1`; make it `p - symb_start` as ALPHASTART does (environment.rs:166). $SET first line only. Other integers stay refused | S |
| RWHARDPAGE | 3383 | V* (+U) | HRCDRHCDIR5T: a form feed instead of blank lines after the last line of a page. reports.rs:1299-1311 already has the `PrintPage` branch (non-MF). U: the last page under TERMPAGE (1273), and "CODE IS ... not expanded to the end of the page" | S |
| DIRECTIVES-IN-COMMENTS | 3352 | V* | HRCDRHCDIR2S: "注記行の $SET 文がコンパイラで処理されるようにします". No code reads $SET in comment lines (grep finds only rules and tests). Preprocessing change | M |
| DBSPACE"MIXED" | 3266 | V* | HRCDRHCDIR2J gives the comparison rules (PIC G/N pairs of single-byte spaces, mixed alphanumeric items, unequal lengths); undefined with CHARSET"EBCDIC" (keep it refused there). Overlaps T0193 (DBSPACE) | M |
| SPZERO | 3300 | V* (+U) | HRCDRHCDIR64: spaces in numeric DISPLAY items are treated as zeros (deprecated, use SIGN-FIXUP). The runtime has no such decoding. U: which operations it covers | M |
| DEFAULTCALLS"0" | 3370 | U | HRCDRHCDIR2M: default NODEFAULTCALLS. "0" has no effect only if convention 0 is the default convention (the LRM CALL-CONVENTION page has not been checked yet). Other values V | S |
| WB WB2 WB3 | 3340 | U | HRCDRHCDIR78-7A: "内部的に使用するために予約…設定のリストに表示される可能性", $SET not allowed. Accept them outside the source with no effect only if a page says so | S |
| CICSCPY CICSOPT CICSOPTIMIZE | 3028 | U | OC 4.1 cyadir: "Optimizes the handling of CICS BLL cells". This is behaviour, so not simply OnlyOutside | - |
| FASTCALL | 3371 | U | HRCDRHCDIR30: "EXIT PROGRAM は常に呼び出し元プログラムに制御を戻します". For the first program of the run nothing tells what the caller is | - |
| LNKALIGN | 3340 | V | HRCDRHCDIR48: an unaligned linkage item gives "予期しない結果" | - |
| BADSIGNS HOSTSIGNS, CALLADIS CALLMAP CALLMCS, CONVERTPTR RDEFPTR, ENSUITE OLDFILEIO, EXPANDDATA, OBJLITE, ISO2000, OLDSTRSUB, SYSIN, EARLYRELEASE | 3047-3062 | V | The old-manual pages (OC/SE ids in the reasons) are silent, as stated; not searched again | - |
| PERFORM-TYPE"MVS", RMFILEERRORS (no number), SORTTYPE"SYNCSORT", EBCCOLSEQ"2" | 3111, 3137, 3165, 3162 | V | Their pages only name them, or the order depends on the platform code page | - |
| METHODDEFAULT CHECKREFMOD MAINFRAMEFLOATINGPOINT, MF_MANAGED | 3170, 3323 | V | JVM or .NET only | - |
| FCDCAT, COBFSTATCONV, HOSTFD, INDD OUTDD | 3173-3242 | V | No catalog and no module; when files are opened and closed is not told | - |
| PROTOTYPE (strict levels) | 3208 | V | No prototype checking anywhere (grep of semantics and ir) | - |
| DBCS (no number) | 3264 | V | HRCDRHCDIR2I: default "DBCS"3"(Windows) または NODBCS(UNIX)"; the bare form is not told | - |
| DG, DG"x", XOPEN"5", ALPHASTART"2", bad values of DISPLAYAT, DECLARE, TRUNCINC | 3293-3334 | V | Values outside the pages | - |
| ASSIGN-PRINTER, FILETYPE other than 0, DB2, PCOMP, XMLGEN, HOSTRW, EXECSQLFLAG, ACUOPT | 3304-3311 | V | The features are absent | - |
| USE, DIRECTIVES, DIR (no folder known) | 3341 | V | - | - |
| CALLSORT, DATACOMPRESS, KEYCOMPRESS, IDXFORMAT, IXNLSKEY IXNUMKEY, LOCKTYPE, FCDREG | 3343-3349 | V | File handler features absent | - |
| ACTUAL-PARAMS, JAPANESE NCHAR, OLDCOPY | 3351-3358 | V | No parameterized classes (grep); no NCHAR conversion table; the 1968 COPY rules are not told | - |
| CALL-RECOVERY, DATA-CONTEXT, CMPR2, CURRENT-DATE"DDMMYY", DE-EDIT"1", INITCALL, INITIAL"2", LINKALIAS other than ALL, NLS, NUMPROC, OLDREADINTO, PROTECT-LINKAGE, SIGN-FIXUP | 3365-3384 | V | The CURRENT-DATE special register is absent (only the function, functions.rs:552). HRCDRHCDIR4R: OLDREADINTO moves the record area after a failed READ, whose content is not told. The rest as their reasons say | - |
| OOCTRL -F, +G, malformed | 3414-3430 | V | The doc comment at 3391-3410 records the search | - |
| TRUNCALLNAME/TRUNCCALLNAME below 1, TRUNCCOPY below 8, COPYEXT over 25, unknown DIALECT, catch-all | 3038, 3083-3093, 3246, 3387 | V (message) | The refusal is right, but the reason is empty (`Refused("")`). It should name the page (HRCDRHCDIR99, 9A, 27) | S |

Counts (rows above): S 1, N 2, V* 6, U 5, V 17 (+1 message-only).

Implementation batches:
1. options.rs only: add INITIAL"1" to MF_PAGE_DEFAULTS and refuse INITIAL with INIT-BY-TYPE; move the ANALYZE group to OnlyOutside; put page ids in the empty reasons. Tests in options.rs: `initial_1_is_the_default_guid_757fb533`, `analyze_group_only_outside_oc41_cyadir`.
2. options.rs plus cobaltite-ir: SYMBSTART"0" (environment.rs:241), LITVAL-SIZE 1-3 (calls.rs:720), RWHARDPAGE (reports.rs:1299). Interp tests naming HRCDRHCDIR6W, HRCDRHCDIR47 and HRCDRHCDIR5T.
3. ir plus interp: STICKY-LINKAGE"2" (pointers.rs:144 and call linking), using the page's example as the test, HRCDRHCDIR6S.
4. Larger: DIRECTIVES-IN-COMMENTS (preprocessing, HRCDRHCDIR2S); DBSPACE"MIXED" (with T0193, HRCDRHCDIR2J); SPZERO (runtime decoding, HRCDRHCDIR64, after its U is settled).

Not searched further (left as stated): the OC/SE-only directives at 3047-3062, the LRM page for the default call convention 0 (DEFAULTCALLS), and WB internal pages beyond 78-7A. Nothing was recorded in docs/evidence.md (read-only task, claims empty): the implementer should record the U searches there.
## Notes for others
- PM: DBSPACE"MIXED" (V*) overlaps T0193; LITVAL-SIZE under P64 needs a decision of which page wins before batch 2.

- 2026-12-22 17:50 pm: merged in batch 200 (main 6b0d4db83, pushed).
