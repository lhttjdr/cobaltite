---
id: T0746
title: Pro*COBOL - read the configuration file (CONFIG=) and the system configuration file
state: merged
priority: high
owner: procobol-engineer
size: M
estimate_h: 1.2
actual_min: 90
progress: 100
depends: []
commits: [eaa0dcc42]
---

## Brief

CONFIG= is refused (`crates/cobaltite-rules/src/oracle.rs` 904), so the options of such a file have to be repeated by hand. The guide describes the file, its order against the command line and EXEC ORACLE, and forbids nesting (26, 14.8.8; 10.2, 14-4). Read it, by release, in every command that takes Pro*COBOL options and in the project file. Also: the error text "--project is only for ..." (`apps/cobaltite-cli/src/main.rs` 1194) leaves out `test`.

## Time
- 2026-12-26 19:54 → 2026-12-26 20:08 12 min procobol-engineer (T0746 and T0753 in one session, split by estimate)
- 2026-12-26 20:17 → 2026-12-26 20:25 9 min procobol-engineer (with the search record of T0753)
- 2026-12-26 20:32 → 2026-12-26 20:38 6 min procobol-engineer
- 2026-12-26 21:08 → 2026-12-26 21:11 4 min procobol-engineer (user guide, with T0753)
- 2026-12-27 00:45 → 2026-12-27 01:44 59 min procobol-engineer (T0746 and T0753, box; about 20 of them waiting for the Oracle slot)

## Log

- 2026-12-26 19:29 pm: found while T0730 was written; confirmed in the current code.

- 2026-12-26 20:08 procobol-engineer: code, tests and docs (en, zh, ja) written; nothing compiled, no test run. Uncommitted in koopa-rs-t0722-openesql-options, branch t0746-procobol-config on e4592bf00. Patch C:/Users/lhttjdr/.cobaltite/patches/T0746.patch (T0746 and T0753 together, with the new files).
- 2026-12-26 20:25 procobol-engineer: all points of the review written, nothing compiled, no test run. Patch T0746.patch refreshed.
  1. export, find, analyze and the ids of run --coverage take --precompiler-option (Workspace::with_precompiler_options); one test per command; java, compile and test added to the --project loop of input.rs.
  2. sql_include.rs same_member: the same bytes, or a built-in file and one of precomp/public. Tested with two precomp/public folders, equal and different; the message names both files.
  3. ORACLE_HOME removed for the child in Place::run and in compile, copybooks, format, json, lint, project, scan, unit_test; the unit tests of cobaltite-project and of the CLI do not read it. Left alone: oracle.rs, oracle_sjis.rs and native/mod.rs, where the client of a database may need it.
  4. A refused option names file:line, found by leaving out the options of the files one after the other; tested with two files.
  5. Done, not "not yet": Workspace::refresh compares the files which the settings were found from and starts the index again; the language server also watches *.cfg. Test of the key of the index and of refresh. This also covers cobol.dir and rule files, which were stale the same way.
  6. README sentence, procob folder of Precompilers 26, and the older manuals and web search of T0753 in evidence/sql.md (en, zh, ja).
- 2026-12-26 20:38 procobol-engineer: the points of the second review written, nothing compiled, no test run. T0746.patch refreshed (51 files).
  1. inputs.rs keeps the bytes which were read (all of them where they differed) for the files settings are found from: configuration files, cobol.dir, cobopt, files of DIRECTIVES, rule files. Workspace::noting_files compares these.
  2. Workspace::settings_of_text records for open programs. After a restart each open document of the project is analysed again, also one saved together with the .cfg or which is no program of it.
  3. ORACLE_HOME removed in graph.rs, environment_encoding.rs and Editor::new of server.rs.
  4. tests/oracle_home/mod.rs: the command of oracle.rs and oracle_sjis.rs panics where ORACLE_HOME has pcbcfg.cfg or pcccob.cfg.
- 2026-12-26 21:11 procobol-engineer: user guide (en, zh, ja): new section "With ORACLE_HOME set" in procobol-options.md, linked from input/README.md and databases.md; openesql.md has the message and an example for a number into PIC X (T0753). Code unchanged; T0746.patch refreshed.
- 2026-12-27 01:44 procobol-engineer: compiled, tested, committed eaa0dcc42 on branch t0746-procobol-config (worktree t0722-openesql-options). The tests showed one defect: cobaltite_backend::session::oracle took the options before ParserSettings::refused was looked at, so in export, find, analyze and the language server a configuration file which cannot be read was told as "CONFIG can be entered only on the command line". Fixed there (oracle() and the order in Session::parse). Corrected tests: the note on assumed rules of --dialect MF, -o of export, --input of sql.

- 2026-12-27 02:55 pm: merged with batch 283, main d97682a06.

## Result

Committed eaa0dcc42, all tests green: check 0 warnings; the list below; ODBC; Oracle 102+14+54+9 at both character sets. All 18 new tests seen by name as passed.

Written:
- cobaltite-rules/src/oracle_config.rs: system file (8.0 on: precomp/admin/pcbcfg.cfg; 1.8: procob/pcccob.cfg, or precomp/admin on Windows) below ORACLE_HOME, then the file of CONFIG=, below all other options (26, 14.3.1). Used by the CLI without a project and by every project setting, so Java gets the resolved options.
- Refused with file and mostly line: unreadable file, CONFIG in a file, a line which is no NAME=VALUE (comments too), a second option on a line, options refused anyway.
- sql_include.rs: with INCLUDE= at two levels a standard file (precomp/public or built-in) is the same member in each reading, as pcbcfg.cfg names that folder.
- The --project message names test. format --project now takes --precompiler-option, which it ignored.

Behaviour change to know: with ORACLE_HOME set and a pcbcfg.cfg there, its options now count. The file which Oracle ships on Windows has COMP-5=, refused as COMP5 is, so every Pro*COBOL program is refused there until the line is removed or ORACLE_HOME unset. The message names the file; the docs say so.

EC2, name t0722-openesql-options (make /dev/shm/w/t0722-openesql-options and the link ~/standard-85/w/t0722-openesql-options first), also for T0753:
1. cargo check --locked --workspace --tests
2. cargo test --locked --no-fail-fast -p cobaltite-rules -p cobaltite-project -p cobaltite-parser (hashes.tsv should not change; manual_pages is in it)
3. cargo test --locked --no-fail-fast -p cobaltite-description --lib
4. cargo test --locked --no-fail-fast -p cobaltite-interp --test sql --test cobsql
5. cargo test --locked --no-fail-fast -p cobaltite-java --test sql
6. cargo test --locked --no-fail-fast -p cobaltite-cli --bins --test input --test rules --test format --test project --test compile --test copybooks --test json --test lint --test scan --test unit_test --test graph
6b. cargo test --locked --no-fail-fast -p cobaltite-backend --test project; and -p cobaltite-lsp -p cobaltite-core
6c. cargo test --locked --no-fail-fast -p cobaltite-cli --features oracle --test oracle --test oracle_sjis (without a database: compiles both, runs the test of the guard); the suites themselves with tools/oracle-test.sh in the batch
7. bash tools/odbc-test.sh --no-fail-fast

New tests, to be seen by name as passed: levels_by_14_3_1_and_14_3_2, system_file_by_release, lines_of_a_file, pro_cobol_configuration_file_14_8_8, system_configuration_file_of_pro_cobol_14_4_3, pro_cobol_configuration_files_14_3_1_14_4_3_14_8_8, pro_cobol_standard_files_of_the_system_configuration_guid_29fe45d4, refused_option_of_one_of_two_files_14_3_1, an_edited_configuration_file_starts_the_index_again_14_8_8, contents_as_they_were_read, a_configuration_file_written_while_it_is_read_14_8_8, directives_and_rules_written_while_they_are_read_hhbuchcomp09, a_configuration_file_of_an_open_program_14_8_8, a_system_configuration_file_stops_the_tests_14_4_3, index_key_has_the_configuration_file_of_pro_cobol_14_8_8, export_takes_precompiler_options_14_8_8, find_takes_precompiler_options_14_8_8, analyze_takes_precompiler_options_14_8_8.

The desktop application (its own crate) calls Workspace::jobs and refresh, whose signatures did not change.

- 2026-12-26 20:09 pm: written, not compiled; review started, tests in the next EC2 round (batch 283).

### Review

2026-12-26 20:16 reviewer: RETURN (working tree on e4592bf00; read only, nothing compiled or run; no compile error seen).

To fix:
1. export, find and analyze with --project ignore --precompiler-option, so CONFIG= too, without a message: apps/cobaltite-cli/src/project.rs:23 and analyze.rs:1242 take `workspace.jobs`, which is `settings_for` (crates/cobaltite-project/src/workspace.rs:185). `export --project . --precompiler-option CONFIG=none.cfg` succeeds. Older than this change, but the brief wants every command, and docs/using/input/procobol-options.md:104 claims it. Pass the options on or refuse them; add the three, java, compile and test to the loops of the CLI test (input.rs), which leave them out with --project.
2. crates/cobaltite-parser/src/preprocessing/sql_include.rs:125 and :136 (`is_standard`): any two files below any `precomp/public` count as the same. With pcbcfg.cfg naming /19c/precomp/public and INCLUDE=/11.2/precomp/public on the command line, the member of 19c is taken silently, though the other two readings give that of 11.2; a file of the user in such a folder too. Accept it only if one of the two is built-in or both have the same bytes; test two homes with different files.
3. Tests depend on ORACLE_HOME of the tester: `Place::run` (apps/cobaltite-cli/tests/input.rs:22), the other CLI tests with --sql oracle, and pro_cobol_configuration_file_14_8_8 and its neighbours (crates/cobaltite-project/src/tests.rs), which read it in the process. With a pcbcfg.cfg there they get other options, or all fail on its COMP-5=. An empty ORACLE_HOME counts as none (oracle_config.rs:40), so one setting for all tests would do, if the Oracle client of the database tests does not need it.
4. A refused option of a file is told without its line: oracle_config.rs:64-65 gives "(with the options of A and B)", with both files not even which one. If an option outside the files is wrong too, the error of the file, which comes first, is told without any file (:66). Check each option of a file by itself where it is read, with file:line; lines_of_a_file has only the name for comp.cfg and wrong.cfg.

Smaller:
5. No test that the key of the index changes with the file. The code is right: the resolved options are in the settings, which key_of hashes (index_cache.rs:125), so export, find and analyze are not stale. The language server and the desktop application are: `Workspace::refresh` compares only cobaltite.toml and changed sources, and the language server does not watch .cfg, so an edited configuration file leaves their index old until a restart.
6. docs/dialects/compatibility/README.md:524: "is refused for plain Pro*COBOL too (...), not of COBSQL" is no sentence any more.
7. The Developer's Guide of the Precompilers 26 puts pcbcfg.cfg in $ORACLE_HOME/procob (running-Oracle-precompilers.html, Table 6-2 and the text after it), against precomp/admin of the Programmer's Guides. Taking the latter is reasonable, but a file in procob is passed over silently; docs/evidence/sql.md should name the difference.

Right, by reading: the order system file, CONFIG=, PREPROCESS(cobsql), project, command line, EXEC ORACLE, and the file by release; run, check, lint, ir, sql, java, compile, test and format take it through settings_with or parse_args, and Java gets the resolved options.
- 2026-12-26 20:17 pm: review RETURN, 4 points and smaller ones; fixes sent to the author, code only.
- 2026-12-26 20:30 pm: fixes written; re-review started.

2026-12-26 20:31: RETURN (second round; T0746.patch against e4592bf00, by reading only, no test run). The four points and the smaller ones are fixed, except leftovers of point 3 (below).

Confirmed by reading:

1. `crates/cobaltite-project/src/workspace.rs:208-221` (`jobs`): the content for the comparison is read after the settings of all programs were found, not when they were read. Scenario: an editor truncates and rewrites pcbcfg.cfg; the settings are taken from the half-written file, the whole content is there when `fs::read` runs. `settings_from` then holds the new content, the next `refresh` sees no change, and the index silently keeps the wrong options until the file is edited again. Fix: keep the bytes which were actually read, or treat a file written after the start of `jobs` as changed (as `unchanged_since` of index_cache.rs).
2. Language server, open programs: `settings_from` is filled only by `jobs`, for programs in `todo`. An open document is analysed with `settings_of_text` and leaves `todo` (`apps/cobaltite-lsp/src/projects.rs:171, 203, 240`). If all programs using a .cfg are open (or CONFIG= was newly written into an open one), an edit of the .cfg is not noticed and the diagnostics stay old; `depends_on` (`analysis.rs:297`) knows only copybooks. This contradicts the sentence of procobol-options.md that the language server makes the index again when a .cfg in the project changes. Record the files there too, with a test with an open program.

Refresh, what holds: a missing or half-written file which is followed by another event recovers; a refused setting is told per program, so the loss is not silent. No restart loop found: missing equals missing, the comparison is by content, indexing writes no watched file. Until the recovery the index and the executed results are cleared (a mistake in cobaltite.toml keeps the last good state, one in a .cfg does not): acceptable, but executed SQL is lost.

Tests and ORACLE_HOME:

- `oracle.rs:31` and `oracle_sjis.rs` (188, 273, 276, 647, 715, 775, 829) run the command with the inherited environment: yes, a pcbcfg.cfg of the tester changes them (COMP-5= stops them with a message; MODE= or INCLUDE= can change them without one). ORACLE_HOME is needed there: stop with a clear message if the system file exists, or say so in `tools/oracle-test.sh`.
- `native/mod.rs` only uses the path: not affected.
- Missed: `apps/cobaltite-cli/tests/graph.rs` (:31 and other calls; its project has sql = "oracle"), `crates/cobaltite-project/tests/environment_encoding.rs:33` and `apps/cobaltite-lsp/tests/server.rs:363-394` (P(cobsql) in process; `cfg!(test)` of the library is false in integration tests).

Note, no change needed: the language server watches only *.cfg, so an edited cobol.dir or rule file restarts its index at the next watched event, not at once; the desktop application watches the whole project. The docs say this for configuration files elsewhere or with another extension.
- 2026-12-26 20:31 pm: second review RETURN: 3 leftovers and a guard for the Oracle tests; sent to the author.

2026-12-26 20:39: PASS (third look; T0746.patch of 20:38 against e4592bf00, only points 1 to 3, the Oracle guard and what they changed; by reading, nothing compiled or run; no compile error seen).

- Point 1 fixed: `inputs::read` and `is_file` keep the bytes at the moment of reading, all of them where a file was read twice with others; `noting_files` compares with these, and the settings cache tells them again. pcbcfg.cfg, CONFIG=, cobol.dir, cobopt, DIRECTIVES files and rule files are read through them. Tested for a half-written file, one which changes between two programs, cobol.dir and a rule file.
- Point 2 fixed: `Workspace::settings_of_text` notes the files too, so a .cfg used only by open programs is seen. Tested in the server with the program open, and with program and .cfg changed together.
- Point 3 fixed: graph.rs, environment_encoding.rs and server.rs remove ORACLE_HOME.
- Oracle guard: every start of the command in oracle.rs and oracle_sjis.rs goes through `oracle_home::cobaltite`, which stops with the file and what to do; tested without a database.
- Restart: each open document of the project is analysed once more, after the pause and interruptible by the editor. No loop: the notes are emptied at the restart, a file seen with two contents gives one restart, and an analysis writes no watched file. No diagnostics lost: the old ones stay until the new ones are published, and the calls between programs are checked again when the index is complete.

Doubt, no change needed: the thread of the index reads directives and rule files again later than `jobs`. A file which is whole in `jobs`, half when the thread reads it, and afterwards the same as at first is not noticed. That needs a rewrite with the same content within that time.

To run: cobaltite-core (inputs), cobaltite-project, cobaltite-rules, cobaltite-lsp --test server, cobaltite-cli --test graph, project, input, and oracle and oracle_sjis with the database.
- 2026-12-26 20:40 pm: third review PASS; waits for the next EC2 round.
- 2026-12-26 21:08 pm: user guide and message additions sent to the author.
- 2026-12-26 21:12 pm: guide accepted; code reviewed earlier (PASS); waits for the EC2 round.
- 2026-12-27 00:45 pm: box up; compile, test, commit.
- 2026-12-27 01:45 pm: committed, ODBC and Oracle green; short review of session.rs.

2026-12-27 01:45: PASS (commit eaa0dcc42, only `crates/cobaltite-backend/src/session.rs` and the corrected tests in input.rs and project.rs; by reading, nothing run).

- No program which is accepted behaves differently without a configuration file or with ORACLE_HOME unset: the new check in `oracle` acts only on settings with `refused`, which `options` and `rules` refused before too, and `options` sets no state, so its place before `oracle` changes no result.
- Only the message can differ, for a program which is refused either way: with two mistakes at once (such as a bad line ending or tab setting and a wrong option of Pro*COBOL) `Session::parse` now tells that of `options` first.
- Tests: the changes give commands the `--input` or `-o` they need, so that they reach the configuration file; no refusal is weakened. The PREPROCESS(cobsql) case still pins exit code and output, but no longer that stderr is empty.
- 2026-12-27 01:45 pm: PASS.
