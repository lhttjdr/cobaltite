---
id: T0285
title: "Names follow-up: component signal/socket/method names strict (interp components.rs); Callback getMessage returns the program's bytes; two-code env keys Java vs interp"
owner: runtime-engineer
priority: high (Japanese)
size: S
estimate_h: 1.2
actual_min: 26
progress: 100
state: merged
worktree: ../koopa-rs-t0285-component-names
branch: t0285-component-names
depends: [T0268]
claims: [crates/cobaltite-interp/src/components.rs, interp Callback getMessage, cobaltite-java Callback getMessage and env keys]
evidence: [tasks/T0268-java-names-followup.md Result (Open)]
started: 2026-12-23 06:38
updated: 2026-12-23 07:04
finished: 2026-12-23 07:04
commits: [2f88a7d01]
---

## Brief

From T0268 Open: (1) interp components.rs name_in reads component signal, socket and method names as lossy UTF-8: decode strictly in the source encoding, refuse invalid bytes. (2) Callback "getMessage" returns the UTF-8 bytes of the decoded name in interp and Java: return the program's own bytes. (3) Java keys program-set environment variables by decoded characters, the interpreter by bytes: they differ for two-code characters; make Java refuse such names (or key by bytes) so the two never disagree silently. (4) Java refuses a Shift_JIS ASSIGN with a Japanese dd_ element on a UTF-8 JVM even when it maps to an ASCII path: check the mapped path, not the assigned name. Tests in Shift_JIS, interp and Java cross-checked; docs en/zh/ja.

## Time
- 2026-12-23 06:38 → 07:04 runtime-engineer (26 min)

## Log

- 2026-12-23 pm: created from T0268 Open.
- 2026-12-23 06:54 runtime-engineer: code done for 1-4 (runtime components.rs Name{bytes,text} strict via Objects::name_in, two-code refusal; Library::Callback/EntryCallback carry bytes for getMessage in interp/native/Java; Java Environment refuses two-code names (Cobol.bytesIn), system env looked up by bytes; CobolFile checks parts after mapping (asGiven) instead of whole name in fileName). Tests in interp run_time_names_* and java names_in_source_encoding; docs en/zh/ja java.md, compatibility.md. progress 60 (code+tests+docs written, EC2 runs pending).
- 07:03 runtime-engineer: EC2 tests green (see Result); fixed Java two-code message (Named now holds Unicode text); commit 2f88a7d01; progress 100 (4/4 items, tests, docs).

## Result
Commit 2f88a7d01 on t0285-component-names (from t0268-java-names-followup 16d9f47e1).

- 1 runtime components.rs: Name{bytes,text}, text via Objects::name_in (strict, source encoding; refusal "the name of a signal for \"defineOutSignal\" in S3: bytes X'81FD' ..."); lookups by bytes, same characters in other bytes refused (position/same). Shared by interp and native. Java toComponent mirrors (Named record, find()). Native needed no change beyond the shared runtime.
- 2 Library::Callback/EntryCallback gain bytes; getMessage gives them (clentr06) in interp, native (callbacks.rs) and Java (CallbackOf.own). Native callbacks.rs edited though not in claims (unclaimed; keeps compile = run).
- 3 Java: Cobol.bytesIn (codes of each character from Cobol.nameOf's decoders; two codes refused); Environment.name/set take the encoding (statements.rs passes encoding_arguments) and refuse two-code names on UNIX; CobolFile.systemVariable looks a non-ASCII name up by JVM bytes of every variable (refuses if one has U+FFFD).
- 4 Java: Cobol.fileName only decodes; CobolFile.asGiven checks each part that reaches the file system after the mapping (mappedBy, objectCobolMapped, place). Shift_JIS/EUC-JP ASSIGN "フォルダ/a.txt" with dd_フォルダ=@ now writes, cross-checked.
- Tests: interp run_time_names_component_signals_in_japanese_clbase0a, run_time_names_get_message_gives_the_bytes_of_the_program_clentr06, run_time_names_variables_are_bytes_on_unix_hrlhlhpdf80d; java component_signals_in_japanese_clbase0a, get_message_gives_the_bytes_of_the_program_clentr06, variables_with_a_character_of_two_codes_are_refused_hrlhlhpdf80d, names-set-japanese-element in variables_which_the_program_sets_map_files_bkfhfhnameu002.
- EC2: check --workspace --tests 0 warnings; -p cobaltite-runtime -p cobaltite-interp 1057 passed 0 failed (39 binaries); -p cobaltite-java 438+1 then the failing one fixed (Java message mojibake), names_in_source_encoding 13/13 and objects 76/76 rerun; manual_pages 2/2; cli --test compile compiled_programs_do_what_run_does 1/1.
- Docs: java.md names section, compatibility.md (row 708, Java row, component framework, Callback) en/zh/ja.
- Open: pre-existing, not changed: other Java class-library messages print chars-of-UTF-8 method names (q(c.message)) as mojibake for non-ASCII names; Windows env keys stay by characters.

## Notes for others
- 2026-12-23 06:38 pm: dispatched from t0268-java-names-followup 16d9f47e1.
- 2026-12-23 07:05 pm: verified 2f88a7d01; out-of-claim native/runtime edits accepted; full java run left to the batch. Garbled Java messages -> T0294.
- 2026-12-23 07:28 pm: merged in batch 214 (main d8963a744, pushed).
