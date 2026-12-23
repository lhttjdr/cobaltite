---
id: T0282
title: "Pro*COBOL: bind PIC N host variables as NVARCHAR2 in NLS_NCHAR (national BindKind)"
owner: procobol-engineer
priority: high (Japanese; raised 2026-12-23 by the user)
size: M
estimate_h: 2.5
actual_min: 58
progress: 100
state: merged
worktree: ../koopa-rs-t0282-pic-n-nvarchar2
branch: t0282-pic-n-nvarchar2
depends: [T0288]
claims: [crates/cobaltite-plsql-base (BindKind), crates/cobaltite-description sql binds, Java mirror]
evidence: [tasks/T0252-procobol-raw-bytes-runtime.md Result/Open]
commits: [60c363d03, 8cd112b19]
finished: 2026-12-23 12:07
updated: 2026-12-23 12:36
---

## Brief

With NLS_LANG bytes (T0252), a PIC N host variable holding a character outside NLS_LANG's set is refused, because it is sent as VARCHAR2 in that set, while Pro*COBOL sends it in NLS_NCHAR. Add a national BindKind and bind PIC N as NVARCHAR2 (NLS_NCHAR), Rust and Java equal, with Oracle tests; cite the Pro*COBOL pages for PIC N / NLS_NCHAR.

## Time
- 2026-12-23 11:29 → 12:07 procobol-engineer (37 min)
- 2026-12-23 12:15 → 12:36 procobol-engineer (21 min)

## Log

- 2026-12-23 pm: created from T0252 Open.

- 2026-12-23 11:45 procobol-engineer: read brief, T0252/T0288-T0290 results, code (to_database bytes_of, Back, oracle.rs bound/given_back, interpreted Program, Java CobolDatabase bind/wrapped). Evidence: CHARSET_PICN default NCHAR_CHARSET "PIC N bind or define buffer is converted according to server-side National Character Set" (26, 14.8.5; 19 14.7.5 GUID-974C52A4); 12.2 4.9.6.2 on 4-34 (19 GUID-0611E543); NLS_NCHAR client set of PIC N (12.2 4.9, 4-31/4-32). Plan: BindKind::National with the PIC N bytes (AL16UTF16), Oracle NVARCHAR2, interpreter NVARCHAR2 variable, Java setNString.

- 2026-12-23 11:56 procobol-engineer: implemented BindKind::National (plsql-base), database.rs national_chars/national_text + log ["bytes",hex] National, oracle.rs NVARCHAR2 bind + given_back, interpreted.rs conversions, run.rs block bind NVARCHAR2(8191), to_database bind_of (PIC N -> National; descriptor Text -> National; non-ASCII PIC N for other kinds refused; PIC N host table in block refused), Back::value by kind, removed national_sent refusal (+ unused nls::Charset::has), Java CobolDatabase (setNString/getNString/NVARCHAR/NVARCHAR2 wrapped/log) + CobolSql bindOf/nationalTexts/table refusal. Tests added: database.rs national_texts_are_al16utf16_4_32, log case; oracle.rs pic_n_goes_as_nvarchar2_14_8_5; interp cases texts_for_the_interpreter... extended; cli tests/oracle/picn-nvarchar2 (+.interpreter), tests/oracle-refused/picn-table-block. Docs input.md + compatibility.md bullet en/zh/ja. EC2: check workspace --tests 0 warnings (also -p description,cli --features oracle); description lib 36/36; plsql all ok; interp --test sql 138/138; java --test sql 140/140; rules manual_pages 3/3; description oracle (1521) 4/4 incl. pic_n_goes_as_nvarchar2_14_8_5. Waiting for 1521 (another cli oracle run active) for cli oracle tests. Progress 75% (basis: code+docs+unit/db tests done; cli oracle runs and commit left).
- 2026-12-23 12:07 procobol-engineer: refused test picn-descriptor-number (upstream ansi_external refusal), bind_of None arms split; recheck 0 warnings; cli oracle refused + database 2/2; committed 60c363d03; progress 100% (basis: all done-criteria met except JA16SJIS DB = T0293).
- 2026-12-23 12:36 procobol-engineer: review fixes, commit 8cd112b19. (1) bind_of: dead arms removed (Rust + Java bindOf/nationalTexts gone; descriptor refuses PIC N for every TYPE in ansi_external), docs sentence corrected en/zh/ja, picn-descriptor-number comment. (2) plsql run.rs bind_kind_for Nvarchar2/Nchar and bind_for_value NText/NChar -> National; picn-nvarchar2 gets a block `SELECT REGEXP_SUBSTR(DUMP(:TXT,1016),...) INTO :OUT` -> AL16UTF16 in all modes; this exposed ORA-06502 in the interpreter's DBMS_SQL parse (DESC_TAB col_name 32 bytes) -> PARSE uses DESC_TAB2/DESCRIBE_COLUMNS2 (interpreted.rs). (3) Reviewer premise checked: the three non-bind uses are refused by the precompiler for PIC N (cobaltite-ir: LOB FILE SET Directory/Filename must be text 13-7/13-15; CHARACTER_SET_NAME must be Kind::Text; VAR of NCHAR refused 4-34), so the runtime refusal would be unreachable; instead pinned by interp test pic_n_is_refused_where_no_bind_takes_it_14_8_5 + comment in host_text; docs bullet en/zh/ja. EC2: check workspace --tests 0 warnings (+ description,cli --features oracle); interp --test sql 139/139; java --test sql 141/141; description lib 36/36, --features oracle 43/43; plsql all ok; cli oracle 10/10 (with_the_database_and_with_the_answers, in_java_with_the_database, refused_with_the_database + 7); rules manual_pages 3/3. Progress 100% (basis: the 3 review items done and tested).

## Result

Commit 60c363d03 on t0282-pic-n-nvarchar2 (worktree C:/Users/lhttjdr/Workspace/koopa-rs-t0282-pic-n-nvarchar2, from main 75be52401).

Done:
- BindKind::National (cobaltite-plsql-base). PIC N host variables (no VAR) bind as National, value = the AL16UTF16 bytes of the item (database::national_chars / strict national_text). Evidence: CHARSET_PICN=NCHAR_CHARSET default (26, 14.8.5; 19 14.7.5 GUID-974C52A4), 12.2 4.9.6.2 on 4-34 (19 GUID-0611E543), AL16UTF16 for PIC N (12.2 4.9 on 4-32).
- Oracle (oracle.rs): NVARCHAR2(8191) bind from the characters (nencoding UTF-8), given back as AL16UTF16. Interpreter (interpreted.rs Program/to_inner/from_inner, run.rs): block bind is an NVARCHAR2(8191) variable; inner SQL gets National unchanged. to_database: bind_of (descriptor Text + PIC N value -> National too), Back::value by kind, Texts::put no longer used for PIC N (removed national_sent refusal and nls::Charset::has).
- Log (COBALTITE_DATABASE_LOG and Java cobaltite.database.log): National value always ["bytes","<UTF-16BE hex>"], kind "National".
- Java: CobolDatabase setNString/getNString/Types.NVARCHAR, wrapped block local NVARCHAR2(8191), log; CobolSql bindOf + nationalTexts (identity set), PIC N host-table-in-block refusal.
- Refused (Rust and Java): a host table of PIC N in a block of PL/SQL (tests/oracle-refused/picn-table-block). PIC N as DATA of a non-character descriptor item is refused upstream by ansi_external (picn-descriptor-number, run/compiled).
- Tests: database.rs national_texts_are_al16utf16_4_32 + log case in texts_are_bytes_of_the_connection_guid_372a5104; oracle.rs pic_n_goes_as_nvarchar2_14_8_5 (JA16SJIS client: é, U+1F600 reach the DB, DUMP Typ=1 AL16UTF16, block gives back, lone surrogate refused); interp cases texts_for_the_interpreter_in_the_set_of_nls_lang_guid_372a5104 extended (LENGTHB 4, ASCIISTR, give back; ASCII-set message updated); cli tests/oracle/picn-nvarchar2 (.toml answers, .interpreter, run/compiled/interpreter/Java, logs equal).
- EC2: cargo check --workspace --tests 0 warnings (also --features oracle for description, cli); description lib 36/36; plsql all binaries ok; interp --test sql 138/138; java --test sql 140/140; rules manual_pages 3/3; description --features oracle all 43/43; cli oracle: with_the_database_and_with_the_answers, in_java_with_the_database, refused_with_the_database + 7 others all ok; oracle_sjis skipped (no JA16SJIS DB). target/tmp deleted.
- Docs: input.md "Character sets" new paragraph, "The same character set as the database" (NVARCHAR2 note, PIC N refusal removed, interpreter sentence), compatibility.md Pro*COBOL bullet (en/zh/ja). Version table cells unchanged (◐ ¹⁷ stays: no level change).

Open:
- Define side: what the database gives into PIC N (FETCH, SELECT INTO, RETURNING) is still CHAR data in the set of NLS_LANG, so a VARCHAR2 character NLS_LANG lacks becomes the replacement character silently (pre-existing; documented as "Not yet" in input.md). Pro*COBOL defines the PIC N buffer as national too (14.8.5). Needs a follow-up task (fetch path; overlaps T0314 region in Java).
- PIC N host tables bound to PL/SQL tables (national PL/SQL tables) refused, not implemented.
- JA16SJIS database end to end for PIC N: T0293.

Review round (8cd112b19): bind_of/bindOf without dead arms; PL/SQL interpreter binds NVARCHAR2/NCHAR values as National in block SQL (tested via DUMP charset in tests/oracle/picn-nvarchar2, all modes); interpreter DBMS_SQL parse now DESCRIBE_COLUMNS2 (long select items gave ORA-06502); non-bind PIC N uses are precompile refusals (pinned by pic_n_is_refused_where_no_bind_takes_it_14_8_5), so no runtime guard was added.

## Notes for others
- 2026-12-23 06:50 pm: raised to high (user).
- 2026-12-23 06:58 pm note (T0271 design): start after S2a (T0288); the national bind value becomes the PIC N bytes as they are (UTF-16).
- 2026-12-23 07:55 pm: from the T0288 review: PIC N and LOB texts of the answers still go through Texts::put (silently lossy in JA16SJIS); this task removes that path.
- 2026-12-23 11:28 pm: dispatched from main 281986121 (CobolSql.java shared with T0314 fetch and T0315 ORACA: stay in own region).
- 2026-12-23 12:07 T0282 procobol-engineer: for T0293: PIC N now binds as NVARCHAR2 (National, AL16UTF16 bytes); please add a JA16SJIS-database case (tests/oracle-sjis) that a PIC N with é/U+1F600 reaches the DB (ASCIISTR) and comes back from a block; not run here.
- 2026-12-23 12:07 T0282 procobol-engineer: for PM: new files in apps/cobaltite-cli/tests/oracle (picn-nvarchar2.*) and oracle-refused (picn-table-block.*, picn-descriptor-number.*) — T0314 claims "cli oracle tests"; no existing file there was edited (tests/oracle.rs untouched, so picn-table-block is not in REFUSED_ALSO_IN_JAVA; Java has the same refusal, could be listed later). Follow-up task suggested: define PIC N INTO/FETCH/RETURNING as national (silent replacement today).
- 2026-12-23 12:07 pm: 60c363d03 verified (trailer, clean, no downstream wording, 29 files). Review dispatched. Receive direction (silent replacement character for PIC N INTO/FETCH/RETURNING) -> T0324 high, after T0323. picn-table-block into REFUSED_ALSO_IN_JAVA -> T0324.
- 2026-12-23 12:15 pm: review a9687423b (25 min): no blocking defect. Back to author: docs sentence + dead bind_of arms; PL/SQL interpreter NVARCHAR2 -> National bind (silent loss); restore refusal for non-bind PIC N uses (FILE SET, CHARACTER_SET_NAME, BOOLEAN). picn-table-block Java list stays in T0324.
- 2026-12-23 12:36 pm: 8cd112b19 verified (trailer, clean, no downstream wording). Points 1-2 fixed (plus DESC_TAB2 fix found by the test); point 3: the precompiler already refuses PIC N there (13-7, 13-15, 10-12, 10-13, 4-34), pinned by pic_n_is_refused_where_no_bind_takes_it_14_8_5: accepted. ready-to-merge.
- 2026-12-23 12:57 pm: merged in batch 225 (main 4a2d4fcd5, 2993/0, oracle_sjis 3/3).
