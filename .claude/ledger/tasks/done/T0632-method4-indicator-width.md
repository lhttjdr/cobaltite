---
id: T0632
title: "Pro*COBOL Method 4: SELDI/BNDDI indicators are read and written as 4 bytes, Oracle's samples declare PIC S9(4) COMP"
owner: manual-researcher (step 1), procobol-engineer (step 2)
priority: high
size: M
estimate_h: 1.4
actual_min: 31
progress: 100
started: 2026-12-26 03:44
state: merged
worktree: ../koopa-rs-t0632-method4-indicators
branch: t0632-method4-indicators
commits: a44ec663d 0eb39a925
depends: T0561, T0622, T0623, T0571
updated: 2026-12-26 10:10
claims: step 1: docs/evidence/sql.md (the record is handed over in this file, not written while T0561 is open); step 2: oracle_put_row and oracle_values in cobaltite-description/src/sql.rs, CobolSql.java, sqladr_buffer in cobaltite-ir/src/sql.rs, the Method 4 tests, docs/using/input/sql.md
---

## Brief

Found in T0561 (tasks/T0561-*.md, Result, "Method 4": evidence, consequences, design, files affected). A wrong result: with PIC S9(4) COMP tables, SEL-DI(j) shows 0 instead of the cut length, and a NULL bind can be sent as not NULL.

Step 1, research (no code): which width and usage do the Pro*COBOL guides of every version in reference/oracle (1.8 to 26, ja too), their release notes, the samples and the OCI/Pro*C descriptions of the SQLDA (short **I) give for SELDI/BNDDI, SELDFCLP/BNDDFCRP, and is the S9(9) example of 11-18 (10.2) corrected in a later version? What does a guide say of a program with S9(9)?
Step 2, code, after batch 279.

## Time

- 2026-12-26 03:44 → 03:56 manual-researcher (12 min)
- 2026-12-26 05:31 → 05:41 procobol-engineer (10 min)
- 2026-12-26 05:42 → 05:45 reviewer (4 min)
- 2026-12-26 05:48 → 05:51 procobol-engineer (3 min)
- 2026-12-26 06:02 → 06:07 reviewer (2 min, of 6 for five tasks)

## Log

- 2026-12-26 03:56 manual-researcher: step 1 done. All guides in reference/oracle read (list in Result), Pro*C chapter 15 of 9.2 to 26 fetched, web searched. Progress 40: step 1 of 2 finished, step 2 (code) is the larger one. No code, no docs changed, EC2 not used.
- 2026-12-26 05:41 procobol-engineer: step 2 written, uncommitted: 2-byte indicators in run and Java, USQ095, tests, docs (en, zh, ja), reference/. Nothing compiled or run (box stopped). Patch: C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/procobol-280/T0632.patch (39 files). Progress 80: only the EC2 run and what it finds are left. State blocked: needs EC2.
- 2026-12-26 06:01 procobol-engineer: the two MUST-FIX of the review and the unsigned case written, uncommitted, not compiled. Patch C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/procobol-280/T0632-review.patch, on top of T0634.patch. Blocked: needs EC2.
- 2026-12-26 06:09 procobol-engineer: review point done: the indicators of `oracle_method_4_integer_byte_order` have the USAGE of the SQLDA. In T0647-review.patch; time counted in T0647.
- 2026-12-26 10:10 procobol-engineer: tested on EC2 and committed as 0eb39a925 (vendor/oracle: a44ec663d). Numbers, found defects and time: T0649.

## Result

### After the review (uncommitted, not compiled)

- A COMP indicator with little-endian rules is USQ053 (widened, no new code; own text with 11-3, F.1.2 and the ways out COMP-5 and MAKESYN), item and group, refused at every level: `oracle_method_4_indicators_big_endian_usq053_11_3`, which also runs COMP-5 and MAKESYN "COMP-5" = "COMP".
- "In bytes" and the length are marked as inferred from 5-3 in docs, comments and tests. No disagreement with 5-3: its "characters" are for PIC N and PIC G (4-23), which dynamic SQL does not take (4-29).
- An indicator without a sign (PIC 9(4) COMP) is USQ095.
- Order of the patches: T0632, T0634, T0632-review, T0643, T0645, T0644.

### Step 2: code (uncommitted, not compiled)

- Run and Java: METHOD_4_INDICATOR = 2, width and stride, in oracle_values and oracle_put_row (cobaltite-description/src/sql.rs), oracleValues and oraclePutRow (CobolSql.java); -2 above 32767.
- USQ095 `unspecified.sql.method4-indicator-not-2-bytes` (scope SQL): sqladr_indicator in cobaltite-ir/src/sql.rs, at lowering, so for run, compiled and Java. Refused by default and at measured; unguaranteed = two-bytes with a warning. A number which is no 2-byte binary is refused (COMP-3, DISPLAY, COMP-1, S9(18) too); PIC X is not looked at.
- Also corrected: the USQ053 check of CALL "SQLADR" looked up a GLOBAL item of an outer program in the inner program's items (sqladr_buffer).
- Tests: cases.rs oracle_method_4_indicators_have_2_bytes_5_3_11_4_11_8, oracle_method_4_indicators_of_other_sizes_usq095_11_18 (interp and java); unspecified_sql.rs method_4_indicators_which_are_not_2_bytes_11_18; with a database oracle/method4ind.cbl (MF, COMP-5, 64-bit SQLDA, double-byte text). Our S9(9) programs changed to S9(4).
- Expected outputs written by hand, to check in the first run: oracle/method4.out, method4mf.out (five digits for S9(4) COMP-5), method4ind.out.

EC2 commands (filter: `test result|FAILED|panicked|error:|overflow|signal`):

1. `ec2.sh t0632-method4-indicators 'cargo check --locked --workspace --tests'`
2. `ec2.sh t0632-method4-indicators 'cargo test --locked --no-fail-fast -p cobaltite-rules'` (registry, manual_pages, inventory)
3. `ec2.sh t0632-method4-indicators 'cargo test --locked --no-fail-fast -p cobaltite-interp --test sql'`
4. `ec2.sh t0632-method4-indicators 'cargo test --locked --no-fail-fast -p cobaltite-java --test sql --test unspecified'`
5. `ec2.sh t0632-method4-indicators 'cargo test --locked --no-fail-fast -p cobaltite-cli --test compile sql'`
6. once 1 to 5 pass: `ec2.sh t0632-method4-indicators 'tools/oracle-test.sh'` (oracle, oracle_sjis)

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
- 2026-12-26 05:31 pm: dispatched from main 43bb80a51 in t0632-method4-indicators, code first without the box (batch 280).
- 2026-12-26 05:41 procobol-engineer: outside this task: a Method 4 FETCH which cuts a text sets no SQLWARN(2), as a static FETCH does, and without an indicator address cuts it silently (read in oracle_put_row, not run; no manual looked up for it).
- 2026-12-26 05:42 pm: written; review of the patch dispatched; the agent goes on in the same worktree.

## Review

- 2026-12-26 05:45 reviewer: **MUST-FIX** (2). Patch T0632.patch against 43bb80a51, by reading; nothing compiled or run. Names, not lines, as the worktree moves.
  1. `sqladr_indicator` (cobaltite-ir/src/sql.rs): `size == 2 && is_binary` accepts a binary in either byte order, and the runtime writes in the order of the machine. With the rules of Micro Focus, `SEL-DI PIC S9(4) COMP` (big-endian there) therefore shows a cut length swapped and without a warning: 9 becomes 2304, -2 becomes -257 (-1 and 0 are right). 11-3 asks for COMP5 there, and the message of USQ095 says so too, but nothing refuses or warns. `docs/using/input/sql.md` tells it only of an INTEGER buffer ("holding 1 is read as 16777216"), and no test has a COMP indicator whose length is read with those rules. The same table passed as its group (`USING XSELDI SELDI(1)`) is refused, but by USQ053, whose text calls the indicator the length field of a VARCHAR. Wanted: for SELDI/BNDDI decide the byte order in `sqladr_indicator` (is_little against `rules.is_little_endian`), skip the USQ053 check for those two fields, test elementary item and group at the default and at a non-default level. Whether it joins USQ095 (its `what` and `why` then need the byte order) or is a point of its own is the PM's decision, as real programs with COMP and only NULL checks would be refused by default.
  2. "Length in bytes (11-8)" is not on that page: 11-8 has only "a positive integer (the value was truncated)". The length is in 5-3, which says "expressed in characters, instead of bytes, for multibyte Globalization Support host variables". Places: `docs/using/input/sql.md` (en, zh, ja: "NULL, 0, or the length in bytes when a text is cut (11-8)"), the comment of `oracle_method_4_indicators_have_2_bytes_5_3_11_4_11_8`, the headers of `method4ind.cbl` and `method4ind.toml`, and "chapter 11 has only -1, 0 and the length" in `oracle_put_row` and its Java twin. Cite 5-3 for the length and call its use for Method 4, and bytes for PIC X, inferred, as the docs already do for -2.
- Checked and right:
  - Pages: 11-4 and 11-32/33 S9(4) COMP, table before 11-29 S9(4), 11-18 S9(9), 5-3 (2-byte integer; -2), 11-8; Pro*C 19 `short **I`, `short ind_dept[ARRAY_SIZE]`. Both new files are in reference/ and match SHA256SUMS.
  - Width 2 and stride 2 for select and bind, -1/0/length/-2, NULL binds, the same in Rust and Java; run and compiled share the code; USQ095 is decided at lowering, so for all three.
  - No wrong refusal by USQ095 found for S9(4) COMP/COMP-5, LINKAGE items, tables, GLOBAL items, or PIC X. Only a group whose first item is S9(9) and is redefined as S9(4) is refused though it could be meant right; rare, accepted.
  - An address taken into another item and moved to SELDI is not seen; 2 bytes are used. The docs say so.
  - USQ053 with GLOBAL items: `owner` gives the right program; tested in a contained program.
  - Expected outputs calculated by hand and equal: method4, method4mf, method4ind, the two new tests in cases.rs, the changed ones (+0000), T0623 (BND-DI -1 stays NULL).
  - Registry, Unspecified.java, inventory, 369/68/31 totals, compatibility notes, en/zh/ja agree. No compile error seen.
- Doubt, not required: `PIC 9(4) COMP` (unsigned) passes as a 2-byte binary, and a NULL is then 65535.
- 2026-12-26 05:46 pm: 2 MUST-FIX sent back. Decision: a COMP indicator under little-endian rules falls under USQ053 (widened), no new code; unsigned items under USQ095.
- 2026-12-26 06:02 pm: written; review of the patches dispatched.

- 2026-12-26 06:07 reviewer: second review, T0632-review.patch, by reading, nothing compiled: **MUST-FIX** (1).
  1. `oracle_method_4_integer_byte_order` (crates/cobaltite-interp/tests/sql/cases.rs) was not changed and will fail. Its case "A COMP buffer there holds 1 as 00 00 00 01" runs `program("COMP-5", "COMP")` with the rules of Micro Focus, and `{buffers}` is the USAGE of BND-DI and SEL-DI too. Those are now USQ053 at `CALL "SQLADR"`, so the lowering fails and the helper panics. Give the indicators a USAGE of their own (COMP-5 in that case) and keep BND-NUM and SEL-NUM in COMP. sql.md (en, zh, ja) names this test as the pin of the 16777216 of a COMP buffer.
  - Both earlier points are done: item and group give USQ053 with its own text at three levels, the VARCHAR text no longer appears, COMP-5 and MAKESYN give 7/-1/0 and -2/300/-1; unsigned is USQ095 at three levels; 11-8 and 5-3 are cited for what they say (4-29 has "No Dynamic SQL"), en, zh, ja alike.
- 2026-12-26 06:07 pm: one test fix sent back; then ready, no further review.
- 2026-12-26 06:09 pm: test fix reported (T0647-review.patch); ready for the EC2 round of batch 280.
- 2026-12-26 10:13 pm: re-review of the late fixes PASS; in the full test of batch 280.
- 2026-12-26 10:33 pm: batch 280 pushed, main df52d6b2f.
