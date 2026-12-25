---
id: T0478
title: "ISO-2022-JP: a character split across columns 72/73 gives the wrong message (character_starts_with ignores escape sequences)"
owner: runtime-engineer
priority: medium
size: S
estimate_h: 0.75
actual_min: 18
progress: 100
state: merged
worktree: ../koopa-rs-t0478-iso2022-split
branch: t0478-iso2022-split
depends: T0456
claims:
  - crates/cobaltite-core/src/util.rs
  - crates/cobaltite-rules/src/cobsql.rs
  - crates/cobaltite-rules/tests/cobsql.rs
  - crates/cobaltite-project/src/tests.rs
  - crates/cobaltite-description/src/cics/bms.rs (tests)
  - crates/cobaltite-runtime/src/files.rs (tests)
  - docs/{,zh/,ja/}dialects/compatibility/README.md
commits: [a23613875, 350bfdd4e]
---

## Brief

From T0456 (tasks/T0456-cobsql-unsaved-text.md, Open): in ISO-2022-JP a 72/73 split is refused with "column 72: bytes X'34' are no character" instead of the "both columns 72 and 73" message, in saved file and editor alike. Cause: cobaltite_core::util::character_starts_with does not follow escape sequences. Fix and test at the place; docs en/zh/ja if the message is documented.


## Time
- 2026-12-25 19:59 → 2026-12-25 20:10 runtime-engineer (11 min)
- 2026-12-25 20:11 → 2026-12-25 20:18 reviewer (7 min)
- 2026-12-25 20:22 → 2026-12-25 20:27 reviewer (5 min)
- 2026-12-25 20:14 → 2026-12-25 20:21 runtime-engineer-2 (7 min)

## Log

- 2026-12-25 10:13 pm: created from T0456's notes.
- 2026-12-25 20:00 runtime-engineer: cause has two parts: core characters_with decodes each run in the initial ASCII set (ESC $ B ignored, so a kanji's two bytes are two ASCII chars), and cobsql pre-scan skipped the 72/73 check when line[..73] is ASCII (always so in ISO-2022-JP).
- 2026-12-25 20:03 runtime-engineer: fix: characters_with treats an escape sequence (3 bytes decoding to nothing) as a unit without a character and decodes later runs after the last escape; pre-scan checks ISO-2022-JP lines and names a cut escape sequence ('an escape sequence of the line of directives is in both columns 72 and 73'). Tests core/rules/project; doc sentence en/zh/ja in compatibility README (ISO-2022-JP paragraph of the LSP cobsql section).
- 2026-12-25 20:10 runtime-engineer: EC2: check --workspace --tests 0 warnings; core lib 51/51, project lib 44/44, rules cobsql 20/20, rules manual_pages 3/3, description 57+13/70. Golden full not run: lexer/preprocessing untouched (characters_with is used by the cobsql pre-scan, BMS, screens and file I/O, not the reader). Committed a23613875.

- 2026-12-25 20:17 reviewer: verdict MUST-FIX (a23613875). Core change correct for ESC ( B / ( J / $ @ / $ B / ( I (each 3-byte escape decodes to empty from the initial state; later runs decoded after the last escape). Cobsql cut check and both messages reached by rules + project tests; the old ISO "bytes X'34'" expectation is gone from tests and docs. Golden: no change expected (no lexer/preprocessor caller). Must-fix 1: character_starts_with now changes untested behaviour for ISO-2022-JP outside cobsql: bms.rs:716 INITIAL cut by LENGTH (INITIAL='日本', LENGTH=4 now UCI002, before it silently cut half a kanji; a LENGTH inside an escape sequence is refused as "cuts a character"); runtime files.rs text_of via interp files.rs:186 / native lib.rs:1420 (kanji bytes such as '/' X'2F' and the '$' of ESC $ B are no longer separators); screens.rs:86 cursor. Add tests (at least UCI002 with an ISO-2022-JP mapset, and one file name), or the PM opens a follow-up and the commit says so. Must-fix 2: project tests.rs:971 comment "ESC ( B ... in columns 71 to 73" is off by one (34 bytes + ESC $ B 35-37 + 17 kanji 38-71: ESC ( B in 72-74). Nits: core test lacks ESC $ @ and ESC ( I; util.rs:376 concat allocates per attempt for every encoding; BMS shown() and web same_name keep is_ascii shortcuts, so ISO-2022-JP rows and names still read as ASCII (pre-existing, follow-up).

- 2026-12-25 20:17 runtime-engineer-2: took over review fixes. Added tests: description bms initial_in_iso_2022_jp_cut_by_length_bmsch1083w_whatwg_12_2_1 (LENGTH=4 and LENGTH=1 inside ESC $ B refused UCI002, LENGTH=10 takes all); runtime files mapping_in_bytes_of_the_system_iso_2022_jp_whatwg_12_2_1 (unix: 渥あ.dat = ESC $ B 0/$" ESC ( B .dat has no sub-path, found via COBDATA; dd_日本); core ESC $ @ and ESC ( I cases; project comment 72-74. Claims += bms.rs, runtime files.rs (tests only; no running task claims them).
- 2026-12-25 20:19 runtime-engineer-2: first file-name test (渥あ.dat = ESC $ B 0/$" ESC ( B .dat via COBDATA) failed with ENOENT: UNIX itself takes the kanji byte X'2F' as a separator, so such a name cannot be one element. Not pinned: the mapping now reads that byte as part of the kanji (no sub-path, COBDATA searched, no element starting with $), while the OS splits it; no manual covers ISO-2022-JP file names. Follow-up suggested: refuse on UNIX a name whose kanji has a byte X'2F' (or file names in ISO-2022-JP). Test replaced by filename_quote_char | around 日 (ESC $ B F| ESC ( B: the | ends no quote, as ポ X'837C' in Shift_JIS, HRRTRHRTCF11) and dd_日 (BKFHFHNAMEU002).
- 2026-12-25 20:20 runtime-engineer-2: screens.rs:86 cursor not pinned: stepping now treats ESC $ B / ESC ( B as a unit, so the cursor can rest on an invisible escape sequence and typing over one replaces its bytes; no manual (GUID-12D27CD2 speaks of the bytes of the code of a character, not of stateful encodings) supports screen items in ISO-2022-JP. Follow-up suggested: refuse ACCEPT of screen items when the source is ISO-2022-JP. Also not pinned in BMS: LENGTH=5 is accepted and keeps ESC $ B F| without ESC ( B (cut at a character boundary, but the state is left in JIS X 0208); and the message for a LENGTH inside ESC $ B says "cuts a character" though it cuts an escape sequence. Pre-existing gaps seen (same is_ascii shortcut as the cobsql pre-scan had): bms.rs statements() skips the UCI001 71/72 check and the "outside quotes are not ASCII" check for ISO-2022-JP lines (all bytes ASCII).
- 2026-12-25 20:21 runtime-engineer-2: EC2: check --tests -p core/description/runtime/project 0 warnings; core lib 51/51; description lib bms 8/8; runtime lib files::tests 28/28; project lib cobsql 4/4; rules --test cobsql 20/20. target/tmp deleted. Committed 350bfdd4e. progress 100 (both must-fix items done; optional core cases done).

- 2026-12-25 20:26 reviewer: re-review 350bfdd4e: PASS. Must-fix 2 done (comment 72-74). Must-fix 1: BMS test reaches UCI002 at bms.rs:716 for LENGTH=4 (trail byte) and LENGTH=1 (inside ESC $ B), LENGTH=10 accepted; file-name test pins the change through the quote case (the | of 日 F| ends no quote, which the old all-ASCII starts would have ended); the dd_日 case passes with old and new starts alike (harmless, pins nothing new). Core ESC $ @ / ESC ( I added. Nothing pinned lacks support: the pinned values are a refusal and two decodings per WHATWG 12.2.1. Left to T0567, as agreed: X'2F' kanji bytes in UNIX names, screen cursor, BMS "cuts a character" wording for an escape sequence (LENGTH=5 acceptance is unchanged from before this branch).

## Result
Commit a23613875 on t0478-iso2022-split. ISO-2022-JP kanji split across columns 72/73 in a COBSQL directive line now gives "a character of the line of directives is in both columns 72 and 73", in saved file and editor alike; an escape sequence cut there gets its own "an escape sequence ..." message. Fix in cobaltite_core::util::characters_with (follows escape sequences; also fixes character_starts_with) and the pre-scan ASCII shortcut in cobaltite-rules cobsql.rs. Tests: util characters_of_iso_2022_jp_follow_escape_sequences, rules cobsql_pre_scan_in_iso_2022_jp_columns_72_and_73_hhbuchcomp08, project cobsql_of_unsaved_text. Docs: compatibility README en/zh/ja. Not checked (out of scope): whether the main reader counts byte columns correctly for ISO-2022-JP sources (escape sequences); a follow-up if the PM wants it.

Review fix 350bfdd4e: tests of the ISO-2022-JP change outside COBSQL where a manual supports it (BMS UCI002 incl. LENGTH inside ESC $ B; file-name quote char around 日; core ESC $ @ / ESC ( I), comment 72-74. Not pinned, follow-ups suggested: kanji byte X'2F' in UNIX file names, screen cursor on escape sequences, BMS UCI001/ASCII-label checks skipped for ISO-2022-JP lines (see Log 20:19-20:20).

## Notes for others
- 2026-12-25 11:43 pm: priority -> medium (user rule: bugs in other dialects are medium).
- 2026-12-25 19:59 pm: dispatched from main 88b4df16d (user 19:55: adjust parallelism to load; EC2 433 GB free, local 3 GB free).
- 2026-12-25 20:10 pm: a23613875 verified; review dispatched. core util changed: golden full comes with the batch. Reader byte columns for ISO-2022-JP -> T0565.
- 2026-12-25 20:14 pm: review a1579d092790c60a1 must-fix both items in this commit: (1) tests for the ISO-2022-JP change outside COBSQL (UCI002 with an ISO-2022-JP BMS mapset, a file name with kanji bytes X'2F'/$ on UNIX, screen cursor stepping) and (2) the column comment at project tests.rs:971 (72-74). Nits optional (ESC $ @ and ESC ( I core cases). BMS shown()/web same_name follow-up not in scope. Dispatched to a new runtime-engineer.
- 2026-12-25 20:22 pm: 350bfdd4e verified; re-review sent to a1579d092790c60a1. Follow-ups (a) X2F in UNIX names, (b) screen cursor on escape sequences, (c) BMS LENGTH leaving an open ESC $ B, BMS UCI001/non-ASCII checks skipped on ISO-2022-JP lines -> T0567.
- 2026-12-25 20:23 pm: re-review PASS; ready-to-merge at 350bfdd4e.
- 2026-12-25 22:03 pm: merged in batch 271b (main 45294fdc8).
