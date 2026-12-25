---
id: T0278
title: "T0273 S4: formatter puts the recorded codes back"
owner: grammar-engineer
priority: high (Japanese)
size: S
estimate_h: 2.0
actual_min: 6
progress: 100
state: merged
worktree: ../koopa-rs-t0278-literal-bytes-format
branch: t0278-literal-bytes-format
depends: [T0275]
claims: [cobaltite format]
evidence: [tasks/T0273-source-literals-keep-bytes.md Result (design, step table)]
updated: 2026-12-23
---

## Brief

Step of T0273; the design and this step's scope, claims and tests are in tasks/T0273-source-literals-keep-bytes.md, Result, step S4. Keep scratch files in your own scratchpad subfolder.

## Time

- 2026-12-23 06:34 → 06:40 grammar-engineer (6 min)

## Log

- 2026-12-23 pm: created from the T0273 design.
- 2026-12-23 06:36 core: added pub decode_checked_kept (util.rs, additive wrapper of decode_kept giving CharCodes); format.rs: kept_codes + pub encode_keeping replace encode_with at the input check and the write-back.
- 2026-12-23 06:38 EC2: cli --test format 37/37 (2 new), format_encoding 1/1, format_corpus 1/1 (1 ignored), rules manual_pages 2/2; cargo check --workspace --tests 0 warnings.
- 2026-12-23 06:40 commit d45314bd4; docs/formatter.md en/zh/ja. progress 100 (all S4 done items).

## Result

Done (commit d45314bd4 on t0278-literal-bytes-format, from t0275 e9f121254). `cobaltite format` no longer refuses Shift_JIS files with two-code characters: it decodes with the reader's codes (new core `util::decode_checked_kept`, additive), writes them back in order (`format::encode_keeping`, pub), and refuses as Refusal::Changed when the count or order of such characters differs in the result; a char with unknown bytes (Big5 pairs) is refused NotEncoded. Tests (apps/cobaltite-cli/tests/format.rs): `two_code_characters_of_shift_jis_keep_their_codes` (X'8790' alone, X'81E0' alone, both, ED40/FA5C in a comment, layout moved, idempotent), `two_code_characters_changed_by_the_result_are_refused`. Docs: formatter.md en/zh/ja (Encodings and widths). compatibility.md: formatter not in its tables, unchanged. Golden/NIST not run (no grammar/core-parsing change; core change is an additive pub fn).

## Notes for others
- 2026-12-23 06:34 pm: dispatched from t0275-literal-bytes-reader e9f121254.
- 2026-12-23 06:40 T0278: touched crates/cobaltite-core/src/util.rs (one additive pub fn `decode_checked_kept` after `decode_checked_with`) outside the format claim; T0276/S5 may reuse it.
- 2026-12-23 06:40 pm: verified d45314bd4; core decode_checked_kept accepted; ready-to-merge.
- 2026-12-23 06:55 pm: merged in batch 213 (main 4bef3684a), pushed.
