---
id: T0299
title: "Java: parm and parameters of the description in the source encoding"
owner: java-engineer
priority: high
size: S
estimate_h: 1.0
actual_min: 55
progress: 100
state: merged
worktree: ../koopa-rs-t0299-java-description-texts
branch: t0299-java-description-texts
depends: T0311, T0313 (merge t0313 tip 053d252ab)
claims: crates/cobaltite-java/src/procedures.rs, crates/cobaltite-java/src/CobolSql.java (parm/parameters), java tests
evidence: see T0295 Result
commits: c5d03dbce, 78c6918ec (merge T0311), f8b5cc666 (merge T0313 + review fixes), 4a2c1354e (re-review: Rust escape table)
updated: 2026-12-23
---

## Brief

From T0295 Open: Java still puts parm and parameters of the description in UTF-8, while the interpreter and native write them in the source encoding (T0295). Make Java equal: source encoding, refuse characters with no code or two codes, same messages byte for byte, and add a cross-check test. The code is in CobolSql.java, so wait for the T0271 chain (T0291 S4a) to finish with that file.

## Time

- 2026-12-23 10:16 → 10:39 java-engineer (23 min)
- 2026-12-23 10:41 → 10:49 java-engineer (8 min, review fixes; then waiting for the box)
- 2026-12-23 11:08 → 11:25 java-engineer (17 min, T0313 changes, tests, commit)
- 2026-12-23 11:30 → 11:37 java-engineer (re-review fixes)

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

- 2026-12-23 11:12 java-engineer: T0313 decision: merged t0313-yen-sign-encode 591a4ed0a (aborted the 053d252ab merge first; evidence.md en/zh/ja and SHA256SUMS conflicts resolved as union, both anchors kept); textBytes refuses ¥ ‾ − and names the character encode_with names (gaiji present: first without code; else first unmappable, then first written-as-another); test ¥/‾/− (SJIS, EUC), ¥한 → 한, \u{E000}¥한 → ¥; ¥− parameter case replaced by ｶﾅ X'B6C5'.
- 2026-12-23 11:23 java-engineer: EC2 (new box): check --workspace --tests 0 warnings; first java run: javac "illegal unicode escape" from a \u in a Java comment, fixed; cargo test -p cobaltite-java --no-fail-fast → 465 passed, 0 failed (sql 146). Committed ade4b3587 (merge commit including the fixes, so no red commit).

- 2026-12-23 11:27 java-engineer: PM rewrote messages (trailer): tip f8b5cc666 (was ade4b3587), T0311 merge 78c6918ec (was f8a6e46cd); worktree clean on f8b5cc666. Waiting for re-review.

- 2026-12-23 11:37 java-engineer: re-review (4): probed rustc 1.100.1 on the box (all code points, str and char Debug; position does not matter): 916 ranges, embedded as CobolSql.ESCAPED; printable reads it; test debug_escapes_what_rust_escapes compares with the building Rust. Finding: this Rust writes U+FF9E/U+FF9F as they are (not Grapheme_Extend any more), escapes U+09BE, U+302E; test description_texts_messages_escape_as_rust_does adjusted to that (cross-checked). zh/ja docs line 51 fixed. EC2: check --workspace --tests 0 warnings; java all green except one test expectation in first run (FF9E), fixed; sql 148/148; others unchanged from same run (total 467). Commit 4a2c1354e.

## Result

Done (commits c5d03dbce, f8a6e46cd, ade4b3587, branch t0299-java-description-texts; contains T0311 4fc12a453 and T0313 591a4ed0a):
- procedures.rs passes `new String[] {decoder, label}` (decoder of Cobol.nameOf or "", label = source_encoding or UTF-8) to `CobolSql.parameters`.
- CobolSql.textBytes = `given::text_bytes`: ASCII or UTF-8 as is; ISO-8859-1/US-ASCII; Shift_JIS/EUC-JP from a table of codes built by decoding every 1/2(/3 for EUC) byte sequence with Cobol.nameOf (same as cobaltite-core ambiguous), first a char of more than one code or U+FFFD, then one of none; U+00A5→5C, U+203E→7E, U+2212→code of U+FF0D as encoding_rs; other encodings refuse non-ASCII (note). Messages byte for byte as Rust (checked by `ran`).
- parm: bytes of the encoding, "parm is too long: it has N bytes in X ..." at start; CobolDescription parse counts code points (M2).
- parameters: `give` uses textBytes, too-long message with ", and it has N in X" as give_in; national items (new Item kind 3 from procedures.rs) get UTF-16 BE padded with X'0020' and the Text(..) too-long message.
- Tests (tests/sql.rs, cross-checked with the interpreter): description_texts_parm_and_parameters_in_shift_jis_guid_12d27cd2 (ソ表 5C trail bytes, ¥−, national, 11000/16384 kanji), ..._in_euc_jp_..., description_texts_without_one_code_are_refused_in_java_guid_12d27cd2 (한, ∪, a한∪ order, too long, national too long).
- Docs en/zh/ja: java.md (parameters bullet), input.md (Java line), compatibility.md (names row: Java UTF-8 clauses removed).

Review fixes (ade4b3587): messages name the item as the description writes it; ¥ ‾ − refused as core since T0313 with the same character named; Shift_JIS gaiji written back (T0311); CobolSql.printable makes debug() escape as Rust {:?} (U+3000, PUA); tests description_texts_refusals_name_the_item_as_written_*, _in_iso_8859_1_*, _in_other_encodings_are_refused_in_java (Java-only, windows-1252), _user_defined_characters_of_shift_jis_*.

Open (pre-existing, not in this task): Java parm area is the whole parameter while the interpreter gives 2+len bytes (reading beyond is an error there); Java `give` ignores JUSTIFIED RIGHT (Rust Kind::RightText right-justifies); Java Item kind 2 (pointer, float) takes a text where Rust refuses; INITIALIZED fills only kind-1 numbers with zeros, Rust also numeric-edited items.

## Notes for others
- 2026-12-23 09:03 pm: from the T0295 review M2: Java CobolDescription.java:917 counts the parm in UTF-8 bytes at parse time; Rust now counts characters at parse time and bytes of the source encoding at start. Make Java equal.
- 2026-12-23 10:15 pm: dispatched from t0301-sql-text 88fa4f5cd (contains T0291). CobolSql.java is shared with T0292 (binds/fetch/log) and T0301 (textInNlsLang): edit only your own region.
- 2026-12-23 10:38 pm: c5d03dbce verified; CobolDescription.java 3-line edit accepted (no running claim). Review dispatched. Give differences split into T0317.
- 2026-12-23 10:41 pm: review not passed (~15 min): gaiji Rust/Java split (resolved by T0311 core fix; add test after merging T0311 tip), names in messages use declared name not description spelling, untested Java-only encoding refusal. Sent back.
- 2026-12-23 11:09 pm: from T0313: merge 053d252ab; textBytes must refuse U+00A5/U+203E/U+2212 in Shift_JIS/EUC-JP; update the "¥−" test.
- 2026-12-23 11:26 pm: ade4b3587 verified; re-review of the delta dispatched. Parm area size difference relayed to T0317.
- 2026-12-23 11:27 pm: merge commit f8a6e46cd lacked the trailer: messages rewritten with filter-branch (trees identical), tip now f8b5cc666 (merge of T0311 now 78c6918ec). T0313 hashes unchanged.
- 2026-12-23 11:30 pm: re-review (~20 min): printable misses Other_Grapheme_Extend (U+FF9E/FF9F etc.) -> Rust/Java message split for half-width dakuten; zh/ja java.md:51 wording. Sent back; asked for a table tied to the Rust Unicode version.
- 2026-12-23 11:38 pm: 4a2c1354e verified; table generated from rustc 1.100.1 and guarded by debug_escapes_what_rust_escapes (measured: U+FF9E/FF9F not escaped in this Rust, reviewer expectation was wrong); accepted; ready-to-merge, batch 222 with T0312 T0313.
- 2026-12-23 11:48 pm: merged in batch 222 (main 17fa24f09, 2967/0).
