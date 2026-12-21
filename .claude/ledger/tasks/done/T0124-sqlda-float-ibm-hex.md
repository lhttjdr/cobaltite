---
id: T0124
title: Method 4 FLOAT (4) buffers under IBM rules (COMP-1 hexadecimal?)
owner: manual-researcher, then procobol-engineer
priority: 2
size: L
estimate_h: 3
actual_min: 37
progress: 100
started: 2026-12-22 02:07
finished: 2026-12-22 03:00
state: merged
worktree: ../koopa-rs-t0124-sqlda-float
branch: t0124-sqlda-float
depends: [T0109]
claims: [crates/cobaltite-runtime/src/sql.rs oracle_sqlda FLOAT and VARCHAR prefixes, crates/cobaltite-description/src/sql.rs signed_prefix, CobolSql.java same parts, docs input.md method 4]
evidence: [Pro*COBOL 10.2 Table 11-2 on 11-12, 11-14, 4-21, 11-3, A-2; 26 GUID-55C667BD; Getting Started for Windows 10.2 A96113-04 2-2]
commits: [de13bb66e, a55cba901]
updated: 2026-12-22 03:00
---

## Brief

Found by T0109 (see tasks/T0109-procobol-method4-byte-order.md, Open): method-4 FLOAT (4) buffers are read as little-endian IEEE under every rule set, IBM included, where COMP-1 may be hexadecimal float. Research first: what the Pro*COBOL guide (10.2 / 19c / 23ai) says about FLOAT external type 4 and COMP-1/COMP-2 per platform, and what our IBM rules say about COMP-1. Then fix or refuse, with a test naming the page. Starts after T0109 is merged.

Added 2026-12-22 00:54 from the T0109 review (tasks/T0109-procobol-method4-byte-order.md, Log 00:54):
- The method-4 length fields of VARCHAR/VARRAW/LONG VARCHAR/LONG VARRAW (types 9, 15, 94, 95) are read big-endian through `signed_prefix` (crates/cobaltite-description/src/sql.rs:934), also under MF rules. Search the manual first (guide table 11-2, VARYING, COMP5), then fix or refuse.
- Delete the leftover crates/cobaltite-interp/tests/sql/cases.rs.orig (from merge c5bdd0cfd).

## Time

- 2026-12-22 02:07 → 02:38 procobol-engineer (31 min)
- 2026-12-22 02:54 → 03:00 procobol-engineer (6 min)

## Log

- 2026-12-22 02:06 pm: dispatched (user: finish high priority quickly); worktree from main
- 2026-12-22 02:23 procobol-engineer: research: Table 11-2 (10.2 11-12) FLOAT=COMP-1/COMP-2, 11-14 'length of COMP-1 numbers on your system'; VARYING expands to PIC S9(4) COMP (4-21); Getting Started Windows 10.2 2-2: COMP-5=yes makes generated items COMP-5, COMP-5=no 'do not run on Intel' -> SQLLIB reads length fields in machine order. Code: OracleSqlda.binary_floats, External.little_prefix (method 4 only; VAR stays big-endian, open), meta VERSION 25, Java same; test oracle_method_4_float_and_length_fields; cases.rs.orig deleted; docs en/zh/ja. progress 60 (code+docs, tests pending)

- 2026-12-22 02:30 procobol-engineer: EC2: interp --test sql oracle_method_4 6/6; java --test sql 116/116 (float test listed NOT_YET: Java reads no COMP-1/COMP-2 host variables, Memory.hexadecimal notYet); description/runtime/ir/native ok; check --workspace --tests 0 warnings
- 2026-12-22 02:36 procobol-engineer: manual_pages 2/2; cli compile compiled_programs_do_what_run_does 1/1. Oracle Free not set up on the box (no docker): real-DB tests not run. Commit de13bb66e. progress 100 (all 3 brief steps done, tests green)

- 2026-12-22 02:52 reviewer: de13bb66e OK, ready to merge, no confirmed bugs. The pages check out (Table 11-2 on 10.2 11-12 with note 2; 11-14 'length of COMP-1 numbers on your system'; 4-21 -LEN S9(4) COMP; GS Win 10.2 2-2). The Java NOT_YET reason is true: hostValue refuses FLOATING and Memory.hexadecimal is notYet. Rust and Java prefix code are mirrors. The tests discriminate (the IBM float part and the MF COMP-5 length part fail on the old code). Docs en/zh/ja are fine. Doubts: (1) the doc line 'COMP length holding 2 is read as 512 and refused' is right for its example only; with a buffer of 256 bytes or more, a COMP length of 256 reads as 1 silently (the same as the INTEGER (3) design of T0109); (2) input.md:698 still says VARCHAR-like method-4 buffers have 'the format which EXEC SQL VAR gives them', now true only under big-endian rules; (3) the open points (VAR under MF, Java COMP-1/2) are not in todo.md.

- 2026-12-22 03:00 procobol-engineer: review fixes (Log 02:52): (1) static refusal: ir Lowerer::sqladr_buffer refuses, with little-endian rules, a CALL "SQLADR" buffer that is a group beginning with COMP/BINARY/COMP-4 of 2 or 4 bytes (VARYING too), whatever it holds; test case now a lowering error, IBM COMP lowers; (2) input.md:698 en/zh/ja corrected; (3) todo.md item 41 (VAR length byte order under MF). EC2: interp sql oracle_method_4 6/6, java sql 116/116, manual_pages 2/2, check 0 warnings. Commit a55cba901. progress 100

## Result

Commits de13bb66e, a55cba901 in t0124-sqlda-float. a55cba901: static refusal of a COMP length field of an SQLADR buffer with little-endian rules (review doubt 1), doc line 698 fixed (doubt 2), todo.md item 41 (doubt 3).

- FLOAT (4): method4_type now gives the program's COMP-1/COMP-2 kind: HexadecimalShort/Long when !rules.has_binary_floats (IBM), Short/Long otherwise. Evidence: Table 11-2 (10.2 11-12) FLOAT = COMP-1/COMP-2; 11-14 "set SELDVTYP(J) to 4 and SELDVLN(J) to the length of COMP-1 numbers on your system". New field OracleSqlda.binary_floats (runtime/ir), mirrors the Db2 Descriptor.binary_floats.
- Length fields of 9/15/94/95 in method-4 buffers: machine byte order (OracleSqlda.is_little), via new External.little_prefix (signed_prefix/write_prefix take it; lob.rs put_buffer too). Evidence: note 2 of Table 11-2; VARYING = PIC S9(4) COMP (4-21); Getting Started for Windows 10.2 2-2: COMP-5=yes makes generated items COMP-5, COMP-5=no "precompiled files generally do not run on Intel platforms" => SQLLIB reads machine order. EXEC SQL VAR keeps big-endian (little_prefix false), documented as open.
- Java CobolSql.java the same (External.littlePrefix, OracleSqlda.binaryFloats, method4Type args, signedPrefix/writePrefix). Native meta VERSION 24 -> 25.
- Tests (cases.rs): oracle_method_4_length_fields (IBM COMP; MF COMP-5; MF COMP length read as 512 and refused) - interp and Java; oracle_method_4_float (IBM hex, MF binary) - interp only, NOT_YET in java/tests/sql.rs with reason.
- cases.rs.orig deleted.
- Numbers: interp sql method_4 6/6, java sql 116/116, description/runtime/ir/native ok, manual_pages 2/2, cli compile 1/1, check 0 warnings. Real Oracle not run (no Oracle Free on the box).
- Docs: docs/{,zh/,ja/}input.md "More of Method 4" (2 bullets + tests line). compatibility.md unchanged: defect fix, support per version unchanged.
- Open: (1) EXEC SQL VAR VARCHAR/VARRAW length fields stay big-endian under MF rules: no page says whether COMP-5=yes converts a length field the program declares itself. (2) Under MF rules PIC X(n) VARYING gives a COMP (big-endian) -LEN, since COMP5 is refused, so a VARYING item is no method-4 buffer there. (3) Java reads no COMP-1/COMP-2 SQL host variables at all (pre-existing gap).

## Notes for others
- To PM: meta.rs VERSION bumped 24 -> 25; on a merge conflict with another bump take the highest + 1.
- To PM: possible follow-ups: Java reading COMP-1/COMP-2 SQL host variables (CobolSql Memory.hexadecimal, hostValue); EXEC SQL VAR length-field byte order under MF (see Result, Open).
- To PM: a coordinator note for T0134 (T0129 rest-of-area refs, NIST failures.tsv rows) reached this session; not in my files, not folded in - please relay to T0134.
- To PM: touched outside the listed claims (needed for the fields): crates/cobaltite-ir/src/sql.rs (oracle_sqlda, external_of_var: one line each), crates/cobaltite-description/src/sql/lob.rs (one write_prefix call), crates/cobaltite-native/src/meta.rs (VERSION), crates/cobaltite-interp/tests/sql/cases.rs (new tests), crates/cobaltite-java/tests/sql.rs (NOT_YET entry).

- 2026-12-22 03:58 pm: review passed; sent back for doubt 1 (MF COMP length >=256 runs with wrong data: refuse statically, 2-2 says such files do not run), doc line 698, todo item for VAR byte order. T0142 depends on this tip; will relay the new sha.

- 2026-12-22 04:35 pm: fixes a55cba901 checked by PM against the review (static refusal under MF of SQLADR groups starting with a COMP length; doc line; todo item 41). False refusal of such a group used as type 1 is documented. Ready.

- 2026-12-22 06:10 pm: merged in batch 191 (main 9dee63d7e).
