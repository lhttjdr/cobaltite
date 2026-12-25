---
id: T0544
title: "Pro*COBOL: indicator -2 (length too large for the indicator) not done; host variable written before the 'does not fit' stop"
owner: procobol-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 26
progress: 100
state: merged
updated: 2026-12-25 20:04
commits: [0e72b62d8, 0c3c60641]
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0541-raw-varraw
branch: t0541-raw-varraw
depends: T0518
claims: description sql fitted/cut paths (text and RAW), Java equivalent
---

## Brief

From the T0518 review (tasks/T0518-raw-length-mismatch.md, Log 16:59): Pro*COBOL 10.2 p. 4-19 says the indicator gets -2 when the original length does not fit in it. Cobaltite cuts a LONG RAW (or text) longer than a PIC S9(4) COMP indicator can hold, writes the host variable, and then stops with "does not fit": something is written before the refusal, and the documented -2 is not given. Implement -2 as the page says (text and RAW alike), Rust and Java equal, tests naming 4-19 with the database and the answers. Start after T0518 is merged.

## Time

- 2026-12-25 18:40 → 19:43 procobol-engineer (20 min of 63, shared by T0541/T0544/T0542)
- 2026-12-25 19:52 → 20:04 procobol-engineer (6 min of 12, review fix shared by T0541/T0544)

- 2026-12-25 19:44 → 19:51 reviewer (7 min, review of branch t0541-raw-varraw, shared by the three)

- 2026-12-25 20:00 → 20:05 reviewer (5 min, re-review of 0c3c60641, shared)

## Log

- 2026-12-25 20:04 procobol-engineer: review fix committed 0c3c60641. Java first failed indminus2-long with the JDBC error (the text went by setCHAR, the bytes-kept path), so the check now precedes all three text binds. Tests: check --workspace --tests and cli --features oracle --tests 0 warnings; java sql 231/231; oracle-test.sh: description 70, mq 13, sjis 8, oracle 25/26 with only in_java failing on that path, then in_java_with_the_database 1/1 after the fix (run, compiled, answers of indminus2-long passed in the full run).

- 2026-12-25 19:58 procobol-engineer: review fix: restored the LONG text half as oracle/indminus2-long (own table CBL_INDM2T, .toml answers; run, compiled, answers, Java with answers); Java CobolDatabase.bind refuses a setString text of 32766+ characters before binding ("not supported in Java yet", ORA-17157), listed in REFUSED_IN_JAVA (with the database); limit recorded in docs/translation/java.md, using/input/sql.md, compatibility (en/zh/ja). Oracle run going.

- 2026-12-25 19:43 procobol-engineer: Oracle oracle/indminus2 (LONG RAW 32768 bytes; run, compiled, answers, Java) passed in run 3 (26/26). The LONG text half was dropped: JDBC setString refuses binds of 32766+ characters (ORA-17157). Committed 0e72b62d8. progress 100.

- 2026-12-25 19:18 procobol-engineer: sql.rs cut_indicated / Java cutIndicated: indicator -2 when the cut length > 32767 (10.2 4-19, 5-3: 2-byte integer), put before the host variable; a length a 2-byte integer holds but the PICTURE does not (S9(4) COMP, IBM) refused before anything is written. Test indicator_minus_2_where_the_length_is_too_large_4_19_5_3 (text, LONG RAW, VARRAW group; 32767 with COMP-5; 10000 refused, nothing printed), run+Java green; oracle/indminus2 (LONG RAW and LONG of 32768, DB + answers) in the Oracle run. Not done: ANSI descriptor REF INDICATOR and Method 4 SQLDA indicators keep the length (other indicator types). progress 85.
- 2026-12-25 pm: created from T0518 review.

- 2026-12-25 19:50 reviewer: verdict RETURN (1 must-fix). -2 reading right: 10.2 5-3 ('could not assign the original length ... because the number was too large'; 'declared as a 2-byte integer'), 4-19 table; threshold 32767 matches. Indicator set before the host (cut_indicated), set again with the same value after: fine. PICTURE refusal reached: the 10000 case asserts no output and the message; Java via cross-check. Must-fix: the LONG-text half of indminus2 was dropped and the Java limit (JDBC setString, ORA-17157 for 32766+ characters) is recorded nowhere in the repo; keep the text half for run/compiled and list Java in REFUSED_IN_JAVA or a .jdbc.out, or at least record the limit in docs/translation/java.md (en/zh/ja) and open a follow-up (ideally Java refuses before binding rather than giving a JDBC error). Doubt: the 10000..32767 refusal rests on silence (what the PICTURE shows) but is a plain refusal, not a point or inventory row (its effect existed before as 'does not fit').

- 2026-12-25 20:04 reviewer: re-review of 0c3c60641: PASS. Both must-fix items answered: oracle/indminus2-long restored (own table CBL_INDM2T, .out/.toml/.args), Java refuses a text bind of 32766+ before any bind or execute in CobolDatabase.bind (covers setChars, setFixedCHAR, setString and the PL/SQL In/InOut binds; batch rows are refused before executeLargeBatch), listed in REFUSED_IN_JAVA; java.md en/zh/ja state the USQ078 Java/compiled limit (T0326) and the JDBC limit; sql.md and compatibility in three languages. Re-running only in_java_with_the_database is enough: the commit changes no Rust code, and no other Oracle program binds an input text of 32766+ (only longbig-4182 has a large PIC X, as output). Nit: length() counts UTF-16 units, the message says characters (the driver counts the same way).

## Result

Done: indicator -2 (10.2 4-19, 5-3) for a cut value whose length exceeds 32767, text and RAW, in run and Java; the indicator is set before the host variable; a length a 2-byte integer holds but the PICTURE does not (S9(4) COMP, e.g. 10000) is refused before anything is written. Tests: interp indicator_minus_2_where_the_length_is_too_large_4_19_5_3 (COMP, COMP-5, refusal; Java cross-check), oracle/indminus2. Open: ANSI descriptor REF INDICATOR and Method 4 SQLDA indicators do not get -2 yet; the 10.2 6-8 rule (VARCHAR length field set to the maximum before a block output) is not checked; Java cannot bind LONG text of 32766+ characters (JDBC setString limit).

## Notes for others
- 2026-12-25 18:39 pm: dispatched after batch 267 (main 1b7641b8d), branch t0541-raw-varraw. One agent: T0541, T0544, T0542.
- 2026-12-25 19:44 pm: commits verified; review dispatched. Follow-ups -> T0561 (indicator -2 in descriptors/SQLDA), T0562 (10.2 6-8 VARCHAR length in blocks).
- 2026-12-25 19:50 pm: review RETURN (Java LONG-text limit unrecorded + indminus2 half dropped; java.md VARRAW line). PM: compiled/Java refusing short VARRAW accepted as documented limit until T0326. Sent to author.
- 2026-12-25 20:03 pm: 0c3c60641 verified; re-review sent.
- 2026-12-25 20:04 pm: re-review PASS; ready-to-merge at 0c3c60641 (next batch; batch 270 rerun already running).
- 2026-12-25 22:03 pm: merged in batch 271b (main 45294fdc8).
