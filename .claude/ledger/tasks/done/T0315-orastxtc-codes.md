---
id: T0315
title: "ORACA ORASTXTC holds the statement bytes (as SQLGLS), not the first 70 characters"
owner: procobol-engineer
priority: high
size: S
estimate_h: 0.8
actual_min: 23
progress: 100
state: merged
worktree: ../koopa-rs-t0315-orastxtc-codes
branch: t0315-orastxtc-codes
commits: [dc58df7c4, d5b1e6ccc]
depends: T0300 (LastStatement codes)
claims: crates/cobaltite-description sql.rs (ORACA), interp/native/Java ORACA writes, tests, docs/input.md
evidence: tasks/T0300-sqlgls-codes.md (Open); Pro*COBOL Programmer's Guide 10.2 ORACA chapter (ORASTXTC); Programmer's Guide 19 8.4.5.8 (8-22), Figure 8-3 (p. 8-20) (8-19)
updated: 2026-12-23 11:48
---

## Brief

input.md says ORASTXTC holds the statement text SQLGLS gives. After T0300, SQLGLS gives the bytes Pro*COBOL holds (source codes, NLS_LANG set, cut before a character); ORASTXTC still saves the first 70 characters. Check the ORACA page for its length and cut rule, make interpreter, native and Java write the same bytes, refuse where SQLGLS refuses, test with a Shift_JIS two-code literal citing the page, docs en/zh/ja.

## Time
- 2026-12-23 11:21 → 11:34 procobol-engineer (13 min)
- 2026-12-23 11:39 → 11:48 procobol-engineer (9 min, review round)

## Log

- 2026-12-23 pm: created from T0300 Open.
- 2026-12-23 11:21 procobol-engineer: started in worktree (main 281986121).
- 2026-12-23 11:31 procobol-engineer: manual: ORASTXTC "At most, the first 70 characters of text are saved", field PIC X(70) (G 19, 8.4.5.8, 8-22; Figure 8-3 (p. 8-20) on 8-19). Code: description sql.rs `statement_bytes_in(.., gives)` behind `statement_start_in`; ORACA writes the statement bytes (limit min(70, field size)) with give_text_bytes, ORASTXTL = byte count of the whole text; errors -> oraca_not_known (start error: both fields; whole-text error: ORASTXTL only), not a refusal of the statement (the ORACA is filled for every statement; reading the field stops). Java `statementBytes` + same ORACA region. Tests (cases.rs, also Java): `orastxtc_holds_the_bytes_which_sqlgls_gives_8_22`, `statement_bytes_with_a_host_name_not_in_nls_lang_8_16_8_22` (the two T0300 refusals, SQLGLS + ORASTXTC); ORACA const hoisted to module level; compile/sql-oracle-orastxtc-sjis.*. Docs input/compatibility en/zh/ja. progress 70 (code+docs done, EC2 pending).

- 2026-12-23 11:34 procobol-engineer: EC2: cargo check --workspace --tests 0 warnings; interp --test sql 140/140, java --test sql 142/142 (both new tests in both); cli compile compiled_programs_do_what_run_does 1/1 (not skipped, new sjis program included); rules manual_pages 3/3. Commit dc58df7c4. progress 100.

- 2026-12-23 11:48 procobol-engineer: review round: (1) Figure 8-3 -> 8-20 (cases.rs x2, evidence line). (2) compile.rs `oraca_text_not_known_stops_a_compiled_program_8_22` + compile/refused/oraca-text-not-known.{cbl,toml} (Shift_JIS X'8790'X'81E0', ORACA=YES): run stops at DISPLAY ORASTXTC, compiled exits 3 at the statement with "not supported in a compiled program which looks at them: ORASTXTC of the ORACA holds what is not known ..." (2/2 with compiled_programs_do_what_run_does). (3) cases.rs `oraca_groups_with_orastxtc_not_known_8_22`: DISPLAY ORASTXT / ORACA stop with the why; MOVE group TO Q carries the unknown bytes on (by design, check_known_in), DISPLAY Q stops. Java: stops too, but Cobol.checkUnknown names the marked field (ORASTXTL) not the group (ORASTXT) and its message carries the file location -> listed in java tests NOT_YET with reason (Cobol.java not touched). Docs input.md en/zh/ja note it. EC2: check 0 warnings, interp sql 141/141, java sql 143/143, cli compile 2/2. Commit d5b1e6ccc.

## Result

Commit dc58df7c4 on t0315-orastxtc-codes (from main 281986121).

Done:
- description sql.rs: `statement_bytes_in(description, last, limit, gives)` (private), `statement_start_in` wraps it with "CALL \"SQLGLS\" gives" (messages unchanged). `Executing::oraca`: ORASTXTC = statement bytes, limit min(70, field size), via give_text_bytes; ORASTXTL = byte count of the whole text ("ORASTXTL of the ORACA counts"). Errors -> oraca_not_known (interp/Java mark not known; compiled stops only if it reads ORACA text): start error -> ORASTXTL+ORASTXTC, whole-text error only -> ORASTXTL. Native uses the same code (description Executing).
- Java CobolSql.java: `statementBytes(.., gives)` behind `statementStart`; ORACA region the same (only the ORASTXTC/ORASTXTL lines and statementStart region touched).
- Tests: cases.rs `orastxtc_holds_the_bytes_which_sqlgls_gives_8_22` (X8790/X81E0 kept, LEN 27 bytes, cut at 70 before ≒ (45 A keeps, 46 A cuts), two codes -> ORASTXTC not known, two codes after byte 70 -> only ORASTXTL not known); `statement_bytes_with_a_host_name_not_in_nls_lang_8_16_8_22` (host variable named 名前: NLS_LANG not told / US7ASCII -> SQLGLS refused, ORASTXTC not known); both run in Java. compile/sql-oracle-orastxtc-sjis.{cbl,args,toml,shows}. ORACA const moved to module level in cases.rs.
- Docs: input.md ORACA bullet (3 sub-bullets) + SQLGLS refusal sub-bullet; compatibility.md two-code literals row: "and so does ORASTXTC of the ORACA (T0315, 19, 8.4.5.8)"; en/zh/ja. Cell symbol unchanged.

Review round (d5b1e6ccc): figure page 8-20; compiled refusal test; ORACA group test (Java in NOT_YET).

Open:
- Java names the marked field, not the group read, for an unknown area (`Cobol.checkUnknown`, message also with file location); oraca_groups_with_orastxtc_not_known_8_22 is NOT_YET in Java. Follow-up if wanted (Cobol.java, Java runtime).
- Not run against real Oracle (ORACA is filled by SQLLIB from the session, not the database; JA16SJIS DB is T0293).
- ORASFNMC (file name) still prefix_bytes(file, 70) of UTF-8 text; not in this brief.

## Notes for others
- 2026-12-23 10:43 pm: from T0300: also add tests for the two untested refusals in statement_start_in (NLS_LANG unset + non-ASCII host variable name in a static text; character not in the NLS_LANG set), Rust and Java.
- 2026-12-23 11:21 pm: dispatched from main 281986121.
- 2026-12-23 11:35 pm: dc58df7c4 verified; review dispatched; ORASFNMC follow-up T0319.
- 2026-12-23 11:39 pm: review passed (~20 min); 3 small items sent back: Figure 8-3 page 8-20, compiled refusal test, group MOVE/DISPLAY test.
- 2026-12-23 11:48 pm: d5b1e6ccc verified (3 items); ready-to-merge, batch 223. Java checkUnknown naming (group vs marked field) relayed to T0317.
- 2026-12-23 12:16 pm: merged in batch 223 (main 9bf5f0934, 2976/0).
