---
id: T0634
title: "Pro*COBOL: a VARCHAR whose length field is short gets a longer value of a PL/SQL block whole; no guide read says what Oracle does"
owner: manual-researcher, then procobol-engineer
priority: high
size: S
estimate_h: 0.8
actual_min: 17
progress: 100
state: merged
worktree: ../koopa-rs-t0632-method4-indicators
branch: t0632-method4-indicators
commits: a44ec663d 0eb39a925
depends: T0571
started: 2026-12-26 03:50
updated: 2026-12-26 10:10
claims: crates/cobaltite-rules/unspecified/sql.toml (one point), description/src/sql/{oracle,to_database}.rs, CobolSql.java, docs unspecified-behaviour.md, interpreters.md
---

## Brief

From the review of T0571. The guides (10.2 6-1, 6-2, 6-8; 9.2, 19, 23, 26 alike) say that the program must set the length field to the declared maximum before a block, not what happens when it does not. Today a longer value is given whole, silently. Search first the OCI guides (maxlen and alen of an IN OUT bind), Pro*C guide, error messages manual (ORA-06502, ORA-01458, SQL-02xxx), old Pro*COBOL supplements. If nothing settles it: register a USQ point (refuse by default), in run and Java, tests at two levels, docs en/zh/ja.

## Time
- 2026-12-26 03:50 → 2026-12-26 04:00 manual-researcher (10 min)
- 2026-12-26 05:42 → 05:48 procobol-engineer (6 min)
- 2026-12-26 06:02 → 06:07 reviewer (1 min, of 6 for five tasks)

## Log

- 2026-12-26 04:00 manual-researcher: step 1 (research) done, nothing outside this file changed. Progress 30%: 1 step of research done; the point, run and Java, tests and docs are left (estimate 0.5 h, unchanged).
- 2026-12-26 06:01 procobol-engineer: step 2 written, uncommitted, not compiled. Patch C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/procobol-280/T0634.patch, on top of T0632.patch. Progress 85: the EC2 run is left. Blocked: needs EC2.
- 2026-12-26 10:10 procobol-engineer: tested on EC2 and committed as 0eb39a925 (vendor/oracle: a44ec663d). Numbers, found defects and time: T0649.

## Result

### Step 2: code (uncommitted, not compiled)

- USQ096 `unspecified.sql.block-varchar-short-length` (SQL): refused by default and at measured; `unguaranteed` gives the value whole with a warning. Run, compiled, interpreter of PL/SQL and Java: `short_length_field` in description/src/sql.rs, `shortLengthField` in CobolSql.java. Nothing is put into any host variable before the refusal (`give_back` checks all values first); the block itself has run, as with USQ056.
- CALL ... INTO belongs to the point: 10.2, 6-16 (19c, 6.8.2.2) puts CALL under the rules of blocks.
- interpreters.md (en, zh, ja) says that MAX_STRING_SIZE=EXTENDED with CALL ... INTO is not measured.
- Tests: cases.rs `a_varchar_of_a_block_with_a_short_length_field_usq096_6_1` and a case in `blocks_of_pl_sql_by_the_interpreter`; unspecified_sql.rs; oracle.rs `a_varchar_with_a_short_length_field_usq096_t0634`. T0506, T0534 and T0571 of oracle.rs now set the length field or the level.

EC2 commands (one run for the five tasks of this worktree; filter `test result|FAILED|panicked|error:|overflow|signal`):

1. `ec2.sh t0632-method4-indicators 'cargo check --locked --workspace --tests'`
2. `ec2.sh t0632-method4-indicators 'cargo test --locked --no-fail-fast -p cobaltite-rules'`
3. `ec2.sh t0632-method4-indicators 'cargo test --locked --no-fail-fast -p cobaltite-interp --test sql'`
4. `ec2.sh t0632-method4-indicators 'cargo test --locked --no-fail-fast -p cobaltite-java --test sql --test unspecified'`
5. `ec2.sh t0632-method4-indicators 'cargo test --locked --no-fail-fast -p cobaltite-cli --test compile sql'`
6. once 1 to 5 pass: `ec2.sh t0632-method4-indicators 'tools/oracle-test.sh'` (oracle and oracle_sjis)


**Not settled: a point to register.** No page says what happens to a value longer than the length field but within the declared length. The pages lean towards the length field being the limit; none gives whole, cut or an error for this case.

Evidence (all read in the files of `reference/oracle/` unless a URL is given):

- What the program must do. Pro\*COBOL Programmer's Guide 19, 6.1.2 (GUID-9F511045), p. 6-1: "When entering a PL/SQL block, Oracle automatically checks the length fields of VARCHAR host variables. Therefore, you must set the length fields before the block is entered. ... For output variables, set the length field to the maximum length allowed by the string field." 6.4.3 (GUID-823348E3), p. 6-9: "you must initialize the length field before entering the block". The same: 8.0.5 (4-29, 6-10), 8.1.5 (6-2, 6-12), 9.2 (6-2, 6-11), 10.2 (6-1, 6-8), 11.2 (6-1, 6-8), 12.2 and 21 (6-1, 6-9), 23 and 26 (6.1.2, 6.4.3), the Japanese guide 19, Pro\*COBOL Supplement 1.8 (ch. 1), Oracle Precompilers 1.8 (ch. 5), PL/SQL User's Guide 2.3 (ch. 9).
- IN OUT: the guides give two rules which exclude each other (input: the length of the value; output: the maximum) and do not speak of a variable that is both.
- CALL: 6.8.2.2, p. 6-17: "The concepts presented earlier for the embedded PL/SQL block holds true for the CALL statement." So CALL is in the point.
- Truncation. 6.1.3.2 (GUID-EDB24807), p. 6-2, and 6.5.2 (GUID-DB2A26EF), p. 6-10: "PL/SQL does not raise an exception when a truncated string value is assigned to a host variable. However, if you use an indicator variable, PL/SQL sets it to the original length of the string." It does not say whether the limit is the length field or the declared length.
- Nearest page for the length field as the limit: Pro\*C/C++ 19, 5.1.4 "VARCHAR Variables and Pointers" (GUID-6601390B): "When you use a pointer to a VARCHAR as an output host variable, the program interface determines the variable's maximum length by checking the length member ... So, your program must set this member before every fetch." The same in Pro\*C 2.2 and 8.0.4. It is only for pointers, whose size the precompiler does not know, and for SELECT and FETCH.
- Pro\*C/C++ 19, 7.3.3 (GUID-41DF2AB2): the same rule as Pro\*COBOL, "(as well as CHARZ and STRING)"; no consequence told.
- OCI 7.3, ch. 3, VARCHAR2, Output: "Specify the desired length for the return value in ... the PROGVL parameter of OBNDRA or OBNDRV for PL/SQL blocks"; OCI 19 and 26 say the same of value_sz. OCI 7.3, ch. 4, OBNDRA, alen: "This is the effective length of the bind variable element, not the size of the array"; "you can change the data length of the bind variable without rebinding. However, the length cannot be greater than that specified in alen"; arcode can tell "that data in progv has been truncated", ORA-01406. OCI 19: alenp is IN/OUT, the maximum is value_sz. None tells which of the two SQLLIB gives the length field to.
- Error messages, 8.0.5 to 21 and the error help pages: ORA-01458 is a buffer below the 2-byte minimum; ORA-01459 a length "less than the minimum required or greater than its length at bind time minus two bytes", so not a short one; ORA-01480 is a missing null of STRING; ORA-06505 is 32767 bytes of contiguous memory; ORA-06502 is a general value error; no SQL-02xxx is about it.
- The samples in `reference/oracle/procobol-samples` set -LEN only for input (user name, password, SQL text); none has a VARCHAR OUT of a block.

**Point to register** (class unknown, scope ORACLE; suggested name `unspecified.sql.block-varchar-short-length`):

- Place: a static or dynamic PL/SQL block, or CALL, gives a VARCHAR host variable a value longer than its length field was at entry and not longer than its declared length. Counted in the unit of the length field (characters for PIC N, 4.6). A length field of 0 is in it.
- Not in it: a value no longer than the length field (as the guide wants); a length field below 0 or above the declared length (refused already, T0571); a value longer than the declared length (`cut_refused`, sql.rs, 6.1.3.2); SELECT and FETCH outside a block, where Pro\*COBOL sets the field itself (4.6).
- `refuse` (default): stop with the pages above. It can only be known when the value comes back, so the block has run in the database, as with USQ056; refusing every short field before the block would refuse each plain IN variable. The message should tell the program to move the declared length to the length field before the block.
- `unguaranteed`: `whole`, as today: the value whole, the length field its length, the indicator 0, with the warning. It is the only behaviour that needs nothing more invented. It is a choice, not the likelier one: the pages lean towards a limit at the length field. The warning should say that Oracle may cut the value or end the block.
- Not offered: `cut` at the length field with the indicator the original length. SQLWARN and SQLSTATE 01004 are not told for a block (`cut_refused`), and Oracle Database Free gives ORA-06502, not a cut, for a value beyond a bind in the database character set (T0455, USQ051, USQ056).
- `measured`: none. The behaviour depends on how SQLLIB binds, which is no allowed source; Oracle Database Free would only show what an OCI bind of our own choice does.

**Tests that should pin it**, each naming 6-1 (GUID-9F511045), 6-9 (GUID-823348E3) and 6-2 (GUID-EDB24807):

1. OUT with the length field short, and with 0: refused at the default, whole with a warning at `unguaranteed`; run and Java, description and database.
2. IN OUT with the length of the input, lengthened by the block: the same, two levels.
3. CALL with a VARCHAR argument (6-17, 6.8.2.2): the same, two levels.
4. The boundary: a value exactly as long as the length field, and a length field at the declared maximum: accepted without a warning.
5. An IN variable with a short field which the block does not change: accepted without a warning.

### Search record (ready for docs/evidence/sql.md; zh and ja to be written with it)

## Pro\*COBOL: a VARCHAR whose length field is short gets a longer value of a block (T0634, 2026-12-26)

No page tells what a block or CALL does when it gives a VARCHAR host variable a value longer than its length field but within its declared length.

- **What the manuals say:**
  - Pro\*COBOL Programmer's Guide 19c, 6.1.2 (GUID-9F511045) and 6.4.3 (GUID-823348E3): the program must set the length field to the maximum before the block. 6.8.2.2: the same concepts hold for CALL.
  - 6.1.3.2 (GUID-EDB24807) and 6.5.2 (GUID-DB2A26EF): a cut value raises no exception, and the indicator gets the original length; not which length cuts it.
  - Pro\*C/C++ 19c, 5.1.4 (GUID-6601390B): for a pointer to a VARCHAR, in SELECT and FETCH, the length member is the maximum length. 7.3.3 (GUID-41DF2AB2): the rule of 6.4.3, also for CHARZ and STRING.
- **Local manuals, `reference/oracle/`, searched for "length field", "length component", "truncated", "alen" and 長さフィールド:** Pro\*COBOL guides 8.0.3 to 26, the Japanese ones held as HTML, the Supplement and Precompilers 1.8, the readme files and release notes, Pro\*C 19, OCI 7.3, 19 and 26, PL/SQL User's Guide 2.3, 8.0.5 and 10.2, PL/SQL Language Reference 19 and 26, the samples. Error Messages 8.0.5 to 21: ORA-01458, 01459, 01480, 06502, 06505 and SQL-02xxx; none is about a short length field.
- **Fetched from docs.oracle.com (200):** Pro\*C 2.2 (`cd/A57673_01/DOC/api/doc/PC_22/ch03a.htm`, `ch05.htm`), 8.0.4 (`cd/A58617_01/server.804/a58233/dev.htm`, `plsql.htm`), 8.1.5 (`cd/A69464_01/nt_815/server.815/a68022/plsql.htm`), 9.2 (`a97269/pc_07pls.htm`), 10.2 (`b14407/pc_07pls.htm`, `pc_15ody.htm`), 19, 21, 23 and 26 (`lnpcc/embedded-PL-SQL.html`, `datatypes-and-host-variables.html`, `Oracle-dynamic-SQL-method-4.html`); OCI 8.0.4 (`a58234/basics.htm`, `bind_def.htm`, `oci_func.htm`) and 8.1.7 (`a76975/oci02bas.htm`, `oci05bnd.htm`); the error help of ORA-01406, 01458, 01459, 01460, 01480, 06502 and 06505. The same sentences, no consequence.
- **Not reached:** `community.oracle.com/thread/536701` 403, community.hpe.com 403, the comp.nus.edu.sg mirror 401. No My Oracle Support note was found; its notes need a login.
- **WebSearch (extended):** `Pro*C VARCHAR .len not initialized before PL/SQL block OUT parameter ORA-06502`, `Pro*COBOL VARCHAR host variable -LEN stored procedure OUT parameter ORA-06502 OR ORA-01458`, `Oracle Call Interface alenp IN OUT bind PL/SQL block maximum length`, `My Oracle Support Pro*C VARCHAR OUT parameter ... ".len" must be set to maximum`, one in Chinese and one in Japanese: Oracle's guides above, and pages on C#, JDBC and PHP binds.
- **Browser (Playwright):**
  - Yahoo! JAPAN: `"Pro*COBOL" VARCHAR 長さフィールド PL/SQLブロック 出力ホスト変数 ORA-06502`, `"Pro*C" VARCHAR .len PL/SQL OUT parameter "ORA-06502" set len maximum before call`, `"Pro*C" varchar len 初期化 PL/SQL OUT パラメータ ORA-06502`, `site:asktom.oracle.com pro*c varchar len out parameter ORA-06502`: Oracle's guides and error messages, and Ask TOM questions on other subjects (the first one opened: a CHAR parameter inside PL/SQL).
  - Bing: `"Pro*COBOL" VARCHAR "length field" PL/SQL block output "ORA-06502"` gave dictionary pages; a second query gave entries without a readable text.
  - Google 429, DuckDuckGo a challenge; not bypassed.

## Notes for others
- 2026-12-26 03:46 pm: created from the review of T0571.
- 2026-12-26 04:00 manual-researcher: the point also reaches the host variable of CALL ... INTO (6.8.2.2), which T0571 binds by its declared length whatever its length field has; decide there or here. The USQ number: USQ091 to USQ093 are used by T0624, USQ100 is named in T0561; the PM picks the next free one. Web pages read were not added to reference/ (outside the claims); the page that matters most (Pro*C 19, 5.1.4) is held already.
- 2026-12-26 04:00 pm: step 1 accepted: point USQ095 (USQ091, 092, 094 T0624, USQ093 T0561), refuse by default, `unguaranteed` = whole, no `measured`. CALL ... INTO a VARCHAR belongs to it if 6-17 (6.8.2.2) puts the INTO variable under the rules of blocks: read the page first; if it does not, leave it sized by the declared length and say why. Step 2 after batch 279.
- 2026-12-26 04:59 pm: from the review of T0571: interpreters.md (en/zh/ja) must say that CALL ... INTO with MAX_STRING_SIZE=EXTENDED is not measured: do it here.
- 2026-12-26 05:31 pm: dispatched from main 43bb80a51 in t0632-method4-indicators, code first without the box (batch 280).
- 2026-12-26 06:01 procobol-engineer: CALL ... INTO with a value longer than the declared length is cut by the rules of a FETCH, while a block refuses that; not changed, the guides do not tell the two apart (6-16).
- 2026-12-26 06:02 pm: written; review of the patches dispatched.

## Review

- 2026-12-26 06:07 reviewer: **PASS**, T0634.patch, by reading, nothing compiled.
  - 10.2, 6-16 read: "The concepts presented earlier for the embedded PL/SQL block holds true for the CALL statement", followed by the syntax with INTO :ret_var, "the optional host variable which receives the result". It does not speak of the length field of ret_var itself; taking INTO into the point is an inference from the general sentence, and a sound one. 6-1 and 6-8 say what the message quotes.
  - Programs which set the field to the declared length, inputs which the block leaves alone, and IN OUT with a value not longer than the field are not touched. IN OUT with the length of the input and a longer value back is refused; that is what 6-1 leaves open.
  - Checked before any host variable of the block is written, with the length fields as before, also for one variable given twice; Rust and Java equal; run and compiled share the code. No existing program under tests/oracle*, and no other case in cases.rs, was found which now meets the point. Three levels, 370/69/32 totals, registry, inventory, three languages agree.
- 2026-12-26 06:07 pm: review PASS; ready for the EC2 round of batch 280.
- 2026-12-26 10:13 pm: re-review of the late fixes PASS; in the full test of batch 280.
- 2026-12-26 10:33 pm: batch 280 pushed, main df52d6b2f.
