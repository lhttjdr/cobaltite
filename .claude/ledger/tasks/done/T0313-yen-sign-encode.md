---
id: T0313
title: "Shift_JIS/EUC-JP encode of U+00A5, U+203E, U+2212: Rust core and Java disagree; refusal label spelling"
owner: runtime-engineer
priority: high
size: S
estimate_h: 0.8
actual_min: 23
progress: 100
started: 2026-12-23 10:48
finished: 2026-12-23 11:08
state: merged
worktree: ../koopa-rs-t0313-yen-sign-encode
branch: t0313-yen-sign-encode
depends: T0311 (shares the bytesForPeople/text_in_encoding helpers)
claims: crates/cobaltite-core (encode_with), Java runtime encode helpers, tests
evidence: WHATWG Encoding Standard 2026-12-21 12.1.2, 12.2.2, 12.3.2; unicode.org MICSFT/WINDOWS/CP932.TXT 2.01
commits: [053d252ab, 591a4ed0a]
updated: 2026-12-23 11:14
---

## Brief

T0311 found that core `encode_with` in Shift_JIS encodes U+00A5 (¥) as X'5C' (WHATWG encoder behaviour), while the Java side refuses it. Rust and Java must give the same bytes or the same refusal. Decide from the manuals/encoding standards which is right for Cobaltite (a character whose decoding never yields it back must not be produced silently: X'5C' decodes to U+005C, so encoding ¥ to 5C does not round-trip), check U+203E→X'7E' too, fix the side that is wrong, and test both (interp + Java cross-check, plus a core unit test). Docs en/zh/ja if behaviour is documented.

## Time
- 2026-12-23 10:48 → 11:08 runtime-engineer (20 min)
- 2026-12-23 11:11 → 11:14 runtime-engineer (3 min)

## Log

- 2026-12-23 pm: created from T0311 Open.
- 2026-12-23 10:48 runtime-engineer: started; read core encode_with/encoder_bytes/encoded_length, Java Cobol.bytesIn/bytesForPeople/codesOf, runtime text_in_encoding, Java encoded.rs label.
- 2026-12-23 10:52 runtime-engineer: evidence: WHATWG Encoding Standard (2026-12-21) 12.1.2/12.3.2 encoders write U+00A5→5C, U+203E→7E, U+2212→code of U+FF0D; decoders give U+005C/U+007E/U+FF0D; CP932.TXT 2.01 has none of the three. Decision: no code is written (round trip). Java (codesOf = decoder inverse) was already right; core wrong. Downloaded reference/whatwg/encoding-standard.html and reference/unicode/vendors/CP932.TXT (README rows + SHA256SUMS).
- 2026-12-23 10:55 runtime-engineer: core: written_as_another() (generic: encoder output decodes to another char) used in encode_with, encoder_bytes, encoded_length. Label: Rust text_in_encoding now trims/empty→UTF-8 like Java `label` (sjis stays sjis in both). Tests: core characters_written_as_another_are_not_encoded_whatwg_12_3_2, interp cics_texts_with_characters_written_as_another_are_refused_whatwg_12_3_2 (Shift_JIS, sjis, EUC-JP), Java class_names_in_the_encoding_of_the_source_clbase06 loop + sjis. Docs input.md + evidence.md en/zh/ja. Progress 70% (code, tests, docs written; wide test run pending).
- 2026-12-23 11:02 runtime-engineer: EC2: core util 19/19, interp cics_names 16/16, java class_names 1/1 (with sjis). Observation: the Å refusal run alone in a fresh thread fails translation ("Å is not defined" + literal refusal) for every label; it passes only after the earlier runs of the same test thread — order dependence in the cobaltite-java test helpers (not chased; noted). Wide run started (check, 6 crates, java names, cli format/input, golden full, manual_pages).
- 2026-12-23 11:08 runtime-engineer: wide run green: check --workspace --tests 0 warnings; core/runtime/description/semantics/interp/graph 64 result lines 1403 passed 0 failed; java names_in_source_encoding 18/18; cli format 47 + input 38; golden full 3/3; manual_pages 2/2. Committed 053d252ab. Progress 100% (brief steps done; T0299 textBytes path left to T0299, claimed there).
- 2026-12-23 11:14 runtime-engineer: review fix: ISO-2022-JP half-width katakana U+FF61-FF9F (WHATWG 12.2.2) refused by written_as_another; core test (all 63 + encoder_bytes/encoded_length, ア and Shift_JIS ｱ still encoded), test renamed ..._whatwg_12_3_2_and_12_2_2; docs input/evidence en/zh/ja reworded to the general rule. EC2: core 4 binaries 53/0, check --workspace --tests 0 warnings. Commit 591a4ed0a.

## Result

- Commits 053d252ab, 591a4ed0a (review fix: ISO-2022-JP half-width katakana) on t0313-yen-sign-encode (base t0311 4fc12a453).
- Decision: no code is written for U+00A5, U+203E, U+2212 in Shift_JIS/EUC-JP (encoder output decodes to U+005C/U+007E/U+FF0D; WHATWG 12.1.2/12.3.2, CP932.TXT). Core fixed (generic written_as_another in encode_with/encoder_bytes/encoded_length); Java codesOf/bytesIn/bytesForPeople were already right. ISO-2022-JP keeps ¥/‾ (Roman, round-trips), refuses −.
- Label: Rust text_in_encoding trims / empty→UTF-8 as Java label; sjis is sjis in both (Java cross-check with sjis).
- Tests: core characters_written_as_another_are_not_encoded_whatwg_12_3_2; interp cics_texts_with_characters_written_as_another_are_refused_whatwg_12_3_2; java class_names_in_the_encoding_of_the_source_clbase06 (+sjis).
- Docs: input.md (#characters-written-as-another), evidence.md, en/zh/ja; reference README rows + SHA256SUMS for whatwg/encoding-standard.html and unicode/vendors/CP932.TXT (files in main checkout reference/). compatibility.md not changed: no dialect support cell changes.
- Open: T0299 CobolSql.textBytes (¥→5C etc.) and its test must follow (Notes for others). Java test helpers: the Å refusal run alone in a fresh thread fails translation; passes after earlier runs in the same thread (order dependence, not chased).

## Notes for others
- 2026-12-23 10:32 pm: from T0311 review: also U+2212 (-> X'817C', EUC-JP X'A1DD') and U+203E; check the encoding name in refusals when the label is not "Shift_JIS" (e.g. sjis): Rust uses the label as given, Java encoding[1].
- 2026-12-23 10:48 pm: dispatched from t0311-class-names-encoding 4fc12a453 (core EUDC write-back in).
- 2026-12-23 11:03 runtime-engineer → T0299 (via PM): core `encode_with` now refuses U+00A5, U+203E, U+2212 in Shift_JIS/EUC-JP (no code decodes back to them; WHATWG 12.1.2/12.3.2, CP932.TXT). So `given::give_in` refuses them, and CobolSql.textBytes must drop its ¥→5C, ‾→7E, −→FF0D mappings (refuse like a char of no code), and the test description_texts_parm_and_parameters_in_shift_jis_guid_12d27cd2 ("¥−") must expect the refusal. CobolSql.java is claimed by T0299, so not edited here; merging T0313 and T0299 together without that change is red.
- 2026-12-23 11:09 pm: 053d252ab verified (reference files gitignored, README+SHA256SUMS rows in the commit). Java textBytes change relayed to T0299 (merge 053d252ab there); T0299+T0313 same batch. Java test-helper order dependence (Å case) noted for T0317. Review dispatched.
- 2026-12-23 11:12 pm: review (~12 min): code correct, set complete for Shift_JIS/EUC-JP; ISO-2022-JP half-width katakana newly refused without docs/test; PM accepts the refusal, sent back for docs + core assert.
- 2026-12-23 11:14 pm: 591a4ed0a verified (docs + core asserts as asked); ready-to-merge, only together with T0299.
- 2026-12-23 11:48 pm: merged in batch 222 (main 17fa24f09, 2967/0).
