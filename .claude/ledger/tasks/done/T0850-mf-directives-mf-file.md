---
id: T0850
title: Micro Focus - directives.mf (from 9.0 on) is executed, not refused; `set` lines of cobopt and COBOPT are told or done
state: merged
priority: high
owner: grammar-engineer
size: M
estimate_h: 0.8
started: 2026-12-27 17:41
actual_min: 88
progress: 100
updated: 2026-12-27 20:22
depends: [T0847]
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0850-directives-mf
branch: t0850-directives-mf
claims: [directives.rs, common_directives.rs, dialects.rs (copy_later, copy_path_folders), cobaltite-api types.rs, cobaltite-project lib.rs, cli main.rs and index_cache.rs, cli tests guide_directives/copybooks/project, options.rs (COPYPATH arm alone, by the PM), mf_directives.rs, cli reading.rs, run.rs, analyze.rs, project.rs, cobaltite-cobol copybooks.rs, is_sql_include_named.rs, tests/built_in_copybooks.rs]
commits: [01c92c18e]
---

## Brief

directives.mf in the folder of the source or above gives directives by file pattern and block (pages in T0847's evidence, docs/evidence/README.md). Cobaltite refuses it where it would count: valid projects of 9.0 and later stop. Execute it by its pages: order against cobol.dir, $SET and the command line, blocks by pattern, MFCROW_DISABLE.
Second: `set NAME=value` lines in cobopt / COBOPT are ignored without a word (COBCPY would change where copybooks are found): do them or say so.

## Time

- 2026-12-27 17:41 → 17:49 grammar-engineer (8 min, stopped by the usage limit)
- 2026-12-27 18:15 → 18:43 grammar-engineer (28 min)
- 2026-12-27 18:50 → 19:14 grammar-engineer (24 min)
- 2026-12-27 19:17 → 19:20 grammar-engineer (4 min)
- 2026-12-27 19:23 → 19:25 grammar-engineer (2 min)
- 2026-12-27 20:00 → 20:22 grammar-engineer (22 min)

## Log

- 2026-12-27 16:46 pm: created from T0847.
- 2026-12-27 17:49 grammar-engineer: pages read: order (yrq1743705125260 9.0, iqb1742952353169 11.0/12.0: cobol.dir, directives.mf, cobopt, COBOPT, command line, $SET; NOCOBOLDIR "anywhere"), folders (syf1742953090009, acq1743705956004: current folder up to @root, then down, last one counts), file (chw1776857187575, cdq1761133693009, tqm1743705955857: # comments, @root, [pattern] case sensitive, one directive a line, ${...}). New, not in reference/: pby1745568686328 "Configurations" of 12.0: directives.CONFIG.mf beside directives.mf, MFCROW_CONFIG a list with commas, applied back to front, names [A-Za-z0-9_].
- 2026-12-27 18:18 grammar-engineer: Configurations is in 11.0 too (pby1745568686328 of both), not in 9.0 and 10.0. Patterns are those of .editorconfig: the page of the VS Code extension (GUID-73AE92B6) tells to follow the editorconfig style and links the specification (0.17.2: *, **, ?, [..], {..}, a pattern with / from the folder of the file, sections top to bottom). Open after the search (Bing, Google, DuckDuckGo, Yahoo! JAPAN, GitHub, forum of Rocket): no @root anywhere, @root after a block, a directive before any block, two directives on a line, a source outside the folder, configurations over several folders: these alone are refused.
- 2026-12-27 18:25 grammar-engineer: `set` lines: 10.2.2.1.1 and .2 of cycobc (SX 4.0 SP2), system-reference-1-39 and -2-78: cob sets the variable; COBCPY is their example. Carried out: COBCPY, MFCROW_*, names in USE"$x" and ${env.x}; COBDIR and COBOPT there are refused unless the environment has the same. Found on the way: COPYPATH on UNIX has colons (mtq1742953117195_1 of 12.0 for UNIX), Cobaltite parted it at semicolons alone; corrected here, as the example of directives.mf writes ${os.ps}. progress 30 (search and design done).
- 2026-12-27 18:43 grammar-engineer: blocked, needs EC2. Code, tests and docs (en, zh, ja) written, nothing compiled, nothing run. Patch: C:/Users/lhttjdr/.cobaltite/patches/T0850.patch (whole diff of the worktree, new file included; not committed).
  Runs, all with --locked --no-fail-fast: `cargo check --workspace --tests` (0 warnings); `-p cobaltite-rules`; `-p cobaltite-grammars`; `-p cobaltite-semantics -p cobaltite-interp`; `-p cobaltite-parser --test speed --test dialects --test issues --test reserved`; `-p cobaltite-project -p cobaltite-backend -p cobaltite-lsp`; `-p cobaltite-cli --bin cobaltite`; `-p cobaltite-cli --test guide_directives --test guide_copybooks --test copybooks --test project --test mf_tabs --test rules --test detect`; `COBALTITE_GOLDEN=full` golden (dialects.rs changed). Then `git add` of common_directives.rs and commit.
- 2026-12-27 19:14 grammar-engineer: answers to the review. Nothing compiled, nothing run; read by eye only.
  1. Both tests corrected: the backtick; the message for a bad name in MFCROW_CONFIG ends with INSTEAD.
  2. `copy_path_parts(list, version, platform)`: colons part on UNIX from 10.0 on, not for 12.0 alone: avm1743378378012_1 of 10.0 and mtq1742953117195_1 of 11.0 and 12.0 have "semicolons (Windows), or colons (UNIX)"; mqm1743705986778_1 of 9.0 has semicolons alone. Elsewhere, and without a platform, a colon is refused. Tests by version and platform.
  3. COPYPATH arm of options.rs uses it: `a::b` and `/a:` are refused as an empty folder.
  4. A second variable on a `set` line is refused where it is read; one which nothing reads stops nothing.
  5. Warning on stderr, once, for run, check, format, analyze, export and find, with the file and the line; not where the folders are equal or COPYPATH leaves COBCPY out. Help of --cobcpy.
  6. Unknown attributes, @root after a block and bad names in MFCROW_CONFIG are refused only where a directive counts for the source; tests for both cases.
  7. Brackets literal by 0.17.2; refused only where the literal reading and the range differ for the source. Evidence corrected; the message for COBOPT with a `$` names double quotes.
  8. omy1763463770907 added to reference/ and S3, with the three COPYPATH pages (sums and row in the worktree).
  9. Tests added at each place.
  Small: spaces and commas in zh and ja; inventory lines of dialects.rs and options.rs (UCB009 and UCB010 were wrong on main too).
  Doubts: `C:\x` and `C:/x` are a drive on every platform, `C:x` on Windows alone (on UNIX `./c:/u` for a folder of one letter); a cobopt which may count is refused where a variable of it is read; MFCROW_CONFIG by `set` is seen. LSP: it does not watch cobol.dir, so directives.mf is not watched either.
  Windows failure of batch 288: `has_pieces` in guide_directives.rs takes `\` and `/` as one, for all four copies of `tells`. The other new tests read for Windows: nothing else found.
  These stop programs which run on main: COPYPATH with a `:` outside UNIX 10.0+ (was one folder); `set COBDIR` or `set COBOPT` in cobopt with another value than the environment; `set COBCPY` with `$`, quotes, a space or a second variable.
  EC2, all with --locked --no-fail-fast: `cargo check --workspace --tests` (0 warnings); `-p cobaltite-rules` (with --test manual_pages); `-p cobaltite-grammars`; `-p cobaltite-semantics -p cobaltite-interp`; `-p cobaltite-parser --test speed --test dialects --test issues --test reserved`; `-p cobaltite-project -p cobaltite-backend -p cobaltite-lsp`; `-p cobaltite-cli --bin cobaltite`; `-p cobaltite-cli --test guide_directives --test guide_copybooks --test copybooks --test project --test mf_tabs --test rules --test detect`; `COBALTITE_GOLDEN=full cargo test --release -p cobaltite-cli --test golden`. Then commit, common_directives.rs included.
- 2026-12-27 19:20 grammar-engineer: answers to the second review. Nothing compiled, nothing run.
  1. The last line `set COBCPY` alone is judged. One which is not told is kept as `Directives.cobcpy_untold` and refused at the COPY (or INCLUDE of OpenESQL) which no folder before COBCPY settles (`Later::untold`, cobaltite-cobol). So not with COPYPATH, COPYSEARCH"RM" (also in $SET), a program without COPY, or a copybook in the folder of the program or a copybook path. A built-in copybook is refused, as COBCPY comes before it. Known limit: where the copybook is found before COBCPY, another extension of COPYEXT in the folder which is not told is not considered.
  2. `set COBDIR` / `set COBOPT` with `$`, quotes or a space: "take the line out, and set COBDIR in the environment alone". COBDIR is compared by the parts of its paths.
  Small: row UCB011 (COPYPATH with `:` on UNIX before 10.0); lines of copybooks.rs and dialects.rs moved.
  Tests: `set_lines_of_cobopt_…` (directives.rs), `copybooks_by_directives_mf_and_cobopt_…` (copybooks.rs), `not_before_folders_which_are_not_told_cycobc` (built_in_copybooks.rs), `files_of_directives_by_version_…` (guide_directives.rs).
  EC2: as in the entry before, and `-p cobaltite-cobol`.
- 2026-12-27 19:25 grammar-engineer: answers to the third review. Nothing compiled, nothing run.
  1. `Later::told` takes, with `PathsOrder::NotKnown`, only what the first folder alone gives; one of a copybook path is refused with the order as the reason, for COPY, INCLUDE of OpenESQL and names with a folder before OC4.1. Each tested with -I in `copybooks_by_directives_mf_and_cobopt_…` (SX4.0SP2, 3.2, RM-EXPANDED). Guide and options.md in en, zh, ja.
  2. The COPYEXT limit is in docs/using/directives.md (en, zh, ja).
  3. java: tested, nothing is written. Graph: tested; it has the copybook as not found (`copybook:?CUSTREC`), without the message: cobaltite-backend/src/lib.rs puts no problem of preprocessing in the unit, for a missing copybook neither.
  EC2: the same list.
- 2026-12-27 20:22 grammar-engineer: EC2: check of the workspace 0 warnings; the listed tests of rules, grammars, cobol, semantics, interp, project, backend, lsp, parser and cli: 140 test binaries or doc tests, 1 failure (copybooks: the test expected the message for a missing directives.mf, but no file had @root, which is told first; expectation corrected, no code changed), then copybooks 12/12. Windows (run only): guide_directives 7/7, cobdir_with_several_folders too. Not run: golden full and NIST (the merge test has them). Committed 01c92c18e; reviewer has passed it, so ready to merge.

- 2026-12-27 21:43 pm: merged with batch 289, main 3d3c97cf4.

## Result

- crates/cobaltite-rules/src/common_directives.rs (new): directives.mf and directives.CONFIG.mf by source; directives.rs: order, NOCOBOLDIR in directives.mf and cobopt, `set` lines, COPYPATH parts.
- The source comes from `ParserSettings.directives_source` (projects, only where a directives.mf is around) or the arguments of the command line; several sources with different directives in one command are an error.
- Behaviour changes: a directives.mf which was refused now counts; `set COBCPY` wins over --cobcpy and `cobcpy`; COPYPATH is parted at `:` on UNIX from 10.0 on and refused with one elsewhere; a warning tells where `set COBCPY` wins.
- reference/: nine new pages, rows and sums in the worktree, copied to S3.

- 2026-12-27 19:11 pm: the Windows failure of batch 288 on GitHub (run 52082446348, cobdir_with_several_folders…, separators in the expected message; test alone) is corrected in this task.

## Notes for others

- T0690: the COPYPATH arm of options.rs is changed here (`copy_path_parts`); leave it as it is when merging.
- The LSP watches neither cobol.dir nor directives.mf (cobaltite-lsp/src/lib.rs); LSP and GUI do not show the warning on `set COBCPY`.
- COPYDIR (new in 11.0) is not supported (T0854).

## Review

- 2026-12-27 18:50 reviewer: **RETURNED**. By reading only (patch T0850.patch = worktree on 07a061646); nothing compiled or run. No compile error found.

Confirmed, to fix:

1. Two new tests fail as written (`crates/cobaltite-rules/src/directives.rs`).
   - 1414 and 1421, `set_lines_of_cobopt_…`: the expected text is `the line ${line}` + backtick, which gives a `$` where the message has a backtick. Write a backtick for the `$`.
   - `configurations_pby1745568686328`: `is_refused(at(version, "debug, 64"), …)` wants the message to end with INSTEAD; the message for a bad name (`common_directives.rs` 178-181) ends with "as debug,64".
2. COPYPATH is parted at `:` for every version and platform (`directives.rs`, `copy_path_parts`). Only mtq1742953117195_1 (12.0, UNIX) has colons; HRCDRHCDIRCQ of every version here, 2.1 to 11.0, has semicolons alone. `MF:8.0` with `COPYPATH(/a:/b)` now takes two folders without a word. Part at `:` where the page has it; elsewhere refuse a colon which is not that of a drive. Tests by version and platform.
3. An empty folder between colons is dropped in silence: `COPYPATH(/a:)`, `COPYPATH(a::b)`, while `;;` is refused (`options.rs` 5393 still parts at `;`). The patch opens this hole, so it cannot merge before the line in options.rs (T0690 has the claim) changes with it, with a test.
4. A second variable on a `set` line is ignored in silence (`variables_of_cob`). system-reference-2-78 has `SET environment-variable=value...`, so several. `set LANG=C COBCPY=/copy`: the name is LANG, nothing is refused, COBCPY is not set, and `options_count` does not see it either. Carry it out, or refuse where a later word sets a variable which is read.
5. `set COBCPY` winning over `--cobcpy` and `cobcpy` is right by the page (`cob` sets the variable, 10.2.2.1.2 of cycobc; "force", system-reference-1-39), but the command does not say so. A cobopt whose line was ignored on main now changes which copybook is read, although `--cobcpy` was given. Warn when both are given and differ, naming the file and the line; add it to the help of `--cobcpy` (`main.rs` 255); test.
6. The guide says a point is refused "only if it matters for your source" (en, zh, ja). Not so for an unknown attribute and for `@root` after a block: `is_root` and the `Attribute` arm refuse before any directive counts. `@root` / `@other` / `[*.psb]` / `NOLIST`, and `@ROOT`, pass on main and now stop. Refuse them only where a directive counts, or correct the guide; test the case where nothing counts.
7. Reasons which the sources contradict:
   - `[a-c]`: the message says the specification does not tell of `-` or `[` in brackets. 0.17.2 does: "Any character inside those brackets is considered literally". Do it literally, or give another reason.
   - Evidence (en, zh, ja): "None tells of quotes, `$` or spaces". 10.2.2.1.2 of cycobc tells that the shell expands `$COBDIR` and `$HOME` in double quotes and not in single ones, and system-reference-1-39 has `set COBCPY=$COBDIR/srclib:$HOME/mylib:` as its example. Open is only what `cob` does with a `$` that reaches it. The message should tell the user of COBOPT to use double quotes.
8. omy1763463770907 (MFCROW_DISABLE of 12.0) is named by a test and its comment, but is in neither `reference/` nor SHA256SUMS. Add the page or drop the name.
9. Refusals without a test at their place: MFCROW_CONFIG set by cobopt to a value with `$`; "something between set and the name"; too many names in braces; `${…}` in a pattern, `[` or `{` not closed (these only in the unit test of `matches`).

Small: zh and ja `options.md`, line of tests: no space between the code and 和 / とほかの, and half-width commas in zh. `docs/unspecified-inventory.tsv`: the lines of dialects.rs move by the patch (UDI002, UCB006 to UCB008).

Doubts, not confirmed as faults:

- `copy_path_parts` takes `c:/u/copy` on UNIX as a drive (a folder `c` and `/u/copy`), and parts `C:copy` on Windows into `C` and `copy`.
- A cobopt in a place which no page settles, or in a COBDIR list, with only `set LIB=…`, is passed over although `USE"$LIB"` or `${env.LIB}` needs it: `options_count` knows five names.
- `has_common_directives_around` does not see MFCROW_CONFIG from a `set` line. It matters only where no directives.mf is around: several sources are then judged by the first one.
- The language server does not watch `directives.mf` (`cobaltite-lsp/src/lib.rs` 324); a change shows only after another watched file changes. cobol.dir is the same on main.

Checked and right: the order cobol.dir, directives.mf, cobopt, COBOPT, command line or project, `$SET` (yrq…, kdj…, iqb…); folders and @root (syf…, acq…, eab…); configurations back to front (pby…); case of patterns; 9.0 comments. The key of the index has the source, MFCROW_CONFIG, MFCROW_DISABLE, `${env.x}` and each file read or looked for. run, compile, java, check, lint go through parse_args; projects, graph and LSP through `settings_for`. The five new pages have rows, and their sums match the files (S3 not checked). en, zh, ja have the same number of changed lines; no task ids, no history. The version table has its row.

### Second review

- 2026-12-27 19:16 reviewer: **RETURNED**, for two small faults in the `set` lines; all else is done. By reading only (patch of 19:14); nothing compiled or run; no compile error found.

The 9 points and the 4 doubts are answered, in the code and with tests at their places; only the watching of directives.mf by the language server is left open, as for cobol.dir. Checked against the pages: colons in COPYPATH (avm1743378378012_1 of 10.0, mtq1742953117195_1 of 11.0 and 12.0; mqm1743705986778_1 of 9.0 has semicolons alone); drives; the empty folder; the warning (once, not with the same folders nor with COPYPATH); unknown attributes, `@root` after a block and names in MFCROW_CONFIG stop only where a directive counts. The nine pages have rows, and the sums match (S3 not checked).

To fix (`crates/cobaltite-rules/src/directives.rs`):

1. `cobcpy_of_cob` (616) returns the error of the first line `set COBCPY` which is not told, also where that line has no effect:
   - a later line sets it: cobopt has `set COBCPY=$HOME/x`, COBOPT has `set COBCPY=/b`. The last one counts (the guide says so, and `set_by_cob` does it), but the command stops;
   - COBCPY is not looked in: with COPYPATH(...) or COPYSEARCH"RM". The warning leaves these out (`Dialect::cobcpy_instead`), the refusal does not.
   Such programs run right on main. Judge the last line alone, and refuse only where COBCPY is looked in. Tests for both.
2. The first remedy for `set COBDIR` and `set COBOPT` (639) does not work for a value with `$`, quotes or a space, as `set COBDIR=$HOME/cobol` or `set COBOPT=-C ANS85`: "set COBOPT to this value in the environment too" is followed, and the line is refused again, as its value is not told (636). Tell there only to take the line out; the guide too (en, zh, ja). `/opt/cobol/` against `/opt/cobol` is refused as well: compare by the parts of the path, as `cobcpy_instead` does.

Small: the colon of COPYPATH on UNIX before 10.0 is a point which no page settles (the evidence says so); it has no row in `docs/unspecified-inventory.tsv`, while UCB009 and UCB010 beside it have.

The three cases which stop programs that run on main:

| Case | Silently wrong on main? | Does the message tell what to write? |
| --- | --- | --- |
| COPYPATH with `:` | Windows: yes, one folder with a name which cannot be. No platform, from 10.0 on: yes if it is UNIX. UNIX before 10.0: not shown; the page has semicolons alone, so one folder may be right | yes: `;`, quotes, or the platform |
| `set COBDIR`, `set COBOPT` with another value | not shown: the line was ignored without a word, and no page tells what `cob` does | yes, but see 2 |
| `set COBCPY` with `$`, quotes, a space, a second variable | yes where the line counts; no in the cases of 1 | yes: folders themselves, a line of its own, `--cobcpy`; double quotes for COBOPT |

`has_pieces` in guide_directives.rs: as strict as before but for `\` and `/` being one. The pieces, their order, the exit code and the output looked at are the same in all four copies. It answers the Windows failure; that it passes there is not shown.

For the next look the change of these two places is enough.

### Third review

- 2026-12-27 19:23 reviewer: **RETURNED**, for one silent acceptance and one limit which is not told. By reading only (patch of 19:20); nothing compiled or run. The two faults of the second review are fixed.

To fix:

1. `Later::told` (`cobaltite-cobol/src/copybooks.rs`) takes any file found outside the built-in folders, also where the order of the copybook paths and COBCPY is not known (`PathsOrder::NotKnown`): versions before 2.1, and COPYSEARCH"RM-EXPANDED" in each version. `copy_later` empties `folders`, so both readings of `arranged` are the same and `agreed` has nothing to compare. Case: `--dialect MF:<before 2.1>` for UNIX, or RM-EXPANDED, with `-I c2` (has CUSTREC) and COBOPT `set COBCPY=$HOME/c1`: c2 is taken without a word. With `set COBCPY=/…/c1`, which has another CUSTREC, the same is refused (UCB006, UCB007). With NotKnown, only a file of the first folder may be taken; one of a copybook path is refused. The same goes for INCLUDE of OpenESQL and for names with a folder before OC4.1. Tests: both cases with `-I` (the test of RM-EXPANDED has none, that of `-I c2` has only the latest version). The guide says "no folder before those of COBCPY": say what holds for these two (en, zh, ja).
2. The limit about COPYEXT is only in the log: neither a message nor the docs tell it. Case: UNIX without COPYEXT (none, .cbl, .cpy), CUSTREC.cpy next to the program, CUSTREC.cbl in the folder of COBCPY: refused as "both candidates" where the folder is told (UCB001), taken in silence where it is not. Write it beside "It stops a COPY only where …" in `docs/using/directives.md` (en, zh, ja).

Asked, and right by reading:

- Commands: the refusal is a problem of preprocessing, the same way as UCB001 and a missing copybook. The COPY stays unexpanded; check, lint, graph and the LSP give the message, as a warning, so check does not fail by it alone, as for a missing copybook. The test at its place is by `run` alone (COPY and INCLUDE); java, compile, lint, graph and LSP have none for this message. Without expansion of copybooks the graph has the COPY without a path and without the reason, as for the other refusals of the search.
- Incremental graph: the key has COBDIR, COBOPT, the text of cobopt, and the folders and files looked at, as the search goes on before the refusal. A corrected line gives another key.
- Ordinary search: unchanged; without such a line `told` gives back what was found, and `copy_later` the same folders.
