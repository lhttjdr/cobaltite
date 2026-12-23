---
id: T0282
title: "Pro*COBOL: bind PIC N host variables as NVARCHAR2 in NLS_NCHAR (national BindKind)"
owner: procobol-engineer
priority: high (Japanese; raised 2026-12-23 by the user)
size: M
estimate_h: 2.5
actual_min: 0
progress: 75
state: running
worktree: ../koopa-rs-t0282-pic-n-nvarchar2
branch: t0282-pic-n-nvarchar2
depends: [T0288]
claims: [crates/cobaltite-plsql-base (BindKind), crates/cobaltite-description sql binds, Java mirror]
evidence: [tasks/T0252-procobol-raw-bytes-runtime.md Result/Open]
updated: 2026-12-23 11:56
---

## Brief

With NLS_LANG bytes (T0252), a PIC N host variable holding a character outside NLS_LANG's set is refused, because it is sent as VARCHAR2 in that set, while Pro*COBOL sends it in NLS_NCHAR. Add a national BindKind and bind PIC N as NVARCHAR2 (NLS_NCHAR), Rust and Java equal, with Oracle tests; cite the Pro*COBOL pages for PIC N / NLS_NCHAR.

## Time
- 2026-12-23 11:29 → (open) procobol-engineer

## Log

- 2026-12-23 pm: created from T0252 Open.

- 2026-12-23 11:45 procobol-engineer: read brief, T0252/T0288-T0290 results, code (to_database bytes_of, Back, oracle.rs bound/given_back, interpreted Program, Java CobolDatabase bind/wrapped). Evidence: CHARSET_PICN default NCHAR_CHARSET "PIC N bind or define buffer is converted according to server-side National Character Set" (26, 14.8.5; 19 14.7.5 GUID-974C52A4); 12.2 4.9.6.2 on 4-34 (19 GUID-0611E543); NLS_NCHAR client set of PIC N (12.2 4.9, 4-31/4-32). Plan: BindKind::National with the PIC N bytes (AL16UTF16), Oracle NVARCHAR2, interpreter NVARCHAR2 variable, Java setNString.

- 2026-12-23 11:56 procobol-engineer: implemented BindKind::National (plsql-base), database.rs national_chars/national_text + log ["bytes",hex] National, oracle.rs NVARCHAR2 bind + given_back, interpreted.rs conversions, run.rs block bind NVARCHAR2(8191), to_database bind_of (PIC N -> National; descriptor Text -> National; non-ASCII PIC N for other kinds refused; PIC N host table in block refused), Back::value by kind, removed national_sent refusal (+ unused nls::Charset::has), Java CobolDatabase (setNString/getNString/NVARCHAR/NVARCHAR2 wrapped/log) + CobolSql bindOf/nationalTexts/table refusal. Tests added: database.rs national_texts_are_al16utf16_4_32, log case; oracle.rs pic_n_goes_as_nvarchar2_14_8_5; interp cases texts_for_the_interpreter... extended; cli tests/oracle/picn-nvarchar2 (+.interpreter), tests/oracle-refused/picn-table-block. Docs input.md + compatibility.md bullet en/zh/ja. EC2: check workspace --tests 0 warnings (also -p description,cli --features oracle); description lib 36/36; plsql all ok; interp --test sql 138/138; java --test sql 140/140; rules manual_pages 3/3; description oracle (1521) 4/4 incl. pic_n_goes_as_nvarchar2_14_8_5. Waiting for 1521 (another cli oracle run active) for cli oracle tests. Progress 75% (basis: code+docs+unit/db tests done; cli oracle runs and commit left).
## Result

## Notes for others
- 2026-12-23 06:50 pm: raised to high (user).
- 2026-12-23 06:58 pm note (T0271 design): start after S2a (T0288); the national bind value becomes the PIC N bytes as they are (UTF-16).
- 2026-12-23 07:55 pm: from the T0288 review: PIC N and LOB texts of the answers still go through Texts::put (silently lossy in JA16SJIS); this task removes that path.
- 2026-12-23 11:28 pm: dispatched from main 281986121 (CobolSql.java shared with T0314 fetch and T0315 ORACA: stay in own region).
