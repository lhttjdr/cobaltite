---
id: T0926
title: Commands that write over files of the user - java, export, probe, coverage, format, desktop
short: 其他命令覆盖用户文件
state: ready-to-merge
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0926-overwrite
branch: t0926-overwrite
depends: [T0905]
claims: []
size: S
estimate_h: 2.5
progress: 95
commits: [928489f7d, 8e35597bd]
actual_min: 62
---

## Brief
Points 3, 4 and 6 of "Review 1" in tasks/T0905-*.md: `java -o src` writes over the user's `A.java`; `export`, `probe`, `coverage report --format html` likewise; `coverage merge`, `coverage dump`, `format` and the save commands of the desktop application are not looked at yet; `-o copy/REC.cpy` over a copybook that was read; `analyze --program <mistyped>` removes the earlier output before the name is checked. The rule of design/analyze-output.md for every command: nothing is written over that the command did not write itself, unless the user says so. Repeated runs into one folder go on.

## Cases

`design/cases/written-files.tsv` (WRF-001 …), and AOF-024, AOF-025 in `design/cases/analyze-output.tsv`; rule and decisions in `design/written-files.md`.

## Time

- 2026-12-29 02:42 → 02:48
- 2026-12-29 03:33 → 04:06
- 2026-12-29 04:08 → 04:30

## Log

- One rule for all commands in `apps/cobaltite-cli/src/targets.rs` (`checked`, `marked`, `write`); compiled programs have the same check in `crates/cobaltite-native/src/coverage.rs`.
- `analyze --program` analyses in a temporary folder first; the earlier output goes only once the program is found.
- "May follow" of Review 2 of T0905: exception told in full in design and docs (en, zh, ja), row AOF-025 with a test, the sentence on the manifest corrected.
- Uncommitted in the worktree. Nothing was compiled or run, not even `cargo check`: no machine was named.
- To run: `-p cobaltite-cli --test written_files --test analyze_output --test graph --test coverage --test unit_test --test compile --test check_for --test input --test format --test format_encoding --test guide_strict --test line_endings --test project`, `-p cobaltite-native`, docs tests (`docs_contents`, `manual_pages`), precheck.

- 03:34 branch fast-forwarded to 247fa695b (T0889), changes stashed and put back; conflicts only in the docs indexes (union) and `analyze-output.tsv`. Rows have 12 columns; AOF-021 `graph` is `n/a`.
- 03:34 `cobaltite test --coverage` looks at the file of coverage before the first test case; tests for it and `coverage jacoco` (WRF-028, WRF-029).
- 03:34 machine i-0a94cfdbb3aaaaa7b until 05:50.

## Result

Commit 928489f7d on 247fa695b.

- Tests (tree of the commit): 27 test files and the unit tests of `cobaltite-cli`, `cobaltite-native`, and `design_cases`, `every_form`, `manual_pages` of `cobaltite-rules`: 657 passed, 0 failed, 2 ignored (ArcadeDB). `jacoco_report_maps_to_the_cobol` skipped: no javac or JaCoCo on the machine.
- Precheck against 247fa695b: ok (commit, text, check, clippy, rules 40, tests 41 passed).
- Not run: golden, NIST, Oracle, MQ, Windows, macOS.
- Not yet: `java --classes` lets javac replace an `X.class` unchecked; a report or table edited by hand is written over (design/written-files.md, Known limits).

Review 1, points 1 to 3 and the two of "May follow": 8e35597bd.

- 1: `Made::Index`; `export` and `find` check the file of `--index`, the sources and the tables together before indexing (WRF-030 to WRF-034).
- 2: guide in en, zh, ja: `java --classes` in the table, section "What is not noticed"; a class file without a Java source of cobaltite beside it is refused before anything is written (WRF-036, WRF-037, WRF-041).
- 3: WRF-035. "May follow": hard links (WRF-038), temporary folder of `test` (WRF-039), `f0.html` (WRF-040). Owner, room in the temporary folder, hard links on Windows: Known limits. No row yet: two Java classes of one name.
- Related suites 298 passed, 0 failed, 2 ignored (ArcadeDB); then `written_files` 16/16; JaCoCo test skipped.

## Added by the PM

From T0905 (read, not tried): `run --coverage` and `coverage jacoco` write over a JSON file that is no coverage file; compiled programs replace any such file; `parse -o <folder>` writes two sources of one name to one XML file.

From "Review 2" of T0905, "May follow": two small windows of the exception, a row and a test for it, one sentence of the design.

## Review 1 (RETURN)

T0926 review of 928489f7d on 247fa695b: **RETURN**. Points 1 to 3 before the merge. Read only; only point 1 was tried.
1. **A file of the user is lost: `export`/`find --index <file>`** (`apps/cobaltite-cli/src/project.rs:27,51`, `index_cache.rs:59-78`). `Kept::load` says "not an index which this program wrote", then `save` replaces the file. Tried with main's `target/debug/cobaltite` (the commit does not touch `index_cache.rs`): `export --project p -o out --index notes.txt`, and with `--index p/b.cbl`, a source of the project. Both exit 0, both files are now the index. By reading, it is also written before the check at `project.rs:223`, so a refused `export` says "Nothing was written" after the loss; the test helper skips `.cobaltite` (`written_files.rs:61`).
   - To do: refuse a non-empty file which is no index, or one that is a source, before anything is written. Add a row, tests for `export` and `find`, and design and guide (en, zh, ja). Name `.cobaltite/` and `.cobaltite-analyze/` there too.
2. **The two known limits are only in `design/written-files.md`.** All three guides say every other file is refused (`docs/using/written-files.md:7`), which is wrong for `X.class` with `java --classes`; that option is not in the table. Nor do they say that hand edits in a CSV, XML, HTML or test report are lost. State both in en, zh, ja.
3. **A new refusal has no row and no test**: "this is a folder, not a file" (`targets.rs:88`).

**May follow**
- `targets::write` renames a new file into place, so `format` on a hard-linked source cuts the link, and the owner can change (by reading; a rename does this). Write in place if there is more than one link, or tell it in the design.
- `written_files.rs:221` uses counts without programs, so `f0.html` is never written there: test a second run and a user's `f0.html`. Two Java classes of one name have no row either.
- `analyze --program` now puts its unit files in the system's temporary folder, all units if no source has the name: a small tmpfs may fill up. `test --compiled/--java` still takes and removes an existing `cobaltite-test-<pid>` (`unit_test.rs:595`).
**Held, by reading:** the other writers listed in the brief check before they write; I found no repeated run, also with other options, that is refused; symbolic links, dangling ones too; names by case on Windows and macOS; exit codes as in the guide; en, zh and ja agree. Not run by me: tests, precheck, Windows, macOS.
Proposed line for `cases.md`: "Every option that names a file (`--index`, `--coverage=`), not only `-o`: is a file of the user there written over, and is it written before a later refusal?"

## Review 2 (PASS)

T0926 second review, 928489f7d..8e35597bd (the tip moved from 6f9bae65b; only one punctuation mark in the zh and ja guides differs): **PASS**, on condition that the precheck of 8e35597bd is ok; I have not seen its counts. By reading only; I ran nothing this time.
1. **`--index`: closed.** `export` and `find` check the file, the program sources and the five tables together, before anything is indexed or written (`project.rs:27-35`). A source, also an empty one, is refused, and so is text or JSON that is no index; an index of another version is taken. A refused table no longer leaves an index behind. Rows WRF-030 to 034, with tests for both commands.
2. **Limits: closed.** The guide has a section "What is not noticed" in en, zh and ja. `java --classes` now also refuses a class file without its Java source of cobaltite beside it (`java.rs:172`).
3. **Folder refusal: closed**, WRF-035, tried with seven commands.

**The guide tells what stops now:** `--index` and `--classes` are in the table in all three languages, with the message for a foreign file, the exit status and what to do. After an upgrade, old Java classes are to be removed together with their `.class` files.
**Nothing found broken:** the names and headers of the tables are unchanged, hard links are written in place, and `test` makes its own temporary folder.

**To confirm before the batch:** WRF-037 and the class-file part of WRF-041 return early with "Skipped: no javac", and the first test run had no javac. If the machine still has none, a second `java --classes` run into one folder was never executed. Run `written_files -- --nocapture` once with javac and look for `Skipped`.

**May follow**
- The index is still saved by its own rename (`index_cache.rs:77`), not by `targets::write`: a symbolic or hard link given to `--index` is replaced or cut. No text of the user is lost, but design step 3 says "A link stays".
- The guide does not quote the new messages for a class file, a folder, or a file which is read.
- Two Java classes of one name still have no row.
