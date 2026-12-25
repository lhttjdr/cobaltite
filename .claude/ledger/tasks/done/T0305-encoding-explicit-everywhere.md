---
id: T0305
title: "Encoding passed explicitly: no thread-based Options default, editor text honours [[override]], encoded_length refuses unknown labels"
owner: runtime-engineer
priority: high
size: S
estimate_h: 1.0
actual_min: 16
progress: 100
state: merged
worktree: ../koopa-rs-t0305-encoding-explicit
branch: t0305-encoding-explicit
depends: T0298
claims: crates/cobaltite-semantics/src/lib.rs (Options::of, Default, encoding doc), crates/cobaltite-backend/src/convert.rs (~538), apps/cobaltite-cli/src/reading.rs (~258), crates/cobaltite-core/src/util.rs (encoded_length ~588) and their tests
evidence: T0298 review (tasks/T0298-bom-followups.md Log 09:30): doubts 1 and 3, plus encoded_length counting in UTF-8 for an unknown label
commits: [e56a66780, 989b90190]
updated: 2026-12-23 09:53
---

## Brief

From the T0298 review:
1. `Options::of`/`Default` (semantics lib.rs:418) still take `source_encoding()` of the current thread, and `None` means both "UTF-8" and "not given". Make the encoding explicit: no thread read; "not given" must be impossible or refused for real callers. Fix the doc comment at lib.rs:93-98.
2. Editor text (backend convert.rs:538): `Retained.encoding` takes the mark from the file on disk and `settings.encoding`. Check that a project `[[override]]` for the program file is honoured, as the old `file_encoding` did; fix it if not. Write the logic once and share it between convert.rs and cli reading.rs:258.
3. `cobaltite_core::util::encoded_length` (util.rs:588) counts in UTF-8 when the label is unknown. That is a hiding fallback: refuse instead (or make an unknown label impossible), and test it.
Done: tests for each item (an override with Shift_JIS for an unsaved editor buffer; unknown label refused); 0 warnings; related tests green on EC2; docs if behaviour visible to users changes (en/zh/ja); committed, never red.

## Time
- 2026-12-23 09:31 → 09:45 runtime-engineer (14 min)
- 2026-12-23 09:51 → 09:53 runtime-engineer (2 min)

## Log

- 2026-12-23 pm: created from the T0298 review; dispatched from t0298-bom-followups 4159d81f4 (review passed, not in main yet).
- 2026-12-23 09:40 runtime-engineer: code done for items 1-3 (semantics FileEncoding::NotGiven, Options::of no thread; backend convert::program_encoding shared with cli reading.rs; encoded_length None for unknown label); tests added; progress 60 (code+tests written, EC2 check/tests pending). Outside literal claims: semantics build.rs, backend session.rs/semantics.rs/examples/loop_phases.rs, cli run.rs/java.rs (one expression each), interp tests/currency_signs.rs, backend tests/project.rs; no running task claims them. core util.rs is under T0017's crates/cobaltite-core/** but the PM gave encoded_length to T0305.
- 2026-12-23 09:45 runtime-engineer: EC2 (t0305-encoding-explicit): check --workspace --tests 0 warnings/errors; core encoded_length 2/2; semantics all binaries ok (file_encodings 4/4); backend all ok (project editor_text 1/1); interp currency_signs 8/8, micro_focus_dbcs ok; cli project_encoding+format+input 95/95, bin reading 1/1. Committed e56a66780. progress 100 (3 items + tests + green).
- 2026-12-23 09:53 runtime-engineer: review fixes 989b90190: test hexadecimal_currency_sign_in_the_encoding_of_its_file_hrlhlhpdf205 (X"8160" in Shift_JIS file vs UTF-8 thread and Options); examples compare_cobc/missed_names (source_bytes + program_encoding as cli), compare_layouts/fuzz_cobc (UTF-8) give the encoding; unused Certainty import removed. EC2: check --workspace --tests 0 warnings; check --examples (semantics, interp, backend) 0 warnings; file_encodings 5/5. COBALTITE_ENCODING unknown label left to T0308.

## Result
Done (e56a66780 + review fixes 989b90190, branch t0305-encoding-explicit, on T0298 4159d81f4). 1) semantics Options::of/Default read no thread: encoding None = not given; build.rs FileEncoding::{Known, NotGiven}: with NotGiven a MF currency string with non-ASCII characters (HRLHLHPDF205) and a hexadecimal currency sign are refused ("the encoding of the text, which was not read from a file, is not given"); ASCII counts 1 byte (as encoded_length does for every encoding). The hexadecimal sign now decodes in its file's encoding (it used decode_bytes = thread). Doc of Options::encoding rewritten. Real callers always give it: cli reading (both paths), run.rs, java.rs (empty = UTF-8, no longer filtered to None), backend Retained.encoding is now String. 2) backend convert::program_encoding(path, settings): [[override]] for the path via cobaltite_project::file_encodings (as the parser has it), else settings.encoding, empty = "UTF-8", BOM -> UTF-8, unknown label refused; computed in session.parse and passed to convert; cli reading.rs uses it (old reading::program_encoding removed). Before, a project-level ParserSettings with the override only in file_encodings gave the editor buffer UTF-8; settings_for (LSP/GUI) already had it. 3) core encoded_length: None for a non-empty label check_encoding refuses; semantics message names the unknown encoding. Tests: core encoded_length_of_an_unknown_encoding_is_not_known; semantics tests/file_encodings.rs an_encoding_which_is_not_given_is_refused_not_utf8_hrlhlhpdf205, an_encoding_which_is_not_known_is_refused_hrlhlhpdf205, text_not_read_... updated; backend tests/project.rs editor_text_honours_an_override_of_the_project_hrlhlhpdf205; interp currency_signs.rs passes its encoding (lowered_in). Docs: none (no user-visible change: every real caller gives the encoding). Golden: core change is encoded_length only (used by parser program_area for non-ASCII column counts with validated labels), so parsing is unaffected unless a label is unknown, which check_encoding refuses earlier; golden full in the batch is enough. Open (not in brief): core encode_with/encoder_bytes/decode_bytes_with still treat an unknown label as UTF-8 (labels are validated upstream; candidate follow-up).

## Notes for others
- 2026-12-23 09:46 pm: e56a66780 verified; sent to rules-reviewer. core encode_with/encoder_bytes/decode_bytes_with unknown label -> T0308.
- 2026-12-23 09:51 pm: review handed back (reviewer 09:46-09:50): hex currency sign test with differing encodings; dev examples give encoding. COBALTITE_ENCODING unknown label -> T0308.
- 2026-12-23 09:54 pm: 989b90190 verified (test + examples as asked); ready-to-merge, batch 219.
- 2026-12-23 10:07 pm: merged in batch 218b (main 789470cce, 2927/0, NIST unchanged).
