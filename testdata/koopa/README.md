# Test data of upstream Koopa

The `.stage` files and samples under `test/` come from upstream Koopa (synced at 4fa7939). The `.stage` files are run by
`crates/cobaltite-grammars/tests/stages.rs`, the `.ppsample` files by `crates/cobaltite-parser/tests/preprocessing.rs`.
The `.sample` files of `test/cobol/koopa/cobol/sources/test` are run by no Rust test: upstream runs them with its Java
`CobolSourcesValidationTest`, which is not copied here. They are kept as upstream has them, but for the local changes
below; when syncing with upstream again, keep these (or drop them if upstream made the same change).

## Local changes

| File | Change | Why |
| --- | --- | --- |
| `test/cobol/koopa/cobol/grammar/test/ReturnStatement.stage` | `-[ RETURN MY-FILE ]` became `+[ RETURN MY-FILE ]` | IBM Enterprise COBOL lets the AT END phrase of RETURN be left out (RETURN statement, p. 431 of the 6.4 Language Reference, SC27-8713-03; the same in 4.2 and 5.2) |
| `test/cobol/koopa/cobol/sources/test/All.NC215A.sample` | removed | An excerpt of NC215A of the COBOL 85 test suite, which has no licence and whose programs say "NOT FOR DISTRIBUTION" (`docs/evidence.md#nist-suite-and-copybooks-licence`). No Rust test read it; upstream keeps it in the Java project |

## Text of the COBOL 85 test suite

`crates/cobaltite-grammars/tests/licence.rs` checks that no file under `test/` has a line with "NOT FOR DISTRIBUTION",
"CCVS" or a CCVS85 identification area (such as `NC2154.2`) beyond the lines it lists. Fragments of the COBOL 85 test
suite (NIST CCVS85) without these marks are not found by the test.

Known fragments of the suite, each pending the user's decision (keep, or replace with own text):

| File | Lines | From |
| --- | --- | --- |
| `test/cobol/koopa/cobol/sources/test/ContinuationOfLines.sample` | the two lines 004500 and 004600 (a split picture string) | NC205A; listed in `licence.rs` |
| `test/cobol/koopa/cobol/grammar/test/Conditions.stage` | 163-221: the conditions under "Errors in NC211", "From NC211A.CBL" and "From NC238A.CBL" | NC211A lines 1404, 1462 and 1765, NC238A line 400; run by `stages.rs` |
