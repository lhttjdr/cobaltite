---
id: T0567
title: "ISO-2022-JP outside COBSQL: kanji X'2F' in UNIX file names, screen cursor on escape sequences, BMS LENGTH leaving ESC $ B open, BMS checks skipped on all-ASCII-byte lines"
owner: runtime-engineer
priority: medium
size: M
estimate_h: 2.5
actual_min: 51
progress: 100
state: merged
worktree: ../koopa-rs-t0567-iso2022-outside-cobsql
branch: t0567-iso2022-outside-cobsql
depends: T0478
commits: 785ed8bb5 7bbdd8e9a 4800bbe68 75e885ac3
claims: crates/cobaltite-runtime/src/files.rs (text_of), crates/cobaltite-description/src/screens.rs, crates/cobaltite-description/src/cics/bms.rs, crates/cobaltite-java/src/files.rs (to_open), crates/cobaltite-interp/tests/{run_time_names_in_source_encoding,dli_and_screen_texts_in_source_encoding,cics_names_in_source_encoding,cics}.rs, crates/cobaltite-rules/unspecified/cics.toml (UCI001/UCI002 what), docs/{,zh/,ja/}evidence/cics-mq.md, docs/{,zh/,ja/}using/input/README.md, docs/{,zh/,ja/}execution/cics.md, docs/{,zh/,ja/}translation/java.md, crates/cobaltite-java/tests/names_in_source_encoding.rs, crates/cobaltite-rules/unspecified/{files,screens}.toml (UFI015, USC047), crates/cobaltite-rules/tests/unspecified_screens.rs (list), crates/cobaltite-runtime/src/screen/program.rs (RUNNING), crates/cobaltite-interp/src/files.rs + crates/cobaltite-native/src/lib.rs (SystemNames policy), crates/cobaltite-rules/tests/unspecified_files.rs (new), docs/{,zh/,ja/}unspecified-behaviour.md (rows), docs/{,zh/,ja/}evidence/README.md (new section)
---

## Brief

Found while fixing T0478 (tasks/T0478-iso2022-column-split.md, Log 20:19 and 20:20, Result). After T0478, character stepping knows ISO-2022-JP escape sequences; four places still behave in ways no manual supports:
(a) a kanji byte X'2F' in a UNIX file name is no longer a separator for the mapping but is one for UNIX (ENOENT); (b) the screen cursor can stop on an invisible escape sequence and typing replaces its bytes; (c) BMS LENGTH=5 on '日本' accepts ESC $ B F| without the closing ESC ( B; (d) bms.rs statements() skips UCI001 and the non-ASCII-outside-quotes check on ISO-2022-JP lines because all bytes are ASCII.
Search manuals first (manual-researcher if needed); where silent, refuse at the place with a test reaching it (and register a point if it is a choice no manual settles). Docs en/zh/ja.

## Time

- 2026-12-25 22:08 → 22:31 runtime-engineer (23 min)
- 2026-12-25 22:34 → 22:48 runtime-engineer (14 min)
- 2026-12-25 22:50 → 22:56 runtime-engineer (6 min)
- 2026-12-25 22:31 → 22:35 reviewer (4 min)
- 2026-12-25 22:49 → 22:51 reviewer (2 min)
- 2026-12-25 22:58 → 23:02 reviewer (4 min)
- 2026-12-25 22:48 → 22:56 manual-researcher (8 min)

## Log

- 2026-12-25 pm: created from the T0478 fix report.
- 2026-12-25 22:25 runtime-engineer: plan: (a) refuse in runtime assigned_os_path_on a final path with a kanji byte X'2F' (non-start, U+012F in text_of) on UNIX; Java to_open: ISO-2022-JP names are ASCII bytes, so the !is_ascii test misses them, refuse via no_decoder like other encodings Cobol.nameOf lacks; (b) refuse MF ACCEPT of screen fields when the source is ISO-2022-JP, before anything (GnuCOBOL path already refuses non-ASCII content); (c) UCI002 also for LENGTH leaving INITIAL after ESC $ B without ESC ( B, own wording for a cut escape; (d) BMS statements: UCI001 for ISO lines (escape in col 72, cols 1-71 ending outside ASCII), bytes of JIS X 0208/escapes masked so they are no quote/comma and refused outside quotes; text_in_other_encoding counts ESC as non-ASCII. Claims widened (no running task claims them).

- 2026-12-25 22:29 runtime-engineer: EC2: check --workspace --tests 0 warnings; description lib bms 11/11 (3 new) and lib 62/62; runtime lib files::tests 28/28 (ISO test extended); interp cics points_no_manual 1/1, cics 64/64, cics_names_in_source_encoding 17/17, dli_and_screen_texts 9/9, run_time_names 13/13, screens 20/20; java names_in_source_encoding 20/20; rules manual_pages 3/3, unspecified 21/21, unspecified_cics 2/2. target/tmp removed. Committed 785ed8bb5. progress 100 (all four items a-d done, plus Java and text_in_other_encoding).

- 2026-12-25 22:35 reviewer: 785ed8bb5 CHANGES REQUESTED. Must-fix: (a) the X'2F' file-name refusal (runtime files.rs assigned_os_path_on) and (b) the ISO-2022-JP screen ACCEPT refusal (description screens.rs accept_on_screen) say "no page tells" but no search is recorded in docs/evidence/README.md and neither is a registered point (files.toml / screens.toml) as the Brief asked when no manual settles it. BMS UCI001/UCI002, Java to_open, SEND MAP refusal, docs en/zh/ja, trailer OK. Doubt: on Windows kanji bytes X'2F'/X'5C' also separate and ESC is not allowed in names, but the refusal is cfg!(unix) only.

- 2026-12-25 22:47 runtime-engineer: review fix 7bbdd8e9a. Searched local MF manuals (131 sets: ISO-2022, JIS7, シフトコード, エスケープシーケンス; BKFHFHNAMEU002, GUID-8D8BB85B, GUID-12D27CD2, HRLHLHEDBC01, BKCICIADISS008/043): no page settles either; web search blocked for curl (DDG/Bing challenge), no Playwright tool here: recorded as still to do. Registered UFI015 (files, refused at every level, decided at the place with the default policy as it has no value) and USC047 (screens, program levels; added to screen RUNNING). Windows: names are the UTF-8 of the characters there (os_name), so no X'2F'/X'5C'/ESC bytes reach the OS: rule not applied, said in code comment and docs. Evidence section docs/evidence/README.md#iso-2022-jp-outside-cobsql-t0567 en/zh/ja; unspecified-behaviour rows+notes; input README bullets. EC2: check --workspace --tests 0 warnings; runtime files::tests 28/28, screen 24/24; interp dli_and_screen 9/9 (USC047 default + unguaranteed), run_time_names 13/13, unspecified_screens 10/10, screens 20/20; rules unspecified 21/21, unspecified_screens 2/2, manual_pages 3/3; description lib 62/62.
- 2026-12-25 22:51 reviewer: 7bbdd8e9a CHANGES REQUESTED (small). USC047 OK (registry, RUNNING, test at default and unguaranteed, docs en/zh/ja). Must-fix: UFI015 is decided with Policy::default() (files.rs:2504) and tested only at the default; nothing pins "refused at every level" (no files registry test like unspecified_screens.rs, no run with --unspecified unguaranteed), so a value added later to UFI015 would be ignored silently. Nit: the UFI015/USC047 bullet in unspecified-behaviour.md (en/zh/ja ~610) sits between the USC003 bullet and the GnuCOBOL bullet it calls "next item".

- 2026-12-25 22:55 runtime-engineer: re-review fix 4800bbe68: UFI015 decided with the policy of the program which opens the file (SystemNames.policy; interp current program, native meta.files[f].program); interp test at default, UFI015=unguaranteed and unguaranteed, no file made; new rules test unspecified_files.rs (refused at all three levels); unspecified-behaviour bullet moved after the GnuCOBOL item (en/zh/ja). Evidence README untouched (manual-researcher). EC2: check --workspace --tests 0 warnings; runtime files::tests 28/28; interp run_time_names 13/13; rules unspecified 21/21, unspecified_files 2/2, unspecified_screens 2/2, manual_pages 3/3.

- 2026-12-25 22:56 manual-researcher: browser web search for UFI015/USC047 done, commit 75e885ac3 (docs/{,zh/,ja/}evidence/README.md only). Google 429 captcha, DuckDuckGo duck challenge (not bypassed), Bing unrelated results to every query; Yahoo! JAPAN (about 40 queries en/ja/zh, site: docs.rocketsoftware.com, amc, community) and docs.rocketsoftware.com search API (en-US and ja-JP) carried it. No page settles either point: "ISO-2022-JP" on docs.rocketsoftware.com has 28 hits, none in a COBOL product; pages found (VC 7.0 Linux readme kterm, NE UNIX Option guide, white papers 059/074/086) name Shift JIS and EUC only. Nothing stored in reference/ (nothing settles). manual_pages not run: docs/evidence is in NOT_CITING_FOLDERS. UFI015 and USC047 stay.
- 2026-12-25 23:02 reviewer: 4800bbe68 PASS. UFI015 now decided with the owning program's policy (interp program.unspecified, native meta.programs[meta.files[f].program], same indexing as lib.rs:2149); interp test default/UFI015=unguaranteed/unguaranteed with no file made; unspecified_files.rs refuses at all 3 levels; bullet moved (en/zh/ja). Native: one-line plumbing, compiled by check --workspace; every compiled OPEN runs it, so the batch NIST compiled run covers it; no separate compile test needed before merge (an ISO-2022-JP compiled refusal test would be a follow-up, gap since 785ed8bb5). Nit: unspecified-behaviour.md says the three tests run "each at the default and at unguaranteed", but mapping_in_bytes_of_the_system_iso_2022_jp_whatwg_12_2_1 (runtime) uses Policy::default only.

## Result
Commit 785ed8bb5 on t0567-iso2022-outside-cobsql. (a) runtime assigned_os_path_on refuses on UNIX a mapped path keeping a kanji byte X'2F' (U+012F in text_of), naming the file in characters; dd_ replacing the element is accepted; Java to_open now sees ISO-2022-JP literal names (ESC) and refuses them at translation via no_decoder. (b) MF accept_on_screen refuses ACCEPT of fields when the source is ISO-2022-JP, first thing (screens::is_iso_2022_jp); GnuCOBOL path already refused non-ASCII content. (c) UCI002: cut escape named as such; LENGTH leaving INITIAL after ESC $ B without ESC ( B refused. (d) UCI001: escape in col 72, cols 1-71 ending after a non-ESC ( B escape; kanji/escape bytes masked (bit X'80') so no quote/comma/letter, refused outside quotes and in XINIT; text_in_other_encoding counts ESC for ISO mapsets. UCI001/UCI002 what widened in cics.toml (codes and names unchanged; CICS points have no accepting level, so no non-default level test). Docs en/zh/ja: execution/cics.md, using/input/README.md, translation/java.md, evidence/cics-mq.md. Not done (out of brief): BMS Screen::shown() and web same_name keep the is_ascii shortcut, so an ISO-2022-JP map sent by an ISO-2022-JP program shows the kanji bytes as ASCII letters (follow-up); native shares the runtime and description code but has no own compiled test case for these refusals; compatibility README untouched (no table cell changes; claimed by T0566).


## Notes for others
- 2026-12-25 22:07 pm: dispatched, worktree ../koopa-rs-t0567-iso2022-outside-cobsql from origin/main.
- 2026-12-25 22:31 pm: 785ed8bb5 verified; review dispatched. Follow-up Screen::shown → T0581.
- 2026-12-25 22:34 pm: review must-fix (ac7475343f05efd2e): files.rs X2F and screens.rs ACCEPT refusals need a search record and registered points; sent back to author.
- 2026-12-25 22:48 pm: 7bbdd8e9a verified (UFI015, USC047, local search record). Re-review dispatched; browser web search dispatched to manual-researcher in the same branch (evidence docs only).
- 2026-12-25 22:51 pm: re-review must-fix (UFI015 decided with Policy::default, no non-default test); sent to author, who stays off docs/evidence/README.md (researcher working there).
- 2026-12-25 22:55 pm: 4800bbe68 verified; second re-review sent. Web search (researcher) still in progress in the worktree.
- 2026-12-25 22:57 pm: second re-review PASS (a1befb12a53dc9a29); docs nit fixed by pm; web search 75e885ac3. ready-to-merge at 070244500 (batch 273). Follow-up: compiled test of the ISO-2022-JP refusals → T0581 note.
- 2026-12-25 23:45 pm: merged in batch 273 (main 91307ac59).
