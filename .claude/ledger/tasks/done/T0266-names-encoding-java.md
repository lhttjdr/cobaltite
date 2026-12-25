---
id: T0266
title: "Names in the source encoding (J): Java translation and runtime"
owner: java-engineer
priority: high (user 2026-12-23: Japanese names)
size: S
estimate_h: 0.7
actual_min: 29
progress: 100
state: merged
worktree: ../koopa-rs-t0266-names-java
branch: t0266-names-java
depends: [T0261]
claims: [crates/cobaltite-java (calls.rs, objects.rs, sql.rs)]
evidence: [audit tasks/done/T0257-lossy-decoding-audit.md]
commits: [047558c25, e0211d8d8]
updated: 2026-12-23 05:32
finished: 2026-12-23 05:32
started: 2026-12-23 05:05
---

## Brief

Part J of the T0257 audit (tasks/done/T0257-lossy-decoding-audit.md, Result, "Site lists per fix", item J): decode names in the program's source (run-unit) encoding, strictly, using T0261's helper and the encoding recorded in ir::Program; invalid bytes → refusal naming the item and the hex bytes. Japanese (Shift_JIS, EUC-JP) names in CALL/CANCEL, ASSIGN, INVOKE, ENTRY, EXTERNAL must resolve exactly; tests with Shift_JIS program names and file names, cross-checked between interpreter, native and Java where the back end exists. Docs en/zh/ja.

## Time
- 2026-12-23 05:01 → 05:27 java-engineer (26 min)
- 2026-12-23 05:29 → 05:32 java-engineer (3 min)

## Log

- 2026-12-23 pm: created by splitting T0261 (user: Japanese names are high priority).
- 2026-12-23 05:01 java-engineer: started; read brief, T0257 item J, T0261 API, T0264 commit a3b35833f (interp messages).
- 2026-12-23 05:15 java-engineer: code written: src/encoded.rs (literal names decoded at translation with Program::name_of_bytes, refused with hex bytes; run-time names via Cobol.programName/fileName/methodName -> Cobol.nameOf, a pure-Java WHATWG Shift_JIS/EUC-JP/UTF-8 decoder, JDK windows-31j/EUC-JP used only as jis0208/jis0212 tables); messages as T0264 interp. Merged T0261 8f8f41ee6 (ff). Size S too low: ~2 h remaining. progress 55 (code + tests written, not yet built).
- 2026-12-23 05:23 java-engineer: user decision (unix file names as program bytes) applied: Cobol.fileName checks the JVM's sun.jnu.encoding bytes equal the program's, else refuses; literal non-ASCII names named at OPEN. Fixed pre-existing: CANCEL by item of a never-called program referenced a missing .program. names_in_source_encoding 5/5 and files_and_calls 19/19 green on EC2 (decoder exhaustive cross-check equal to encoding_rs). Docs: compatibility + java.md en/zh/ja. progress 80 (full cobaltite-java run pending).
- 2026-12-23 05:27 java-engineer: full -p cobaltite-java 429 passed / 0 failed (20 result lines), workspace check clean, manual_pages 2/2; committed 047558c25; state review. progress 100.
- 2026-12-23 05:29 java-engineer: PM decisions: (2) SORT USING/GIVING already open via to_open (same check as OPEN) - adding a test; (1) env values used as paths on unix: CobolFile.setVariable now refuses values with U+FFFD (bytes the JVM could not read), place() uses it too; env names come from already-checked file names. Tests added.
- 2026-12-23 05:32 java-engineer: EC2: -p cobaltite-java 431 passed / 0 failed (20 result lines), names_in_source_encoding 7/7, workspace check clean, manual_pages 2/2; committed e0211d8d8; state review.

## Result

Commit 047558c25 on t0266-names-java (based on t0261 8f8f41ee6; T0264 a3b35833f not merged here: doc conflicts in compatibility.md, left to the batch).

- Literal names (CALL, CANCEL, SET TO ENTRY, INVOKE, ASSIGN) decoded at translation with Program::name_of_bytes; invalid bytes refused with hex (src/encoded.rs).
- Item names decoded at run time: Cobol.programName/fileName/methodName -> Cobol.nameOf (pure Java WHATWG decoder UTF-8/Shift_JIS/EUC-JP + ISO-8859-1/US-ASCII; JDK windows-31j/EUC-JP used only as jis0208/jis0212 tables). Error texts equal T0264's interp ("not supported: the name of the program in N: bytes X'..' at offset 0 are no character of EUC-JP, the encoding in which the source is read"). Other encodings: refused in Java where a name is read at run time.
- Objects: method names compared in ASCII case only (was Locale.ROOT toLowerCase of UTF-8 byte chars).
- User decision (unix file names = program bytes): Java can give paths only as characters (JVM sun.jnu.encoding); Cobol.fileName refuses a non-ASCII name on UNIX where those bytes differ from the program's (e.g. Shift_JIS program on a UTF-8 JVM; works with a locale of that encoding). Windows: characters.
- Pre-existing bug fixed: CANCEL by item of a program no CALL reaches generated a missing `.program`.

Tests (EC2): cargo test --locked --no-fail-fast -p cobaltite-java -> 20 result lines, 429 passed, 0 failed; cargo check --locked --workspace --tests: no warnings; cobaltite-rules manual_pages 2/2. New tests/names_in_source_encoding.rs (5): call_and_cancel_japanese_programs_hrlhlhpdf902, names_with_bytes_of_no_character_are_refused, invoke_japanese_method_hrlhlhooxt07, assign_japanese_file_names_bkfhfhnameu002, decoders_are_those_of_cobaltite_core (~120k sequences, equal to encoding_rs).
Cross-check with T0264 run_time_names_*: same programs and expected outputs pinned in Java (not via check_groups, as the interpreter fix is on another branch). After the batch merge, they can become check_groups cross-checks. Java differs/not yet: DBCS literal CALL variant not mirrored; dd_ env variable set by the program (Java's file mapping reads only the real environment); ASSIGN Shift_JIS names on UNIX refused on a UTF-8 JVM (interp writes the bytes).
Docs: compatibility.md (Java section row) and java.md ("Names in the encoding of the source"), en/zh/ja.
Open (to T0268 per PM): class-library names from data; dd_ variable set by the program; interpreter cross-checks. Follow-up e0211d8d8: SORT USING/GIVING go through to_open (same check as OPEN), test sort_files_with_japanese_names_bkfhfhnameu002; env values used as paths on UNIX refused when they hold bytes the JVM cannot read (U+FFFD), test environment_values_with_bytes_of_no_character_are_refused_bkfhfhnameu002.

## Notes for others
- 2026-12-23 05:17 pm note (user decision via T0264): on unix, file names go to the OS as the program bytes unchanged; windows as characters. Do the same.
- 2026-12-23 05:27 pm: verified 047558c25. Decisions: unix refusal when JVM bytes differ stays (env as paths too); SORT/MERGE USING/GIVING check added in this task. Rest to T0268.
- 2026-12-23 05:32 pm: verified e0211d8d8; merges with the names batch (212).
- 2026-12-23 06:12 pm: merged in batch 212 (main 626fdc19d), pushed.
