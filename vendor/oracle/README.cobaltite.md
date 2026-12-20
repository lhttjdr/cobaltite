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

All of it uses `dpiStmt_scroll`, `dpiStmt_define` and `dpiStmt_getRowCount` of ODPI-C, which `odpic-sys` already has; nothing
else changes.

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

The changes are small enough to be offered upstream; that is for the owners of Cobaltite to decide.
