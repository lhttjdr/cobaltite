# Test data of upstream Koopa

The `.stage` files and samples under `test/` come from upstream Koopa (synced at 4fa7939) and are run by
`crates/cobaltite-grammars/tests/stages.rs`. They are kept as upstream has them, but for the local changes
below; when syncing with upstream again, keep these (or drop them if upstream made the same change).

## Local changes

| File | Change | Why |
| --- | --- | --- |
| `test/cobol/koopa/cobol/grammar/test/ReturnStatement.stage` | `-[ RETURN MY-FILE ]` became `+[ RETURN MY-FILE ]` | IBM Enterprise COBOL lets the AT END phrase of RETURN be left out (RETURN statement, p. 431 of the 6.4 Language Reference, SC27-8713-03; the same in 4.2 and 5.2) |
