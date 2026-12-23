---
id: T0271
title: "Pro*COBOL: carry CHAR text as bytes (byte-valued Bind/Cell) instead of private-use escapes"
owner: procobol-engineer
priority: high (Japanese; raised 2026-12-23 by the user)
size: L
estimate_h: 9.0
actual_min: 7
progress: 100
state: merged
worktree: ../koopa-rs-t0271-sql-byte-values
branch: t0271-sql-byte-values
depends: [T0252]
claims: [crates/cobaltite-description (Bind, Cell, sql.rs), interpreted, mock, cobaltite-plsql-base]
evidence: [T0252 review (tasks/T0252-…, Log 05:35)]
updated: 2026-12-23 06:57
started: 2026-12-23 06:50
---

## Brief

Replace the private-use escapes of T0252 by byte values from the Oracle back end (e.g. Value::Chars(Vec<u8>) / byte Bind), consumed by host_bytes, SQLDA and messages. Split into steps under 3.5 h before dispatch.

## Time
- 2026-12-23 06:50 → 06:57 procobol-engineer (7 min)

## Log

- 2026-12-23 pm: created.
- 2026-12-23 06:50 procobol-engineer: phase 1 (design and split, read-only) started.
- 2026-12-23 06:54 procobol-engineer: read main code: sql.rs chars/exact/host_bytes/message_start_in (1200-1560), nls.rs escapes (405-540), oracle.rs Codec, database.rs trait+Logged, interpreted.rs, to_database.rs, plsql-base Bind, Java CobolDatabase/CobolSql charset paths; T0252 Result/review, T0273 design, T0274 Result, T0279/T0282 briefs.
- 2026-12-23 06:57 procobol-engineer: design and split written in Result (7 steps S1-S5, 21 h raw, ~8 h at factor 0.4). Size: L confirmed; remaining raw estimate 21 h. progress 10 (design done; counted as 1 of ~8 deliverables incl. the split). state review (PM to accept design and create step tasks).


## Result

Phase 1 (design and split). No product files changed, no commits, nothing run. Read on main 8e2fadabc (= 626fdc19d + ledger).

### Where the escapes are today (main)
- Data: `Executing::chars` (description sql.rs:1383) decodes host bytes with `decode_exact`; `host_bytes_of` (:1483) encodes with `encode_exact`; `exact()` (:1418) = Oracle with `carries_bytes`.
- Oracle back end: `Codec` (oracle.rs:155) does `encode_exact`/`decode_exact` on binds, cells, table elements, RETURNING, CLOB pieces, column names, ORA messages. NCHAR goes as UTF-8 (`Codec::national`).
- Messages: `message_start_in(.., exact)` (sql.rs:1331) turns escapes back into bytes.
- Guards that only exist because of escapes: `is_private_plane`, `private_planes_in_answers`, `national_got`, the plane-15/16 refusals (sql.rs:1233-1300), `nls::Charset::{escapes, decode_exact, encode_exact, encode_char_exact, escaped}` (nls.rs:405-505).
- Log: `Logged` (database.rs:430-470) writes Strings, so escapes come out as private-use characters (T0252 open point).
- Pipeline types are all Strings: `host_value -> Option<String>`, `values: Vec<(String, Option<String>)>`, `Bind.value: Option<String>` (plsql-base), `Bound::Table.elements`, RETURNING rows `Vec<Vec<Option<String>>>`, `LobData::Text(String)`, `Described.name`, `Failed::Database.message`.

### Design: one rule per kind of text
1. **Data is bytes at the Database boundary.** Every text which a `Database` takes or gives is the bytes of the character set its connection was made in: NLS_LANG's set for the program's connection (GUID-372A5104; Pro*COBOL Programmer's Guide 12.2, 4-33, 4-34), AL32UTF8 for the inner connection of the PL/SQL interpreter. New newtype `database::Chars(Vec<u8>)` (Debug: ASCII as text, else hex) so that CHAR bytes are never mixed up with RAW bytes (`Value::Bytes`).
2. **Parsed texts are characters plus codes.** SQL text (static and dynamic) and nothing else is parsed by Cobaltite. It is a String plus `Codes` (for each character of the statement which the set has at more than one code, the one code it came as; only non-canonical ones; empty for UTF-8). Two codes of one character in one statement, or bytes which are no character: refused (T0274's message). This is T0273's rule 3 applied to SQL. At the boundary the text is encoded with its codes into `Chars`.
3. **Messages are bytes.** ORA messages come as the bytes of the connection; SQLERRMC/SQLGLM cut them before a character (nls `code_length`). Cobaltite's own refusals stay Strings (`Refused`), they never reach SQLERRMC.
4. **No escapes anywhere.** `decode_exact`/`encode_exact`/`escaped`/`is_private_plane`/`private_planes_in_answers` and the plane-15/16 refusals are deleted; a character of planes 15/16 is an ordinary character (refused by strict encode where the set lacks it).

### Types (crate by crate)
- `cobaltite-plsql-base`: unchanged. Its `Bind` (String) stays the interpreter's currency; the interpreter "works in characters" (T0252 decision). T0282 adds `BindKind::National` there.
- `cobaltite-description` `sql/database.rs`: own byte types for the `Database` trait (stop re-exporting plsql-base `Bind`/`Failed`/`Answered`):
  - `Bind { value: Option<Chars>, kind: BindKind }` (non-text kinds: ASCII, as today's texts);
  - `Failed { Database { code, message: Chars }, Refused(String) }`, `Answered<T>`;
  - `Bound::Table.elements: Vec<Option<Chars>>`; RETURNING rows `Vec<Vec<Option<Chars>>>`;
  - `Described.name: Chars`; `LobData { Bytes(Vec<u8>), Chars(Chars) /* CLOB */, National(String) /* NCLOB */ }`;
  - SQL text parameters `text: &str` → `&Chars`.
- `cobaltite-description` `lib.rs`: `Value::Chars(Chars)` (SQL only; the description loader never makes it). Cells from Oracle: `Cell::Value(Value::Chars)` for CHAR/VARCHAR2/LONG/CLOB/ROWID-as-text; NCHAR/NVARCHAR2/NCLOB stay `Value::Text` (UTF-8 from ODPI-C).
- `sql.rs` (Executing): `host_value -> Option<Chars>`; `values: Vec<(String, Option<Chars>)>`; text externals send their bytes as they are (trailing-space trim on bytes is safe: 0x20 is never a trail byte of SJIS/EUC/UTF-8). Put paths (`fitted`, `as_characters`, `set_host`, `set_external_host`, `give`, `oracle_put_row`, `ansi_put_rows`, `sqlda_put_name`, LOB READ into host) get a `Value::Chars` arm: PIC X/VARCHAR copy and cut before a character; numeric decode ASCII; PIC N decode strictly (refused where the set has several codes, until T0282 defines NCHAR).
- `cobaltite-runtime` `Sql`: `codes` field (char → code) next to T0274's `bytes_not_known`; T0279 fills it from T0276's recorded source codes.
- `apps/cobaltite-cli/src/schema.rs:65`: one `Bind` construction, ASCII key → `Chars`.

### How each back end takes bytes
- **Oracle (ODPI-C)**: identity. `Codec` shrinks to `national` (NCHAR UTF-8) and the check that a UTF-8 connection (no/unsupported NLS_LANG) gets UTF-8. `statement_bytes`, `bind_array_bytes`, `CharBytes` already exist (vendor/oracle, T0252).
- **`carries_bytes()` stays as a capability flag** ("bytes reach the database unchanged"): true for Oracle, false for Interpreted. When false, Executing keeps T0249's checks (`chars`+`changed`, `as_they_are`, `fetched_text`) on the bytes it sends and gets, without escapes.
- **Mock (answers of the description)**: not a `Database`. Its texts stay Unicode in TOML; `answered` decodes the byte host values with `chars` for matching `with`; its cells are `Value::Text`, encoded strictly by `host_bytes` when put. `Value::Bytes` in answers still gives exact bytes.
- **PL/SQL interpreter (`Interpreted`)**: converts at both edges. Program side: `Chars` in NLS_LANG ⇄ plsql `Bind` String (decode/encode strictly; non-round-trip codes already refused upstream by T0249 because `carries_bytes` is false). Inner side (`Inner` implements `cobaltite_plsql::Sql`): String ⇄ UTF-8 `Chars`. LOB ops passed to inner: CLOB pieces transcoded NLS ⇄ UTF-8. Interpreter messages encoded strictly into NLS bytes (a character the set lacks: refused).
- **Logged (COBALTITE_DATABASE_LOG)**: a `Chars` which is ASCII is logged as a JSON string, any other as `["bytes","<hex>"]` (as `LobData::Bytes` already is). Java writes the same. Fixes T0252's open point.
- **Messages**: `message_start_in(description, bytes, limit)` without `exact`; mock messages (Unicode) are encoded strictly first.

### Java / JDBC
- Java mirrors the types: `byte[]` host values in CobolSql.java, byte-valued Bind/Described/LOB data in CobolDatabase.java, mock path identical to Rust.
- JDBC always hands Java Strings (UTF-16) for `getString/setString`; the thin driver converts from the database set. So:
  - **Database set ≠ NLS_LANG set**: decode the NLS bytes with the Java nls mirror → `setString`; `getString` → encode with the mirror (strictly). Same as OCI, which converts on the client too; one-way mappings follow the existing `ONE_WAY_*` tables.
  - **Database set = NLS_LANG set** (the JA16SJIS case): bytes are only exact through `oracle.sql.CHAR` (`OracleResultSet.getCHAR(i).getBytes()`, `OraclePreparedStatement.setCHAR`), if the thin driver keeps the database-set bytes and sends them unconverted, and if it does so without `orai18n.jar`. Not verified: measure on the JA16SJIS container (1522) and cite the JDBC Developer's Guide "Globalization Support" chapter (to download into `reference/` with README row and SHA256SUMS). If it works: exact bytes in Java. If not: keep today's refusal ("so that the bytes are not known", REFUSED_IN_JAVA) only for codes that do not round-trip.
  - Statement text: JDBC prepares from a String, so a non-canonical code in SQL text (Codes not empty) is refused in Java (T0273 design, GUID-CFA6BCB6). PL/SQL tables (`ARRAY` of CHAR) and CLOB pieces follow the same two cases.

### How this fits with T0279 and T0282
- **T0279 (T0273 S5)**: drop its escape plan. New scope: the IR fills `Sql::codes` (char → recorded code) from T0276's `bytes_of`, and refuses two codes of one char in one statement. The runtime field, encoding with codes, and refusal in interpreter/mock/Java come from T0271-S3. Order: T0271-S3 before T0279. T0279 shrinks to about 1.5 h, claims `cobaltite-ir sql.rs` only.
- **T0282 (PIC N as NVARCHAR2)**: its claims (plsql-base BindKind, description binds, Java mirror) overlap S1/S2a. Do it after S2a, on byte Binds. A `BindKind::National` bind's value is then the PIC N item's bytes as they are (UTF-16, AL16UTF16), and the Oracle back end binds them as NVARCHAR2. The ODPI-C nencoding for UTF-16 still has to be checked. This lifts `national_sent`. Fetch of a CHAR column into PIC N (now decoded strictly from NLS bytes) could be defined as NCHAR there too: a note for T0282.
- **T0274**: `bytes_not_known` stays until T0279 replaces it with `codes`.
- **T0253**: S5 needs its JA16SJIS container and `tests/oracle-sjis` in main.

### Test plan (JA16SJIS Oracle Free on port 1522, `COBALTITE_ORACLE_CHARSET=JA16SJIS bash tools/oracle-db.sh`; AL32UTF8 on 1521)
- Unit (description, no DB): `Chars` Debug/log form; `message_start_in` on bytes cuts before a character (JA16SJIS 2-byte, EUC 3-byte X'8FA2AF'); `Value::Chars` into PIC X/VARCHAR/numeric/PIC N; Codes: one code per char kept, two codes refused, non-char bytes refused (Pro*COBOL Programmer's Guide 12.2, 4-33; GUID-372A5104).
- Oracle, equal sets (1522): bind X'8790', X'ED40', X'FA5C', X'81CA'/X'EEF9'/X'FA54', single X'85' → `SELECT DUMP` gives the same bytes and FETCH gives them back; the same through PL/SQL table elements, RETURNING INTO, CLOB WRITE/READ pieces, an SQLDA column name in X'8790', and an ORA-12899/ORA-00001 message with such a name in SQLERRMC and SQLGLM.
- Oracle, different sets (1521, AL32UTF8 database, JA16SJIS client): X'8790' is stored as U+2252 and comes back as Oracle converts it (measured, not assumed).
- cli `tests/oracle-sjis/*.out`: drop the "--- refused" parts, add FETCHED X'…' (T0252 Result, not-done item 1); run, compiled and Java (or REFUSED_IN_JAVA with the measured reason).
- Interpreter (`plsql = "interpreter"`, NLS_LANG JA16SJIS): canonical codes go through; X'8790' refused with T0249's message (unchanged); CLOB through the inner UTF-8 connection.
- Mock: existing T0249/T0252 tests keep passing. A plane-16 character in answers is now refused by strict encode ("does not have"), not by the private-plane rule; rewrite those tests (`nchar-plane16-picx/-picn` expectations change).
- Log: Rust and Java write the same `["bytes","8790"]` (cli cross-check).
- Always: `cargo check --locked --workspace --tests` 0 warnings; `-p cobaltite-description` (with and without `oracle`), `-p cobaltite-interp --test sql`, `oracle-test.sh`, `-p cobaltite-java`, `cobaltite-rules --test manual_pages`.

### Steps (raw hours; procobol factor about 0.4 → about 8 h calibrated, matching the estimate)
| # | Step | raw h | Claims | After |
|---|---|---|---|---|
| S1 | `Chars`; byte-valued Bind/Failed/Bound/RETURNING/Described/LobData/text in the `Database` trait; Oracle `Codec` identity; Interpreted converts at both edges; Logged byte form (+ Java log writer); to_database bridges Executing's Strings with today's exact codec (temporary, still green) | 3.5 | description sql/database.rs, oracle.rs, interpreted.rs, lob/database.rs, to_database.rs, nls.rs; cli src/schema.rs; java CobolDatabase.java (log writer) | T0252 (merged) |
| S2a | Send side in bytes: `host_value -> Chars`, `values`, binds, host tables, LOB WRITE, SQLDA/ANSI values; answers path decodes with `chars`; remove the bridge's send half | 3.0 | description sql.rs (host_value, host_values, external_data, oracle_values, ansi_values), to_database.rs, lob.rs | S1 |
| S2b | Receive side: `Value::Chars` puts (fitted, set_host, external, give, oracle_put_row, ansi_put_rows, sqlda_put_name, LOB READ), messages as bytes, delete escapes and private-plane guards; docs input.md/compatibility.md en/zh/ja | 3.5 | description sql.rs (put paths, message_start_in), lib.rs (Value::Chars), nls.rs; interp/native callers of message_start_in; docs | S2a |
| S3 | SQL text: String + `Codes` → `Chars`; dynamic text from host bytes decoded with codes; `Sql::codes` field; refusal in Interpreted | 2.5 | description sql.rs (text paths), to_database.rs, nls.rs; runtime sql.rs (field) | S2a; before T0279 |
| S4a | Java mirror of S2a/S2b/S3 (byte[] values, Chars puts, messages, codes refusal), cross-check tests | 3.5 | java CobolSql.java, CobolDatabase.java; java tests sql | S2b, S3 |
| S4b | JDBC bytes: download the JDBC guide chapter; measure getCHAR/setCHAR on 1522; implement or refuse; evidence.md | 2.5 | java CobolDatabase.java (JdbcDatabase); reference/ (JDBC guide, README, SHA256SUMS); docs/evidence.md | S4a, T0253 in main |
| S5 | End-to-end JA16SJIS suite: flip oracle-sjis .out files, new programs (CLOB, table, RETURNING, SQLDA name, SQLGLM); docs (T0252 open item 2), compatibility Pro*COBOL rows en/zh/ja | 2.5 | cli tests/oracle-sjis/, tests/oracle_sjis.rs (after T0253); docs input/compatibility/evidence | S2b, S3, T0253 |

- Order: S1 → S2a → (S2b ∥ S3) → S4a → S4b; S5 after S2b+S3 and T0253. T0282 after S2a; T0279 after S3.
- Total about 21 h raw (about 8 h at factor 0.4). The step split is by commit size; each commit stays green. S1 keeps the bridge so that S1 alone changes no behaviour except the log form.
- Risks:
  - The JDBC byte access is not verified (S4b may end in a documented refusal).
  - ODPI-C nencoding UTF-16 is not verified (T0282).
  - NCHAR into PIC X: OCI converts on the server, Cobaltite encodes UTF-8 strictly. Unchanged here, noted for T0282.
  - Source encoding ≠ NLS_LANG set for SQL text: T0274 open point, not modelled.

## Notes for others
- 2026-12-23 pm note (from T0252 Open): COBALTITE_DATABASE_LOG writes escapes as private-use characters; byte values fix it.
- 2026-12-23 06:50 pm: raised to high (user).
- 2026-12-23 06:50 pm: design-and-split phase dispatched (read-only).
- 2026-12-23 06:57 procobol-engineer (for PM): T0279 should drop the escape plan and only fill `Sql::codes` in the IR after T0271-S3 (about 1.5 h, claims ir sql.rs). T0282 should start after T0271-S2a (same lines: Bind, binds, Java mirror); its National bind value becomes the PIC N bytes (UTF-16). S4b and S5 need T0253 in main.
- 2026-12-23 06:58 pm: design accepted; steps T0287 (S1) T0288 (S2a) T0289 (S2b) T0290 (S3) T0291 (S4a) T0292 (S4b) T0293 (S5). T0279 narrowed to filling Sql::codes after S3. T0282 after S2a.
- 2026-12-23 15:58 pm: umbrella closed: all its step tasks are merged (see tasks/done); it was left as planned by mistake and inflated the remaining high hours.
