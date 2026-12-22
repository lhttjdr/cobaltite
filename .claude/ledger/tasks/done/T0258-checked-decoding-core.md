---
id: T0258
title: "Checked decoding in cobaltite-core (decode_checked_with, decode_strict_with, read_source_file_checked)"
owner: grammar-engineer
priority: high
size: S
estimate_h: 0.7
actual_min: 8
progress: 100
state: merged
worktree: ../koopa-rs-t0258-checked-decoding
branch: t0258-checked-decoding
depends: []
claims: [crates/cobaltite-core/src/util.rs]
evidence: [audit tasks/done/T0257-lossy-decoding-audit.md]
commits: [e8d982b8a]
updated: 2026-12-23 04:46
started: 2026-12-23 04:55
---

## Brief

Part A of the T0257 audit (tasks/done/T0257-lossy-decoding-audit.md, Result, "Site lists per fix", item A). Do the sites listed there; invalid bytes are reported naming the file/item and the hex bytes, never silently replaced (except the sites the audit says must stay lossy for Koopa-compatible raw output). Tests with Shift_JIS and EUC-JP input; docs en/zh/ja where behaviour changes.

## Time
- 2026-12-23 04:41 → 2026-12-23 04:46 grammar-engineer (5 min)
- 2026-12-23 04:47 → 2026-12-23 04:50 reviewer (3 min)

## Log

- 2026-12-23 pm: created from the T0257 audit.
- 2026-12-23 04:41 grammar-engineer: started; plan: checked decoders beside the lossy ones in util.rs, text identical to the lossy result
- 2026-12-23 04:46 grammar-engineer: util.rs: BadBytes {offset, bytes, hex()}, decode_checked_with (same text as decode_bytes_with: UTF-8 via utf8_chunks = from_utf8_lossy chunks; WHATWG via decode_to_string_without_replacement loop; ASCII per byte >7F; Latin-1 none), decode_strict_with (Err "bytes X'..' at offset N are no character of ENC"), read_source_file_checked(path, cuts_ctrl_z) -> (text, Vec<BadSourceBytes {line, column (chars from 1; lines end CRLF/CR/LF), bad (file offset incl. BOM)}>), Display "L:C: bytes X'..'". Lossy fns and line_endings untouched.
- 2026-12-23 04:46 grammar-engineer: EC2 cargo test -p cobaltite-core --lib util:: 8/8 (new: checked_decoding, checked_decoding_gives_the_lossy_text [random bytes x 8 encodings], reading_checked); cargo check --locked --workspace --tests 0 warnings. Commit e8d982b8a. Golden full not run (no behaviour change; the batch runs it).
- 2026-12-23 04:50 reviewer: reviewed e8d982b8a read only: no confirmed bug; doubts on column unit and sticky line endings for T0259 (Result, Review)

## Result

Done in e8d982b8a (branch t0258-checked-decoding): checked decoders in crates/cobaltite-core/src/util.rs for T0259/T0261.
- `decode_checked_with(&[u8], Option<&str>) -> (String, Vec<BadBytes>)`; `BadBytes { offset, bytes }`, `hex()` gives "81FD".
- `decode_strict_with(&[u8], Option<&str>) -> Result<String, String>`; message "bytes X'81FD' at offset 2 are no character of Shift_JIS" (encoding as given, "UTF-8" for none).
- `read_source_file_checked(path, cuts_ctrl_z) -> io::Result<(String, Vec<BadSourceBytes>)>`; `BadSourceBytes { line, column, bad }`, Display "L:C: bytes X'..'" (callers prefix FILE:). Column is in decoded characters from 1.
- Text always identical to the lossy functions (tested on random bytes for 8 encodings). No callers changed; no docs (no behaviour change).

### Review (2026-12-23, reviewer, e8d982b8a)

Verdict: no confirmed bug; mergeable. The checked text equals the lossy text by construction: UTF-8 uses the same `utf8_chunks` as `from_utf8_lossy`, and encoding_rs decodes with replacement as its without-replacement loop plus one U+FFFD per Malformed. Malformed offsets (`start - after - length`) hold across OutputFull refills and for the last incomplete sequence (EUC-JP trailing A4). ASCII and Latin-1 equal decode_bytes_with. BOM offset, ctrl-Z cut and CRLF/CR/LF placement checked by hand against the test data. The helper `fn bad` has no attribute; no stolen #[test].

Doubts for callers (not defects of this commit):
- util.rs:300 `BadSourceBytes.column` counts decoded characters; the parser's `Position::column` goes by `ColumnRule` (tabs expanded, bytes counted for MF, cobaltite-backend/src/parser.rs:110). On a Shift_JIS MF line with DBCS characters or tabs before the bad bytes the two columns differ. T0259 should place by the U+FFFD index through the LineSplitter (expose the index decode_placed has) or call it a character column.
- util.rs:325 `place_bad_bytes` always splits on CRLF, CR and LF; the LineSplitter is sticky (first ending wins, sources/line_endings.rs) and honours COBALTITE_LINE_ENDINGS, so line numbers can differ in files with mixed endings.
- util.rs:290 `decode_strict_with` names the encoding as given; an unknown label decodes as UTF-8 but the message says "of <label>". Callers should check_encoding first.
- util.rs:673 asserts `bad.len() <= U+FFFD count`; asserting that each placed index holds a U+FFFD would pin the count exactly. Minor.

## Notes for others
- 2026-12-23 04:49 pm: review passed (no bug); ready-to-merge. Column/line-ending/encoding-name doubts relayed to T0259.
- 2026-12-23 05:07 pm: merged in batch 210 (main 08dd8b250, 2721 passed, golden full, NIST same, oracle 30/30, vendor char_bytes 7/7).
