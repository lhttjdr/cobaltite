# The crate odpic-sys, which keeps the warnings and errors of a fetch and the prefetched rows

This is a copy of the crate [odpic-sys](https://github.com/kubo/odpic-sys) 0.1.1, by Kubo Takehiro, with the sources of
[ODPI-C](https://github.com/oracle/odpi) of Oracle which it has. The workspace uses it in place of the crate from crates.io through
`[patch.crates-io]` in the root `Cargo.toml`.

## Upstream

- Version 0.1.1, as published on crates.io.
- License: "UPL-1.0/Apache-2.0", as `Cargo.toml` says; the texts and the notice of ODPI-C are `odpi/LICENSE.txt` and `odpi/NOTICE.txt`.
- `README.md` and `odpi/README.md` are those of the upstream.

## What was taken

`Cargo.toml`, `build.rs`, `src`, and of `odpi` what is compiled: `embed`, `include` and `src`. The documentation, samples and tests of
ODPI-C are left out.

## What was changed

`dpiOci__stmtFetch2` (`odpi/src/dpiOci.c`): where OCI ends a fetch with OCI_SUCCESS_WITH_INFO, the warning goes into the error of the thread, as
`dpiStmt_execute` does. ODPI-C drops it. Pro*COBOL needs it: ORA-24347, NULLs left out by a group function, comes with a row of the query and
sets SQLWARN2 (Pro*COBOL Programmer's Guide 10.2, 8-9). `dpiContext_getError` gives it with `isWarning`, and `Connection::last_warning` of
`vendor/oracle` after it.

The same function gives the error of a fetch of the last row (`DPI_MODE_FETCH_LAST`). ODPI-C drops each error there and tells that there is no
row. `dpiStmt_scroll` (`odpi/src/dpiStmt.c`) asks the database for each row if the fetch array has one row, as all fetches of Cobaltite do. ODPI-C
gives a row which is still in its buffer by itself. Pro*COBOL needs both: a FETCH from a cursor FOR UPDATE after COMMIT is ORA-01002 (Programmer's
Guide 10.2, 3-16).

`dpiStmt_execute` (`odpi/src/dpiStmt.c`; the field `keepPrefetchRows` in `dpiImpl.h`): the number of rows which `dpiStmt_setPrefetchRows` set
stays for the fetches after the execution. ODPI-C sets it back to 0, so that OCI fetches rows ahead only with the execution. Pro*COBOL needs it
for each batch of a cursor: the option PREFETCH (Programmer's Guide 10.2, 5-13, 14-26). A statement for which it was not set is as in ODPI-C.

`build.rs` tells cargo to build again after a change in `odpi`, and `src/lib.rs` has a hash of these files (`ODPI_SOURCES`), so that sccache
does not take the crate, or a library which has it, with an older C library from its cache. Without both a change of the C sources is not in the build.
