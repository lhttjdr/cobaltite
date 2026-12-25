---
id: T0632
title: "Pro*COBOL Method 4: SELDI/BNDDI indicators are read and written as 4 bytes, Oracle's samples declare PIC S9(4) COMP"
owner: manual-researcher (step 1), procobol-engineer (step 2)
priority: high
size: M
estimate_h: 1.4
actual_min: 12
progress: 40
started: 2026-12-26 03:44
state: planned
worktree:
branch:
depends: T0561, T0622, T0623, T0571
claims: step 1: docs/evidence/sql.md (the record is handed over in this file, not written while T0561 is open); step 2: oracle_put_row and oracle_values in cobaltite-description/src/sql.rs, CobolSql.java, sqladr_buffer in cobaltite-ir/src/sql.rs, the Method 4 tests, docs/using/input/sql.md
---

## Brief

Found in T0561 (tasks/T0561-*.md, Result, "Method 4": evidence, consequences, design, files affected). A wrong result: with PIC S9(4) COMP tables, SEL-DI(j) shows 0 instead of the cut length, and a NULL bind can be sent as not NULL.

Step 1, research (no code): which width and usage do the Pro*COBOL guides of every version in reference/oracle (1.8 to 26, ja too), their release notes, the samples and the OCI/Pro*C descriptions of the SQLDA (short **I) give for SELDI/BNDDI, SELDFCLP/BNDDFCRP, and is the S9(9) example of 11-18 (10.2) corrected in a later version? What does a guide say of a program with S9(9)?
Step 2, code, after batch 279.

## Time

- 2026-12-26 03:44 → 03:56 manual-researcher (12 min)

## Log

- 2026-12-26 03:56 manual-researcher: step 1 done. All guides in reference/oracle read (list in Result), Pro*C chapter 15 of 9.2 to 26 fetched, web searched. Progress 40: step 1 of 2 finished, step 2 (code) is the larger one. No code, no docs changed, EC2 not used.

## Result

### Step 1: conclusion

**The rule is 2 bytes: a signed 2-byte binary, PIC S9(4) COMP, in the byte order of the machine (COMP-5 on byte-swapped platforms), for select and bind.** The rows of `FOR :n` are 2 bytes apart. SEL-DI PIC S9(9) COMP occurs in one example only, which was never corrected. No text says what such a table gets: make it a **registered point, default `refuse`**; `unguaranteed` = 2 bytes at the address; no `measured` (no allowed source).

Not to be confused: SELDI/BNDDI, SELDFCLP/BNDDFCLP and SELDFCRCP/BNDDFCRCP (so spelt, not "DFCRP") are fields of the descriptor, not indicator tables. The indicators are SEL-DI/BND-DI, whose addresses are in SELDI/BNDDI.

### Declarations of the indicator tables

| Place | Versions read | Declaration |
| --- | --- | --- |
| Figure 11-1 (12-1, 4-1), SEL-DI and BND-DI | 8.0.5, 8.1.5, 8.1.6, 9.0, 9.2, 10.1, 10.2 (11-4), 11.1, 11.2, 12.1, 12.2, 18, 19 (11-5); 10.1 and 10.2 ja | S9(4) COMP |
| Figure 11-1 "(64 bit)", SEL-DI and BND-DI | 21 (image `img/pco81005.jpg`, online page) | S9(4) COMP-5 |
| Figure 11-1 "(64 bit)" | 23 (11-5), 26, 26 ja | only SELDSC/BNDDSC, tables not shown |
| Example "Declare the SQLDAs", SEL-DI | every version, 1.8 to 26, en and ja: 1.8 ch. 4, 8.0.5 12-25, 9.2 11-26, 10.2 11-18, 11.2 11-18, 19 11-21, 23 11-21, 26 page 21 of 41; topic 11.6.2, GUID-6F093975 | **S9(9) COMP**, never corrected |
| Host tables with Method 4, BND-DI | every version (10.2 11-29, 19 11-33, 26 page 33 of 41; GUID-3CE8E1BC); not found in the text of the 10.1 ja PDF | S9(4) COMP |
| Sample Program 10, SEL-DI and BND-DI | every version (10.2 11-32, 11-33; 19 11-37; 26 pages 36, 37; GUID-C057FFDB); procobol-samples/sample10.cbl lines 42, 73 | S9(4) COMP |

- Not read: the figure of 20 and of the ja HTML guides (an image without text), of 1.8 and 8.0.3 (image). The 11.1 ja set here has no Method 4 chapter.
- 9.2 has the S9(9) example on 11-26; in 10.2, 11-26 is Figure 11-7, without PICTURE. docs/using/input/sql.md:602 cites "11-18 and 11-26" as if both were of 10.2.

### Text that gives the width

- SELDI | BNDDI "contains the addresses of data buffers that store indicator-variable values" (10.2 11-8; GUID-50504330), and an indicator variable
  - "must be explicitly declared as PIC S9(4) COMP" (all guides 8.0.3 to 26; 19 and 26: 4.4.2);
  - "must be declared as a 2-byte integer" (all guides 8.0.5 to 26; 10.2 5-3).
- PCC-00024 and PCB-00229 "Indicator variable has wrong type or length": "Indicator variables must be defined as 2-byte integers" (Error Messages 8.0.5 to 9.2; 10.2 55-8 and 56-4; 11.2 108-9 and 109-4). They are for indicators in the Declare Section; nothing says the precompiler checks SEL-DI.
- Pro*C, chapter 15, same words for the same field: `short **I; /* Ptr to Arr of addresses of indicator vars */` in 9.2, 10.2, 11.2, 19 (15.2.3, GUID-54CB400D), 21, 23 and 26. Not in reference/ yet.
- Pro*C 15.6.19 "Using Host Arrays" (19: GUID-94EB52EA) settles the stride: `short ind_dept[ARRAY_SIZE]`, `binda->I[2] = ind_dept`, `ind_dept[3] = -1; /* set indicator to -1 to insert NULL */`, then `EXEC SQL FOR :array_size EXECUTE`.
- OCI 19, OCIBindByName and OCIDefineByPos, `indp`: "a pointer to sb2 or an array of sb2"; OCI 7.3 `[sb2 *indp]`.
- Usage: "For byte-swapped platforms, use COMP5 instead of COMP when declaring a SQLDA" (10.2 11-3).
- Descriptor fields: SELDI, SELDFCLP, SELDFCRCP S9(9) for 32 bits. For 64 bits S9(18): the note "For 64-bit platforms, use PIC S9(18) declarations instead of PIC S9(9) when declaring a SQLDA" (11.2 to 19), shown in the 64-bit figures of 21 to 26, with SELDFILL1/SELDFILL2. The indicators stay S9(4) there (figure of 21).

Corroboration, not a manual: `bndsel.cob`, the copybook the guides name for Sample 10 ("bndsel.cob 64 bit version in precomp/public"), has SEL-DI and BND-DI S9(4) in all six copies found on GitHub (clients 10.2 win32, win64, linux, linux64; one in a folder oracle11g; one unlabelled). COMP or COMP-5 by platform. Third-party copies of an Oracle file: do not copy into the repo and do not cite as evidence.

### -2

- No Method 4 chapter of any version (1.8 to 26, en and ja; Pro*C 9.2 to 26) mentions -2: only -1, 0 or "a positive integer (the value was truncated)".
- That -2 comes above 32767 is therefore an inference: the buffer holds an indicator-variable value, and 5-3 (10.2) gives -2 when the length cannot be told in it. I recommend it: the width leaves no room for the length. Say in the docs that it is inferred.

### S9(9) tables

- Searched and not told: guides, release notes, readmes, Getting Started, error messages, web.
- Derived from the 2-byte rule, not from a text:

| Table after MOVE ZERO | FETCH, NULL (-1) | FETCH, cut length n | OPEN with -1 or 0 |
| --- | --- | --- | --- |
| S9(9) COMP, big-endian | -65536, so `= -1` is false | n * 65536 | read right |
| S9(9) COMP-5, little-endian | 65535, so `= -1` is false | n | read right |

- Why not accept: a NULL is missed silently. Why not a plain error: Oracle's own guides print this declaration in every version, so the sources conflict, which is what a registered point is for.

### For step 2

1. 2 bytes read and written, stride 2 with `FOR :n`, -2 above 32767; run and Java.
2. The point is decided at `CALL "SQLADR"` when the second argument is the I field of a descriptor and the first is an elementary binary item not of 2 bytes. Where the item cannot be seen, 2 bytes are used and no refusal is possible: say so in the docs.
3. Our own programs use S9(9) and must become S9(4): tests/oracle/method4.cbl (72, 77), method4mf.cbl (76, 81), sqldaraw.cbl (55), oracle-refused/describe-nchar-method4.cbl (50), compile/sql-oracle-ibm.cbl (47), interp tests/sql/cases.rs (3064, 3068, 3231, 3299).
4. docs/using/input/sql.md:601-604 (en, zh, ja): replace 4 bytes; the stride is told (Pro*C 15.6.19); correct "11-26".
5. The host-table example (10.2 11-29 to 11-31) has one BND-DI per column for 8 rows, so rows 3 to 8 of column 1 are read from the storage behind it, whatever the width. A test must not copy it as it is.

Tests to pin it (each names its page):
- S9(4) COMP and COMP-5: cut length, 0 and -1 on FETCH, the neighbouring element and the byte after the last one unchanged (11-4, 11-8, 11-33);
- a NULL bind followed by a not-NULL one (11-8);
- `FOR :n` with a NULL in one row (11-29; Pro*C 15.6.19);
- a length above 32767: -2 (5-3);
- S9(9): refused by default, and with `unguaranteed` the values of the table above (11-18);
- the same programs in Java.

### Search record, ready to paste into docs/evidence (zh and ja still to be translated)

#### Pro*COBOL: width of the Method 4 indicators (T0632)

The indicators at SELDI/BNDDI are 2-byte integers. What a PIC S9(9) COMP table gets is told nowhere. This is what was searched (2026-12-26).

- `reference/oracle/`, pdftotext or tags removed, for `SEL-DI`, `BND-DI`, `SELDI`, `BNDDI`, `2-byte`, `half-word`, `indicator`, `-2`:
  - Pro\*COBOL guides 1.8 (Supplement), 8.0.3, 8.0.5, 8.1.5, 8.1.6, 9.0, 9.2, 10.1, 10.2, 11.1, 11.2, 12.1, 12.2, 18, 19, 20, 21, 23, 26; Japanese 10.1, 10.2, 11.2, 12.1, 12.2, 18, 19, 20, 26 (11.1 has no Method 4 chapter here).
  - Example of "Declare the SQLDAs": S9(9) in all of them. Everywhere else S9(4).
  - Release notes, readmes and Getting Started: nothing on the SQLDA indicators.
  - Error Messages 8.0.5 to 19: PCC-00024, PCB-00229 and PCC-02367, for declared indicators only.
  - `procobol-samples/sample10.cbl`: S9(4). OCI 7.3, 19 and 26: sb2.
- docs.oracle.com (curl), Pro\*C chapter 15, `short **I` in all:
  - `/cd/B10501_01/appdev.920/a97269/pc_15ody.htm`, `/cd/B19306_01/appdev.102/b14407/pc_15ody.htm`, `/cd/E11882_01/appdev.112/e10825/pc_15ody.htm`: 200.
  - `/en/database/oracle/oracle-database/{19,21,23,26}/lnpcc/Oracle-dynamic-SQL-method-4.html`: 200 (23 and 26 the same bytes).
  - `/en/database/oracle/oracle-database/21/lnpcb/img/pco81005.jpg`: Figure 11-1 (64 bit), S9(4) COMP-5.
  - `/en/database/oracle/oracle-database/19/lnoci/oci-programming-basics.html`: 200, nothing on sb2 indicators.
- WebSearch, English (`Pro*COBOL dynamic SQL method 4 SEL-DI "PIC S9(4) COMP" SELDI indicator SQLADR S9(9) wrong indicator null`) and Japanese (`Pro*COBOL 動的SQL 方法4 SELDI 標識変数 SEL-DI PIC S9(4) COMP S9(9) SQLADR 2バイト`): only copies of the same guides.
- Browser (Playwright MCP):
  - Bing, two English queries, one Japanese, one Chinese (`Pro*COBOL 动态SQL 方法4 SQLDA SELDI 指示变量 SQLADR`): unrelated pages only (matches on "Pro").
  - DuckDuckGo: image challenge, not passed. Google: `/sorry/` (HTTP 429), not bypassed.
- GitHub code search (`bndsel.cob`, `SEL-DI OCCURS`, `SELDI SQLADR COMP`, `BND-DI SQLADR`): six copies of Oracle's `bndsel.cob`, S9(4) in all; no program with S9(9) except those of this project.
- Not found: any correction of the S9(9) example, what an S9(9) table gets, -2 for the SQLDA.

## Notes for others
- 2026-12-26 03:44 pm: created from T0561.
- 2026-12-26 03:56 manual-researcher: step 1 in review; step 2 needs the decision on S9(9) (registered point, default refuse, recommended).
- 2026-12-26 03:56 manual-researcher: outside the claims, so not done: Pro*C chapter 15 (19 and 26) should go into reference/ (README row, SHA256SUMS); URLs in the search record.
- 2026-12-26 03:56 manual-researcher: the 64-bit descriptor (S9(18) addresses, SELDFILL1/2; guides 11.2 to 26): oracle_sqlda in cobaltite-ir/src/sql.rs finds the fields by name and their own size, so it should work (read, not run); no program in crates/ or apps/ has SELDFILL. Step 2 should use one 64-bit SQLDA in its tests, as production is Oracle 19c on x86_64.
- 2026-12-26 03:57 pm: step 1 accepted. Decision by the project's policy for unsettled behaviour: an S9(9) table is a registered point, refused by default, `unguaranteed` = 2 bytes at the address, no `measured`. Say in the docs that -2 above 32767 is inferred from 5-3. Step 2 (procobol-engineer) after batch 279 is merged; it also adds Pro*C ch. 15 to reference/ (README row, SHA256SUMS) and translates the search record.
