---
id: T0541
title: "After a short RAW, the rest of a VARRAW's data is set to zero bytes, which no page states"
owner: procobol-engineer
priority: high
size: S
estimate_h: 1
actual_min: 41
progress: 100
state: merged
updated: 2026-12-25 20:04
commits: [dd15ea84b, 0c3c60641]
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0541-raw-varraw
branch: t0541-raw-varraw
depends: T0518
claims: description sql fitted_bytes, Java fittedBytes, sql.toml
---

## Brief

From T0518 (tasks/T0518-raw-length-mismatch.md, Open): When fewer bytes arrive than a VARRAW's data area, the rest is filled with zero bytes; no page says what SQLLIB leaves there. Search the Pro*COBOL guide once more (VARRAW, 4-18/4-19, 7-4); if silent, register a point (ask the PM for a USQ code) and refuse a program that reads that area, or leave it unchanged if a page says so. Literal decide, tests at default and non-default level. Tests name the page IDs; Rust and Java equal; docs en/zh/ja. Start after T0518 is merged.

## Time

- 2026-12-25 18:40 → 19:43 procobol-engineer (35 min of 63, shared by T0541/T0544/T0542)
- 2026-12-25 19:52 → 20:04 procobol-engineer (6 min of 12, review fix shared by T0541/T0544)

- 2026-12-25 19:44 → 19:51 reviewer (7 min, review of branch t0541-raw-varraw, shared by the three)

- 2026-12-25 20:00 → 20:05 reviewer (5 min, re-review of 0c3c60641, shared)

## Log

- 2026-12-25 20:04 procobol-engineer: review fix committed 0c3c60641. Java first failed indminus2-long with the JDBC error (the text went by setCHAR, the bytes-kept path), so the check now precedes all three text binds. Tests: check --workspace --tests and cli --features oracle --tests 0 warnings; java sql 231/231; oracle-test.sh: description 70, mq 13, sjis 8, oracle 25/26 with only in_java failing on that path, then in_java_with_the_database 1/1 after the fix (run, compiled, answers of indminus2-long passed in the full run).

- 2026-12-25 19:58 procobol-engineer: review fix: docs/translation/java.md (en/zh/ja) VARRAW sentence now records that Java and compiled refuse a short VARRAW at the statement (USQ078) where run marks the rest, as a limit of those back ends, with T0326 (exact marks) as the way out.

- 2026-12-25 19:43 procobol-engineer: Oracle run 2 failed 6 programs with ORA-01012/ORA-12516 (session and listener limits of the shared task container, programs unrelated: usq051, ansidyn, at, calldemo); run 3 on the same tree: description 70, mq 13, oracle 26/26, sjis 8 all passed; rules manual_pages 13, unspecified 21, unspecified_sql 3. Committed dd15ea84b (branch t0541-raw-varraw). progress 100 (code, tests, docs, Oracle green).

- 2026-12-25 18:55 procobol-engineer: searched 10.2 (4-8 VARRAW, 4-18/4-19, 5-3, 7-4), 19c (4.1.2.22, 4.6.4.2 On Output), 8.0.5: no page tells the rest of a VARRAW's data. Plan: point (class unknown, scope SQL); the rest is marked not known (interp, Java; compiled refuses at the fetch), so only a program which reads it is refused. Code taken tentatively: USQ078 (USQ076 T0532, USQ077 T0552).
- 2026-12-25 19:18 procobol-engineer: code+tests+docs written: Memory::not_known_part (interp marks, native refuses), sql.rs varraw_rest in set_host group and set_external_host VARRAW/LONG VARRAW (text into a VARRAW group now its bytes too); Java varrawRest refuses the statement (Java checks marks by whole field, T0326) and varraw_rest test is in Java NOT_YET with that reason; registry USQ078 + Unspecified.java; tests varraw_rest_is_not_known_usq078_4_8 (default, USQ078=unguaranteed, USQ=measured), oracle-refused/varraw-rest (run, compiled, Java); existing short-VARRAW tests (varraw_groups, var_length_fields x2, method 4 x2, raw_shorter RG) and oracle varmf/ansiraw made exact-length so compiled and Java still run them. interp sql 202/202, java sql 231/231, rules unspecified 21, unspecified_sql 3, java unspecified 2, check 0 warnings. Oracle run going. progress 85.
- 2026-12-25 pm: created from T0518 report.

- 2026-12-25 19:50 reviewer: verdict RETURN (must-fix shared with T0544). USQ078 OK: interp test reaches it at refuse, USQ078=unguaranteed and USQ=measured with the level text; compiled (Storage::not_known_part) and Java (varrawRest) refuse at the statement at run time, before the host variable is written and before any DISPLAY (earlier host variables of the same statement may be written; harmless, the program ends); oracle-refused/varraw-rest only at the default level. Writes clear the marks (Machine::defines). Registry 48/SQL 26 and inventory 561/511/USQ 71 consistent; will conflict with USQ076/077 at merge. Must-fix: docs/translation/java.md:376 (+zh/ja) still says a VARRAW group gets the bytes 'as in run (T0517)'; Java now refuses a short one where run marks: record it as a Java difference. Doubts: compiled/Java now refuse every short VARRAW (VARRAW's normal case), PM should know; set_host group now takes a description-file Text as UTF-8 bytes, not NLS_LANG host bytes (matches the PIC X path; no non-ASCII test); intermediate commits untested on their own.

- 2026-12-25 20:04 reviewer: re-review of 0c3c60641: PASS. Both must-fix items answered: oracle/indminus2-long restored (own table CBL_INDM2T, .out/.toml/.args), Java refuses a text bind of 32766+ before any bind or execute in CobolDatabase.bind (covers setChars, setFixedCHAR, setString and the PL/SQL In/InOut binds; batch rows are refused before executeLargeBatch), listed in REFUSED_IN_JAVA; java.md en/zh/ja state the USQ078 Java/compiled limit (T0326) and the JDBC limit; sql.md and compatibility in three languages. Re-running only in_java_with_the_database is enough: the commit changes no Rust code, and no other Oracle program binds an input text of 32766+ (only longbig-4182 has a large PIC X, as output). Nit: length() counts UTF-16 units, the message says characters (the driver counts the same way).

## Result

Done: USQ078 unspecified.sql.varraw-rest (unknown, refused at every level). The bytes of a VARRAW's data after the received length are marked not known (interpreter), so only a read of them is refused; compiled and Java refuse at the statement (Java marks are per whole field, T0326). Tests: interp varraw_rest_is_not_known_usq078_4_8 (default, USQ078=unguaranteed, USQ=measured; in Java NOT_YET with the reason), oracle-refused/varraw-rest (run, compiled, Java). Existing short-VARRAW tests made exact-length. Docs en/zh/ja (unspecified-behaviour, inventory, evidence/sql, using/input/sql incl. the T0518 nit, compatibility). Open: Java exact unknown marks (T0326 follow-up) would let Java run the interp case.

## Notes for others
- 2026-12-25 17:11 pm: unblocked once T0518 merges (ready-to-merge). Also fix the stray space before a comma in docs/using/input/sql.md (T0518 review nit).
- 2026-12-25 18:39 pm: dispatched after batch 267 (main 1b7641b8d), branch t0541-raw-varraw. One agent: T0541, T0544, T0542.
- 2026-12-25 18:55 procobol-engineer: PM: a USQ code is needed; USQ078 is used tentatively (next after USQ077 of T0552). Another code is a search-and-replace.
- 2026-12-25 18:56 pm: USQ078 confirmed for T0541; next free USQ079.
- 2026-12-25 19:44 pm: commits verified; review dispatched. Follow-ups -> T0561 (indicator -2 in descriptors/SQLDA), T0562 (10.2 6-8 VARCHAR length in blocks).
- 2026-12-25 19:50 pm: review RETURN (Java LONG-text limit unrecorded + indminus2 half dropped; java.md VARRAW line). PM: compiled/Java refusing short VARRAW accepted as documented limit until T0326. Sent to author.
- 2026-12-25 20:03 pm: 0c3c60641 verified; re-review sent.
- 2026-12-25 20:04 pm: re-review PASS; ready-to-merge at 0c3c60641 (next batch; batch 270 rerun already running).
- 2026-12-25 22:03 pm: merged in batch 271b (main 45294fdc8).
