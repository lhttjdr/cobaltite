---
id: T0905
title: analyze -o deletes the whole folder it is given, sources included; an upper layer is taken as a base
short: analyze -o 误删目录
state: ready-to-merge
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0905-analyze-output
branch: t0905-analyze-output
depends: []
claims: [apps/cobaltite-cli/src/analyze.rs, docs/ai/graph-export: -o and --base]
size: S
estimate_h: 1.5
actual_min: 56
progress: 100
commits: [0fa0e30f7, c29b730e1, 41bc7d610]
updated: 2026-12-29
---

## Brief

Defects 13 and 14 of T0873 (task file, by number: how they were shown). Loss of files: `analyze --project p2 -o p2` removes the sources and ends with 0 (analyze.rs:1270, :1666). Goes into batch 291.

- Nothing is ever removed that analyze did not write. The output folder has to be absent, empty, or an earlier output of analyze (its manifest); from an earlier output only the files which it wrote go. Anything else is refused before a file is read or removed, exit status not 0, with a message that says what is there and what to do. No option that forces it.
- Refused as well: the folder of the project or one that holds it, the base (also as its manifest names it), the working folder and those above it; by links, `..` and other spellings too. An output inside the project (`out/`) stays allowed, and is not read as source.
- An interrupted run leaves a folder which the next run accepts, or the old output whole: decide and test.
- Look for the same in every other command that writes to a folder or file the user names (java, compile, format, coverage, guide, test, project, the language server, the desktop application): what do they overwrite or remove? Correct the like, list the rest.
- Defect 14: an upper layer given as `--base` is refused with a message (or works, if that is small).
- docs in three languages; the interactive use by the indexer (repeated runs into one folder) goes on without a change.

## Time
- 2026-12-29 01:45 → 2026-12-29 02:41 runtime-engineer (56 min)

## Cases

In the repository: design/cases/analyze-output.tsv (AOF-001 to AOF-021), design/analyze-output.md.

## Log
- 2026-12-29 01:51 runtime-engineer: case table, analyze_output.rs, tests and docs written; first run on the pool.
- 2026-12-29 02:06 runtime-engineer: 18 of 18 new tests pass; with the old sources 14 of them fail (temporary folders only).
- 2026-12-29 02:08 runtime-engineer: commit 0fa0e30f7; precheck ok 02:12.
- 2026-12-29 02:16 runtime-engineer: line_endings failed (it used an upper layer as a base), corrected in c29b730e1. settings and with_data failed as the disk of i-039d74b59e1fcab2b was full; they passed at 02:20.
- 2026-12-29 02:41 runtime-engineer: precheck of c29b730e1 found a race of two runs in the first look (a wrong message, no file lost); corrected, two_runs repeated 10 times without a failure. Review 1, points 1 and 2 and the sentence of 3: 41bc7d610; analyze_output 20 of 20, precheck --no-tests ok (commit, text, check, clippy, rules 31 passed). Points 4 to 6 are T0926.

## Result

Commits 0fa0e30f7, c29b730e1, 41bc7d610. How it works: design/analyze-output.md; cases design/cases/analyze-output.tsv; users: docs/ai/graph-export/README.md (en, zh, ja), "The output folder".

Decisions: files of others beside an earlier output stay; in `units/` or under a name of analyze they are refused. An output which was not finished (analyze.unfinished) is written anew. The second of two runs at once is refused. An upper layer as --base is refused.

Changed outside the claims: compile.rs, sql.rs, coverage_report.rs, main.rs (parse), new targets.rs: -o is refused when it is a program, input or coverage file which the command is given (copybooks not yet); compile no longer writes over and removes `<program>.ll`. Cargo.toml and Cargo.lock: same-file, which was in the lock already.

Tests at 41bc7d610: analyze_output 20 and precheck --no-tests. graph 69 (2 ignored, ArcadeDB) with the race corrected, before the journal of Review 1. Before both: analyze_sources 13, bad_bytes 4, compile 34, copybooks, coverage, guide_strict, project 12+9+4+12, line_endings 15, settings 8, with_data 13, lint, format, json and the unit tests of the binary: all pass. Windows not run.

Other commands which write where the user says, read in the code, not changed:
- java -o, export -o, probe -o, test (reports), coverage report --format html: write over files of the same names in the folder (`<PROGRAM>.java`, calls.csv, `<probe>.cbl`, TEST-*.xml, index.html); they remove nothing.
- run --coverage and coverage jacoco: a JSON file which is no coverage file is taken as one and written over; compiled programs with COBALTITE_COVERAGE replace any file which is no coverage file, `run` stops for one which is no JSON.
- parse -o <folder>: two sources of one name in different folders write one XML file.
- format writes the sources in place, as it is meant to; the desktop application writes the file of its save dialog and cobaltite.toml; the language server writes no files.

## Review 1 (RETURN)

T0905 review of 0fa0e30f7: **RETURN**. There are two narrow ways left to lose a file of the user, both shown; both look small to correct.
A later commit, c29b730e1, changes only the test `line_endings.rs`. My second probe ran on it; I did not run that test.

**Before the merge** (paths under /home/demo/Workspaces/koopa-rs-t0905-analyze-output)
1. `apps/cobaltite-cli/src/analyze_output.rs:267` (read back at :173): the journal lists all 11 names of `FILES` and every unit, also those the run never writes. A file the user puts there after an unfinished run is then removed without a word.
   - Shown: `analyze --project p -o out --program NOSUCH` (exit 3, a mistyped name is enough); `echo mine > out/apply.sql; echo mine > out/changes.json`; `analyze --project p -o out` → exit 0, both gone. A base run writes neither. With `out/schema.sql` the user's text was replaced.
   - This contradicts the table in the docs ("under a name which `analyze` uses: refused").
   - To do: list only what this run can write. For the names that remain, either tell the files apart or state the exception in the design and the docs (en, zh, ja). Add a row and a test.
2. `analyze_output.rs:103-104`: an edited manifest can still name files of the user for removal. `name_of` accepts anything below `units/` and any `graph.ndjson*` or `upsert.jsonl*`.
   - Shown: with `ed/units/mine.txt` and `ed/graph.ndjson.bak` present, the run is refused. After the manifest's `links.file` and unit `file` are changed to these names, and the two real files are moved away, it ends with exit 0 and both are gone.
   - AOF-007 and `design/analyze-output.md` ("a manifest cannot name another file for removal") say otherwise. The test tries only `..`, an absolute path and `notes.txt`.
   - To do: accept only the exact names in `FILES`, and for a unit only `units/<its key>.cgu.gz` or `.jsonl`.

**May follow**
3. `compile.rs:73,76`, `sql.rs:47`: `not_a_source` gets `all.sources`, which holds only the program files (`run.rs:344`). So `-o copy/REC.cpy` is not refused for a copybook that was read. By reading only; my probe did not get that far. The design's "none of the files which they read" has to be corrected now, or copybooks included.
4. `java`, `export`, `probe` and `coverage report --format html` write over files of the same name (`java -o src` over the user's `A.java`). The design lists them; this needs a task. Its list lacks `coverage merge` and `coverage dump`, `format` and the desktop's save commands, which the brief asked for.
5. `analyze_output.rs:227`: I see no way for a program to reach "is no name for a file of the output", as unit paths are normalised. Make it an internal error with a comment.
6. A mistyped `--program` removes the earlier whole output before the name is checked. The next run recovers.

**Held when tried**
- Refused, nothing changed: the project, base, working folder and those above them; links, `..`, a trailing `/` or `/.`; a damaged manifest; the base's `units`; `--base` equal to `-o`; an upper layer as `--base`.
- Hard links to old output files keep their contents.
- Runs killed at 8 moments were all recovered; the result equals an undisturbed run.
- Six runs at once: the output is whole (the author's test).
- Repeated runs into one folder work: base, upper, `--whole-callers`, `--apply-sql`, `--units-plain`, levels, `--program`, one program id twice, sources outside the project.
- The docs changed in en, zh and ja alike. `Cargo.lock` is in the commit.

Tests: `-p cobaltite-cli --test analyze_output` → 18/18, nothing skipped. Not run by me: precheck, `manual_pages`, the other suites that call `analyze`. The task file has no log, counts or precheck block yet.
Not tried: `-o /` and `-o ""`. Auto mode blocked my first script, which had them and an `rm -rf`; I ran a version without deletions. Also not tried: bind mounts, Windows.
Left on i-062e733718aeab4a7: two small scratch folders, `/tmp/r0905.*`.
Needs: the author corrects 1 and 2, with tests. The second round can be limited to these and the sentence in 3.
Details: `/tmp/claude-1000/s/124976812947/scratchpad/r0905/` has `probe.txt` and `run.log`, `probe2.txt` and `run2.log`.

## Review 2 (PASS)

T0905 second review, limited, of 41bc7d610: **PASS**. Nothing has to be done before the merge.

1. **Unfinished run: met.** `analyze.unfinished` now names a file beside `units/` only just before it is written (`analyze_output.rs:313`), and the names of the earlier output stop counting once those files are gone (`:195`, `:306`).
   - Shown: after `--program NOSUCH`, a user's `apply.sql`, `changes.json`, `schema.sql`, `links.jsonl` or `manifest.json` is refused with exit 3 and stays. The same holds for `schema.sql` after an earlier whole output.
   - Test: `a_file_put_into_an_output_which_was_not_finished_is_refused` (AOF-022).
2. **Edited manifest: met.** Only the exact names of `analyze` and `units/<key>.cgu.gz` or `.jsonl` count (`:113-169`).
   - Shown: my first case is now refused, and `units/mine.txt` and `graph.ndjson.bak` stay.
   - Test: `an_edited_manifest_brings_in_no_file_of_the_user` (AOF-023).
3. **Exception: told** in `design/analyze-output.md` and in the docs in en, zh and ja, for the unit files.
4. **New ways to lose a file through the changed `analyze.unfinished`: none found** beyond the small windows in "May follow".
   - By reading: each name is on the disk before its file is touched, and a line cut short brings in no name of a file that is still there.
   - Shown: base and upper runs in turn into one folder, 18 of 20 killed at 0.03 to 1.1 s. No later run was refused, the user's `notes.txt` stayed, and the final output equals an undisturbed one.

**May follow (T0926)**
- The exception has two more small windows. A run stopped while it removes the earlier output: a user's file put under one of those old names counts as written by `analyze`; neither the design's exception nor the docs say so. A run stopped at a file beside `units/`: the design tells this, the docs do not.
- The exception has no row in the case table and no test.
- A manifest edited by hand in both the unit's key and its `file` can still name `units/<anything>.jsonl` or `.cgu.gz` (by reading). The design's "It cannot name another file for removal" is slightly too strong.

Tests, at 41bc7d610: `-p cobaltite-cli --test analyze_output --test line_endings` → 20/20 and 15/15. Not run by me: precheck, `manual_pages`, the other suites. When I looked at 02:41, the task file still had no log, counts or precheck block.
Left on i-066288a22ad88002b: one scratch folder, `/tmp/r0905.W9YEVP`.
Needs: none.
Details: `/tmp/claude-1000/s/124976812947/scratchpad/r0905/probe4.txt` and `/tmp/claude-1000/s/124976812947/scratchpad/r0905/run4.log`.
