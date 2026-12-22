---
id: T0275
title: "T0273 S1: reader records the codes of two-code characters by position (core/parser)"
owner: grammar-engineer
priority: high (Japanese)
size: M
estimate_h: 3.0
actual_min: 19
progress: 100
state: merged
worktree: ../koopa-rs-t0275-literal-bytes-reader
branch: t0275-literal-bytes-reader
depends: [batch 212]
claims: [cobaltite-core util.rs decode, parser ParseResults]
evidence: [tasks/T0273-source-literals-keep-bytes.md Result (design, step table)]
started: 2026-12-23 06:14
updated: 2026-12-23 06:33
finished: 2026-12-23 06:33
commits: [7ce780923, e9f121254]
---

## Brief

Step of T0273; the design and this step's scope, claims and tests are in tasks/T0273-source-literals-keep-bytes.md, Result, step S1. Keep scratch files in your own scratchpad subfolder.

## Time
- 2026-12-23 06:14 → 06:33 grammar-engineer (19 min)

## Log

- 2026-12-23 pm: created from the T0273 design.
- 2026-12-23 06:14 grammar-engineer: started; read T0273 design S1, T0281 Result, core util.rs decode, parser bad_bytes/parse_file.
- 2026-12-23 06:16 grammar-engineer: merged t0260-project-encoding (09508da39) as told by PM: 7ce780923 (docs input.md en/zh/ja: both paragraphs kept).
- 2026-12-23 06:30 grammar-engineer: implemented core sources::{CharCodes,SourceBytes} (source_bytes.rs), util::ReadBytes + decode_kept/decode_codes_whatwg (byte-at-a-time decoder only when the text has a two-code char), read_source_file_checked -> (String, ReadBytes); parser ParseResults::source_bytes (main + MemberBytes per member, in its own T0260 encoding); backend ParseOptions.read: Option<ReadBytes>, ParseOutcome::source_bytes; cli reading.rs, lsp encoding.rs adapted. EC2: check 0 warnings; core+parser+backend tests all pass except new source_bytes test (tree keeps continued-literal pieces as separate leaves; fixed the test, codes were right) -> 2/2. progress 70% (code + unit tests done; golden/semantics/interp running, commit left).
- 2026-12-23 06:33 grammar-engineer: EC2 semantics+interp 1130/1130, golden full 3/3, check 0 warnings; committed e9f121254; state review. progress 100% (all S1 items of the T0273 step table done).

## Result

Done. Commits on branch t0275-literal-bytes-reader: 7ce780923 (merge of t0260-project-encoding 09508da39, PM's request; docs/input.md en/zh/ja conflict: both paragraphs kept), e9f121254 (this step).

What S2/S7 get:
- core `cobaltite_core::sources::{CharCodes, SourceBytes}` (crates/cobaltite-core/src/sources/source_bytes.rs). CharCodes: per file, encoding read in + sorted (position_in_file, bytes) of every char of `ambiguous(e)` (canonical code too; "not recorded" = not known; empty bytes = decoder gave it together with another char, e.g. Big5 pairs). `bytes_at`, `is_recorded`, `within(from,to)`. SourceBytes: per resource name (Position::resource_name), `bytes_at(&Position)`, `codes_in(&Token)` -> [(Position, bytes)] in range order, `files()`, `of()`.
- core `util::ReadBytes { bad, codes }`; `read_source_file_checked` -> (String, ReadBytes). `decode_kept`: normal decode, then only if the text has a two-code char, a byte-at-a-time decode (`decode_codes_whatwg`) giving the same text/bad (property test over 6 encodings).
- parser `ParseResults::source_bytes`: main file (key canonical_name, as the splitter) + every member read by MemberBytes (COPY, -INC, ++INCLUDE, EXEC SQL INCLUDE), each in its own encoding (T0260 InOwnEncoding). `parse_read`/`parse_again_read` take `&ReadBytes`; parse_text/parse_again record nothing.
- backend: `ParseOptions.read: Option<ReadBytes>` (was bad_bytes), `ParseOutcome::source_bytes` (GrammarParser keys by `path` as its splitter does); `Checking.read`; `read_source_checked` -> (String, ReadBytes). cli reading.rs and lsp encoding.rs adapted (one line each).
- Note for S2: continued literals are separate leaves in the tree (one token per line piece); collect over node.tokens() or join them; REPLACING replacement tokens carry the place in the REPLACING text of the copying file.

Tests (EC2): cargo check --workspace --tests 0 warnings; -p cobaltite-core -p cobaltite-parser -p cobaltite-backend all pass (new: util two_codes_of_shift_jis_are_recorded (≒ 8790/81E0, 纊 ED40/FA5C, ￢ 81CA/EEF9/FA54), two_codes_after_bad_bytes, two_codes_of_euc_jp_are_recorded, no_codes_without_two_codes, codes_read_a_byte_at_a_time; parser tests/source_bytes.rs 2/2: continuation + COPY + REPLACING, text not read); -p cobaltite-semantics -p cobaltite-interp 49 binaries 1130 passed 0 failed; COBALTITE_GOLDEN=full release golden 3/3. NIST not run (batch). Docs: none (no behaviour change). compatibility.md unchanged.

## Notes for others
- 2026-12-23 06:13 pm: dispatched from main 626fdc19d (box up).
- 2026-12-23 06:34 pm: verified; ready-to-merge (contains T0260). T0276, T0278, T0281 (code) branched from its tip.
- 2026-12-23 06:55 pm: merged in batch 213 (main 4bef3684a), pushed.
