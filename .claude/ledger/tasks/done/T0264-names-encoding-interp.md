---
id: T0264
title: "Names in the source encoding (G): interpreter, runtime, MCS"
owner: runtime-engineer
priority: high (user 2026-12-23: Japanese names)
size: S
estimate_h: 2.5
actual_min: 48
progress: 100
state: merged
worktree: ../koopa-rs-t0264-names-interp
branch: t0264-names-interp
depends: [T0261]
claims: [crates/cobaltite-interp (files.rs, lib.rs:789, objects.rs, communication.rs), crates/cobaltite-runtime (outside.rs, objects/deep.rs), crates/cobaltite-mcs/src/cd.rs]
evidence: [audit tasks/done/T0257-lossy-decoding-audit.md]
commits: [a3b35833f, c6346abbf, 51999fff6, e8af99ae1, 99b210134]
updated: 2026-12-23 05:55
started: 2026-12-23 05:05
finished: 2026-12-23 05:55
---

## Brief

Part G of the T0257 audit (tasks/done/T0257-lossy-decoding-audit.md, Result, "Site lists per fix", item G): decode names in the program's source (run-unit) encoding, strictly, using T0261's helper and the encoding recorded in ir::Program; invalid bytes → refusal naming the item and the hex bytes. Japanese (Shift_JIS, EUC-JP) names in CALL/CANCEL, ASSIGN, INVOKE, ENTRY, EXTERNAL must resolve exactly; tests with Shift_JIS program names and file names, cross-checked between interpreter, native and Java where the back end exists. Docs en/zh/ja.

## Time
- 2026-12-23 05:01 → 05:17 runtime-engineer (16 min)
- 2026-12-23 05:17 → 05:23 runtime-engineer (6 min)
- 2026-12-23 05:26 → 05:41 runtime-engineer (15 min)
- 2026-12-23 05:44 → 05:55 runtime-engineer (11 min)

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
- 2026-12-23 05:44 rules-reviewer: re-review of e8af99ae1 (rework over 323d87936): changes needed. Four earlier scenarios fixed and tested. New leaks of the one-char-per-byte text where it meets ASCII/Latin-1 chars: runtime files.rs:2475 with_cobdata contains('\\') skips COBDATA for Shift_JIS names with trail byte 0x5C (表.dat); files.rs:2371/2352 configured filename_escape_char/quote_char (e.g. ^, |, or U+0080-00FF) match trail bytes (データ with escape ^ opens another file); files.rs:2320 eq_ignore_ascii_case on trail bytes (ア vs ヂ) false refusal; shown_bytes re-decodes static Japanese text of messages (device_on_unix デバイス名の割り当て) in the source encoding. Nits: dead lossy Changed::name/name_to_set/value/set_variable, outside::variable; compile.rs:52 doc of files() moved onto names_on_disk. (12 min)

## Result

Second rework (2026-12-23 05:55), commit 99b210134: core characters_with/character_starts_with (encoding_rs decoder, unit test characters_of_names for Shift_JIS 表/データ/ポ/ア/ヂ, EUC-JP, UTF-8); runtime SystemNames {starts, bytes_of, shown} for assigned_os_path; bytes after the first of a character are U+0100+byte in the mapping text, so no separator/quote/escape/ASCII-letter match at trail bytes; quote/escape matched as the system bytes of the configured char (literal_name_with); shown_bytes decodes only runs U+0080..U+01FF (name parts); lossy Changed String APIs and outside::variable removed; interp Cargo.toml: cobaltite-core moved to [dependencies]; runtime dev-dependency cobaltite-core (Cargo.lock). with_cobdata keeps both \\ and / as sub-path marks as HRENRHENVV01 says, now only at character starts. Tests: runtime mapping_in_bytes_of_the_system_bkfhfhnameu002 extended (表.dat+COBDATA, データ+escape ^, ポ+quote |, ア/ヂ in mfextmap, message with 帳票); interp run_time_names_cobdata_with_japanese_folders_hrenrhenvv01 (+表.dat), run_time_names_messages_of_the_mapping_in_japanese_bkfhfhnameu002. EC2: check 0 warnings; core+interp+runtime+mcs+llvm+native 51 binaries 1117 passed 0 failed; cli compile 12/12 all programs, no Skipped; manual_pages 2/2.

Rework after review (2026-12-23 05:41): e8af99ae1 = merge of t0265-names-native (323d87936) with the byte mapping folded in (one green merge commit; the earlier red merge eddcaa4c8 was replaced before anyone used it). PUA carrying removed. runtime files::assigned_os_path(bytes, mapping, value: Fn(&[u8])->Option<Vec<u8>>, shown) maps in the bytes of the system (unix: program bytes; windows: UTF-8) and converts at every system edge (variables, COBDATA probes, MFEXTMAP/COBDIR, mfextmap.dat read as bytes; internally one char per byte, never leaving runtime). Changed keyed by bytes (set_name_bytes, value_of, set_variable_of, os_value); outside::os_name, os_variable, shown_os_name shared by interp and native (native located/path/assigned_name and outside.rs adapted). mfextmap.dat split at ASCII whitespace only (0xA0 of Shift_JIS was taken as a space). Messages: names strictly decoded or hex. Tests: runtime mapping_in_bytes_of_the_system_bkfhfhnameu002 (dd_日本, COBDATA two dirs, MFEXTMAP in SJIS dir, SJIS mfextmap.dat incl. conflict message); interp run_time_names_assign_japanese_file_names_bkfhfhnameu002 (dd_フォルダ set by the program, dd_台帳… from the real env), run_time_names_cobdata_with_japanese_folders_hrenrhenvv01, call refusal renamed run_time_names_call_with_bytes_of_no_character_is_refused_hrlhlhpdf804; compile case names-shift-jis-mf.disk (harness checks Shift_JIS bytes on disk, unix). EC2: check 0 warnings; interp+runtime+mcs+llvm+native 47 binaries 1073 passed 0 failed; cli --test compile 12/12, all 260 programs (no Skipped); manual_pages 2/2.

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
- 2026-12-23 05:41 runtime-engineer: rework done per review (byte mapping in runtime, native adapted, merged t0265), commit e8af99ae1; tests green (see Result). progress 95% (Java and MCS elsewhere).
- 2026-12-23 05:41 pm: verified e8af99ae1 (merges T0265). Re-review dispatched.
- 2026-12-23 05:55 runtime-engineer: second rework done, 99b210134, tests green (Result). Problem hit: the session scratchpad is shared with other agents; a file I wrote there (ln.rs) was overwritten by another agent's content between write and use, which inserted foreign code into runtime files.rs; caught by cargo check and repaired; later scratch files go under scratchpad/t0264/.
- 2026-12-23 05:55 pm: verified 99b210134 (Cargo.lock with Cargo.toml). COBDATA \ and / per HRENRHENVV01 accepted. ready-to-merge (batch 212).
- 2026-12-23 06:12 pm: merged in batch 212 (main 626fdc19d), pushed.
