---
id: T0300
title: "SQLGLS returns the statement text with its own codes"
owner: procobol-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 25
progress: 100
state: merged
worktree: ../koopa-rs-t0300-sqlgls-codes
branch: t0300-sqlgls-codes
depends: T0279, T0291
claims: runtime last_statement type, interp/native SQLGLS, java CobolSql (SQLGLS)
evidence: Pro*COBOL Programmer's Guide (SQLGLS); see T0279 Result
commits: [d4aa38b64, 93135b284]
updated: 2026-12-23 10:44
---

## Brief

From T0279 Open: `CALL "SQLGLS"` gives the last statement text with the NLS_LANG set's own codes, not the codes of the source (e.g. X'81E0' for a source X'8790'). Keep the codes: last_statement carries `Codes`, and interp, native and Java return the source's bytes. Tests with Shift_JIS ≒, docs en/zh/ja.

## Time
- 2026-12-23 10:16 → 10:33 procobol-engineer (17 min)
- 2026-12-23 10:36 → 10:44 procobol-engineer (8 min, review round)

## Log

- 2026-12-23 pm: created from T0279 Open.
- 2026-12-23 10:16 procobol-engineer: started in worktree from 88fa4f5cd.
- 2026-12-23 10:28 procobol-engineer: code done (description `LastStatement {text, codes, not_known, code}` + `statement_start_in`; prepared keeps not_known; statement_text gives why for two codes in a host variable; interp/native/Java SQLGLS write bytes, STMLEN in bytes; Java `statementStart`, `textNotKnown`, Prepared.notKnown); test `sqlgls_gives_the_codes_of_the_source_8_16` (cases.rs, also Java), compile test sql-oracle-sqlgls-sjis; docs input/compat en/zh/ja. First check found a missed field type (fixed); EC2 check+tests running. progress 70 (code+docs done, tests pending).

- 2026-12-23 10:32 procobol-engineer: EC2: cargo check --workspace --tests 0 warnings; interp --test sql 138/138, java --test sql 140/140 (new test ok in both); cli compile compiled_programs_do_what_run_does 1/1 (not skipped); rules manual_pages 2/2. Committed d4aa38b64. progress 100.

- 2026-12-23 10:44 procobol-engineer: review round (PM): (1) prepared path tested: PREPARE S FROM :Q + EXECUTE S (X8790/X81E0, two codes refused), OPEN of cursor for S (LEN 30, X8790); (2) refusal only when an unknown char (several codes in the set, no code here, not_known set) lies within the bytes given: limits 23/24 give 23 bytes, 25 refused, static and dynamic, Rust and Java; (3) no-description fallbacks -> unreachable!/ctx.fail internal error (a statement needs a description); NLS_LANG unset: a non-ASCII host text is refused at the statement already (tested); the SQLGLS NLS check stays as a refusal (reachable at most via non-ASCII host names in static text, not tested). EC2: interp sql 138/138, java sql 140/140, check 0 warnings, cli compile 1/1. Commit 93135b284.

## Result

Commit d4aa38b64 on t0300-sqlgls-codes (on t0301-sql-text 88fa4f5cd; merge after T0291/T0301).

Done:
- description sql.rs: `Session::last_statement` is `Option<LastStatement { text, codes, not_known, code }>`; `pub fn statement_start_in(description, last, limit)` gives the bytes: ASCII as is; else each char with `codes.of(c)` or encoded in the NLS_LANG set, cut before a character. Refused: `not_known` ("CALL \"SQLGLS\" gives what is not known: the bytes of the text of ..., which Pro*COBOL has, as <why>"), NLS_LANG not told with non-ASCII text, a char the set lacks.
- `not_known` = `Sql::bytes_not_known` for static/literal text; for a host-variable text `statement_text` now returns "<:host> has the character C (U+XXXX) at more than one code" when it drops an empty (two-code) entry. Prepared statements keep it (tuple now (text, codes, not_known)).
- interp/native SQLGLS write the bytes (give_text_bytes / oracle_put_bytes), STMLEN = byte count (before: UTF-8 length of the text; interp gave the text re-encoded, i.e. the set codes). Removed now-unused `oracle_put_text` (interp, native) and Java `sqllibPutText`.
- Java CobolSql.java (SQLGLS region + recording of lastStatement): `Session.lastStatementCodes/lastStatementNotKnown`, `Executing.textNotKnown`, `Prepared.notKnown`, `statementStart` (same messages as Rust).
- Tests: cases.rs `sqlgls_gives_the_codes_of_the_source_8_16` (static X8790/X81E0, cut at 24 -> 23, two codes refused, editor text refused, EXECUTE IMMEDIATE :Q X8790/X81E0, two codes in :Q refused; runs in interp and Java); compile/sql-oracle-sqlgls-sjis.{cbl,args,toml,shows} (Shift_JIS source, --encoding Shift_JIS, JA16SJIS).
- Docs: input.md SQLLIB section (4 sub-bullets) and same-character-set bullet; compatibility.md two-code literals row: SQLGLS clause now "gives the code of the source in the interpreter, compiled programs and Java" (row stays ◐ for Java/JA16SJIS); en/zh/ja.

Open:
- ORACA ORASTXTC ("the text which CALL \"SQLGLS\" gives", input.md) still takes the first 70 characters of the text, not these bytes (Rust and Java `prefixBytes(text, 70)`); not in this brief, a follow-up if wanted.
- Not run against a real Oracle (SQLGLS reads the session, not the database; JA16SJIS DB is T0293).

## Notes for others
- 2026-12-23 10:15 pm: dispatched from t0301-sql-text 88fa4f5cd (contains T0291). CobolSql.java is shared with T0292 (binds/fetch/log) and T0301 (textInNlsLang): edit only your own region.
- 2026-12-23 10:33 pm: d4aa38b64 verified; review dispatched. ORASTXTC follow-up noted (to a later task).
- 2026-12-23 10:36 pm: review (reviewer 10:31-10:38, ~20 min): no bug; Prepared-path SQLGLS untested. Sent back: Prepared tests; PM decision: refuse only if an unknown character lies within the returned bytes; unreachable fallbacks (sql.rs:1389, interp sql.rs:305, native sql.rs:489) become explicit internal errors.
- 2026-12-23 10:43 pm: 93135b284 verified; ready-to-merge, batch 221. Untested reachable refusals (statement_start_in NLS_LANG unset with non-ASCII host name in static text; charset lacks the character) moved to T0315.
- 2026-12-23 11:21 pm: merged in batch 221 (main 281986121, 2947/0).
