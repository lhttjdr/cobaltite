---
id: T0365
title: "UB module: screens (USC); GC rows measured with cobc"
owner: runtime-engineer
priority: medium
size: M
estimate_h: 3.0
actual_min: 22
progress: 70
state: blocked
worktree: ../koopa-rs-t0365-ub-screens
branch: t0365-ub-screens
depends: T0359
claims: see item 7 of the split list in tasks/T0356-unspecified-behaviour-policy.md (Result)
updated: 2026-12-24 07:22
commits: []
---

## Brief

Item 7 of the split list in tasks/T0356-unspecified-behaviour-policy.md (Result); design in docs/unspecified-behaviour.md, rows in docs/unspecified-inventory.tsv (after T0356 merges).

User decisions 2026-12-24: one central module (registry, resolver, one diagnostic path); global default `refuse` plus per-rule overrides by code/name/prefix; `measured` only from GnuCOBOL (GC), Oracle Free, IBM MQ developer queue manager, else still refused; the 14 rules accepted today as open/assumed join the registry and are refused by default too (tests and examples that need them get an explicit override).

Every entry: test naming the manual pages searched; Rust/Java/native equal; docs en/zh/ja; compatibility.md where support changes.

## Time

- 2026-12-24 07:00 → 07:22 runtime-engineer (22 min)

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

## Result

## Notes for others
- 2026-12-24 06:59 pm: dispatched from main 525ce317d, code-only until the next box (user: start the box only when every task is blocked).
- 2026-12-24 07:22 runtime-engineer → PM: (1) touched crates/cobaltite-llvm/src/emit/screens.rs and crates/cobaltite-ir/src/show.rs (outside the listed claims, unclaimed). (2) compatibility.md "The screen of Micro Focus" has a table of 4 choices executed where the manual is silent (PROMPT character, end of a clearing DISPLAY, DISPLAY of a TO-only item, console while the screen is used): by the decision on assumed rules they would join the registry and be refused by default; not done here (would change running behaviour, not in the inventory) — decision needed. (3) docs/unspecified-behaviour.md says 490 inventory rows; now 502 (USC row updated, total left for the merge).
- 2026-12-24 07:21 pm: ready for box (uncommitted; GC 14 rows to measure with cobc+tmux on the box). 4 assumed screen values wait for the user decision with T0377. Claims + llvm emit/screens.rs, ir show.rs accepted.
