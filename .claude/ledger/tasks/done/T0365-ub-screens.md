---
id: T0365
title: "UB module: screens (USC); GC rows measured with cobc"
owner: runtime-engineer
priority: medium
size: M
estimate_h: 3.0
actual_min: 61
progress: 100
state: merged
worktree: ../koopa-rs-t0365-ub-screens
branch: t0365-ub-screens
depends: T0359
claims: see item 7 of the split list in tasks/T0356-unspecified-behaviour-policy.md (Result)
updated: 2026-12-24 10:12
commits: [3c0024e5e, a9cef8ae1]
---

## Brief

Item 7 of the split list in tasks/T0356-unspecified-behaviour-policy.md (Result); design in docs/unspecified-behaviour.md, rows in docs/unspecified-inventory.tsv (after T0356 merges).

User decisions 2026-12-24: one central module (registry, resolver, one diagnostic path); global default `refuse` plus per-rule overrides by code/name/prefix; `measured` only from GnuCOBOL (GC), Oracle Free, IBM MQ developer queue manager, else still refused; the 14 rules accepted today as open/assumed join the registry and are refused by default too (tests and examples that need them get an explicit override).

Every entry: test naming the manual pages searched; Rust/Java/native equal; docs en/zh/ja; compatibility.md where support changes.

## Time

- 2026-12-24 07:00 → 07:22 runtime-engineer (22 min)
- 2026-12-24 09:28 → 10:00 runtime-engineer (32 min)
- 2026-12-24 10:05 → 10:12 runtime-engineer (7 min)

## Log

- 2026-12-24 pm: created from T0356 split list.
- 2026-12-24 07:05 runtime-engineer: read design, module, registry tests; surveyed screen files. The inventory missed 12 places of the same kind (Adis LEFT_OF_POINT; WITH COLOR underline/blink and white 25/256; in description screens.rs: window clear, control character, CURSOR in no field, CRT STATUS after last field, no position in window, REVERSED intensity, window past edge, CLOSE earlier window, REVERSE-VIDEO in REVERSED): added as USC035-046.
- 2026-12-24 07:08 runtime-engineer: GC rows (USC001, 002, 006-014, 027-029) not registered: cobc 3.2 is their source, measured they become rules (design). Measuring needs tools/screens/measure.py (cobc with curses + tmux): this workstation has no tmux, no WSL distro, no Python, and ucrt64 cobc draws on the Windows console, so they are measured on the box (open). Cases e35 (ACCEPT OMITTED) and h38 (BEFORE TIME 100) exist since 2026-12-15 but do not settle the points; new cases with @wait are needed. USC026 (BACK/FORE) is no point (words in no manual).
- 2026-12-24 07:12 runtime-engineer: runtime points: a statement carries `Levels` (runtime/screen/program.rs: levels other than refuse of the 20 RUNNING codes, resolved at lowering from rules.unspecified) on Showing, Window, CloseWindow (serde default); description sets OnScreen.levels per statement and asks registry().decide with Levels::policy(); Adis errors became enum `Adis` (Reaction::Unsettled), refusal() asks USC031-035; window_colour takes the policy (USC030, 036, 037). No screen point has a choice, so every level refuses; `unsettled()` refuses an Accept too. Texts: old refusal text + registry text in brackets (Refusal::with), as T0364; switch to the code field after T0373 (coordinator note 07:21).
- 2026-12-24 07:18 runtime-engineer: written, NOT compiled (no box): screens.toml 31 points; decide sites ir 11, runtime 8 (incl. Adis 5), description 12; tests rules/tests/unspecified_screens.rs (2), interp/tests/unspecified_screens.rs (6; each point at default, code, prefix and global level), runtime unit tests (program.rs 4, screen.rs 1), compile cases screens-unspecified{,-level}-mf (run = native). Docs: unspecified-behaviour.md table+note, inventory TSV (status, 12 rows), compatibility.md paragraph (en/zh/ja). Outside listed claims: crates/cobaltite-llvm/src/emit/screens.rs (copy levels, 3 lines), crates/cobaltite-ir/src/show.rs (`..` in a pattern); nobody else claims them. Progress 70% = code+tests+docs written; left: box run, Unspecified.java regeneration, GC measurement.
- 2026-12-24 07:22 runtime-engineer: ready for box. Commands (worktree t0365-ub-screens):
  1. `ec2.sh t0365-ub-screens 'export CARGO_INCREMENTAL=0; COBALTITE_WRITE_UNSPECIFIED=1 cargo test --locked -p cobaltite-java --test unspecified 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"'`, then copy crates/cobaltite-java/src/Unspecified.java back from the box worktree.
  2. `ec2.sh t0365-ub-screens 'export CARGO_INCREMENTAL=0; cargo test --locked --no-fail-fast -p cobaltite-rules --test unspecified --test unspecified_screens --test manual_pages -p cobaltite-runtime --lib -p cobaltite-description --lib -p cobaltite-interp --test unspecified_screens --test screens --test micro_focus --test micro_focus_dbcs -p cobaltite-java --test unspecified 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"; cargo test --locked --no-fail-fast -p cobaltite-cli --test compile screens 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal|Skipped"; cargo check --locked --workspace --tests 2>&1 | grep -E "^(warning|error)" -A4 | head -60'`
  3. GC measurement on the same box (tmux): new cases in tools/screens/cases.txt, `python3 tools/screens/measure.py tools/screens/cases.txt <names>`; turning the records into GC rules is a follow-up (est. 2-3 h).

- 2026-12-24 09:35 runtime-engineer: box up (setup done ~09:38). First box build: ir did not compile (`self.rules.unspecified`: the policy is on `self.program.settings.rules.unspecified`, as T0364 does); fixed. Unspecified.java regenerated on the box (93 USC rows) and copied back (regenerate and fetch in one ec2.sh call: each call uploads the worktree again).
- 2026-12-24 09:45 runtime-engineer: GC rows measured with cobc 3.2 + tmux (tools/screens/measure.py): 49 new cases u01a-u28e appended to cases.txt, records to gnucobol.out. Results: BEFORE TIME = TIMEOUT in seconds (u07a = u07d: 8001 after 1 s; TIME 200/2000 not over at 2.7 s); UPDATE+SIZE: SIZE places, number as shown cut or space-padded (u09); SECURE `*` everywhere, NO ECHO nothing, UPPER/LOWER no change for digits (u10); one ring per BELL entry (u11), in ACCEPT S once per shown entry and twice for the field (u12); in ACCEPT, BLANK SCREEN clears, BLANK LINE/ERASE EOL/EOS do nothing (u14); Backspace/Delete in a number pull in a 0 (u27a-d), but without UPDATE the field keeps spaces (u27e/f, not modelled); Left/Right at the ends wrap (u28a-e); ACCEPT OMITTED waits for a terminating key, characters ring (u06); numeric-edited typing (u13) and BLANK WHEN ZERO+UPDATE (u08) measured.
- 2026-12-24 09:50 runtime-engineer: defect found by the new records: u14c (BLANK LINE on a VALUE entry in ACCEPT S) was executed as blanking, cobc does nothing: fixed. Rules executed: USC007, 009, 010 (unsigned integers), 011, 012 (one field), 014, 027 (no spaces), 028/029; still refused with the measurement cited: 006, 008, 013, 027 (spaces); 001/002 only where not measured. Harness: 283 same, 117 refused, 9 not here, 0 wrong (was 257/138/9/1). New test measured_points_of_gnucobol_usc (screens_gnucobol.rs) pins each u case as executed or refused. MF tests screens.rs: 3 asserts `ends_with` -> `contains` with the code (texts now end with the registry bracket).
- 2026-12-24 09:55 runtime-engineer: docs: unspecified-behaviour.md note (en/zh/ja), inventory TSV status of the 14 GC rows, compatibility.md GC screen table +7 rows, refused list and counts (en/zh/ja). Java has no screen execution (refuses), native shares cobaltite-description.
- 2026-12-24 10:00 runtime-engineer: related tests green (see Result), check 0 warnings; committed 3c0024e5e; target/tmp deleted on EC2. Progress 100% = code, tests, docs, measurement done; follow-ups listed in Result.
- 2026-12-24 10:11 runtime-engineer: review fixes (coordinator 10:03): measured u14d-f (BLANK LINE on a field, ERASE EOS on a field, ERASE EOL on a value entry: cobc does nothing, as the rule), u07e (BEFORE TIME 100 not over after 1.5 s: seconds); place tests at every level for USC003, 022, 031-035, 040, 041 and the window branch of 043 (interp unspecified_screens 10/10); refused_when_run asserts "; no level accepts it"; USC025 retired (all displayWindow phrases are handled; arm now plain unsupported); Unspecified.java regenerated (30 points); compatibility.md ACCEPT-phrase bullet clarified, counts 413/287/117. Tests: rules unspecified 14, unspecified_screens 2, manual_pages 3; interp unspecified_screens 10, screens 20, screens_gnucobol 3 (287 same, 0 wrong), micro_focus_dbcs 40; java unspecified 2; check 0 warnings. Commit a9cef8ae1.

## Result

Commits 3c0024e5e, a9cef8ae1 (review fixes: u14d-f, u07e measured; place tests at every level; USC025 retired, 30 points). Commit 3c0024e5e (branch t0365-ub-screens). 31 MF screen points registered (USC003-USC046), refused at every level, code in the message; run-time points resolved at lowering (Levels). The 14 GC rows measured with cobc 3.2 (tools/screens, 49 cases u01a-u28e, records in gnucobol.out): USC007, 009, 010, 011, 012, 014, 027 (no spaces), 028/029 executed as measured; USC006, 008, 013, 027 (spaces) still refused with the measurement cited; USC001/002 refused only where not measured. Defect fixed: BLANK LINE in ACCEPT S was executed (cobc does nothing). Tests: rules unspecified/unspecified_screens/manual_pages, interp unspecified_screens/screens/screens_gnucobol (283 same, 117 refused, 0 wrong)/micro_focus/micro_focus_dbcs, java unspecified + micro_focus, runtime and description lib, cli compile compiled_programs_do_what_run_does: all green; cargo check --workspace --tests: 0 warnings. Docs en/zh/ja: unspecified-behaviour.md, compatibility.md (GC screen table +7 rows, counts, refused list), inventory TSV.
Open (follow-ups, not in this task): execute ACCEPT OMITTED (u06), numeric-edited typing and BLANK WHEN ZERO+UPDATE (u08, u13), Backspace/Delete in a number field without UPDATE (u27e/f: cobc keeps spaces in the buffer); unspecified-behaviour.md total row count (502) left for the merge; the 4 assumed MF screen choices are T0377.

## Notes for others
- 2026-12-24 06:59 pm: dispatched from main 525ce317d, code-only until the next box (user: start the box only when every task is blocked).
- 2026-12-24 07:22 runtime-engineer → PM: (1) touched crates/cobaltite-llvm/src/emit/screens.rs and crates/cobaltite-ir/src/show.rs (outside the listed claims, unclaimed). (2) compatibility.md "The screen of Micro Focus" has a table of 4 choices executed where the manual is silent (PROMPT character, end of a clearing DISPLAY, DISPLAY of a TO-only item, console while the screen is used): by the decision on assumed rules they would join the registry and be refused by default; not done here (would change running behaviour, not in the inventory) — decision needed. (3) docs/unspecified-behaviour.md says 490 inventory rows; now 502 (USC row updated, total left for the merge).
- 2026-12-24 07:21 pm: ready for box (uncommitted; GC 14 rows to measure with cobc+tmux on the box). 4 assumed screen values wait for the user decision with T0377. Claims + llvm emit/screens.rs, ir show.rs accepted.
- 2026-12-24 09:27 pm: box i-02654fcefdec8f109 up (user approved 09:24); re-dispatched to test and commit.
- 2026-12-24 10:01 pm: verified 3c0024e5e; review dispatched. Follow-ups (u06, u08, u13, u27e/f) -> T0381.
- 2026-12-24 10:05 pm: review: must-fix unmeasured BLANK LINE/ERASE variants run as no-op; place tests USC003/022/025/043 window, non-default levels; compat bullet; USC007 timing case. Sent back.
- 2026-12-24 10:12 pm: fixes a9cef8ae1 verified -> ready-to-merge (USC025 retired, u14d-f and u07e measured).
- 2026-12-24 10:56 pm: merged in batch 237 (main fb30b8096, pushed).
