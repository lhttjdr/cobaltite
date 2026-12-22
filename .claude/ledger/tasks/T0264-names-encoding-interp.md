---
id: T0264
title: "Names in the source encoding (G): interpreter, runtime, MCS"
owner: runtime-engineer
priority: high (user 2026-12-23: Japanese names)
size: S
estimate_h: 2.5
actual_min: 22
progress: 70
state: running
worktree: ../koopa-rs-t0264-names-interp
branch: t0264-names-interp
depends: [T0261]
claims: [crates/cobaltite-interp (files.rs, lib.rs:789, objects.rs, communication.rs), crates/cobaltite-runtime (outside.rs, objects/deep.rs), crates/cobaltite-mcs/src/cd.rs]
evidence: [audit tasks/done/T0257-lossy-decoding-audit.md]
commits: [a3b35833f, c6346abbf, 51999fff6]
updated: 2026-12-23 05:23
started: 2026-12-23 05:05
finished: 2026-12-23 05:23
---

## Brief

Part G of the T0257 audit (tasks/done/T0257-lossy-decoding-audit.md, Result, "Site lists per fix", item G): decode names in the program's source (run-unit) encoding, strictly, using T0261's helper and the encoding recorded in ir::Program; invalid bytes → refusal naming the item and the hex bytes. Japanese (Shift_JIS, EUC-JP) names in CALL/CANCEL, ASSIGN, INVOKE, ENTRY, EXTERNAL must resolve exactly; tests with Shift_JIS program names and file names, cross-checked between interpreter, native and Java where the back end exists. Docs en/zh/ja.

## Time
- 2026-12-23 05:01 → 05:17 runtime-engineer (16 min)
- 2026-12-23 05:17 → 05:23 runtime-engineer (6 min)

## Log

- 2026-12-23 pm: created by splitting T0261 (user: Japanese names are high priority).
- 2026-12-23 05:01 runtime-engineer: started; read T0257 item G and T0261 Result (Program::source_encoding, name_of_bytes).
- 2026-12-23 05:07 runtime-engineer: interp Machine::name_in_source (current program's name_of_bytes, refusal "not supported: <what>: bytes X'..' at offset n are no character of <enc>, the encoding in which the source is read"); used by name_of_program (CALL/CANCEL/address of program), files.rs located/path (ASSIGN), outside.rs env names, objects.rs INVOKE/respondsTo/implements/message_of, communication.rs KEY. Runtime: Changed::variable_with (decoder for values set by the program), trimmed_name, Objects::name_in (default strict UTF-8, interp overrides; used by deep.rs sort_message). Native signatures untouched.
- 2026-12-23 05:07 runtime-engineer: decided values of env variables are decoded to characters on Unix too (not raw OsString bytes as the audit line said), so a path set by the program and the ASSIGN name are the same characters on every platform; raw bytes would mix Shift_JIS bytes with UTF-8 path parts.
- 2026-12-23 05:10 EC2: check --workspace --tests clean; new tests 5/5; -p interp -p runtime -p mcs all ok. progress 80% (all sites but MCS).
- 2026-12-23 05:12 commit a3b35833f; merged T0261 fix 8f8f41ee6 (conflict in compatibility.md x3 resolved: T0261 text + my run-time sentence); CALL/CANCEL N"日本語" with DBCS"3" added to the test.
- 2026-12-23 05:16 EC2: check clean (0 warnings); -p cobaltite-interp -p cobaltite-runtime -p cobaltite-mcs: 43 binaries, 1068 passed, 0 failed; manual_pages 2/2. commit c6346abbf. progress 90% (MCS cd.rs left, see Result).
- 2026-12-23 05:23 runtime-engineer: user decision (via PM): on UNIX file names go to the file system as the program bytes. files.rs: os_name_of carries non-ASCII bytes as U+F780..U+F7FF through the text-based mapping (values of the run environment too, via new `here` closure of Changed::variable_with), os_path restores bytes; Windows keeps characters; refusal texts and message paths shown as characters. Tests: assign test now checks names on disk as bytes (literal, program-set dd_, real-env dd_ joined as bytes), new run_time_names_assign_bytes_not_utf8_on_unix_bkfhfhnameu002, unit test carried_bytes_come_back. EC2: check 0 warnings; interp+runtime+mcs 43 binaries 1070 passed 0 failed; manual_pages 2/2. Commit 51999fff6. Windows variant (cfg(not(unix)) on_disk) compiles but is not run on EC2.

- 2026-12-23 05:40 rules-reviewer: review of a3b35833f+51999fff6: changes needed. PUA carrying leaks into runtime files.rs: env lookups by non-ASCII element names (dd_<PUA> matches neither program-set dd_日本 nor the real env), COBDATA readable() and MFEXTMAP/COBDIR File::open get un-restored PUA paths, mfextmap.dat entries never match carried names. Proposed fix: byte-based mapping. Report in the reviewer handback to PM.

## Result

Commits a3b35833f, c6346abbf (merge of t0261 8f8f41ee6), 51999fff6 (UNIX bytes) on t0264-names-interp.

- Interpreter: names given at run time are read with Program::name_of_bytes of the current program, strictly: CALL/CANCEL (item, literal, DBCS literal), program addresses, INVOKE method names (national ones from UTF-16), ASSIGN file names (located and path for messages), environment variable names, values of variables the program set when the MF filename mapping reads them, "respondsTo"/"implements", Callback/entryCallback message names, SortedCollection sort message (runtime deep.rs via new Objects::name_in), KEY of ENABLE/DISABLE.
- Refusal text: `not supported: the name of the program in N: bytes X'8EFF' at offset 0 are no character of EUC-JP, the encoding in which the source is read`; files: `the value of the environment variable dd_JPBAD, which gives the file F: ...`.
- Tests for T0266/T0265 cross-check: crates/cobaltite-interp/tests/run_time_names_in_source_encoding.rs
  - run_time_names_call_and_cancel_japanese_programs_hrlhlhpdf902 (Shift_JIS, EUC-JP: CALL/CANCEL literal, item, DBCS literal, Japanese PROGRAM-ID and ENTRY)
  - run_time_names_call_with_bytes_of_no_character_is_refused
  - run_time_names_invoke_japanese_method_hrlhlhooxt07
  - run_time_names_assign_japanese_file_names_bkfhfhnameu002 (literal path データ.txt; dd_ variable set by the program)
  - run_time_names_assign_bytes_not_utf8_on_unix_bkfhfhnameu002 (unix only)
  - run_time_names_assign_with_bytes_of_no_character_is_refused_bkfhfhnameu002
- Docs: input.md en/zh/ja (paragraph after the T0261 one), compatibility.md en/zh/ja row "Names which literals give" (still ◐: native, Java, MCS).
- Open:
  - MCS cd.rs: queue/terminal names in a CD area still from_utf8_lossy. The cd.rs functions are infallible and partly static (Terminals::count etc.), and native calls them; giving them a decoder changes their signatures for native (T0265's claim). Needs a small follow-up across mcs + native.
  - runtime outside::name_of_variable and Changed::variable stay lossy for native only (interp no longer uses them); T0265 should switch native to trimmed_name + its decoder and Changed::variable_with, then delete them.
  - Not in item G but found: ACCEPT FROM ENVIRONMENT puts the OS value as UTF-8 bytes into an item of a Shift_JIS program (interp outside.rs variable_into); command-line arguments likewise. Encoding direction, not decoding.
  - Unix file names: decided (bytes on UNIX, characters on Windows), done in 51999fff6. Edge: mfextmap.dat entries are compared with carried env values, so a non-ASCII value set in both would be reported as a conflict (refusal, not a wrong file).
  - The Windows branch of the file-name tests is not run (EC2 is Linux).

## Notes for others

- T0265 (native): use Objects::name_in override (runtime objects.rs) for the class library; runtime outside::trimmed_name + Changed::variable_with replace name_of_variable / Changed::variable (lossy). Cross-check names listed in Result.
- T0266 (Java): test names listed in Result.
- PM: MCS cd.rs needs an API change touching native; suggest a follow-up task.
- 2026-12-23 05:17 pm: verified a3b35833f + merge c6346abbf (trailers, clean, no ledger files). Open: Unix file name bytes question to the user; MCS names split to T0267.
- 2026-12-23 05:17 pm: user decision: on unix, file names go to the file system as the program bytes unchanged (strict check stays); windows keeps characters. Sent back.
- 2026-12-23 05:24 pm: verified 51999fff6; review by rules-reviewer of the PUA byte carrying in files.rs before merge.
- 2026-12-23 05:26 pm: review changes needed (PUA carrying leaks inside assigned_path). Decision: byte mapping on unix (paths, Changed keys, env names and values, mfextmap.dat); shown_names strict; T0264 takes native's caller (claims widened); estimate raised to 2.5 h. Sent back.
- 2026-12-23 05:30 pm: T0264 to merge t0265-names-native, move byte helpers into cobaltite-runtime, adapt native lib.rs located/path, names-shift-jis-mf on-disk bytes; add llvm/native/compile tests.
