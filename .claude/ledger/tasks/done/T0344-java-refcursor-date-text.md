---
id: T0344
title: "Java: DATE and BINARY_* from a cursor variable into character hosts differ silently from Rust (no defines on ref cursors) — refuse or define"
owner: java-engineer
priority: high
size: S
estimate_h: 1.0
actual_min: 63
progress: 100
state: merged
worktree: ../koopa-rs-t0344-java-refcursor-date
branch: t0344-java-refcursor-date
depends: [T0332, T0337]
claims: [crates/cobaltite-java runtime CobolDatabase.java (ref cursor cells), oracle tests]
evidence: T0332 review (tasks/T0332-picn-cursor-variables.md Log): CobolDatabase.java:1216-1219 applies no defines to ref cursors, getString gives driver format (26-12-23) vs Rust VARCHAR2 define with NLS format (2026-12-23 00:00:00); BINARY_* Float.toString vs Oracle text (unchecked)
commits: [91a8ee5b0, 2a9c50ce5]
updated: 2026-12-23
---

## Brief

A DATE (and likely BINARY_FLOAT/DOUBLE) fetched from a cursor variable into PIC X gives different text in Java and Rust, silently. Make Java equal (convert as Rust does, if exact) or refuse at the first FETCH of a cursor variable, reusing the metadata loop of variableNationals. PIC X test programs run, compiled, Java; REFUSED lists; docs en/zh/ja.

## Time

- 2026-12-23 17:17 → 17:27 (10 min) java-engineer
- 2026-12-23 17:45 → 18:18 (33 min) java-engineer
- 2026-12-23 18:22 → 18:42 (20 min) java-engineer (review fixes)

## Log

- 2026-12-23 pm: created from T0332 review finding 1.
- 2026-12-23 17:18: started; reading CobolDatabase.java ref cursor path and the Rust define path.

- 2026-12-23 17:26 java-engineer: code+tests+docs written, uncommitted (untested; box down). Java: Open.variable; row() -> variableCell for cursor variables: DATE/BINARY_FLOAT/BINARY_DOUBLE sent back as is (getOracleObject/setOracleObject) in `SELECT CAST(:1 AS VARCHAR2(4000)|NVARCHAR2(2000)) FROM DUAL` (not logged; run asks nothing of the kind), RAW/LONG RAW hex in capitals by Java; variableNationals refusal removed (picn-curvar-date/raw/bfloat/bdouble out of REFUSED_IN_JAVA, .out unchanged). Also cursors/SELECT INTO: forRows now defines BINARY_FLOAT/DOUBLE as VARCHAR (Rust column_define does), cell() no longer Float.toString -> number. New tests/oracle/curvar-text.{cbl,args,out} (PIC X: DATE in two NLS formats + NULL, RAW, LONG RAW, BINARY_FLOAT 1.5/NaN/-2.5, BINARY_DOUBLE 0.1/Inf, static cursor and SELECT INTO). .out predicted from oracle.rs measured values (1.5E+000, 1.0000000000000001E-001, Nan, Inf); -2.5E+000 and -7.5E-001 assumed in the same form: check on the box. javac (JDK 17, -Xlint:all) of crates/cobaltite-java/src clean locally. Docs: java.md Fetching, compatibility.md Pro*COBOL PIC N item and Java table row (en/zh/ja). progress 80% (basis: all written, only box run + commit left).

- 2026-12-23 17:55 java-engineer: box up (PM). cargo check --workspace --tests: 0 warnings; cobaltite-java --test sql 167/167. Oracle run (KEEP=1, JA16SJIS=start) launched; first attempt lost to two ec2.sh uploads at once (tar into removed dir), relaunched alone.

- 2026-12-23 18:10 java-engineer: run 1: oracle 8/10. Java cursor-variable lines all equal (guessed -2.5E+000 right); but ordinary cursor and SELECT INTO BINARY_* gave 1.5 / 0.1 / -0.75 in Java: ojdbc11 23.26.4 ignores defineColumnType VARCHAR for BINARY_FLOAT/DOUBLE. Fix: no BINARY define in forRows (national neither), cell() sends BINARY_* through convertedCell (renamed from variableCell) for every query. curvar-text without answers failed the refusal check (needs "not supported without a database") -> added curvar-text.toml with the answers (also runs with answers now).
- 2026-12-23 18:16 java-engineer: run 2: tools/oracle-test.sh (KEEP=1, JA16SJIS) description 45+13+0, cli oracle 10/10, oracle_sjis 6/6, EXIT 0; cargo check --workspace --tests 0 warnings; cobaltite-java --test sql 167/167. Committed 91a8ee5b0. Containers and box left up for T0342/T0352/batch 233; target/tmp removed.

- 2026-12-23 18:22 reviewer: review of 91a8ee5b0 (read-only, 4 min): code correct; Rust/Java paths match (nationals only at the first FETCH with a PIC N in both; log omission is structural, helper below the logged Database interface). Must fix: docs/input.md:1360,1372 and zh/ja input.md:1055 (+ Tests lines) still say DATE/RAW/BINARY_* into PIC N are refused in Java. Should: tests for NULL BINARY_*/RAW (null branches of convertedCell) and PIC N BINARY_* from a static cursor (changed forRows/cell path). Perf: one prepare+execute per cell per row (static cursors with BINARY_* went from 0 to rows*cols round trips). Doubt: NLS change between OPEN and FETCH untested.

- 2026-12-23 18:42 java-engineer: review fixes 2a9c50ce5: input.md en/zh/ja (no longer refused), curvar-text NULL BINARY_FLOAT/RAW/BINARY_DOUBLE, new picn-binary (static cursor + SELECT INTO into PIC N, NULL), convertedCell caches one prepared CAST per connection and form (NVARCHAR2 stays 2000: the SQL limit in AL16UTF16; texts are short). Tests: oracle 10/10, oracle_sjis 6/6, description 45+13, java sql 167/167, check 0 warnings.

## Result

Commit 91a8ee5b0 on t0344-java-refcursor-date. Java converts instead of refusing: cursor variable DATE/BINARY_FLOAT/BINARY_DOUBLE via `SELECT CAST(:1 AS VARCHAR2(4000)|NVARCHAR2(2000)) FROM DUAL` with the value as it is (getOracleObject/setOracleObject, not logged), RAW/LONG RAW hex in capitals; BINARY_* of every query the same way, as ojdbc ignores its define (Float.toString gave 1.5 for 1.5E+000). picn-curvar-date/raw/bfloat/bdouble no longer refused in Java. New tests/oracle/curvar-text (+ .toml). Tests: oracle 10/10, oracle_sjis 6/6, description 58, java sql 167/167, check 0 warnings. Docs java.md, compatibility.md en/zh/ja.
## Notes for others
- 2026-12-23 17:17 pm: dispatched from main 46873e273; box down: code+tests now, test at next batched box.
- 2026-12-23 17:27 pm: code uncommitted, waiting for the next batched box (javac -Xlint clean locally).
- 2026-12-23 17:45 pm: box i-061208c15a30941da ready; testing.
- 2026-12-23 18:19 pm: 91a8ee5b0 verified; review dispatched.
- 2026-12-23 18:22 pm: review: stale input.md docs, 2 tests, statement cache; sent back (before continuing T0350).
- 2026-12-23 18:44 pm: 2a9c50ce5 (review fixes) committed at 18:32, clean, trailer; ready-to-merge (author commits only green; report pending).
- 2026-12-24 04:32 pm: merged in batch 233 (main 87e647021, 3102/0, NIST 380/383/382 + 392/403/403, oracle 45+13+10+6, mq 13+8).
