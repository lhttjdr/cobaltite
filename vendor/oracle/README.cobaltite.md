# The crate oracle, with scrollable cursors

This is a copy of the crate [oracle](https://github.com/kubo/rust-oracle) 0.6.3, by Kubo Takehiro, with
scrollable cursors added. Cobaltite needs them for `FETCH` other than `NEXT` of Pro*COBOL, and 0.6.3, the
latest version, cannot scroll. The workspace uses it in place of the crate from crates.io through
`[patch.crates-io]` in the root `Cargo.toml`.

## Upstream

- Version 0.6.3, as published on crates.io; the same sources as the tag `v0.6.3` of the repository
  (commit 4593547, "Bump version to 0.6.3").
- License: "UPL-1.0/Apache-2.0", the Universal Permissive License 1.0 and/or the Apache License 2.0, as
  `Cargo.toml` and the header of each source file say. Both allow copies with changes. The upstream has no
  license file of its own, so the texts are here from the SPDX License List: `LICENSE-UPL-1.0.txt` (with
  the copyright line of the sources) and `LICENSE-Apache-2.0.txt`.
- `README.md` and `ChangeLog.md` are those of the upstream. Its README says: "Some of doc comments were
  copied from ODPI-C documentation verbatim. Oracle and/or its affiliates hold the copyright of the parts."

## What was taken

- `src/`, `Cargo.toml` (as normalized by crates.io), `README.md` and `ChangeLog.md`.
- Left out: the tests, the examples, the documents and the copy of ODPI-C, which the crate does not build
  (it builds through the crate `odpic-sys`).
- `Cargo.toml`: the `[[example]]` and `[[test]]` targets and the dev-dependency `uuid` are taken out, as
  their files are not here. `[lints.rust]` allows `mismatched_lifetime_syntaxes`: as a path dependency
  its lints are not capped, and the Rust of today warns of 17 elided lifetimes in code which upstream wrote
  before that lint. Nothing else in it is changed.

## What was added

The first part uses `dpiStmt_scroll`, `dpiStmt_define` and `dpiStmt_getRowCount` of ODPI-C, which `odpic-sys` already has; nothing
else changes. The last part, the text in the encoding of the connection, uses only what `odpic-sys` already has as well.

- `StatementBuilder::scrollable()` (`src/statement.rs`): sets the `scrollable` field which the builder
  already had and passed to `dpiConn_prepareStmt`, but had no way to set.
- `FetchMode` (`src/statement.rs`, exported in `src/lib.rs`): `Next`, `Prior`, `First`, `Last`,
  `Absolute(n)` and `Relative(n)`, the modes of `dpiStmt_scroll`.
- `Stmt::scroll` (`src/statement.rs`): calls `dpiStmt_scroll`, with the rows which the crate holds but has
  not given out yet as its row count offset, and then fetches the row there into the buffer of the crate.
- `ResultSet::scroll(mode)` (`src/row.rs`): the row where `mode` moves the cursor, `None` when there is
  none. Out of the result set ODPI-C gives its error DPI-1027.
- `ResultSet::row_count()` (`src/row.rs`): the row count of the statement, which after `scroll` with one
  row at a time is the number of the row fetched last (ODPI-C sets it from the current position of OCI).
- `Stmt::fetch_rows` (`src/statement.rs`) keeps the warning of the fetch, which `Connection::last_warning` then gives, as after
  an execution: ORA-24347, NULLs left out by a group function, comes with a row and not with the execution.
- `Batch::row_count()` (`src/batch.rs`): the rows which the last execution processed, all of them
  together (`dpiStmt_getRowCount`), also after one which stopped at an error.
- `Statement::bind_array` and `Statement::array_value` (`src/statement.rs`): bind a host array
  of texts (all of it, `None` for NULL), as a given type such as NUMBER, CHAR or VARCHAR2, to a
  PL/SQL table parameter
  (`INDEX BY BINARY_INTEGER`), with `dpiConn_newVar`'s `isArray` flag and
  `dpiVar_setNumElementsInArray`, and read back the elements which the block left
  (`dpiVar_getNumElementsInArray`). `SqlValue` keeps the flag in `is_array` and sets the
  element at `buffer_row_index`.
- `StatementBuilder::define` (`src/statement.rs`): a function which chooses the type each column is
  defined as, with the position of the column and the type which the database gives it. The database
  then converts the value to that type, as it does for a host variable of that type; `Stmt::init_row`
  passes the chosen type to `SqlValue::for_column` instead of the column's own.
- `Bfile` (`src/sql_type/mod.rs`): exported (`pub use` instead of `pub(crate) use`), so that a BFILE
  locator which a SELECT gives can be held and bound back for Pro*COBOL's LOB FILE statements.
- `Statement::parse_only` (`src/statement.rs`): `dpiStmt_execute` with `DPI_MODE_EXEC_PARSE_ONLY` (OCI_PARSE_ONLY), so that
  the database parses a statement without executing it and without values for its place-holders: PREPARE of Pro*COBOL.
- `ResultSet::define` (`src/row.rs`, with `Stmt::define_again` in `src/statement.rs`): defines
  the columns again with such a function, before any row is fetched, by building the row of the
  crate again (`dpiStmt_define` for each column); an error after a row was fetched. A
  `RefCursor` gets its columns defined by the statement which gave it, before the program knows
  how it fetches them: Cobaltite defines the columns which a cursor variable fetches into PIC N
  host variables in the national character set at its first FETCH.

### Text in the encoding of the connection

Pro*COBOL's OCI connects in the character set of NLS_LANG, so that the bytes of host variables reach
a database of the same character set as they are (Database Globalization Support Guide 19,
GUID-372A5104). The crate always connected in UTF-8, the default of ODPI-C, and read every text as
UTF-8. These additions let a connection take another encoding and pass its text as bytes; the
functions with `&str` and `String` are unchanged.

- `Connector::encoding` and `Connector::nencoding` (`src/connection.rs`): set
  `dpiCommonCreateParams.encoding` and `nencoding` (an IANA or Oracle name such as `JA16SJIS`,
  null-terminated as ODPI-C takes it; empty or with a NUL it is an error). ODPI-C then has the user
  name and password, the SQL of statements, CHAR, VARCHAR2, LONG and CLOB values, the names of
  columns and of bind variables, and the messages of OCI errors in it (odpi-c.readthedocs.io,
  `dpiCommonCreateParams`, `dpiConn_prepareStmt`, `dpiQueryInfo`, `dpiErrorInfo`). The doc comment
  of `Connector::encoding` says what is in characters (sizes of columns and binds, offsets and
  amounts of LOBs) and what in bytes (the values). `Connection::encodings` gives the encodings
  which ODPI-C has for the connection (`dpiConn_getEncodingInfo`).
- `Connection::statement_bytes` and `Connection::batch_bytes` (`src/connection.rs`): statements and
  batches from SQL as bytes. `StatementBuilder` and `BatchBuilder` hold the SQL as `&[u8]`;
  `statement` and `batch` pass the UTF-8 of their `&str`.
- Bind names: binding by name passes the name as UTF-8, and the names which ODPI-C gives are read as
  UTF-8 (`src/statement.rs`, `Statement::new`). So a name which is not ASCII would not be found on a
  connection whose CHAR data is not UTF-8; `BindIndex` and `BatchBindIndex` for `&str` refuse it
  at once with an error which says to bind by position (`InnerConn::check_bind_name`).
- `sql_type::CharBytes` (`src/sql_type/char_bytes.rs`): a text as bytes, bound as a VARCHAR2 (or the
  type given with it) through `dpiVar_setFromBytes`, and fetched from `dpiData_getBytes`, or from a
  CLOB locator with `dpiLob_readBytes`, as they are. `SqlValue::to_char_bytes` and `set_char_bytes`
  (`src/sql_value.rs`) do it; for the types which the crate converts itself (dates, intervals,
  numbers as Rust numbers, BOOLEAN, ROWID) they use the ASCII text of `String`.
- `Clob` and `Nclob` (`src/sql_type/lob.rs`): `read_bytes_at(offset, amount)`,
  `write_bytes_at(offset, bytes)` and `append_bytes(bytes)`, with offsets and amounts in
  characters, counted from 1 as in `DBMS_LOB`, and the text as bytes of the encoding of CHAR data
  (CLOB) or NCHAR data (NCLOB). `read_bytes_at` gives how many characters it read, the smaller of
  `amount` and those up to the end; `append_bytes` how many it added, from the size before and
  after. Their `Read`, `Write` and `SeekInChars` are unchanged and take UTF-8.
- `ColumnInfo::name_bytes` (`src/statement.rs`) and `DbError::message_bytes` (`src/error.rs`): the
  bytes which ODPI-C gives, beside `name` and `message`, which read them as UTF-8.
- Tests in `src/sql_type/char_bytes.rs`: three without a database, four with
  one (`COBALTITE_ORACLE`, ignored without it), which connect in JA16SJIS to the AL32UTF8 database
  of `tools/oracle-db.sh`, so Oracle converts. A database with the character set of the
  connection, where it converts nothing (GUID-372A5104), and X'8790' of the NEC row 13, are tested
  only with a database of JA16SJIS.
  As the crate is outside the workspace, `cargo test -p oracle` finds no package; from the root:
  `cp Cargo.lock vendor/oracle/ && cargo test --manifest-path vendor/oracle/Cargo.toml --lib
  sql_type::char_bytes -- --include-ignored` after `. tools/oracle-db.sh`, and then remove that
  `Cargo.lock`. The tests of upstream need a database of their own and are left out.
- The statement cache of ODPI-C: the same SQL text prepared once without `lob_locator` and once
  with it on one connection gets the cached statement, whose CLOB column is defined as LONG, and
  the server answers ORA-03106 (measured on Oracle Database Free 23.26.4; the test uses two texts). The
  runtime of Cobaltite therefore connects with `Connector::stmt_cache_size(0)`.
- `Statement::bind_array_bytes` and `Statement::array_value_bytes` (`src/statement.rs`): as
  `bind_array` and `array_value`, with the elements as bytes in the encoding of the connection
  (`SqlValue::set_array_element_bytes`, `array_elements_bytes`). An array of `OracleType::Raw` takes
  and gives the bytes of its elements as they are (T0656).
- `Statement::bind_char_array_bytes` (`src/statement.rs`, with `SqlValue::for_array_bind_bytes`
  and `SqlValue::new_var` in `src/sql_value.rs`): as `bind_array_bytes`, an array of CHAR whose
  size counts bytes (`sizeIsBytes` of `dpiConn_newVar`), not characters as `OracleType::Char(n)`
  does. OCI then binds it as SQLT_AFC with `value_sz` of that many bytes and `maxarr_len` of the
  number of elements, as Pro*COBOL binds a host table of CHARF to PL/SQL (Pro*COBOL Programmer's
  Guide 19c, 4.1.2.2 GUID-C6E97CC3, 6.6 GUID-F737A34F; T0387). `init_handle` is unchanged; it now
  calls `new_var` with sizes in characters.
  - ODPI-C sets OCI_ATTR_MAXDATA_SIZE to the size (`dpiStmt__bind`), which the OCI guide advises
    against for PL/SQL binds (19c, GUID-2A4C92CD). Changing that would mean patching ODPI-C, which
    `odpic-sys` builds.
  - It makes no difference to the sizes PL/SQL sees. Measured with raw OCI on Oracle Database Free
    23.26.4 (ledger T0387), both databases and three client character sets: the same as without the
    attribute (T0384).
  - One apparent exception: a block that reads, assigns and measures both binds in one go
    (`:L1 := LENGTH(:T(1)); :T(2) := 'ZZ'; ...; :C := 'Q'; :L4 := LENGTH(:C)`) ended with ORA-06502
    "host bind array too small". The cause is the shared cursor, not the attribute: Oracle reuses a
    child cursor of the same text whose bind was larger (V$SQL_BIND_METADATA showed MAX_LENGTH 4000
    for a child parsed with the earlier CHAR(2000) bind, beside 4 for a fresh text), and PL/SQL then
    pads to the larger size. A session of another character set, whose bind PL/SQL sees larger, does
    the same (`a_charf_table_in_a_block_is_bound_by_its_bytes_guid_f737a34f`).
- `Statement::bind_char_bytes`: one CHAR whose size counts bytes, the same for a CHARF scalar in a
  block (`SqlValue::init_char_bytes_handle`).
- `Statement::bind_varchar2_bytes` and `Statement::bind_varchar2_array_bytes`: the same for a VARCHAR2 and an array of
  VARCHAR2 (`SqlValue::init_varchar2_bytes_handle`). A size in characters has whole characters only, 32764 bytes in
  AL32UTF8, so that a block could not give the 32767 bytes of a VARCHAR2 of PL/SQL (T0908).

### Numbers with 19 digits or more

`Scanner::read_digits` (`src/util.rs`), which `check_number_format` reads the text of a number to bind with, computed
it in a `u64` and multiplied once more after the last digit, so that a build with overflow checks panicked for
9223372036854775807 (T0647, `tests/oracle/comp5mf.cbl` of cobaltite-cli). It now stops at the largest `u64`; the text itself is
bound as it was. Test: `test_check_number_format`.

The changes are small enough to be offered upstream; that is for the owners of Cobaltite to decide.
