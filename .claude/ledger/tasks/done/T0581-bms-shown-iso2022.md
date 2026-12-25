---
id: T0581
title: "BMS Screen::shown and web same_name treat ISO-2022-JP rows as plain ASCII (kanji shown as letters)"
owner: runtime-engineer
priority: medium
size: S
estimate_h: 1.5
actual_min: 25
progress: 100
state: merged
worktree: ../koopa-rs-t0581-bms-shown-iso2022
branch: t0581-bms-shown-iso2022
depends: T0567
claims: crates/cobaltite-description/src/bms.rs (shown, same_name), tests, docs/execution/cics.md
started: 2026-12-25 23:41
finished: 2026-12-26 00:06
commits: [9e92dd2ec]
updated: 2026-12-26 00:06
---

## Brief

From T0567 (tasks/T0567-iso2022-outside-cobsql.md, Result/Open): `Screen::shown()` and the web `same_name` in bms.rs treat all-ASCII rows as plain text, so an ISO-2022-JP map sent by an ISO-2022-JP program shows its kanji bytes as ASCII letters (wrong output). Decode ISO-2022-JP rows, or refuse before showing; test at the place; Java equal or refused; docs en/zh/ja. Also consider a compiled (native) test case for T0567's refusals if cheap.

## Time
- 2026-12-25 23:41 → 2026-12-26 00:06 runtime-engineer (25 min)

## Log

- 2026-12-25 pm: created from T0567's report.
- 2026-12-25 23:50 runtime-engineer: shown() now reads each field (attribute to attribute) with characters_with, units crossing a line end are blanks; web same_name skips the ASCII shortcut in ISO-2022-JP. Decided to decode, not refuse: the existing documented rule (bytes which are no character are blanks) covers escape sequences; no new no-page point.
- 2026-12-25 23:58 runtime-engineer: the web test exposed pairs()/unescape() splitting the query string at kanji bytes & = + % in ISO-2022-JP (INVREQ for ア, wrong pairs for 界): fixed with ascii_characters (only characters of ASCII separate/escape; body stays bytes).
- 2026-12-26 00:03 runtime-engineer: EC2: description --lib 64/64, interp cics_names_in_source_encoding 18/18, description_texts_in_source_encoding 14/14, cics 64/64, rules manual_pages 3/3, cli compile compiled_programs_do_what_run_does 1/1 (all programs), check --workspace --tests no warnings. A compiled UCI002 case was dropped: run refuses the mapset when reading the description, before it tells the assumed rules, so the harness compare of assumed lines differs although both refuse.
- 2026-12-26 00:05 runtime-engineer: commit 9e92dd2ec. progress 100 (brief steps done).
- 2026-12-26 00:09 reviewer: 9e92dd2ec PASS (read-only). shown per field, ISO-2022-JP from ASCII correct (data[attr]=0 in write_fields); Shift_JIS line-end change tested and documented en/zh/ja; web pairs/same_name correct; `unix:` only gates .shows lines, the run=compiled compare still runs everywhere; trailer ok; no stray files. Non-blocking: screen_shown_character_across_lines_dfhp3cf cites dfhp3cf (Defining BMS macros), which says nothing about the screen display; the blanks for split characters and escapes are the operator view (no page, not visible to the program).

## Result
Commit 9e92dd2ec on t0581-bms-shown-iso2022. (1) bms.rs Screen::shown: each field read by itself from its attribute byte (ISO-2022-JP from ASCII on, WHATWG 12.2.1); kanji shown as kanji, escape sequences as blanks of their places, ESC $ B carried across a line end; a character crossing a line end is blanks in every encoding (fixes Shift_JIS trail byte shown as a letter on the next line). (2) web.rs same_name: no ASCII shortcut in ISO-2022-JP (メ no longer finds チ); pairs/unescape split and escape only at characters of ASCII in the query string (界, ア). (3) Compiled cases: cics-iso-2022-jp-mf, cics-web-names-iso-2022-jp-mf, names-iso-2022-jp-separator-mf (UFI015, with new `unix:` lines in .shows of compile.rs), screens-accept-iso-2022-jp-mf (USC047). Java refuses EXEC CICS at translation (unchanged). Docs en/zh/ja execution/cics.md. Tests: see log 00:03. No new refusal, no new unspecified point. Open: compiled case for UCI001/UCI002 not possible with the harness (description refusals happen before run tells assumed rules); documents.rs unescape of SYMBOLLIST may have the same ISO-2022-JP kanji-byte issue (& and % in kanji), not checked.

## Notes for others
- 2026-12-25 22:57 pm: from T0567 review: no compiled (native) test drives a program to the ISO-2022-JP refusals (UFI015 etc.); add one here.
- 2026-12-25 23:41 pm: dispatched from origin/main 91307ac59.
- 2026-12-26 00:07 pm: 9e92dd2ec verified; review dispatched. SYMBOLLIST unescape and compiled UCI001/UCI002 case → T0593.
- 2026-12-26 00:09 pm: review PASS (a1f7ef2b2fea6bf9c); ready-to-merge at 9e92dd2ec (batch 275).
- 2026-12-26 00:40 pm: merged in batch 275 (main 38dfd64b1).
