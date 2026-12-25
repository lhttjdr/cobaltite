---
id: T0265
title: "Names in the source encoding (H+I): LLVM emit and native runtime"
owner: runtime-engineer
priority: high (user 2026-12-23: Japanese names)
size: S
estimate_h: 1.2
actual_min: 29
progress: 100
state: merged
worktree: ../koopa-rs-t0265-names-native
branch: t0265-names-native
depends: [T0261]
claims: [crates/cobaltite-llvm/src/emit.rs, crates/cobaltite-native]
evidence: [audit tasks/done/T0257-lossy-decoding-audit.md]
commits: [43dbbbbe8, 323d87936]
updated: 2026-12-23 05:30
started: 2026-12-23 05:05
finished: 2026-12-23 05:30
---

## Brief

Part H-I of the T0257 audit (tasks/done/T0257-lossy-decoding-audit.md, Result, "Site lists per fix", item H-I): decode names in the program's source (run-unit) encoding, strictly, using T0261's helper and the encoding recorded in ir::Program; invalid bytes → refusal naming the item and the hex bytes. Japanese (Shift_JIS, EUC-JP) names in CALL/CANCEL, ASSIGN, INVOKE, ENTRY, EXTERNAL must resolve exactly; tests with Shift_JIS program names and file names, cross-checked between interpreter, native and Java where the back end exists. Docs en/zh/ja.

## Time
- 2026-12-23 05:01 → 05:30 runtime-engineer (29 min)

## Log

- 2026-12-23 pm: created by splitting T0261 (user: Japanese names are high priority).
- 2026-12-23 05:01 runtime-engineer: started; read brief, T0257 H/I, T0261 Result.
- 2026-12-23 05:10 runtime-engineer: native Meta.source_encoding (VERSION 30), Ctx::name_of strict decode; emit CALL/CANCEL/INVOKE/SET ENTRY literals decoded via name_of_bytes, items pass a 'what' text (cbl_find_program, cbl_program_address, cbl_invoke get i32); ASSIGN, respondsTo/implements, callbacks, ENABLE KEY strict; messages aligned with T0264 working copy ('not supported: the name of the program in X: bytes ..., the encoding in which the source is read'). Claims widened to crates/cobaltite-llvm/src/emit/unit.rs and compile test cases (no other task claims llvm). Merged t0261 8f8f41ee6. progress 45 (code done, tests/docs not).

- 2026-12-23 05:23 runtime-engineer: merged t0264 c6346abbf; native Objects::name_in, Changed::variable_with; removed lossy runtime name_of_variable/Changed::variable. EC2: check --workspace --tests clean; llvm+native+runtime all ok (120+7+2); manual_pages 2/2; interp names tests 11+5; cli --test compile 12/12 (262 programs incl. names-shift-jis-mf, names-shift-jis-oo-mf, no Skipped). Commit 43dbbbbe8. progress 80. Left: unix raw-byte file names (user decision), mirror T0264 once committed.

- 2026-12-23 05:28 runtime-engineer: began mirroring T0264's unix byte file names (51999fff6) via a runtime os_names module; dropped it and aborted that merge after the PM narrowed claims (mapping and native's caller belong to T0264). Added a dd_ mapped Japanese file to names-shift-jis-mf; compile 12/12 green, check clean. Commit 323d87936. target/tmp removed.

## Result

Commits 43dbbbbe8, 323d87936 on t0265-names-native (on T0264 c6346abbf, which contains T0261 8f8f41ee6).

- Native carries the source encoding (Meta.source_encoding, runtime VERSION 29→30; emit refuses programs read in different encodings). Ctx::decoded_name / name_in_source decode strictly; refusal texts equal the interpreter's ("not supported: the name of the program in NAMED: bytes X'81FD' at offset 0 are no character of Shift_JIS, the encoding in which the source is read").
- Emit: CALL/CANCEL literals decoded at compile time with Program::name_of_bytes (invalid → cbl_fail at the statement); items pass a text naming the item to cbl_find_program / cbl_program_address / cbl_invoke (new i32 argument); cbl_unit_is takes ctx; runtime helpers after the lookup get source-encoding bytes (literal path and cbl_called re-encode). INVOKE N"…" passes national bytes.
- Native sites: ASSIGN name and program-set env values (variable_with), env variable names (trimmed_name), respondsTo/implements, Callback names, Objects::name_in, ENABLE/DISABLE KEY, CICS EIB check, DL/I, SQLLIB, unit routines. Removed lossy runtime outside::name_of_variable and Changed::variable.
- Tests (EC2): check --workspace --tests clean; -p cobaltite-llvm -p cobaltite-native -p cobaltite-runtime green; manual_pages 2/2; interp names tests 11+5; cli --test compile 12/12 (262 programs, no Skipped) incl. new names-shift-jis-mf (Japanese PROGRAM-ID, ENTRY, CALL/CANCEL by literal and item, ON EXCEPTION, ASSIGN file, dd_ mapped file, invalid bytes) and names-shift-jis-oo-mf (Japanese METHOD-ID by literal and item, class file 口座, invalid bytes).
- Docs: input.md and compatibility.md row (en/zh/ja): compiled programs do the same; ◐ remains for Java and CD names.
- Not done here (by claim change): unix byte file names in native (located/path in native lib.rs call files::assigned_path with the current signature; T0264 adapts it). When it lands, names-shift-jis-mf checks native against run on disk names. Env names/values on unix as bytes: also T0264's.
- Open: respondsTo with a Japanese CharacterArray not covered by a compile case ("withLengthValue" with bytes ≥ x"80" is refused in both back ends). Env-variable names in an item are reported as "the name of the environment variable" in native (interp names the item).
## Notes for others
- 2026-12-23 05:17 pm note (from T0264-names-encoding-interp.md): runtime now has Objects::name_in, Changed::variable_with, trimmed_name; name_of_variable and Changed::variable are lossy and used only by native: switch native to the new ones and delete the old.
- 2026-12-23 05:17 pm note (user decision via T0264): on unix, file names go to the OS as the program bytes unchanged; windows as characters. Do the same.
- 2026-12-23 05:23 T0265 → T0264/PM: for the unix raw-byte file names, native needs the same helpers as interp files.rs (os_name_of, os_value, os_path, carried_byte, shown_path/shown_names). Please put them in cobaltite-runtime (e.g. runtime files.rs, pub) so native calls the same code instead of a copy; T0265 mirrors as soon as the commit lands. Native messages already match interp texts (names-shift-jis-*.shows in apps/cobaltite-cli/tests/compile).
- 2026-12-23 05:26 pm: claims narrowed: runtime files.rs mapping functions and native's caller of them belong to T0264.
- 2026-12-23 05:30 pm: verified 43dbbbbe8, 323d87936. Unix byte paths in native go to T0264 (merges this branch, moves byte helpers to runtime). Merge with the names batch.
- 2026-12-23 06:12 pm: merged in batch 212 (main 626fdc19d), pushed.
