---
id: T1197
title: "Micro Focus screens: keys of ACCEPT after the Adis key table (Up, Down, BackTab, Home, End, Undo, Right)"
short: "Micro Focus 屏幕：按键后输入落到别处"
state: merged
priority: high
size: M
estimate_h: 3
depends: []
claims: []
branch: t1197-screen-keys
commits: [b76721fae, 4315c2eb7, 0d633e669, 6a84a586f, afdd02700, 34d5afdc7]
progress: 80
batch: 302
updated: 2026-12-30 16:50
---

## Brief

Slice 1 of studies/T0900.md (A1 to A7), pages and places there. Two tests of today pin the wrong BackTab. The study is done.

## Log

- 2026-12-30 13:48 Design handed over: 7ad1d95c6 in t1197-screen-keys (design/screens.md, design/cases/screens.tsv, SCR-001 to 169). 138 programs run on the binary of 12:41: 58 right, 71 wrong, 9 open. Study corrected: one Home goes to the first field at once (function 7: picture uiadcf14.gif of SE 4.0 SP2, GUID-405EF5D3 of ED 7.0). New points USC053 (place behind a text with PROMPT) and USC054 (place after Undo). Progress: study and design of four loops. Logs: selfcheck/T1197-logs.
- 2026-12-30 14:09 Design after review 1 handed over: 27655dab2. USC053 and USC054 go on by default with one warning each (a point gets a `default`, shared with T1186; `Levels::of` and `sql_levels` must keep a chosen refuse). cobc 3.2 measured: Ctrl+Home and Ctrl+End do nothing. 151 programs tried, docs tests 11/11.
- 2026-12-30 14:20 pm: Ctrl+T as the UNIX key for insert mode (uiadis) is added in this task, so nobody loses insert mode. The registry feature "a point whose default is not refuse" is built HERE first (it is coded before T1186): Levels::of and sql_levels included, with a test that a chosen `refuse` still refuses; T1186 uses it.
- 2026-12-30 14:15 Design after review 2 handed over: efa86d4fb. SCR-176 warns; Ctrl+T is Key::InsertMode, told apart from Insert by dialect and system; five rules of the model compared into the page; screens_time_out.rs:321 has to change on UNIX. 154 programs, docs tests 11/11.
- 2026-12-30 16:01 Code handed over: b76721fae (registry: default of a point), 4315c2eb7 (keys). 160 programs green in run and compiled, Java refuses; results of run: 0 of 48090 changed. Not run, no machine: check, clippy and the whole precheck on the commit (commit and text ok here), Oracle suite. Progress: study, design, code of the loops; the unit test is open.
- 2026-12-30 16:01 For the designer, not changed by me: (1) SCR-116 expects `-Zb`, the rule of End gives `-abZ` (after `ab` in three places the cursor is on the last one); the program gives `-abZ`; the row stays no-test. (2) Step 4 says Home uses the place if there is a CURSOR item; SCR-085, with CURSOR, and the model have no warning; coded as the row. (3) cobc rings the bell at Ctrl+Home, Ctrl+End and Ctrl+T (tools/screens w01a to w01e), we do not.
- 2026-12-30 16:50 Code after review 1 handed over: 6a84a586f on 0d633e669. The 11 points are answered; compiled (cargo check of console, interp and cli) and docs tests green here; no test which executes a program has run on it, no machine.
- 2026-12-30 16:50 One command for all when a machine is up: `/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh any /home/demo/Workspaces/koopa-rs-t1197-screen-keys 'tools/dev/precheck.sh; cargo test --locked --no-fail-fast -p cobaltite-interp --test screens --test screens_gnucobol --test screens_time_out --test unspecified_screens; cargo test --locked --no-fail-fast -p cobaltite-cli --test screen_cases; COBALTITE_CASES=screens-accept-mf,screens-section-gc cargo test --locked -p cobaltite-cli --test compile -- compiled_programs_do_what_run_does; cargo test --locked -p cobaltite-cli --test three_ways -- selection; until [ -e /run/oracle-ready ]; do sleep 2; done; COBALTITE_ORACLE_SUITES=oracle bash tools/oracle-test.sh statements_of_pro_cobol'`
- 2026-12-30 16:57 After the correction of the PM: afdd02700. ZZZ.99 with zero: the decimal point is a place while all digits before it are suppressed, for CURSOR, Up and Down (SCR-202, SCR-210); the amount does not change. The collected command above holds for this commit.
- 2026-12-30 17:09 After review 2 of the code: 34d5afdc7, the three points and the half sentence on ZZZV99. The collected command above holds for it.

## Time
- 2026-12-30 14:17 → 2026-12-30 16:01 coder T1197 (with the wait of the usage limit)
- 2026-12-30 16:09 → 2026-12-30 16:50 coder T1197, after review 1
- PM 2026-12-30 16:53: CURSOR at a suppressed digit of ZZZ.99 with zero: the first place to the right is the decimal point (uiadis examples), so 5 gives 5.00 as today.
