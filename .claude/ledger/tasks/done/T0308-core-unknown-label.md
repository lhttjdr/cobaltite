---
id: T0308
title: "core: encode_with, encoder_bytes, decode_bytes_with refuse an unknown encoding label instead of UTF-8"
owner: runtime-engineer
priority: high
size: S
estimate_h: 1.0
actual_min: 19
progress: 100
state: merged
worktree: ../koopa-rs-t0308-core-unknown-label
branch: t0308-core-unknown-label
depends: T0305
claims: crates/cobaltite-core/src/util.rs (encode_with, encoder_bytes, decode_bytes_with) and their callers' error paths; core tests; COBALTITE_ENCODING handling (core util.rs source_encoding, cli reading.rs, run.rs)
evidence: T0305 Result/Open (tasks/T0305-encoding-explicit-everywhere.md)
commits: [d4ca113ce, 9e3cc474a]
updated: 2026-12-23
---

## Brief

Same as T0305 item 3, for the other core helpers: an unknown label must be refused (or made impossible by type), never treated as UTF-8. Labels are checked before reaching them today, so this removes a latent fallback. Tests; 0 warnings; golden full runs in the batch (core change). Branch from T0305's tip after its review.

## Time

- 2026-12-23 09:56 → 10:08 runtime-engineer (12 min)
- 2026-12-23 10:12 → 10:19 runtime-engineer (7 min, review fixes)

## Log

- 2026-12-23 pm: created from T0305 Open.
- 2026-12-23 10:00 runtime-engineer: core helpers know no character of an unknown label; environment_encoding/checked_source_encoding; reader, cli start(), project settings_with refuse an unknown COBALTITE_ENCODING; tests core 3, project environment_encoding, cli project_encoding; docs input.md en/zh/ja. To EC2. progress 60.
- 2026-12-23 10:08 runtime-engineer: EC2 check --workspace --tests 0 warnings; 41 binaries 486/0 (core project cobol rules description semantics); parser all + interp encoding tests 30 binaries 569/0; cli project_encoding format input format_encoding + lsp environment server 8 binaries 130/0. Committed d4ca113ce. progress 100.
- 2026-12-23 10:18 runtime-engineer: review fixes 9e3cc474a: parser encoding_read text true (no UTF-8 claim); lsp lone-file settings refuse unknown COBALTITE_ENCODING; project environment_disagrees None for detected project (refused carries it); lsp Analysis::new drops an encoding diagnostic equal to the parse failure (was 2 identical diagnostics for any refused setting). EC2: check 0 warnings; project+parser+backend+lsp 440 passed, lsp environment failed once (duplicate), after fix lsp 5 binaries green. Docs input.md en/zh/ja bullet updated.

## Result

Done (d4ca113ce + review fixes 9e3cc474a, branch t0308-core-unknown-label, on T0305 989b90190). Review fixes: lsp lone file refuses an unknown COBALTITE_ENCODING; told once everywhere (project environment_disagrees None when detected; LSP no longer doubles any refused-settings diagnostic); parser encoding_read text true. Decided: CLI refuses it even when --encoding or cobaltite.toml overrides. Core: decode_bytes_with, decode_placed (so decode_checked_with/kept, decode_strict_with, characters_with, the reader), encode_with and encoder_bytes know no character of a label check_encoding refuses: each byte one U+FFFD and a BadBytes (strict: "bytes X'41' at offset 0 are no character of bogus"); encode_with Err(first char), Ok(empty) for empty text; encoder_bytes None; is_utf8(unknown) now false (was true). Signatures kept (type approach would touch ~100 callers). COBALTITE_ENCODING: core environment_encoding() / checked_source_encoding() -> Err "Unknown encoding in COBALTITE_ENCODING: bogus"; the reader (marked) uses the checked one, so it refuses instead of reading UTF-8; cli start() refuses it before any command, exit 2 (as --encoding); project settings_with of a detected project pushes it to refused, environment_disagrees returns it as the message (LSP/CLI tell it); project's own environment_encoding removed. Tests: core encoding_with_an_unknown_label_is_refused_not_utf8, decoding_with_an_unknown_label_is_refused_not_utf8, an_unknown_encoding_of_the_environment_is_refused; project tests/environment_encoding.rs (own binary: sets the variable); cli project_encoding an_unknown_cobaltite_encoding_is_refused_not_utf8 (check, check --json, run, run/check --project; --encoding bogus; known and empty run). Docs: input.md "The encoding of the source" two bullets en/zh/ja. Golden: for known labels every helper takes the same path as before (is_known is true, is_utf8 unchanged for known labels), so parsing of known labels cannot change; golden full runs in the batch. Not tested: LSP with an unknown COBALTITE_ENCODING end to end (covered at project level). is_known allocates per call (normalized label); characters_with calls it per byte, names only.

## Notes for others
- 2026-12-23 09:51 pm: added from T0305 review: COBALTITE_ENCODING with an unknown label is not refused at its source (core util.rs:45-51 source_encoding returns it as is; reader falls back to UTF-8; reading.rs:142 bare "Unknown encoding", run.rs:155, program_area.rs:422/782, parser bad_bytes.rs:141-146). Refuse it like --encoding, naming the variable, with a test.
- 2026-12-23 09:54 pm: dispatched from t0305-encoding-explicit 989b90190.
- 2026-12-23 10:00 runtime-engineer: core helpers (decode_bytes_with, decode_placed, encode_with, encoder_bytes, is_utf8) know no character of an unknown label; environment_encoding/checked_source_encoding; reader refuses an unknown COBALTITE_ENCODING; cli start() refuses it (exit 2); project settings_with refuses / environment_disagrees tells it; tests core 3, project environment_encoding, cli project_encoding; docs input.md en/zh/ja. To EC2. progress 60 (code+docs, tests not run).
- 2026-12-23 10:08 runtime-engineer: EC2: check --workspace --tests 0 warnings; 41 binaries 486/0 (core project cobol rules description semantics); parser all + interp encoding tests 30 binaries 569/0; cli project_encoding format input format_encoding + lsp environment server 8 binaries 130/0. Committed d4ca113ce. progress 100.
- 2026-12-23 10:09 pm: d4ca113ce verified; sent to rules-reviewer.
- 2026-12-23 10:12 pm: review (12 min) passed with small fixes: bad_bytes.rs stale fallback text; LSP single-file None branch must refuse; duplicate warning. Decision: CLI refuses unknown COBALTITE_ENCODING even when overridden (broken setting). Sent back.
- 2026-12-23 10:19 pm: fixes 9e3cc474a verified (trailers, clean); accepted without re-review; batch 220.
- 2026-12-23 10:39 pm: merged in batch 220 (main 6026578b3, 2938/0).
