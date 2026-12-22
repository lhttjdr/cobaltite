---
id: T0200
title: Audit refused directives - IBM, CICS, OpenESQL, GnuCOBOL, others
owner: manual-researcher
priority: high (user request 2026-12-22)
size: M
estimate_h: 1
actual_min: 15
progress: 100
state: merged
worktree: none (read-only audit of main)
branch: none
depends: []
claims: []
evidence: T0195 found HOSTARITHMETIC refused with a stale reason (runtime already cuts, number.rs:558) and NATIVE-FLOATING-POINT refused too broadly; refusal tests only pin "is refused", not that the reason still holds.
commits: []
started: 2026-12-22 14:02
finished: 2026-12-22 14:17
updated: 2026-12-22 14:17
---
## Brief
Scope: crates/cobaltite-rules/src/options.rs lines 1384-2655 (preprocessor, other, ibm, cics_translator, cics_ecm, open_esql, gnucobol, ...). Skip HOSTARITHMETIC and NATIVE-FLOATING-POINT (T0196). For every refused directive/option value in scope: read the refusal reason and its page, then check the current code (runtime, interp, IR, semantics, grammar) and the manual: does the gap still exist? Classify each: (S) stale - already implemented, can be accepted; (N) narrower - only part needs refusing; (V) valid - gap is real; (U) unclear - manual unclear, research needed. For S/N give the code location proving it and the test to add (page ID). Output a table in Result (directive, value, line, class, evidence, est. size); group S/N into implementation batches by file. No code changes, no EC2.
## Time
- 2026-12-22 14:02 → 14:17 manual-researcher (15 min)
## Log
- 2026-12-22 14:02 manual-researcher: started; reading options.rs 1384-2655 (main bcd69d2bc)
- 2026-12-22 14:05 manual-researcher: extracted IBM PG 6.4, CICS TS 5.3 APG, CICS/MVS SC33-0512, COBOL Linux PG to scratchpad text; read CURRENCY, OPTFILE, XMLPARSE, JAVAIOP, OUTDD, EXIT, NUMCHECK, SYSEIB, NOLENGTH
- 2026-12-22 14:09 manual-researcher: cobc 3.2 measured: CALLFH and CALLFH"EXTFH" same output and file statuses as none (35/47/00/00/22/23/00), CALLFH"MYFH" link error; ASSIGN"FOO", COMP1"FOO" errors; REMOVE no object; CBL DEFINE(X=1) ignored with warning, >>IF X DEFINED false (default, ibm, mf)
- 2026-12-22 14:12 manual-researcher: OpenESQL pages: CLOSE_ON_COMMIT (GUID-A6D23CA1) and CLOSE_ON_ROLLBACK (GUID-773F494B) say cursors stay open with BEHAVIOR=UNOPTIMIZED; GUID-643BE97C (ED 2.3) scroll+update except explicit read-only; CICSECM FUNCTION/OPTION pages (HRCORHCPRE02/05)
- 2026-12-22 14:14 manual-researcher: found IBM run rule invalid-zoned="error" (IBM-run.toml:25) and packed NotNumeric (number.rs:292-304): NUMCHECK ABD ZON/PAC reason stale
- 2026-12-22 14:17 manual-researcher: 65 rows classified: S 0, N 14, U 12, V 39; progress 100% (all refusals of the range have a class)

## Result
Audit of options.rs 1384-2655 at main bcd69d2bc. 65 refusal rows: **S 0, N 14, U 12, V 39**. No code, docs or commits (read-only task). Constants RM, ANS74, ISO2002 and ODOOSVS (2478-2570) are reasons used by micro_focus() and left to T0198/T0199.

### Top findings
1. **BEHAVIOR=UNOPTIMIZED (N)**: half of the reason is stale. CLOSE_ON_COMMIT (GUID-A6D23CA1, VC 11.0) and CLOSE_ON_ROLLBACK (GUID-773F494B, VC 9.0) say "BEHAVIOR=UNOPTIMIZED: ... カーソルは COMMIT/ROLLBACK の後も開いたままです". GUID-643BE97C (ED 2.3) says everything except what is explicitly read-only scrolls and updates. Only a scrolling FETCH on an explicit FOR READ ONLY cursor is still unknown. docs/input.md:2193 cites only GUID-643BE97C and GUID-F83D3B45.
2. **NUMCHECK(ZON/PAC,ABD) (U, stale reason)**: the reason says invalid zoned or packed numbers do not stop the program here. But IBM-run.toml:25 has `invalid-zoned = "error"`, and number.rs:285-304 returns `Fault::NotNumeric` for a bad digit or packed sign. So the program does stop. What stays open is whether this stops where NUMCHECK's class test runs: "implicit numeric class tests for each sending field", with ALPHNUM checking alphanumeric senders and LAX tolerance (PG 6.4 pp. 388-390). docs/compatibility.md:4497 repeats the wrong sentence.
3. **CALLFH (GC, N)**: cobc 3.2 (measured) expands CALLFH to `#CALLFH "EXTFH"`, and the result is the same as with no CALLFH. Only a user handler name (link error) needs refusing.
4. **GC `CBL DEFINE` (N)**: cobc ignores it ("ignoring unknown directive", measured). But conditional_compilation.rs:94 counts it for every dialect. The fix is to skip it there for GnuCOBOL, then accept the line.
5. **CICSECM FUNCTION / OPTION (N)**: unsupported commands are refused here anyway, and cics.md:586 says every command executed here is supported by ED. So FUNCTION=NOOP can be done exactly (the preprocessor treats the command as a comment, HRCORHCPRE02, with cics-support.tsv), and FUNCTION=ABEND can refuse at the command. For OPTION, refuse only the options that ED's pages do not list but Cobaltite executes (UOW of DEQ, BYTEOFFSET, NOSUSPEND of READNEXT/READPREV/REWRITE, EXECUTABLE; cics.md:599).
6. **CICS NOLENGTH (N)**: only commands that leave out an optional LENGTH change (SC34-7401-00 p. 91, "not to generate a default length if the LENGTH option is omitted"). Accept the option, and refuse those commands in ir/cics.rs (Area length default, ~806).
7. **IBM XMLPARSE(COMPAT), OUTDD(x), CURRENCY(X'nn'), JAVAIOP/NOJAVAIOP (N)**: see the table. NOJAVAIOP, the default, falls through to `Effect::Unknown` ("there is no option"), as do JIOP/NOJIOP.

### Table
Line = options.rs at bcd69d2bc. Size: S < 1 h, M 1-3 h.

| # | Directive / value | Line | Class | Evidence / reason | Size |
|---|---|---|---|---|---|
| 1 | PREPROCESS(BASIS) | 1408 | V | grammar knows BASIS/INSERT/DELETE (dialects.rs:148, 2731) but editing the basis file by sequence numbers is not done (HRLHLHCOMP0C-0F) | - |
| 2 | PREPROCESS other than window1/PREXML/cobsql | 1411 | V | unknown preprocessors | - |
| 3 | PREPROCESS not before the program | 1414 | V | HRCDRHCDIR56 | - |
| 4 | PREXML with WARN, O(x) | 1417 | U | examples only (BKDIDIXMLEIDBC, BKDIDIXMLES007) | - |
| 5 | window1 AUTOCLOSE | 1425 | V | BKUIUIWNSYS004 says EXIT PROGRAM ends window processing and the next init redisplays the background, not what ending shows | - |
| 6 | window1 other options | 1426 | V | pages name only COLOR, NOERRQ, AUTOCLOSE | - |
| 7 | GC CBL/PROCESS DEFINE | 1523 | **N** | cobc 3.2 ignores it with a warning; >>IF X DEFINED false (measured -std default/ibm/mf). Fix conditional_compilation.rs:94 (skip for GC), then Effect::None | S |
| 8 | MF CBL/PROCESS | 1524 | U | no MF page found (local refs; web search 2026-12-22) | - |
| 9 | COBOL 85 CBL/PROCESS | 1525 | V | the standard has none | - |
| 10 | IBM/Standard $SET other than SOURCEFORMAT | 1533 | V | no SET directive | - |
| 11 | SOURCEFORMAT TERMINAL | 1545 | V | TERMINAL not read (dialects.rs:986) | - |
| 12 | >>TURN, PROPAGATE, CALL-CONVENTION, LEAP-SECOND, REF-MOD-ZERO-LENGTH (non-GC), @OPTIONS | 1554 | V | no MF/IBM page has them (MF VC 8.0/11.0 refs grepped); the reason is empty, so add one | S (msg) |
| 13 | BASIS/INSERT/DELETE | 1555 | V | source editing not done | - |
| 14 | `?` (NonStop) | 1556 | V | - | - |
| 15 | NUMCHECK(BIN,ABD) | 1632 | V | PG 6.4 p. 388 does not say which uses are sending uses for BIN | - |
| 16 | NUMCHECK(ZON/PAC,ABD) | 1633 | U* | **stale reason**: IBM-run.toml:25 invalid-zoned=error, number.rs:292-304. Open: check points (each sending field, ALPHNUM senders, LAX), PG 6.4 pp. 388-390 | M |
| 17 | SQL('unknown subopts') (IBM) | 1641 | U | Db2 SQL processing options (APOSTSQL, DATE, DEC, STDSQL, CONNECT, ...) not in reference/; empty reason | - |
| 18 | SQLIMS(subopts) | 1642 | V | EXEC SQLIMS not executed | - |
| 19 | EXIT, ADATA | 1643 | V | PG 6.4: "Do not specify the EXIT option in a PROCESS (CBL) statement"; ADATA same | - |
| 20 | SRCFORMAT | 1647-1652 | V | SC28-3118-01 p. 284 | - |
| 21 | XMLPARSE(COMPAT) / XP(C) | 1660 | **N** | only XML PARSE changes (PG 6.4 XMLPARSE); compatibility.md:2024 already refuses XML PARSE "as with XMLPARSE(COMPAT)". Accept the option, refuse the statement | S |
| 22 | OUTDD(other) | 1660 | **N** | PG 6.4 p. 36: an unallocated OUTDD ddname outside z/OS UNIX gets "a default DD of SYSOUT=*", the same as OUTDD(SYSOUT). Refuse (or write) only when DD_<name> is allocated (files.rs:2039) | M |
| 23 | CURRENCY(X'nn'), multi-character | 1624/1663 | **N** | PG 6.4 CURRENCY: "alphanumeric literal (optionally a hexadecimal literal) that represents a single character". parts() turns X'5B' into "X5B", which is refused. Map through CODEPAGE. Also: CURRENCY(A) is accepted though forbidden (over-acceptance) | S-M |
| 24 | JAVAIOP(...), NOJAVAIOP, JIOP | 1660/1664 | **N** | NOJAVAIOP is the default (PG 6.4 JAVAIOP) but gives Effect::Unknown. Accept it; JAVAIOP only affects Java interop, refused elsewhere | S |
| 25 | OPTFILE | 1660 | V | options from the SYSOPTF data set | - |
| 26 | WORD(other than CICS) | 1660 | V | installation reserved-word tables | - |
| 27 | DEFINE without args; other values of ARITH, DISPSIGN, INTDATE, LP, NSYMBOL, PGMNAME, QUALIFY, TRUNC, VLR | 1660 | V | values the manual does not have | - |
| 28 | CICS SYSEIB | 1729 | V | SC34-7401-00 p. 94 (system EIB, implied NOHANDLE). Implementable: NOHANDLE exists in runtime/cics.rs, needs a second EIB | (M if wanted) |
| 29 | CICS NOLENGTH | 1730 | **N** | p. 91: only a command that leaves out LENGTH changes. Refuse per command in ir/cics.rs | M |
| 30 | CICS EXCI | 1731 | V | p. 88 | - |
| 31 | CICS CPSM | 1732 | V | p. 87 | - |
| 32 | CICS unknown | 1734 | V | pp. 86-94 | - |
| 33 | CICSECM EXCI=YES | 1757 | V | HRCORHCPRE07 | - |
| 34 | CICSECM FUNCTION=ABEND/NOOP | 1758 | **N** | HRCORHCPRE02 (default: compile error). NOOP = comment, which can be done exactly with cics-support.tsv; ABEND refuses at the command | M |
| 35 | CICSECM OPTION=ABEND/NOOP/IGNORE | 1759 | **N** | HRCORHCPRE05; refuse only the unlisted options executed here (cics.md:599) | M |
| 36 | CICSECM unknown | 1760 | V | HRCORHCPRE01-07 | - |
| 37 | OPTION=OPTIMIZESPCURSORS | 1962 | U | GUID-B3314EA8 names it only | - |
| 38 | DBMAN=JDBC | 1986 | V | JVM COBOL | - |
| 39 | TARGETDB=MSSQLSERVER | 2009 | U | AUTOFETCH page HRDBRHSQLO07 unclear | - |
| 40 | BEHAVIOR=UNOPTIMIZED | 2019 | **N** | GUID-A6D23CA1, GUID-773F494B: cursors stay open after COMMIT and ROLLBACK; HRDBRHSQLO08 and GUID-643BE97C: ambiguous cursors scroll and update. Refuse only a scrolling FETCH on an explicit FOR READ ONLY cursor | M |
| 41 | primitive before BEHAVIOR+TARGETDB | 1925 | V | RHDBRHSQLO09F008 | - |
| 42 | ERRORMAP without name | 2038 | V | invalid | - |
| 43 | DATEDELIM/TIMEDELIM/TSTAMPSEP not 1 char | 1982 | V | invalid | - |
| 44 | DETECTDATE=SERVER | 2055 | V | asks the DB; mock only | - |
| 45 | NIST | 2071 | U | HRDBRHSQLO0R | - |
| 46 | ODBCV3 | 2074 | U | HRDBRHSQLO0U | - |
| 47 | AUTOCOMMIT | 2084 | **N** | HRDBRHSQLO06. OpenESQL runs only with a description, so the only observable effect is on open cursors. Refuse at OPEN of a cursor while autocommit is on; SET AUTOCOMMIT ON (cases.rs:4263) the same way | M |
| 48 | CONCAT/NOT non-default | 2094 | U | HRDBRHSQLO0C, 0S | - |
| 49 | ESQLVERSION=2.0 | 2102 | **N** | follows #47 (HRDBRHSQLO0K) | with 47 |
| 50 | GEN-INIT-FLAG | 2113 | U | HRDBRHSQLO0N (no description text in the ED 10.0 copy) | - |
| 51 | GEN-SQLCA | 2116 | **N** | GUID-F3AFCCF2 (ED 10.0): "SQLCODE または SQLSTATE は、アプリケーションで定義されていない場合には、生成されたコピーブックによって定義されます" (= STDSQL(YES)). Accept when the program defines neither; keep refusing otherwise (COBES0003) | M |
| 52 | INIT (connect) | 2124 | V | HRDBRHSQLO0P | - |
| 53 | JNDI/JNDIENC | 2126 | V | JDBC only | - |
| 54 | ODBCVER=30/38 | 2131 | U | GUID-0D50DB78 | - |
| 55 | OPTIMIZECURSORS=NO | 2136 | U | GUID-9800783A | - |
| 56 | NOSAVE-RETURN-CODE | 2145 | V | GUID-9EF40673 only says "use it when the dialect lacks RETURN-CODE" | - |
| 57 | SPDISPLAY | 2149 | V | console messages of SQL Server | - |
| 58 | TRANSACTION=GLOBAL/MIXED | 2155 | V | GUID-89019343 | - |
| 59 | TRANSACTION=AUTO | 2158 | **N** | follows #47 | with 47 |
| 60 | XAID | 2167 | V | ES region | - |
| 61 | unknown OpenESQL option | 2169 | V | HRDBRHSQLO03 | - |
| 62 | GC ASSIGN other | 2221 | V | cobc 3.2: "invalid ASSIGN directive option" (measured); the reason is empty, so add it | S (msg) |
| 63 | GC COMP1 other | 2228 | V | cobc 3.2: "invalid COMP1 directive option" (measured) | - |
| 64 | GC REMOVE | 2231 | V | cobc 3.2 makes no object (measured) | - |
| 65 | GC CALLFH | 2232 | **N** | cobc 3.2 (measured): CALLFH = `#CALLFH "EXTFH"`, same output and statuses; only another name needs a user handler (link error) | S |

### Implementation batches (S/N)
- **A, crates/cobaltite-rules/src/options.rs only** (S, ~2 h): #65 CALLFH (accept bare and "EXTFH"); #24 NOJAVAIOP/JIOP/JAVAIOP; #21 XMLPARSE(COMPAT) with a new Effect plus a refusal of XML PARSE in the IR; #23 CURRENCY hex; empty reasons (#12, #17, #27, #62). Tests in options.rs tests / tests/cics_translator.rs naming PG 6.4 SC27-8714-03 pages and "cobc 3.2 measured".
- **B, conditional_compilation.rs + options.rs:1523** (S): #7 GC CBL DEFINE. Test: GC `CBL DEFINE(X=1)` + `>>IF X DEFINED` → NOX.
- **C, options.rs open_esql + interp/ir sql.rs** (M-L): #40 UNOPTIMIZED (close_on_commit/rollback=false, ambiguous updatable+scrolls, refuse scroll on explicit READ ONLY); #47/#49/#59 AUTOCOMMIT family (refuse at cursor OPEN); #51 GEN-SQLCA. Tests in crates/cobaltite-interp/tests/sql/cases.rs naming GUID-A6D23CA1, GUID-773F494B, GUID-643BE97C, HRDBRHSQLO06, GUID-F3AFCCF2; Java cross-check (cobaltite-java tests/sql.rs NOT_YET or shared).
- **D, options.rs cics_translator/cics_ecm + ir/cics.rs** (M): #29 NOLENGTH per command; #34 FUNCTION=NOOP/ABEND; #35 OPTION. Tests in tests/cics_translator.rs and interp tests/cics.rs naming SC34-7401-00 p. 91, HRCORHCPRE02, HRCORHCPRE05.
- **E, options.rs OUTDD + runtime display** (M): #22 OUTDD(name) unallocated = SYSOUT (PG 6.4 p. 36).
- **F, NUMCHECK ZON/PAC** (research M): rewrite the reason and compatibility.md:4497 now; decide on acceptance after mapping the check points (PG 6.4 pp. 388-390).

### Searched without result (for docs/evidence.md, see Notes)
- MF CBL/PROCESS statements: grep of reference/micro-focus/**/*.htm* for "CBL 文", "PROCESS 文", "CBL/PROCESS", "PROCESS statement" found only TOC hits in enterprise-developer-5.0 to 11.0 mf-toc.html, none of them about MF directives. A web search (2026-12-22) found only the IBM PROCESS(CBL) pages and the MF $SET page (HHBUCHCOMP08).
- MF >>TURN, >>PROPAGATE, >>CALL-CONVENTION, LEAP-SECOND: no hit in visual-cobol-8.0-ja and 11.0-ja pages or in toc.tsv.
- Db2 SQL processing options for IBM SQL('...'): not in reference/ (no Db2 for z/OS manual); not fetched in this read-only task.

## Notes for others
- PM: the search records above belong in docs/evidence.md (+zh, ja), which is outside this read-only task's claims. Give them to whichever task implements batch A or F.
- PM: two over-acceptances seen (outside the refusal audit). MDECK is in IBM_WITHOUT_EFFECT (options.rs:1570), but PG 6.4 says "You cannot specify the MDECK option in a PROCESS (or CBL) statement". CURRENCY(A) or a digit is accepted though PG 6.4 forbids them.
- PM: docs/compatibility.md:4497 ("a number which is not valid does not stop the program here") contradicts IBM-run.toml:25 and compatibility.md:1727-1731.
- 2026-12-23 pm: merged in batch 204 (main ba9b42ad1, pushed); 2663 passed, golden full, NIST unchanged.
