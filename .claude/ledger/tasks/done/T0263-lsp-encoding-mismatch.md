---
id: T0263
title: "LSP: report editor text vs project encoding mismatch and U+FFFD in open documents; semantics currency size refusal"
owner: grammar-engineer
priority: high (user 2026-12-23: Japanese names)
size: S
estimate_h: 0.9
actual_min: 7
progress: 100
state: merged
worktree: ../koopa-rs-t0263-lsp-encoding
branch: t0263-lsp-encoding
depends: [T0259]
claims: [apps/cobaltite-lsp, crates/cobaltite-semantics/src/build.rs:2023]
evidence: [audit tasks/done/T0257-lossy-decoding-audit.md]
commits: [4e7c6525d]
updated: 2026-12-23
---

## Brief

Part D-E of the T0257 audit (tasks/done/T0257-lossy-decoding-audit.md, Result, "Site lists per fix", item D-E). Do the sites listed there; invalid bytes are reported naming the file/item and the hex bytes, never silently replaced (except the sites the audit says must stay lossy for Koopa-compatible raw output). Tests with Shift_JIS and EUC-JP input; docs en/zh/ja where behaviour changes.

## Time

- 2026-12-23 05:53 → 06:00 grammar-engineer (7 min)

## Log

- 2026-12-23 pm: created from the T0257 audit.
- 2026-12-23 05:58 code done: semantics build.rs currency_string counts encoded_length per char (refuses U+FFFD / unknown length); lsp src/encoding.rs compares editor text with disk read in project encoding (bad bytes in hex, editor-encoding mismatch among 8 candidates, unexplained U+FFFD); tests currency_string_bytes_in_the_encoding_of_the_source (interp currency_signs.rs), editor_text_against_the_file_in_the_encoding_of_the_project (lsp server.rs); docs input.md, compatibility.md en/zh/ja. Running on EC2. progress 60 (code+docs done, tests pending).
- 2026-12-23 06:00 EC2: cargo check --locked --workspace --tests 0 warnings; lsp server 21/21 (new test passes), semantics all binaries green, interp currency_signs 7/7, manual_pages 2/2. Commit 4e7c6525d. progress 100.

## Result

- Commit 4e7c6525d on t0263-lsp-encoding.
- E: semantics build.rs currency_string counts the MF 32 bytes (HRLHLHPDF205) with core encoded_length per character: ≒ (Shift_JIS X'81E0'/X'8790') counts 2; U+FFFD or a char of unknown length is refused naming the encoding. The audit's "check-time diagnostic for U+FFFD in literals/names" beyond this site was not in the claims: not done here.
- D: apps/cobaltite-lsp/src/encoding.rs, called from Analysis::new: reads the file from disk in the project encoding (session::read_source_checked). Same text as the editor -> warning per bad byte, hex, at its U+FFFD. Different -> if one of UTF-8, Shift_JIS, EUC-JP, GBK, Big5, EUC-KR, windows-1252, UTF-16LE decodes the bytes to the editor text, a warning on the first differing line naming both encodings. Any U+FFFD not explained by disk bytes -> warning. analysis.rs:59 (OnDisk, copybook locations) left lossy: it only places ranges; copybook bad bytes are already told by the parser (T0258).
- Tests: editor_text_against_the_file_in_the_encoding_of_the_project (Shift_JIS read as UTF-8, typed U+FFFD, EUC-JP X'FF'), currency_string_bytes_in_the_encoding_of_the_source.
- Docs: input.md (bad bytes section, LSP bullet replaced) and compatibility.md (currency string), en/zh/ja.

## Notes for others
- 2026-12-23 05:41 pm note (from done/T0270 Result): also fix the MF currency-string length at semantics build.rs:2023 via encoded_length (counts UTF-8 bytes: ≒ gives 3 instead of 2).
- 2026-12-23 05:53 pm: dispatched (box up; worktree from main e9025b7b1).
- 2026-12-23 06:00 grammar-engineer (for T0273/T0274 or the IR owner): the IR puts the currency string in as UTF-8, `string.as_bytes()` at crates/cobaltite-ir/src/lower.rs:1943, and Java does the same at crates/cobaltite-java/src/data.rs:1225. A Shift_JIS currency string is edited as UTF-8 bytes; it should go through bytes_of. Not in T0263's claims.
- 2026-12-23 06:00 grammar-engineer: the test for the currency change is in crates/cobaltite-interp/tests/currency_signs.rs (where the currency refusals are tested), outside the claims; one new fn appended, no other edits.
- 2026-12-23 06:01 pm: verified 4e7c6525d; ready-to-merge (batch 212). Currency string as UTF-8 in IR/Java relayed to T0274.
- 2026-12-23 06:12 pm: merged in batch 212 (main 626fdc19d), pushed.
