---
id: T0856
title: Java - MOVE and comparisons under HOSTNUMMOVE and HOSTNUMCOMPARE (run does them, Java refuses all, valid numbers too)
state: merged
priority: medium
owner: java-engineer
size: S
estimate_h: 0.8
actual_min: 176
progress: 100
depends: [T0704]
started: 2026-12-28 01:25
updated: 2026-12-28 11:16
claims: [crates/cobaltite-java (MOVE and comparisons under HOSTNUMMOVE and HOSTNUMCOMPARE), its tests, docs (en, zh, ja)]
branch: t0856-java-hostnum
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0856-java-hostnum
---

## Brief

Translated Java refuses every MOVE and comparison these directives check. Make it do what run does, with cross-check cases. Source: tasks/T0704-mf-hostnum-2.md, log of 2026-12-27.

## Time

- 2026-12-28 01:25 → 02:12 java-engineer (47 min)
- 2026-12-28 02:30 → 02:38 java-engineer (8 min)
- 2026-12-28 05:47 → 05:57 java-engineer (10 min)
- 2026-12-28 08:55 → 09:46 java-engineer (51 min)
- 2026-12-28 10:16 → 11:16 java-engineer (60 min)

## Log

- 2026-12-27 pm: created from T0704.

- 2026-12-28 01:25 pm: batch 290, code first; dispatched, the box is off.
- 2026-12-28 02:12 java-engineer: code, tests and docs written, NOT COMPILED, not committed. Patch C:/Users/lhttjdr/.cobaltite/patches/T0856.patch on main cee675998 (297 lines, 11 files).
  - Java: `Condition::Fail` translated as `Cobol.fail(...)` (`texts.rs`, `Cobol.java` `static boolean fail`); HOST-NUMMOVE guard written with the MOVE (`host_num_move_guard` in `texts.rs`; `nest::Program.host_num_move` from `settings.host_num_move`); `Operation::Fail` of IR `check_moved` skipped at `moveStatement` (`statements.rs`). MOVE of a zoned item to a group (IR `raw` of `move_to`) takes its number from the item (`number_of_item`); reference modification is left out as the IR does not guard it. `MOVE ... CORRESPONDING` pairs get their guard per Move op, as the IR does.
  - Test `host_nummove_and_host_numcompare_hrcdrhcdir8u_8t` (renamed from `..._are_refused_...`) in `crates/cobaltite-java/tests/micro_focus.rs`: for no value, "1" and "2" of both directives, valid numbers moved/compared and invalid numbers failing with the interpreter's message in both runtimes; arithmetic expression in a comparison; short-circuit `IF N IS NUMERIC AND N > 5`; HOST-NUMMOVE not affecting comparisons; MOVE of characters; MOVE of a zoned item to a group (valid and invalid).
  - Docs, en/zh/ja: `docs/dialects/compatibility/option-effects.md` (Java does as `run`), `docs/translation/java.md` (new bullet on HOST-NUMMOVE/HOST-NUMCOMPARE). Compatibility README: no cell changes (none of its cells names Java for these directives).
  - Progress 85%: code, tests, docs and patch done; 15% left for EC2 compile and tests (the box is off).
- 2026-12-28 02:12 java-engineer: EC2 tests to run (the box is off, needs EC2):
  1. `cargo check --locked --workspace --tests` → 0 new warnings; Cobol.java is compiled by the tests with `-Xlint:all -Werror`.
  2. `cargo test --locked --no-fail-fast -p cobaltite-java --test micro_focus host_nummove_and_host_numcompare_hrcdrhcdir8u_8t -- --nocapture` → passes; generated Java compiles with `-Xlint:all -Werror`; the `java_failures` lines for HNB1, HNB3, HNB5, HNB7, HNB9, HNB11, HNE12, HNE16 contain the interpreter's messages (`moved`/`compared`).
  3. `cargo test --locked --no-fail-fast -p cobaltite-java` → no regressions (Cobol.java, texts.rs, statements.rs, nest.rs changed).
  4. `cargo test --locked --no-fail-fast -p cobaltite-rules --test manual_pages` → passes (docs cite HRCDRHCDIR8U, HRCDRHCDIR8T).
  Measure: `host_nummove_and_host_numcompare_hrcdrhcdir8u_8t`, the message lines (moved, compared, arithmetic expression, group move, plain items HNP18/HNP19), and that valid numbers and all other statements in the test run in Java as in `run`.
- 2026-12-28 02:38 java-engineer: points of the review done, NOT COMPILED, patch renewed on main cee675998 (12 files, 373 lines).
  - 1: assertions of groups 13 to 15 now expect `N\n`, `Y\n`, `A1B\n` (no `BEFORE` in those procedures).
  - 2: `is_valid` (`stored.rs`) returns `Result<Option<String>>` and gives `None` when `tested_text` is None (no characters: a plain field kept as a number, or a special register); `host_num_move_guard` writes no guard then, `zoned_move_guard` likewise (it already had `tested_text` Some, so no change there), and `Condition::Class` of a number without characters is `true`, `false` when negated. Test groups `HNP18` (`$SET HOST-NUMMOVE`, `01 N PIC 9(3) VALUE 100`, `MOVE N TO M DISPLAY M`, `100\n`) and `HNP19` (`$SET HOST-NUMCOMPARE`, `IF N > 5`, `Y\n`) added; `docs/translation/java.md` en/zh/ja say an item Java keeps as a number has no guard and its class `NUMERIC` is true.
  - 3: the MOVE guard's text is a second copy of `check_moved`'s because Java translates a MOVE from its syntax tree, not from the IR blocks. The two stay related by `host_nummove_and_host_numcompare_hrcdrhcdir8u_8t`: for every failing MOVE and comparison it compares the Java failure line with `interpreted_failure` of the same program for the interpreter's `moved`/`compared` text, so a change of either text fails the test. The SPZERO guard is not copied: Java refuses every SPZERO program in `rules.rs` (`SPACES_ZERO`) before translation. `Operation::Fail` at a `moveStatement` node is produced only by `check_moved`; the other IR Fail producers are ENTRY (`entries.rs`, entryStatement), call-prototype copies (`prototypes.rs`, callStatement, refused in Java), parameterized section fall-through (`statements.rs:369`, paragraph/section node) and report routines (`reports.rs`), so skipping it at `moveStatement` while `host_num_move` is set cannot hide another failure today; a new IR Fail producer on a MOVE statement would have to narrow that skip.

- 2026-12-28 05:57 java-engineer: EC2 run attempted at 05:47: `ec2.sh t0856-java-hostnum 'cargo check --locked --workspace --tests'` got `ssh: connect to host 35.79.226.2 port 22: Connection timed out`; `box.sh admit` and `box.sh status` say `stopped`; `box.sh run 'echo hi'` times out too. No command ran, nothing committed; In use line removed; blocked again (needs box up).

- 2026-12-28 09:43 pm: paused by the user; box stopped; patches as last renewed in C:/Users/lhttjdr/.cobaltite/patches/.
- 2026-12-28 11:16 java-engineer: EC2 at 08:55: `cargo check --locked --workspace --tests` green, 0 warnings (tree e15afa03). Targeted `host_nummove_and_host_numcompare_hrcdrhcdir8u_8t` first red only in the test's class-name prefix (`Hnb1`, not `HNB1`; the Java failure text was already the interpreter's `moved`/`compared` message), fixed by matching the prefix without case. Rerun on tree cdd0588a: 1/1 passed (5.35 s); all groups, including plain HNP18/HNP19, matched the interpreter. The box stopped at ~09:46 during the combined `-p cobaltite-java` + `manual_pages` run; the 10:16 attempt got `Connection reset` (box stopped at ~10:20). Full `-p cobaltite-java` and `manual_pages` have NOT run; nothing committed; patch renewed after the test fix.

## Result

Code, tests and docs written (including the points of the review of 2026-12-28). On EC2: `cargo check --locked --workspace --tests` green (0 warnings); `host_nummove_and_host_numcompare_hrcdrhcdir8u_8t` 1/1 passed (tree cdd0588a, after the test prefix fix). Not yet run: full `-p cobaltite-java` and `-p cobaltite-rules --test manual_pages`; no commit. Patch C:/Users/lhttjdr/.cobaltite/patches/T0856.patch on main cee675998, `state: blocked` (needs EC2 for the remaining tests and the commit).

## Notes for others

## Review

RETURNED (2026-12-28, read only, nothing compiled)

1. `crates/cobaltite-java/tests/micro_focus.rs:3118-3120`: three assertions expect a `BEFORE` line which the programs HNE13, HNE14 and HNE15 never display. `program` wraps `procedure` as `"{procedure} STOP RUN."` and `source` adds nothing, yet those procedures (`IF N IS NUMERIC ...`, `IF N = 'A1B' ...`, `MOVE X TO T ...`) have no `DISPLAY 'BEFORE'`. `interpreted_by` gives `N\n`, `Y\n`, `A1B\n`; the test fails at line 3118 before `check_groups_by` runs. Remove `BEFORE\n` from those three expected values.
2. Java still refuses an ordinary numeric item under both directives. `is_valid` (`stored.rs:240-251`) builds `Cobol.isNumeric`/`isZoned` through `text_of_number(path)`, which is `None` for a plain field (not in an area: `path` has no `()`, `areas.rs:934` `method_in`), and returns `not supported in Java: whether N is NUMERIC`. `host_num_move_guard` (`texts.rs:430`) calls it for every zoned source, and the HOST-NUMCOMPARE wrapper `or(Condition::Class(p, Numeric), Fail)` reaches it through `texts.rs:976-978` (pre-existing for IS NUMERIC too). Scenario: `$SET HOST-NUMMOVE` with `01 N PIC 9(3) VALUE 100. 01 M PIC 9(3). ... MOVE N TO M DISPLAY M.` prints 100 in `run` and is refused by Java at translation; likewise `$SET HOST-NUMCOMPARE` with `IF N > 5 ...`. An item with no separate characters can never hold non-digits, so no guard is needed and `Class(p, Numeric)` is true. The test hides this because N is `REDEFINES X` (an area). The added docs (`docs/translation/java.md:660-665` and zh/ja, and option-effects en/zh/ja) say "Java does as `run`", which is false for plain items. Fix: skip the guard when the place has no text (`tested_text` None) and make the Class test of an untestable number true; add plain-item cases to the test.
3. Doubt: the MOVE guard is a second copy of IR `check_moved`'s text in Java; it matches today (and SPZERO is refused in Java), but nothing in the test relates the two. Also, `statements.rs:250` skips every `Operation::Fail` in a `moveStatement` while `host_num_move` is set (safe today: `check_moved` is the only source there).

Checked: no compile error found by reading (`Cobol.fail`, `quoted_text`, imports, test types); no program that compiled on main now fails or changes (both directives were refused outright before); docs en/zh/ja changed, CJK spacing fine, no task ids, old test name no longer cited; page IDs HRCDRHCDIR8U/8T named by the test; no vendor compiler comparison; no Cargo.toml/Cargo.lock change.

## Review (second look)

PASS (2026-12-28, read only, nothing compiled)

- Point 1 fixed: `micro_focus.rs` now expects `N\n`, `Y\n`, `A1B\n` for groups HNE13-15, which match the procedures (no `DISPLAY 'BEFORE'`).
- Point 2 fixed: `is_valid` returns `Result<Option<String>>`, `None` when `tested_text(p, &path)` is `None` (plain field, or area member without characters); all five callers updated (`texts.rs:391,396,409,431,979`). `host_num_move_guard` writes no guard then; `Condition::Class` of a number returns `true`/`false` per `negated` (Java keeps it as a number, always digits; IR allows only `Class::Numeric` on `Kind::Number`, `conditions.rs:462-466`). `zoned_move_guard` already returned `None` at its own `tested_text` test, so its new branch is unreachable and changes nothing. Types check by reading (`Test { code, precedence: SIMPLE }` is in texts.rs, same module).
- Test: HNP18 (`HOST-NUMMOVE`, `MOVE N TO M DISPLAY M.`) and HNP19 (`HOST-NUMCOMPARE`, `IF N > 5 ...`) are `groups[18]` and `groups[19]` (i is 18 after the second loop); assertions `100\n` and `Y\n` match `run` and are checked in Java by `check_groups_by`. In Java HNP19 gives `(true || Cobol.fail(...)) && ...`, which javac accepts.
- Docs en/zh/ja `translation/java.md` say the item Java keeps as a number has no guard and class `NUMERIC` true; CJK spacing fine, no task ids, no other doc claim left false.
- Earlier doubt (guard text duplicated from IR `check_moved`, `Operation::Fail` skip in `moveStatement`) unchanged and safe today.
