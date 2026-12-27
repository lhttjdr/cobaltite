---
id: T0775
title: Pro*COBOL - show which options are in force and where each comes from (pcbcfg.cfg, CONFIG=, project, command line, EXEC ORACLE)
state: merged
priority: high
owner: procobol-engineer
size: S
estimate_h: 0.8
actual_min: 10
progress: 100
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0782-comp5
branch: t0782-comp5
depends: [T0746]
claims: [option output of the CLI for Pro*COBOL]
commits: [04f46e7b5]
---

## Brief

T0746 makes a file under ORACLE_HOME change the options, and nothing shows it. The user must be able to see it. Look first whether a command already lists directives or settings and extend that, in text and JSON; else propose the smallest place. Each option: value, source (file and line, command line, project, default). Oracle's precompiler prints option values for `?` (Programmer's Guide, "Entering options"): find the page and follow it where it fits. Tests; guide in en/zh/ja: the sentence that no command shows it goes.

## Time

- 2026-12-27 03:08 → 03:15 (7 min), code first; the time of 2026-12-26 was not recorded here.
- 2026-12-27 03:25 → 03:27 (2 min), the review findings, code first.

## Log

- 2026-12-26 21:12 pm: created from the report of T0746; sent to its author, code first.
- 2026-12-27 00:46 procobol-engineer: on hold for the box round of T0746. Written: rules (default_value, in_force, with_sources) and project (precompiler_option_sources) with unit tests, not compiled; saved in patches/T0775.patch, increment on T0746.patch, taken out of the worktree. Open: `cobaltite rules` (options with source, --project, --json), CLI tests, docs.

- 2026-12-27 02:55 pm: dispatched, code first (box off).

- 2026-12-27 03:15 procobol-engineer: written, not compiled, no test run; needs EC2. patches/T0775.patch is now an increment on T0782.patch.

- 2026-12-27 03:27 procobol-engineer: the three review findings done, patches/T0775.patch refreshed (increment on T0782.patch); not compiled, no test run; needs EC2.

- 2026-12-27 03:40 pm: review PASS; waits for the EC2 round.

- 2026-12-27 04:16 pm: box up; test and commit.

- 2026-12-27 08:02 procobol-engineer: tested together with T0782 (04:16 to 04:45), its own tests are all green (rules and project crates; cobaltite-cli input, settings, rules, json, project). Not committed: the commit is joint with T0782, which has one red Oracle test of unknown cause (runs and next step in its log). No change since the review. The time is counted in T0782.

- 2026-12-27 10:25 procobol-engineer: committed together with T0782 as 04f46e7b5; tests in the log of T0782.

- 2026-12-27 13:02 pm: merged with batches 284 to 286, main 91fe02e7a.

## Result

Compiled and tested, not committed (Log).

- `cobaltite rules --sql oracle [<source>...]` lists all options with value and source (file and line, project, command line, PREPROCESS(cobsql), MODE, default) and the EXEC ORACLE OPTION of the sources with their lines; `rules --project <folder> <source>...` the options for each source, without the rules; `--json` for both. As `procob ?` (26, 14.3.3; 10.2, 14-4), with the source added.
- COMP5 is listed only where it is given (no page tells its default). USERID is shown as `...`.
- New: apps/cobaltite-cli/src/rules.rs; docs: procobol-options.md "Which options are in force", json.md "The document of rules", en/zh/ja.
- EC2: the commands of T0782, both patches together.

### After the review

Not compiled, no test run. New in the patch:

1. Tests: exit 1 with its message (text and JSON), exit 3, "source": "cobsql", USERID in EXEC ORACLE OPTION as `...` (text and JSON).
2. The guide names the options which rules takes, and that it refuses --unspecified (tested).
3. CLOSE_ON_COMMIT with MODE=ANSI14 or ISO14 alone is shown as USQ080, in JSON "value": null with "unspecified": "USQ080", as the run treats it; unit and CLI tests, guide, json.md.

### Review

2026-12-27, reviewer, by reading only (nothing compiled or run): **RETURNED**, small points.

1. Test missing: json.md documents `exit` 1 for a source which is not parsed (apps/cobaltite-cli/src/rules.rs:174), with a message on standard error; no test reaches it. Nor is there one for exit 3 of `rules` (no such file), `"source": "cobsql"` in JSON, or USERID in EXEC ORACLE OPTION shown as `...`.
2. Confirmed, docs/using/input/procobol-options.md:188 (zh, ja too): "It takes the same options as `run`" is wrong: `rules --unspecified ...` is refused with code 2 (apps/cobaltite-cli/src/main.rs:1235).
3. Doubt: with MODE=ANSI14 and no CLOSE_ON_COMMIT, `rules` shows NO (Table 14-1), while the run takes it as open (USQ080: `close_on_commit` is true). The unit test leaves this case out on purpose; the guide does not tell it.

Right by reading: files, levels and sources come from the code which execution uses (`file_options`, `given`, `with_cobsql`), and a test compares them with `settings_with`. The values are worked out a second time (`in_force` beside `OracleOptions::of`), held together by a unit test over pairs of option lists. The JSON fields agree with the code.

### Second review

2026-12-27, reviewer, by reading only: **PASS**, subject to the test run on EC2. The three findings are settled: tests for exit 1 and 3, the cobsql source and USERID; the guide says which options `rules` takes; USQ080 is shown as open, in text and JSON, with tests.

## Notes for others
- 2026-12-26 21:21 pm: paused by the user (token limit); agent stopped, work uncommitted in the worktree, may be ahead of the saved patch. Resume here.
- 2026-12-27 00:32 pm: on hold, to save tokens; resume after batch 283.
