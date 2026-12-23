---
id: T0282
title: "Pro*COBOL: bind PIC N host variables as NVARCHAR2 in NLS_NCHAR (national BindKind)"
owner: procobol-engineer
priority: high (Japanese; raised 2026-12-23 by the user)
size: M
estimate_h: 2.5
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0282-pic-n-nvarchar2
branch: t0282-pic-n-nvarchar2
depends: [T0288]
claims: [crates/cobaltite-plsql-base (BindKind), crates/cobaltite-description sql binds, Java mirror]
evidence: [tasks/T0252-procobol-raw-bytes-runtime.md Result/Open]
updated: 2026-12-23 11:45
---

## Brief

With NLS_LANG bytes (T0252), a PIC N host variable holding a character outside NLS_LANG's set is refused, because it is sent as VARCHAR2 in that set, while Pro*COBOL sends it in NLS_NCHAR. Add a national BindKind and bind PIC N as NVARCHAR2 (NLS_NCHAR), Rust and Java equal, with Oracle tests; cite the Pro*COBOL pages for PIC N / NLS_NCHAR.

## Time
- 2026-12-23 11:29 → (open) procobol-engineer

## Log

- 2026-12-23 pm: created from T0252 Open.

- 2026-12-23 11:45 procobol-engineer: read brief, T0252/T0288-T0290 results, code (to_database bytes_of, Back, oracle.rs bound/given_back, interpreted Program, Java CobolDatabase bind/wrapped). Evidence: CHARSET_PICN default NCHAR_CHARSET "PIC N bind or define buffer is converted according to server-side National Character Set" (26, 14.8.5; 19 14.7.5 GUID-974C52A4); 12.2 4.9.6.2 on 4-34 (19 GUID-0611E543); NLS_NCHAR client set of PIC N (12.2 4.9, 4-31/4-32). Plan: BindKind::National with the PIC N bytes (AL16UTF16), Oracle NVARCHAR2, interpreter NVARCHAR2 variable, Java setNString.

## Result

## Notes for others
- 2026-12-23 06:50 pm: raised to high (user).
- 2026-12-23 06:58 pm note (T0271 design): start after S2a (T0288); the national bind value becomes the PIC N bytes as they are (UTF-16).
- 2026-12-23 07:55 pm: from the T0288 review: PIC N and LOB texts of the answers still go through Texts::put (silently lossy in JA16SJIS); this task removes that path.
- 2026-12-23 11:28 pm: dispatched from main 281986121 (CobolSql.java shared with T0314 fetch and T0315 ORACA: stay in own region).
