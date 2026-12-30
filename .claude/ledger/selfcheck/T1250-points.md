# T1250 review points: byte order behind an SQLDA

Rule: OpenESQL has COMP-5 behind SQLDATA and SQLIND; 8192 says the item is COMP, 4096 the indicator (cck1742952470485, BKDBDBDATAS021). Written with the study, by its author; the checker adds to them.

P1 Each cell of the matrix which is not "stays" has a row, sent and fetched, in run, compiled and Java, or the decision which leaves it out.
P2 500, 496, 492, each even and odd, with values which show the order: 1, 256, -2, the largest and the smallest. 7 and -1 alone do not prove it.
P3 8192 alone, 4096 alone, both together, 4096 on an even SQLTYPE, 8192 on 452, 484, 480 and 448: each runs or is refused, by a page or a point.
P4 The indicator by itself: COMP-5 item with COMP indicator and the reverse; a positive length of a cut text (ODBC), not only -1 and 0.
P5 Big-endian rules (`run.byte-order`, dialect IBM, the default of the tests): COMP and COMP-5 are one; the flags change nothing.
P6 Db2 and OpenESQL are told apart at one place; Db2 with the rules of IBM gives the same bytes as before.
P7 Tables in an SQLDA (flag X'0001' in SQLNAME): each element and each indicator, not only the first.
P8 DESCRIBE, then FETCH and OPEN with what it wrote, unchanged by the program: right for INTEGER, SMALLINT and BIGINT.
P9 ODBC: 492 goes as BIGINT for COMP-5 and as numeric for COMP, as the static host variables do; a function whose type tells the routine is found.
P10 The two bytes of SQLLEN of a DECIMAL stay as they are, in both orders.
P11 A COMP item with a plain 500 changes without a message: the guide names who, old and new, and the remedy, tried exactly as written; is there a place which can warn?
P12 The IR has a new field: Java reads it, compiled programs too, and no other maker of `Descriptor` is left.
P13 Each point (Db2, length at level 49) is refused where it happens, before anything is sent or fetched, at the default and at another level, and names what was searched.
P14 Tests which run with COMP items in an SQLDA stay as they are; if one is changed, the page says why.
P15 Guide, compatibility row and evidence say the same in en, zh and ja; openesql.md on USING DESCRIPTOR tells the flags.
P16 `--sql hirdb` and no `--sql`: the same point as Db2, with the remedy to name OpenESQL.
P17 The warning: never for an item which is not certain (REDEFINES, computed address), and the guide says where it cannot come.
P18 Db2 (only Db2) in the order of the machine, by the type table of IBM (r0006152 of 11.5) and dbedb2.htm: 500, 496, 492 and the indicator; the pages kept in reference/. A COMP item is right today and swapped afterwards: warning, who is affected, and a remedy WITHOUT 8192 or 4096, which Db2 does not have.
P19 (missed before) The warning where another program of the run filled the SQLDA (caller fills, called program fetches, and the reverse), and where the pointer is computed within the record of a named item (SET P UP BY): the run knows these items. Else a program changes its data without a word.
P20 (missed before) Dialect as a dimension: GC with --sql db2, openesql, hirdb and none (little-endian, tried: 117440512 for 7); rules whose `run.byte-order` is unknown or missing (GCOS, COBOL85, RM): `needs` before the order is taken.
P21 (missed before) DESCRIBE of a VARCHAR column writes 448, then FETCH: USQ143 and its remedy (the program sets 452).

Code review, round 1 (by reading, nothing run with the new code). P22 to P24 return it, P25 to P30 are binding for the commit.

P22 (reader) `each_lowered`, apps/cobaltite-cli/src/run.rs:421 and 433: `db2` is not taken out of `Source` nor given to `Options`; `..Default::default()` makes it false. So `run`, `test` and `compile` with `--sql db2` have `SqldaOrder::Open` and refuse with USQ142 what is right by Table 33; Java (java.rs:109) has Db2. 30 of the 249 programs go red in run and compiled: all of OSD-020 to 023, 036, 041, and those of 029 and 032 with db2.
P23 (valid, control) A REDEFINES at level 01, `01 X COMP. 01 Y REDEFINES X COMP-5.`, SQLDATA with ADDRESS OF X, SQLTYPE 500: `keeps_numbers` (crates/cobaltite-ir/src/pointers.rs:270) lists only the record of X, as `record_of` stops at level 01. The run warns, and its remedy "add 8192" makes a right program wrong. The guide and OSD-012 say no warning; osd-012-redefined goes red in all three ways. All records of one storage belong into the list: REDEFINES at level 01, several records of a file, LINKAGE.
P24 (claim) "The warning comes once for an item, with how often" (openesql.md, three languages; design "Each once for the run"): the text of an indicator has its value, and all have SQLTYPE, so a loop which sends 128 to 255 gives 128 warnings. Correct the text of the warning or the sentence; a row with two values.
P25 (question) OUT and INOUT of a prepared call of OpenESQL: right, as the database fills the item as FETCH does, but no row: 448 OUT with a length of 0 (USQ143 before the call), INOUT with NULL (USQ143), 500 OUT at a COMP item (runs, warning), 448 at unguaranteed, 452 as the remedy; for EXECUTE and for OPEN of a cursor of the call. openesql.md and unspecified-behaviour.md say that OPEN and EXECUTE run with 0, -1 and NULL: not for these parameters.
P26 (claim) NULL with USQ143 (449, indicator -1, length 3) runs by the guide; only USQ142 has such programs (osd-037-*-same). A program for 449, sent.
P27 (told, refusal) The guide tells a user of SQLTYPE 448 or 456 without a precompiler to name `openesql` or `db2`: with openesql it is refused again, USQ143. Say it in the row, as the message does; also "name the precompiler" in unspecified-behaviour.md. Three languages.
P28 (refusal) OSD-033 and the guide have "a rule file which does not tell the order"; only GC+GCOS and GC+COBOL85 have programs. A program with such a file, and the remedy "set byte-order in the rule file" tried as written.
P29 (claim) json.md: `run.sql.sqlda-order` from `run` and `test`: no test reads a document with this ID, and none compares `SQLDA_ORDER` of the runtime with `ids::RUN_SQLDA_ORDER` (as program_address.rs:337 does for `run.program.not-given`).
P30 (claim) USQ142 and USQ143 are new points whose web search was in English only: Japanese and Chinese before the commit (evidence.md). And osd-026-point says "the item is as before" and shows nothing of it: correct the title or show it.

Code review, round 2 (uncommitted on ec4e3d472, by reading). P22 to P29 are done. P30: searched, but what was found was not read. P31 returns it to the design.

P31 (missed before, by design and code review; evidence) USQ143 and the message "no page tells which one the SQLTYPE means": the chapter Data Types says "If you are using OpenESQL, the length field must be defined as COMP-5": dbdtyp.htm, "Variable-length Character Strings", in reference/micro-focus: server-express-2.0, 4.0-sp2, 5.0, net-express-4.0, 5.0; the same in Japanese in BKDBDBDTYP.html of enterprise-developer-2.1-ja, 2.2-ja, 2.2-u1-ja. Net Express 3.0 and, from BKDBDBDTYPU015 of 2.3 on, xmk1742952487196 of 11.0 and 12.0 have COMP or COMP-5 without this sentence. So for these releases a plain 448 or 456 has a COMP-5 length, which is also what DESCRIBE, then FETCH needs (OSD-034), and today this right program is refused. The design decides: plain 448 and 456 as COMP-5 with the warning of a COMP item, as 500 has it, for which releases, and what is left of the point (8192 with them; 11.0 and 12.0). Rows OSD-017, 018, 034, 035, 047, 048, 050, the guide and evidence follow.
P32 (told) `searched` of USQ142 and USQ143 in sql.toml and Unspecified.java name the web in English alone, and USQ142 "no manual of HiRDB is at hand". docs/evidence/sql.md has dbdtyp.htm "found by title and not read": it is in reference/. All words on HiRDB (Rust, Java, sql.toml, unspecified-behaviour.md, guide, design, OSD-037, in three languages) are read again when they are done. Do not tell a user of HiRDB in one sentence that its SQLDA is not executed yet and that SQLTYPE 484 helps: 484 is no code of HiRDB either.
