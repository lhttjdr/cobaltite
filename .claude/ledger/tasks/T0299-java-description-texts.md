---
id: T0299
title: "Java: parm and parameters of the description in the source encoding"
owner: java-engineer
priority: high
size: S
estimate_h: 1.0
actual_min: 23
progress: 80
state: running
worktree: ../koopa-rs-t0299-java-description-texts
branch: t0299-java-description-texts
depends: T0311, T0313 (merge t0313 tip 053d252ab)
claims: crates/cobaltite-java/src/procedures.rs, crates/cobaltite-java/src/CobolSql.java (parm/parameters), java tests
evidence: see T0295 Result
commits: c5d03dbce
updated: 2026-12-23
---

## Brief

From T0295 Open: Java still puts parm and parameters of the description in UTF-8, while the interpreter and native write them in the source encoding (T0295). Make Java equal: source encoding, refuse characters with no code or two codes, same messages byte for byte, and add a cross-check test. The code is in CobolSql.java, so wait for the T0271 chain (T0291 S4a) to finish with that file.

## Time

- 2026-12-23 10:16 → 10:39 java-engineer (23 min)
- 2026-12-23 10:41 → 10:49 java-engineer (8 min, review fixes; then waiting for the box)
- 2026-12-23 11:08 → (open) java-engineer (T0313 changes, tests)

## Log

- 2026-12-23 pm: created from T0295 Open.
- 2026-12-23 10:16 java-engineer: started in worktree koopa-rs-t0299-java-description-texts (88fa4f5cd).
- 2026-12-23 10:26 java-engineer: code and docs done (uncommitted): procedures.rs passes {decoder, label} to CobolSql.parameters; CobolSql.textBytes = given::text_bytes (codes of Shift_JIS/EUC-JP built from Cobol.nameOf, ambiguous first then none, ¥→5C, ‾→7E, −→FF0D as encoding_rs), give uses it (too-long message with bytes in the encoding), national items (new kind 3) get UTF-16 BE as give_in; M2: CobolDescription parse counts code points. 3 cross-check tests appended to tests/sql.rs (description_texts_*). Docs java/input/compatibility en/zh/ja. Progress 70% (code+docs, tests not yet run). EC2 run started.
- 2026-12-23 10:31 java-engineer: EC2 -p cobaltite-java --test sql description_texts → 3/3 passed; check -p cobaltite-java --tests 0 warnings.
- 2026-12-23 10:33 java-engineer: EC2 cargo test --locked -p cobaltite-java --no-fail-fast → 456 passed, 0 failed (20 test binaries, incl. sql 142); -p cobaltite-rules --test manual_pages 2/2.
- 2026-12-23 10:37 java-engineer: EC2 cargo check --locked --workspace --tests → 0 warnings. Committed c5d03dbce. Progress 100% (all done-criteria met).
- 2026-12-23 10:39 java-engineer: note: M2 needed a 3-line edit in CobolDescription.java (parm parse, outside the literal claims; no running task claims it). Cobol.java untouched (codes built through its package-private nameOf).
- 2026-12-23 10:44 java-engineer: review fixes 2-3 (uncommitted): give names the item as the description writes it (v.first.text, given.name; Rust reads parameter names in capitals, so `value` of q is named Q); in_java split out of ran in tests/sql.rs; tests description_texts_refusals_name_the_item_as_written_*, description_texts_in_iso_8859_1_*, description_texts_in_other_encodings_are_refused_in_java (windows-1252, Java-only). First EC2 run: 3 failed on test expectations (interp parm area is 2+len bytes, so T beyond it is an error; Q capitals), fixed; rerun cut off: box went down 10:45. Waiting for the new box (~11:15). Item 1 (gaiji) waits for T0311.
- 2026-12-23 10:48 java-engineer: merged T0311 tip 4fc12a453 (merge f8a6e46cd, no conflicts); added description_texts_user_defined_characters_of_shift_jis_* (F040/F9FC in parm and parameters, EUC-JP refusal). Found: Rust {:?} escapes PUA, U+3000 and other non-printables, Java debug() did not; added CobolSql.printable (Cc Cf Cs Co Cn Zl Zp Zs-but-space Mn Me), tested with U+E000 and U+3000. Docs java.md en/zh/ja updated. Box shutting down again at 10:47; waiting for the new one (time stopped).

## Result

Done (commit c5d03dbce, branch t0299-java-description-texts):
- procedures.rs passes `new String[] {decoder, label}` (decoder of Cobol.nameOf or "", label = source_encoding or UTF-8) to `CobolSql.parameters`.
- CobolSql.textBytes = `given::text_bytes`: ASCII or UTF-8 as is; ISO-8859-1/US-ASCII; Shift_JIS/EUC-JP from a table of codes built by decoding every 1/2(/3 for EUC) byte sequence with Cobol.nameOf (same as cobaltite-core ambiguous), first a char of more than one code or U+FFFD, then one of none; U+00A5→5C, U+203E→7E, U+2212→code of U+FF0D as encoding_rs; other encodings refuse non-ASCII (note). Messages byte for byte as Rust (checked by `ran`).
- parm: bytes of the encoding, "parm is too long: it has N bytes in X ..." at start; CobolDescription parse counts code points (M2).
- parameters: `give` uses textBytes, too-long message with ", and it has N in X" as give_in; national items (new Item kind 3 from procedures.rs) get UTF-16 BE padded with X'0020' and the Text(..) too-long message.
- Tests (tests/sql.rs, cross-checked with the interpreter): description_texts_parm_and_parameters_in_shift_jis_guid_12d27cd2 (ソ表 5C trail bytes, ¥−, national, 11000/16384 kanji), ..._in_euc_jp_..., description_texts_without_one_code_are_refused_in_java_guid_12d27cd2 (한, ∪, a한∪ order, too long, national too long).
- Docs en/zh/ja: java.md (parameters bullet), input.md (Java line), compatibility.md (names row: Java UTF-8 clauses removed).

Open (pre-existing, not in this task): Java `give` ignores JUSTIFIED RIGHT (Rust Kind::RightText right-justifies); Java Item kind 2 (pointer, float) takes a text where Rust refuses; INITIALIZED fills only kind-1 numbers with zeros, Rust also numeric-edited items.

## Notes for others
- 2026-12-23 09:03 pm: from the T0295 review M2: Java CobolDescription.java:917 counts the parm in UTF-8 bytes at parse time; Rust now counts characters at parse time and bytes of the source encoding at start. Make Java equal.
- 2026-12-23 10:15 pm: dispatched from t0301-sql-text 88fa4f5cd (contains T0291). CobolSql.java is shared with T0292 (binds/fetch/log) and T0301 (textInNlsLang): edit only your own region.
- 2026-12-23 10:38 pm: c5d03dbce verified; CobolDescription.java 3-line edit accepted (no running claim). Review dispatched. Give differences split into T0317.
- 2026-12-23 10:41 pm: review not passed (~15 min): gaiji Rust/Java split (resolved by T0311 core fix; add test after merging T0311 tip), names in messages use declared name not description spelling, untested Java-only encoding refusal. Sent back.
- 2026-12-23 11:09 pm: from T0313: merge 053d252ab; textBytes must refuse U+00A5/U+203E/U+2212 in Shift_JIS/EUC-JP; update the "¥−" test.
