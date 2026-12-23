---
id: T0311
title: "className / description / display give the class file name in the source encoding (interp, native, then Java)"
owner: runtime-engineer
priority: high
size: S
estimate_h: 1.0
actual_min: 40
progress: 100
state: merged
worktree: ../koopa-rs-t0311-class-names-encoding
branch: t0311-class-names-encoding
depends: T0306
claims: crates/cobaltite-interp/src/objects.rs (name_for_people and class-name results), native equivalent, Java Cobol.java className/description/display after T0306, tests, docs; crates/cobaltite-core encode_with (CP932 EUDC write-back, PM 2026-12-23)
evidence: T0306 Result/Open (tasks/T0306-java-names-other-generators.md): in a Shift_JIS/EUC-JP program, className, description and display return the class file name as UTF-8 bytes (interp name_for_people -> new_characters(name.into_bytes())); Java mirrors it, so cross-check passes but both are wrong
commits: [8d9d0043d, 4fc12a453]
updated: 2026-12-23 10:46
---

## Brief

Class-library methods that return a class name to the program (className, description, display, and any other) must give it in the source encoding, as every other name since T0261. Fix interp and native first, then Java to match; Shift_JIS and EUC-JP tests compared across run/compile/java; cite the class-library pages (cl*.htm). Docs en/zh/ja.

## Time
- 2026-12-23 10:03 → 10:29 runtime-engineer (26 min)
- 2026-12-23 10:32 → 10:46 runtime-engineer (14 min)

## Log

- 2026-12-23 pm: created from T0306 Open.
- 2026-12-23 10:05 runtime-engineer: sites found: interp objects.rs Name/className/description/display(Recursion)/whatdidntIUnderstand/default handler; native objects.rs same + callbacks.rs default handler; Java Cobol.java same + handler (System.out.print of UTF-8-chars text). whatdidntIUnderstand (clbase25) is "any other": the message name came back as UTF-8 too.
- 2026-12-23 10:12 runtime-engineer: runtime text_in_encoding(method, encoded: Result<Vec<u8>,char>, encoding) builds the refusal (runtime has cobaltite-core only as dev-dependency, so callers pass encode_with's result; no Cargo.lock change). Interp in_source uses the current program's encoding (as name_in_source); native meta.source_encoding; Java Objects.encoding (the sender's) via bytesForPeople with codesOf; EUC-JP excludes 3-byte JIS X 0212 codes, which encoding_rs's encoder does not write (else Java would accept what Rust refuses). Java whatdidntIUnderstand upper-case check now on characters (was on UTF-8 bytes: CE of α counted as Î).
- 2026-12-23 10:15 runtime-engineer: refusal case: Ⅺ dropped (X'875E' is not in Shift_JIS); Å (U+212B, X'81F0' / X'A2F2') lowers to å, which Shift_JIS lacks and EUC-JP has only in JIS X 0212 -> refused in both.
- 2026-12-23 10:27 runtime-engineer: EC2: check --workspace --tests 0 warnings; interp run_time_names 12/12, objects 86/86, micro_focus 164 ok; java names_in_source_encoding 18/18, objects 76/76, micro_focus 59/59; cli compile compiled_programs_do_what_run_does 1/1 (all programs, not skipped); rules manual_pages 2/2. Progress 100% (all done-criteria met).

- 2026-12-23 10:33 runtime-engineer: review fixes (PM 1, 2): core encode_with/encoder_bytes/encoded_length write U+E000..U+E757 back to X'F040'..X'F9FC' for Shift_JIS (fn user_defined, CP932 EUDC; EUC-JP stays refused); core test user_defined_characters_of_shift_jis_go_back_to_their_code. Gaiji message 外+X'F040' in interp, Java (check) and class-names-shift-jis-mf (bytes); message 飛ぶα everywhere (clbase25 upper-case check on characters). "display" cited clbase0m, 17.4.1. encoded_length needed it too: fixed format refused the gaiji column (found by the compile case).
- 2026-12-23 10:45 runtime-engineer: EC2: check --workspace --tests 0 warnings; core all ok (incl. new test); ir, description, mcs, graph ok; interp+semantics+native all 54 binaries ok; interp run_time_names 12/12, objects 86/86; java names_in_source_encoding 18/18, two_code_literals ok; cli compile 1/1 (all programs), format 38/38, format_encoding, bad_bytes ok. Not run: COBALTITE_GOLDEN=full (core change touches only Shift_JIS private-use characters; box ended 10:51). Commit 4fc12a453.

## Result

Commit 8d9d0043d on t0311-class-names-encoding (on T0306 tip 8ff1a554f). Review fixes 4fc12a453: Shift_JIS gaiji round trip in core (encode_with, encoder_bytes, encoded_length), gaiji and α cases in run/compile/java, docs compatibility.md en/zh/ja two bullets. Golden full not run (core change; only U+E000..U+E757 in Shift_JIS).

- "Name" (clbeha0i), "className" (clbase06), "description" (clbase0j), "display"/"displayRecursion" (17.4.1), the system exception handler text and "whatdidntIUnderstand" (clbase25) now give their text in the source encoding in interp, native and Java; a character with no single code is refused with one message in all three: `not supported: "className" of the class library gives a name with the character å (U+00E5), for which Shift_JIS, the encoding in which the source is read, has no single sequence of bytes`.
- Files: cobaltite-runtime/src/objects.rs (text_in_encoding), cobaltite-interp/src/objects.rs (in_source), cobaltite-native/src/objects.rs (in_source, give_characters takes bytes), native/objects/callbacks.rs, cobaltite-java/src/Cobol.java (bytesForPeople).
- Tests: interp run_time_names_class_names_in_the_encoding_of_the_source_clbase06 (exact bytes, Shift_JIS + EUC-JP, refusal); java class_names_in_the_encoding_of_the_source_clbase06 (exact bytes + check() vs interpreter, refusal); compile cases class-names-shift-jis-mf and class-names-euc-jp-mf (.bytes pins run's stdout, .shows the refusal, compiled = run).
- Docs: compatibility.md en/zh/ja (paragraph after the Base list), java.md en/zh/ja (bullet). Version tables unchanged (correctness of existing support, no new support).
- Not covered by a program: the system exception handler with a Japanese class name (same in_source path), and encodings other than UTF-8/Shift_JIS/EUC-JP in Java (refused there as elsewhere in Cobol.nameOf).
- Noted, not changed (core, not claimed): encode_with maps U+00A5 to X'5C' in Shift_JIS (encoder quirk of WHATWG) where Java refuses; unreachable here, as no decoded name has U+00A5.

## Notes for others
- 2026-12-23 10:02 pm: dispatched from t0306-java-names-rest 8ff1a554f (in review).
- 2026-12-23 10:29 pm: 8d9d0043d verified (trailer, clean, 21 files); review dispatched.
- 2026-12-23 10:32 pm: review not passed: (1) gaiji X'F040'..X'F9FC': decoders read U+E000..U+E757, core encode_with does not write them -> Rust refuses, Java outputs bytes; PM: fix in core encode_with (write EUDC back), claims extended, test run/compile/java. (2) uppercase-on-characters change of whatdidntIUnderstand untested: add alpha case (clbase25). Sent back to author.
- 2026-12-23 10:41 pm: note: T0299 waits for your core EUDC fix to add a gaiji test; report the commit as soon as it is in.
- 2026-12-23 10:46 pm: 4fc12a453 verified; core change -> re-review of the delta dispatched; T0299 told to merge this tip.
- 2026-12-23 10:48 pm: re-review passed (~10 min, delta 8d9d0043d..4fc12a453); ready-to-merge, batch 221 (golden full in batch).
- 2026-12-23 11:21 pm: merged in batch 221 (main 281986121, 2947/0).
