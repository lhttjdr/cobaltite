---
id: T0032
title: "Micro Focus screen: remaining checks against Adis"
owner: runtime-engineer
state: merged
priority: high
size: M
estimate_h: 3
actual_min: 11
progress: 100
started: 2026-12-21 22:47
finished: 2026-12-21 23:00
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0032-adis
branch: t0032-adis
depends: []
claims:
  - crates/cobaltite-console/**
  - crates/cobaltite-interp/src/screens.rs
  - crates/cobaltite-interp/tests/screen*
  - docs/todo.md section "Syntax of Micro Focus": the Adis lines only
  - docs/{,zh/,ja/}semantic-rules.md: Adis/screen paragraphs
evidence:
  - Visual COBOL 11.0 "Adis" (GUID-D9C822FD) BKCICIADISS008, 009, 013, 015, 017, 021
commits: [855574533, f7fee2085]
updated: 2026-12-21 23:45
---

## Brief

todo.md "Syntax of Micro Focus": against "Adis" (GUID-D9C822FD, Visual COBOL 11.0): a second ACCEPT of a screen item without DISPLAY starts from what the first left; FILLER in a group skips its positions; AT below the screen scrolls one line; DISPLAY of a binary item shows its stored bytes. Tests citing the page.

### PM additions (2026-12-21 22:50)

For each of the four behaviours confirm the wording of "Adis" (GUID-D9C822FD, Visual COBOL 11.0; look in reference/micro-focus first) before coding; if the page is silent on one, search other MF versions per .claude/rules/evidence.md and refuse only after that. If you need interp/src/lib.rs or IR changes, write it under Notes for others first (T0006 claims them). EC2: starting the Spot box for this round is approved by the user (2026-12-21). Register in ../ec2.md; `box.sh status` first, the box may already be up for another task; do not take it down while another "In use" line exists. Done = tests naming the manual page ID; docs en/zh/ja; compatibility.md rows if support changes; `cargo check --locked --tests` shows no new warnings for the crates touched; committed with trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`; never commit red. Report in the format of .claude/rules/handoffs.md.

## Time
- 2026-12-21 22:47 → 22:57 runtime-engineer (10 min)
- 2026-12-21 22:59 → 23:00 runtime-engineer (1 min)

## Log

- 2026-12-21 pm: entered from docs/todo.md
- 2026-12-21 22:50 pm: estimated and dispatched (see PM additions)
- 2026-12-21 22:47 runtime-engineer: started; reading Adis page and screens.rs
- 2026-12-21 22:54 runtime-engineer: Adis wording confirmed for all four (BKCICIADISS017 work area; 013/015 FILLER; 021 AT off screen scrolls one line, excess rows lost; 008/009 binary bytes copied, ANSI DISPLAY converts). All four already behave so in cobaltite-description/runtime screen code; no code change needed. Added 4 tests to interp tests/screens.rs; EC2 -p cobaltite-interp --test screens 15/15 passed. progress 60% = tests done, docs left.
- 2026-12-21 22:56 runtime-engineer: docs: paragraph added to docs/{,zh/,ja/}compatibility.md "The screen of Micro Focus" after the existing Adis paragraph (prose, not T0037's version-table rows; semantic-rules.md only links there, so unchanged); todo.md Adis paragraph deleted. EC2: -p cobaltite-rules --test manual_pages 2/2; cargo check -p cobaltite-interp --tests: no warnings. Commit 855574533. progress 100% (4/4 behaviours tested + docs).
- 2026-12-21 23:00 runtime-engineer: review fixes (Notes for others, reviewer 2026-12-21): en/zh wording of ACCEPT and the work area (BKCICIADISS017), DBCS/EUC exception (BKCICIADISS008) in en/zh/ja, comment in below_the_screen that line 25 and the single scroll are inferred from BKCICIADISS021. Docs and a comment only, no EC2 run. Commit f7fee2085.
- 2026-12-21 23:05 reviewer: reviewed 855574533 against VC 11.0 ja BKCICIADISS008/009/011/013/015/017/021: tests assert the manual with discriminating cases, page IDs right, no unrelated changes; changes needed in doc wording only (en compatibility.md:1689 "empties it", zh 981), see Notes.

- 2026-12-21 23:05 pm: review fixes f7fee2085 checked against the reviewer's notes; review time ~10 min (reviewer, not in Time); ready-to-merge. Open, not in scope: native run of the four behaviours not tested.

- 2026-12-21 23:38 pm: in batch 187 (merge-tester)

- 2026-12-21 23:45 pm: merged in batch 187, main 4887141e7 pushed

## Result

Commit 855574533 on t0032-adis. All four Adis behaviours were already done by the shared screen code in cobaltite-description/cobaltite-runtime (screen items ACCEPT from their work area, ACCEPTREFRESH only with MS; FILLER pieces are What::Nothing; Screen::place scrolls once and show_piece drops pieces past the screen; shown() copies binary bytes). No code change was needed.
- Tests in crates/cobaltite-interp/tests/screens.rs: work_area_of_the_screen_section (BKCICIADISS017), fillers_in_groups (013, 015, the manual's example on 80 columns), below_the_screen (021), binary_items (008, 009; bytes below 32 stay refused per 011).
- EC2: -p cobaltite-interp --test screens 15/15; -p cobaltite-rules --test manual_pages 2/2; cargo check -p cobaltite-interp --tests clean.
- Docs: docs/{,zh/,ja/}compatibility.md (prose of the screen section; slightly outside the literal claims, no other task claims that prose); docs/todo.md item deleted.
- Review fixes: f7fee2085 (doc wording, test comment).
- Not tested: native compile of these four (it uses the same cobaltite-description code).

## Notes for others

- reviewer 2026-12-21 (855574533): verdict changes needed, doc wording only; code and tests pass review.
  - docs/compatibility.md:1689 says ACCEPT "empties" the work area. BKCICIADISS017 says ACCEPT moves it from the work area to the data and the work area keeps it (the point of the test). Suggest "only `ACCEPT` moves it back to the data". docs/zh/compatibility.md:981 "把它取出" is ambiguous in the same way (suggest "把它转记回数据"). ja:981 is correct.
  - Tests: work_area (017) tells data from work area (xones vs xbcde); fillers (015) uses FILLER VALUE ALL '?' over dots, positions 1/56 and 3/11 as in the manual; binary (009) #A from X'2341' plus ANSI DISPLAY 9025 per the note; the 011 refusal is pre-existing.
  - Doubt, not a bug: below_the_screen asserts that the off-screen item lands on line 25 and that AT 4001 scrolls only once; BKCICIADISS021 only says "scrolls up one line", where the data goes is inferred. The test comment could say so.
  - Nits: docs/{,zh/,ja/}compatibility.md is outside the task's claims (the agent noted it); the doc line "as many columns as it has bytes" omits the DBCS/EUC exception of BKCICIADISS008.
