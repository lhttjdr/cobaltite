---
id: T1068
title: COPY, REPLACE and directives - invalid code accepted, check silent
short: COPY/REPLACE：非法写法未报
state: merged
priority: high
size: S
estimate_h: 4
owner: grammar-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1068-invalid-forms
branch: t1068-invalid-forms
depends: [T0895]
claims: [crates/cobaltite-cobol, crates/cobaltite-semantics]
progress: 100
batch: 296
---

## Brief

From the audit T0895 (tasks/T0895-*.md, defects by severity; its case table in the worktree koopa-rs-t0895-audit-copy-replace). About 15 rows of invalid code accepted, and 4 things which run refuses while check is silent. Do the 4 of check first.

## Cases

`design/cases/copy-replace.tsv` in the worktree (programs in `apps/cobaltite-cli/tests/source_cases.json`): 21 defect rows now expected to hold, about 26 new rows. The table is written in the state expected from the run; no row has run yet.

## Log

- 2026-12-29: code, tests, design page, guides (en, zh, ja) and compatibility rows written on c0e4fd871, uncommitted. Nothing built or tested: no machine; only the syntax check of rustfmt.
- Order done: `GOBACK. END PROGRAM X.` on one line (places.rs), what run refuses and check did not tell (parser.rs), then the invalid forms.
- `crates/cobaltite-parser/tests/micro_focus.rs`: the test of the `$` lines expected no message; it now expects the text of `$DISPLAY`, which is told (HRLHLHCOMP0K).

From the reviews of T1066/T1067: MIF-037 ($IF in a copybook, $END in the source) is accepted without a word (unsettled); `at_dummy_operand` (replacing.rs, the colon of `(1:2)`) is not limited to MF: GC by cobc 3.2, others by golden; RPL-019 to 021 and SRF-043 to 045 are defects.
- 2026-12-29 11:43 The points of review 1 and T1073, T1096 are written in this one tree (uncommitted, not built, only the syntax check of rustfmt):
  - `_` and `#` (Micro Focus) are parts of a word where text-words are counted, split and matched: `is_sign_of_name` in both `replacing.rs`. Rows CPR-058 to 065, RPL-028 to 031.
  - 322 characters in REPLACE (RPL-032 to 035, CPR-066); free format by release, an indented `*>` exempt (SRF-052 to 058).
  - MIF-037 `ok`, with MIF-045 to 048 for cases 2 to 5; the message on a COPY which is left out; search in docs/evidence/micro-focus.md.
  - `>>WHEN` and AS PARAMETER with BINLIT (ISC-050 to 053), kof1742953057980 cited.
  - T1073 rows are CPR-056 and 057, T1096 rows MIF-042 to 044; `name` in Directives.kg takes `_` and `-`.
  - Guides (en, zh, ja) with tests: `signs_of_a_word_…`, `lengths_…` (guide_replace.rs), `if_and_end_in_two_texts_…` and `booleans_…` (guide_directives.rs).
  - No row yet for `#1st`: a name since batch 294, not in this base; add it after the join.
- 2026-12-29 11:46 Measured with cobc and read, tree not touched: see Notes for others, `_` and `:TAG:`.
- 2026-12-29 11:50 Decision of the PM: the colon is a text-word of its own, `:TAG:` is three, in this tree, in all dialects; to start after the second reading. Prepared, tree not touched: 36 rows with programs, `/tmp/claude-1000/s/124976812947/scratchpad/t1068/rows3.py <tree>` appends them (MF, IBM, GnuCOBOL; COPY and REPLACE; ids are given when it runs). cobc 3.2.0 gives the expected result for the program of each.
  - Code to change: `at_dummy_operand` and `building_dummy_operand` in cobaltite-parser `replacing.rs` go; a hyphen after a digit (`:N1-T:`) is then held by `word_goes_on` alone.
  - `refused_operand` is called for MF only. `LEADING ==:TAG:==` has to stop in the others too (IBM: "partial-word-1 consists of one text word", 6.5 pdf pp. 733, 743; cobc: syntax error), so its rule on the count needs a call and a page for each dialect.
  - Tests which must stay green: `ibm_replaces_parts_of_words_in_parentheses_lr_6_4_p_694`, `micro_focus_replaces_parts_of_words_between_separators` (parser issues.rs), DIFFERENCES_COPIED (interp, Java programs.rs), `a_tag_between_colons_is_one_text_word_hrlhlhglos01` (guide_replace.rs: its name is wrong then).
- 2026-12-29 12:06 Review 2 and the colon written, not built. 145452925 is merged into the tree without a commit (MERGE_HEAD), T1068, T1073 and T1096 on top, all in the index. Patch: `~/.cobaltite/scratch-moved/t1068/after-join.patch` (against 145452925). rustfmt reads each changed file; the table and its programs agree (322 rows, 317 programs); `precheck.py text` on an unreferenced commit of the index tells one thing, see Result.
- 2026-12-29 12:22 The two points of the last review are written, not built. (1) `ReplaceTrailing` takes a part with colons over its text-words (`reads_rest_of_part`, replacing.rs); rows CPR-089, CPR-090, RPL-057, RPL-058, tests `parts_of_words_with_colons_of_rm` (conditions.rs) and `leading_and_trailing_with_colons` (replacing.rs). The old binary gives the expected results of the four rows and of the five programs of the first test. (2) execution.md en, zh, ja: `:TAG:` is compared as three text-words; the table names the dialects which take such a part. 326 rows and 321 programs agree; rustfmt reads both files; the text part of precheck has the one known finding (program_area.rs:892). Patch written anew: `~/.cobaltite/scratch-moved/t1068/after-join.patch` (against 145452925).
- Notes: `TRAILING ==(TAG)==` is not replaced in RM, as before, while `LEADING ==(TAG)==` is. The COPY pages of the RM/COBOL 12 Language Reference (pdf 60 on) have neither LEADING nor TRAILING; we take them for RM.
- 2026-12-29 13:20 Committed: 08e2b16cd, a merge of c0e4fd871 and 145452925 with T1068, T1073 and T1096. Precheck against 145452925: all ok but the text rule (program_area.rs:892, reached by rows SRF-008, 043 to 045, 047, 048). Golden full on that commit: 510 of 510 and 459 of 459 files, 0 differ. The run found wrong tests (SRF-004 had text in area A, CPR-053 its message, three programs of conditions.rs, editions of 14 rows) and new questions for the dialect by name, which are now properties in cobaltite-grammars.
- Note: the page MAiFIN4xY6iPJGWv~M5oZA is cited in the rows, the guide and the evidence, but is not in `reference/`.
- 2026-12-29 13:27 Merge of 4876a5bf6 resolved in the worktree, being tested. CONSTANT(NAME(1)) was written on both sides: main's stays (grammar, `constant_of_directive`, `in_parentheses_together`), `named_values` uses it. PROBE67 of moved-floats is PROBE69.
- 2026-12-29 13:27 The page MAiFIN4xY6iPJGWv~M5oZA answers 404. The same title and sentence are on tzq1742952433174 (visualcobolvs_ug_120, read at docs-be.rocketsoftware.com): now in `reference/` with README row, sources.tsv and SHA256SUMS, in S3, and cited in place of the other everywhere.
- 2026-12-29 13:27 dialects.rs and T0691 ask nothing twice. `OperandRules` is a property (`Dialect::operand_rules`). The test `dialect_questions` now finds `match` too; the 10 other places, which stay: main.rs `storage_of` (2) and the rules of `--dialect`, backend session.rs, and texts with pages in ir calls.rs, conditions.rs (3), national.rs, strings.rs.
- 2026-12-29 14:02 Do not take cc95a50db nor 08e2b16cd: both have red tests which the named runs did not have. (1) The limit of 256 bytes for a line of free format stops programs which compile.rs writes (2 tests; on 08e2b16cd too), as are `diagrams` and `dialects` with the text of $DISPLAY (corrected). (2) By the merge: COMPUTE of a COMP-1/COMP-2 item alone was refused as UAR001, a wrong refusal, as the batch has new nodes for bitwise operators in the tree (`float_alone`); corrected. DAT-195 and DAT-284 run right now. All of -cli, -java, -ir, -lint, -description is running.
- PM: 295 is frozen without T1068, T1073 and T1096; first into 296. The run on i-0b8a0116242c19232 ends, no other one today; then the final commit of 295 is merged once.
- 2026-12-29 14:35 Run of -cli, -java, -ir, -lint, -description on cc95a50db with the four corrected files: RED, 2216 passed, 38 failed in 10 test binaries of -cli; nothing committed. Log: ~/.cobaltite/scratch-moved/t1068/run-m7.log. The corrections are in the worktree, not committed. By cause:
  - 23 (input 22, json 1): "may depend on rules which are only assumed: run.moved-floats". The rule came with 145452925 and is `assumed` for IBM (IBM-run.toml:173); it is told for programs without any floating item. To do: ask for it only where a floating item is moved, or find the page.
  - 9 (two_runs 7, table_cases, file_cases FILES-197 and maybe 3 other rows): programs of the tests have lines over 256 bytes. In compile.rs corrected (`in_short_lines`), passes now.
  - 2 (arithmetic_cases): COMPUTE of a COMP-1/COMP-2 item alone still refused as UAR001. A wrong refusal. Adding the bitwise nodes to `float_alone` did not cure it; the cause is open.
  - 1 data_cases: DAT-284 runs in run and compiled, not in Java and check; row corrected after the run, not tested.
  - 1 unit_test `every_jvm_is_started_without_a_performance_file`: names arithmetic_cases.rs:335.
  - 1 format `kept_lines_run_the_same`, case `directives`: $IF in the middle of a statement, nothing kept or said. 1 scan: tests/scan/check.txt has another line 296. Both not looked at.
- 2026-12-29 14:37 By reading only, nothing compiled or run; patch ~/.cobaltite/patches/batch296/t1068-on-cc95a50db.patch, on cc95a50db, also uncommitted in the worktree:
  - UAR001: the operand of an expression is now below a node `identifierAtom`, which `float_alone` did not know. 216478e63 has the node in the list, so the batch has not the fault; the same line is taken here.
  - Line limit, right by HRLHLHINTR01U008: the 4 rows of file_cases (FILES-197, IXF-042, IXF-103, IXF-103b), table-256 to 258 and the programs of two_runs and compile are written in shorter lines (tests/short_lines).
  - `kept_lines_run_the_same`: `$IF 1 = 2` is refused rightly, HRLHLHCOMP0N has a constant there; the test compares K of $SET CONSTANT.
  - scan: `check` tells now EXEC SQL in a copybook of COPY (GUID-0499C071), rightly; the error paragraphs of the corpus are members of EXEC SQL INCLUDE. Whether check.txt stays as it is shows the run.
  - every_jvm: -XX:-UsePerfData in arithmetic_cases.rs, as in the batch.
  - docs/using/replace.md (en, zh, ja): "Long lines in free format", test a_long_line_of_free_format_is_refused_hrlhlhintr01u008.
- 2026-12-29 16:02 main 71a5ff7b3 taken in, not committed (MERGE_HEAD stays in the worktree), nothing compiled. Result as patch on main: ~/.cobaltite/patches/batch296/t1068-on-main-71a5ff7b3.patch (tree 7d305b600). Conflicts: docs/evidence/micro-focus.md (union), compile.rs (both `mod` lines), DAT-195 and DAT-284 in data_cases.txt and data-descriptions.tsv (main's; both files now equal main). Every line which one side added since both merge bases is in the result, but for DAT-195 and the 2 places of compile.rs changed on purpose. Tests of 12-30: ~/.cobaltite/patches/batch296/t1068-tests-12-30.txt.
- 2026-12-29 16:47 The two refusals of continuation lines (program_area.rs:892) have a test of their whole message and line: `continuation_lines_with_area_a_or_a_parted_prefix_hrlhlhcpro01u070` in input.rs, not compiled or run. The two messages stand whole in the source, their words unchanged. Patch on refs/join296/20-fixes: ~/.cobaltite/patches/batch296/t1068-program-area-tests.patch.

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).

## Time

- 2026-12-29 11:11 to 11:26
- 2026-12-29 11:27 to 11:31 (paper only: common run, three open points)
- 2026-12-29 11:32 to 11:32 (paper only: programs for MIF-037)
- 2026-12-29 11:35 to 11:43
- 2026-12-29 11:44 to 11:46
- 2026-12-29 11:47 to 11:50 (rows for the colon)
- 2026-12-29 11:51 to 12:06 (review 2, colon, join)
- 2026-12-29 12:07 to 12:22 (two points of the last review; part of it reading for T1114)
- 2026-12-29 12:25 to 13:20 (the common run; about half of it waiting for a place)
- 2026-12-29 13:21 to 14:35 (merge of 4876a5bf6; most of it waiting for runs)

## Result

Commit 08e2b16cd. The common run below stood for 103031575, c0e4fd871, T1068, T1073 and T1096.

### The common run

One tree: the worktree `koopa-rs-t1068-invalid-forms`: c0e4fd871 (on 103031575) with 145452925 merged in, not committed, and T1068, T1073 and T1096 on top, not committed. None of the commands below has been tried in this form.

After a green run: the merge commit has to be green as well, so commit the whole tree as the merge (`git commit` with MERGE_HEAD), naming T1068, T1073 and T1096. Single commits for each would need a split, with a build of each.

`precheck.py text` (base 145452925): one finding, `program_area.rs`, "not supported: {why} (HRLHLHCPRO01U070)". The message is put together from other texts, and rows drive a program to each: area A SRF-008 and 047, prefix and quote on two lines SRF-043 to 045 and 048.

The run (W = `/home/demo/Workspaces/koopa-rs-t1068-invalid-forms`, R = `/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh <machine> $W`; each output into a file of its own):

```
E='export KOOPA_JAVA=$HOME/koopa COBALTITE_COBC=$HOME/standard-85/cobc/usr/bin/cobc LD_LIBRARY_PATH=$HOME/standard-85/cobc/usr/lib:$LD_LIBRARY_PATH;'
# 1 check: ends the run if it is red
$R "$E cargo check --locked --workspace --tests --examples"
# 2 the related suites
$R "$E cargo test --locked --no-fail-fast -p cobaltite-core -p cobaltite-cobol -p cobaltite-grammars -p cobaltite-parser -p cobaltite-rules -p cobaltite-semantics -p cobaltite-backend -p cobaltite-interp;
    cargo test --locked --no-fail-fast -p cobaltite-cli --test source_cases --test conditions --test copybooks --test copy_positions --test guide_replace --test guide_directives --test guide_copybooks --test input --test json --test unspecified;
    cargo test --locked --no-fail-fast -p cobaltite-rules --test design_cases --test manual_pages;
    cargo test --locked --no-fail-fast -p cobaltite-java --test unspecified --test micro_focus --test programs"
# 3 golden full (grammar and parser changed)
$R "$E export COBALTITE_GOLDEN=full CARGO_TARGET_DIR=\$HOME/t/release;
    cargo test --locked --release --no-fail-fast -p cobaltite-cli --test golden -- --nocapture"
# 4 the programs of the changed tests in the three ways
$R "$E COBALTITE_THREE_WAYS=/conditions.rs::,/guide_replace.rs::,/guide_directives.rs::,/copybooks.rs:: cargo test --locked --no-fail-fast -p cobaltite-cli --test three_ways -- --nocapture"
# 5 after the commit
$R 'tools/dev/precheck.sh 145452925'
```

- Read each output with `grep -nE 'test result|FAILED|panicked|^error|^warning|overflow|signal|Skipped|_exit='`; the exit code is that of the last command only.
- Order: 1, then 2; the table is corrected from 2; then 3 and 4; commits (T1068, T1073, T1096); 5 last, as its first step fails with uncommitted files.
- NIST and the full three_ways run on the merged tree of the batch, not here.
- 4 takes programs from the Rust code of the tests; those of `source_cases.json` are not among them and run with `run` only.

### The three open points, settled on paper

Written in the code, with rows, guides and design; not built.

| Point | Conclusion | Pages |
| --- | --- | --- |
| A text-word over 322 characters in REPLACE | Refuse it, in both operands: "A text-word within pseudo-text must be between 1 and 322 characters long". Said for REPLACE only: the page of COPY has no such rule, so COPY REPLACING stays as it is | HRLHLHCOMP03 (Enterprise Developer 2.1 en; 14 Japanese editions up to 11.0), lhcomp03 (Server Express 4.0 SP1 to 5.1), COBOL for UNIX HP MPE/iX 5.0 (`language-reference-71.htm`). All 36 local copies of the page have the number |
| The 250 characters | Variable format: done already (`VARIABLE_LAST_COLUMN`, refused for MF), and right for every release, 12.0 too. Free format: "250 single-byte or 125 double-byte characters" up to 2.3, "256 bytes ... UTF8" from 3.0 on. So `check_long_line` needs the release: before 3.0 (level 19) 250, a single-byte character counted as 1 and a double-byte one as 2; from 3.0 on and without a release 256, as now | HRLHLHINTR01U999, OBGYGeKWSP4ZyaeXvNcpBQ (12.0); HRLHLHINTR01U008 (2.1 en: 250; 3.0 to 11.0 ja: 256), qEqyn_rdUHZxTI1S~ofKyA (12.0) |
| MIF-037: `$IF` in a copybook, `$END` in the source | Accepted, as it is now. My reading of two rules together, not a sentence about this case: the compilation "is logically equivalent to the processing of all COPY statements before the processing of the resultant compilation group", the text "logically replacing the entire COPY statement"; and `$END` ends "the innermost $IF". The rule that all parts are in one text is on the pages of `>>IF` and `>>EVALUATE` only | HRLHLHCOMP02 (Enterprise Developer 2.1 en, Visual COBOL 7.0 en), HRLHLHCOMP0M, HRLHLHCOMP0N, GUID-FA468BC8 |

As planned before the review (all written now):

- 322: `refused_operand` in `replacing.rs`, for `PhrasesOf::Replace`; rows at 322 (taken) and 323 (refused) for each operand, and 323 in COPY REPLACING (taken); guide row; the limit goes out of "Known limits". The quotation marks of a literal count: a text-word is a literal "with the quotation marks at both ends" (HRLHLHGLOS01 of Visual COBOL 11.0 ja, translated).
- 250: rows for free format at 250 and 251 with `MF:VC-2.3` and at 256 and 257 with `MF:VC-3.0`, one with a double-byte character; the line on 2.1 in `design/copy-replace.md` and the guide row change.
- MIF-037: the four programs below.

#### Programs for MIF-037

On paper: not run. "Expected" follows from the pages; the last column is what I read in `check_block` and `open` of `conditional_compilation.rs` (one stack of blocks for all texts; the rule of one text leaves out `$` directives).

`a.cbl`, for 1 and 2 (1 has the `$SET` line, 2 has not):

```
      $SET CONSTANT V"1"
       PROGRAM-ID. A.
       PROCEDURE DIVISION.
           COPY D.
           DISPLAY "a".
      $else
           DISPLAY "e".
      $end
           DISPLAY "b".
           GOBACK.
```

`D.cpy`: `      $if V DEFINED`

`a.cbl`, for 3 and 4 (3 has the `$SET` line, 4 has not):

```
      $SET CONSTANT V"1"
       PROGRAM-ID. A.
       PROCEDURE DIVISION.
      $if V DEFINED
           DISPLAY "a".
           COPY E.
           DISPLAY "b".
           GOBACK.
```

`E.cpy`: `      $end`

| | Case | Expected | Why | The code, as read |
| --- | --- | --- | --- | --- |
| 1 | `$IF` in the copybook holds, `$ELSE` and `$END` in the source | `a`, `b` | the copied line stands in the place of COPY (HRLHLHCOMP02), `$END` ends the innermost `$IF` (HRLHLHCOMP0M) | the same |
| 2 | the same, `$IF` does not hold | `e`, `b` | the same; the lines after the COPY are left out up to `$ELSE` (HRLHLHCOMP0N, HRLHLHCOMP0L) | the same |
| 3 | `$IF` in the source holds, `$END` in the copybook | `a`, `b` | as 1 | the same |
| 4 | the same, `$IF` does not hold | refused, "it has no $END" | the COPY is itself a line which is ignored (HRLHLHCOMP0N), so its `$END` is not read | the same |

Case 4 shows the limit of the reading: with "all COPY statements before" taken word for word, `$END` would be seen there and `b` shown, and the missing copybook of a branch not taken (MIF-020) would be an error. The page of `$IF` ("COBOL source lines are ignored") is taken for the lines which are left out, that of COPY for the others. No page settles 4 by itself; refusing executes nothing. For the reviewer.

What was searched for MIF-037 (for `docs/evidence`):

- Local: the pages of COPY, `$IF`, `$ELSE`, `$END` in all editions with them; the messages of Visual COBOL 12.0 (COBCH0650 "No matching $IF - ignored", COBCH0767 "$END-IF expected"), which name no copybook.
- Examples: `$IF` in the pages of Visual COBOL 12.0, Server Express 4.0 SP2 and Net Express 5.1 (jrs1742953058751, elf1742952514882, fnw1742952544182, pvx1742953323680, scs1742952179007, dijaco, mgnewf, opparw and others), and `copybooks/c2.cpy` of Personal COBOL 1.1: each block shown begins and ends in one text, so none settles it.
- Web, English, Japanese and Chinese: Yahoo! JAPAN answered, with hits that lead to pages held here or say nothing of it. Bing gave no usable hits, DuckDuckGo an error page, Google no results page (not gone around). So the web part rests on one engine.

## Notes for others

- `_` in GnuCOBOL, measured with cobc 3.2.0 (`-E`; default, ibm, mf, cobol2014; COPY and REPLACE alike): `==W==` leaves `W_A` and `A_W`, `LEADING ==WS_==` and `TRAILING ==_A==` match, `==1==` leaves `1ST-A` and `1_A`. As in the tree.
- `REPLACING ==TAG==` against `:TAG:` is right, not a wrong result: the colon is a separator and `TAG` a text-word of its own.
  - Micro Focus: HRLHLHCLANU904 (ED 2.1 en, VC 11.0 ja; vtv1742953018188 of VC 12.0), HRLHLHGLOS01 (VC 11.0 ja). IBM: Enterprise COBOL 6.4 and 6.5 Language Reference, COPY (6.5: pdf p. 735 en, 729 ja; 6.4: pdf p. 721: TAG is a standalone operand as the colons are separators). ISO: FCD 1989:2001 and CD 2009, "Text-words", rule 1. cobc: `:X:`.
  - Written in the tree for every dialect: `==:TAG==` gives `X:`, `==:==` gives `XTAGX`, and `LEADING ==:TAG:==` is refused for MF, IBM and GC. Other dialects have no rule about the number of text-words after LEADING and TRAILING.
  - Open: `::` is two colons here, so `==:==` matches in `A::B`, as cobc does (`AXXB`); the page of Micro Focus excludes the invocation operator. Under Known limits in design/copy-replace.md.
- The check for a COPY or REPLACE left in the text is not needed in crates/cobaltite-backend/src/parser.rs: `session.rs` takes `PreprocessingParser`, which is `CobolParser` with the check, whenever preprocessing is on; `GrammarParser` runs only without it, where no COPY or REPLACE is done and `CobolParser` does not check either.

The corrected rows count: last review of tasks/T0895-*.md (points 1 to 7, 13 to 17, 21 add or change defects).

## Review 1 (RETURN)

**T1068: RETURN. T1073: RETURN. T1096: RETURN.** By reading, plus small trials with main's older binary. Nothing here has been built. I saw no compile error in either diff.

**T1068, holds it up**
1. **Valid code refused: `LEADING ==WS_== BY ==LS_==`.** `_` is a SEPARATOR token (cobaltite-core separation.rs; cobaltite-grammars/src/base.rs `is_cobol_word_part`), so `count_of_text_words` (replacing.rs) counts `WS` and `_` as two text-words. It joins only `-`. Main runs this program and shows `w`. The same goes for `==WS_A==`, `==_X==` and an underscore in partial-word-2. Underscore is a letter of a COBOL word (HRLHLHCLANU005). Correct the splitting itself, see 2; rows for `WS_`, `_X`, `WS_A` in COPY and REPLACE.
2. **Same cause, wrong text without a word (on main; missed before, T0895/T1067):** `COPY W REPLACING ==W== BY ==V==` changes `W_A` to `V_A`. `W_A` is one text-word and must not match. T1068 does not touch it. Correct it here, or make it a task at high priority.
3. **Guide says something false.** replace.md (en, zh, ja) exempts comments from the 256 bytes, but `check_long_line` exempts only a `*` or `/` in column 1. An indented `*> ...` line over 256 bytes, which runs on main, would be refused. Exempt it, or change the guide; add a row.

**T1068, the three points settled on paper**
- **MIF-037: settled, no point to register.** `$END` ends "the innermost $IF" (HRLHLHCOMP0M), and copied text replaces the COPY (HRLHLHCOMP02). The one-text rule is only on the pages of `>>IF` and `>>EVALUATE`. Cases 1 to 3 follow.
- **Case 4 is settled too, with no conflict.** `$IF` leaves parts of the source "not included in the compilation" and its lines "are ignored" (HRLHLHCOMP0N). A COPY there is not part of what is compiled, so its `$END` is never read. MIF-020 rests on the same rule.
  - Its message should add that a COPY in the text left out is not read, else "has no $END" misleads.
  - Add case 5: as 4, with a second `$end` in the source. That one closes the block, and nothing is told.
  - Change the row from `unsettled`, call it our reading of these pages, and put the search into docs/evidence.
- **322 characters:** agreed, REPLACE only (HRLHLHCOMP03).
- **250 characters:** agreed. I checked 2.1 en (250) and 3.0 ja (256), not 2.3.

**T1068, notes**
- BINLIT: the page says it for 11.0 en (YG_KLQcp4_rj44fxtt1Gug) and 12.0 (kof1742953057980; cite it). `>>EVALUATE TRUE` with `>>WHEN V`, and `DEFINE V(TRUE)` with `AS PARAMETER`, stop too: no row, not in the guide.
- Pages checked and right: area A, `X"` `N"` `G"` `H"` on one line, operands of COPY and REPLACE, one REPLACING in nested COPY, `$DISPLAY`, SITE-2 (Pro*COBOL 18 ja: digit first or a dash is an error, underscore allowed).
- `not_done` in parser.rs works for every dialect, not only MF. Read golden full for that.
- The changed rows say `ok` or `refused` and `yes` though none has run. Do not commit the table before the run.

**T1073, holds it up**
4. **`REPLACING pid BY "z"` still changes `#pid`.** Main gives `#"z" "z"`, "not understood", so a valid program is refused. The patch changes only the grammar of the operand, not the matching. CPR-046 hides it: `#pid BY pid` comes first and takes the word, so its text "# is a part of the word" is not shown. Make `#` part of the text-word for MF, and add a row with `pid BY ...` alone, also for `==pid==` and REPLACE.
- Note: `#1st`, a name since T1057 (batch294), is not in this base. Add a row after the join.

**T1096, holds it up**
5. **MIF-040 cannot hold.** It expects 2024 from `$set CONSTANT EXP_DATE (2024)`, the page's own example. The rule `name` in Directives.kg:682 takes no `_`, and the patch leaves it so. Main says "EXP_DATE is not defined". Take `_` into the name.
- HRCDRHCDIR24 (11.0 ja) does say that name and value can be in parentheses together, and refusing it for DEFINE is right. The correction in build.rs for names whose letters are in CONSTANT is right: main fails on `CONSTANT A(5)`.

**Not checked:** zh and ja texts in full; Java; all tests, golden full, precheck. The ids MIF-039 to 041 and CPR-045, 046 need a check against T1068 at the join, as its author says.

**Proposed line for cases.md:** "Words with `_`, `#` or a digit first, in every rule that counts, splits or matches words: they are several tokens here."

## Review 2 (RETURN)

T1068 RETURN (two small points), T1073 PASS, T1096 PASS. I read /home/demo/Workspaces/koopa-rs-t1068-invalid-forms (uncommitted, on c0e4fd871). Nothing of this tree was compiled or run. I ran only cobc 3.2 and the old `cobaltite` binary of 00:53 from the main checkout. `:TAG:` was left out, as you said.

**T1068: RETURN**

1. **The `_` rule also changes programs of IBM, GC and RM, and nobody is told** (new; crates/cobaltite-cobol/src/sources/replacing.rs `is_sign_of_name`, and its use in crates/cobaltite-parser/src/preprocessing/replacing.rs).
   - Program: `01 W_A PIC X VALUE "a". 01 V_A PIC X VALUE "v".`, then `REPLACE ==W== BY ==V==. DISPLAY W_A.`
   - The old binary shows `v` with `--dialect GC`, `IBM`, `RM` and `MF`. By the new code it is `a` in all four.
   - `A_W` shows the same in GC and IBM. By reading, so does `TRAILING ==W==` or `==A==` when it meets only a part of such a name.
   - The new result is right for GC. `cobc -E` leaves `W_A`, `_W`, `W_`, `A_W_B` and `W-_W` alone for `==W== BY ==V==`, also with `-std=ibm`, `mf`, `acu` and `rm`. It replaces `LEADING ==WS_==`, `TRAILING ==_W==` and `==W_A==`. The author's "not measured with cobc" can go.
   - `#` stays Micro Focus only, which also fits: cobc makes `V#A` of `W#A`.
   - Missing in the docs: docs/using/replace.md:55 is a page "(Micro Focus)" and cites only MF pages. docs/dialects/compatibility/execution.md:240, for all dialects, speaks only of the hyphen. Add old and new there in en, zh and ja, with an IBM page for `_` in a word. I did not find that page in a short search.
   - Missing in the tests: none of the 274 cases in source_cases.json has a GC or IBM option, and the new tests use MF only. Add one test each for GC and IBM.

2. **After the join, `check` will refuse a valid literal** (crates/cobaltite-semantics/src/resolve.rs, `hexadecimal_literal`).
   - It reports any odd number of digits as a sure error.
   - f01c9be8a, which is in 145452925 but not in this base, lets MF have an odd number (`odd-hexadecimal-digits`, HRLHLHCLANU014F001 of ED 2.1).
   - `DISPLAY X"123"` would then run, while `check` calls it "not a hexadecimal literal". ACU also takes an odd number there.
   - Use `hexadecimal_bytes` with `OddDigits::of` when joining, and add a `check` row for an odd literal.

**The five points of review 1, all answered in the code**
- 1: `WS_`, `_X`, `WS_A` count as one text-word (CPR-058, 059, 061; RPL-028, 030).
- 2: `W` no longer matches in `W_A` (CPR-060, RPL-029), apart from the gap above.
- 3: an indented `*>` is exempt, and the limit is 250 before 3.0 and 256 from 3.0 or without a release (SRF-052 to 058).
- 4 (T1073): `pid` leaves `#pid` alone (CPR-057, 063, 064; RPL-031). The joined word `#qid` parses, as `cobolWord` takes a single WORD token.
- 5 (T1096): `name` takes `_` and `-`. The example of the page is MIF-043, `CONSTANT(N(3))` is MIF-042, and the refusal is MIF-044.

The paper points are answered too: 322 characters, `$IF` and `$END` in two texts, `>>WHEN` and AS PARAMETER with BINLIT.

**Compile errors:** none found by reading. I checked the changed signatures and their callers, the borrows in `settings` and `refused_operand`, and the imports.

**Notes, not holding up**
- `joined_tags` (parser replacing.rs:618): with `LEADING ==W==` on `WS_A`, the rest `S` has no tags, so the new word keeps SEPARATOR. I found no wrong result from it, only a wrong category in crates/cobaltite-backend/src/convert.rs.
- crates/cobaltite-backend/src/parser.rs did not get the check for a COPY or REPLACE left in the text, which `CobolParser` has.
- The rows marked ok/yes are expectations until the tree has run.
- The `#1st` row for T1073 is still to be added after the join.

T1062: not reviewed, as you gave it to another agent.

## Review 3 (RETURN)

**T1033: PASS. T0992 corrections: PASS. T1068: RETURN, two small points.**
None of the three trees has been compiled or run. I read the diffs and made small trials with the old `cobaltite` binary (T1033's grammar loaded with `--grammars`) and with cobc 3.2.

**T1068: RETURN** (/home/demo/Workspaces/koopa-rs-t1068-invalid-forms)

1. **`TRAILING ==:TAG:==` no longer replaces in RM, ACU, ISO and FUJITSU, and nothing tells it.**
   - Place: crates/cobaltite-parser/src/preprocessing/replacing.rs:845 (`ReplaceTrailing`). It reads one text-word, now only `:`, and `rest_of_word` adds text only after a hyphen, so `:TAG:` never matches. `ReplaceLeading` (line 758) collects several text-words and still matches.
   - Program: `REPLACE TRAILING ==:TAG:== BY ==AB==.`, `01 WS-:TAG: PIC X VALUE "t".`, `DISPLAY WS-AB`. The old binary shows `t` with `--dialect RM`. ACU, ISO and FUJITSU also replace it, tried with `--rules MF`.
   - By reading, the new code leaves `WS-:TAG:` in the text. The old binary, given that text, says only "WS-AB is not defined", which does not name the cause.
   - The table in docs/dialects/compatibility/execution.md:265 names only GnuCOBOL, IBM and Micro Focus as changed. The task file says the other dialects have no such rule.
   - Correct it either way: let `ReplaceTrailing` match several text-words as `ReplaceLeading` does, or refuse both for these dialects with a source and put them in the table. Add an RM test for LEADING and TRAILING; there is none now.

2. **The guide contradicts itself about `:TAG:`.** docs/dialects/compatibility/execution.md:250-254 still says "it is part of the word". The paragraph right after it says a colon is a text-word of its own. zh and ja say the same, both at line 197. Correct all three.

**Your question about the common `:TAG:` forms: same result in every dialect, by reading.**
- `==:TAG:==` and `==TAG==` against `:TAG:-X`, `WS-:TAG:`, `WS-:TAG:-X` and `:TAG:_X` replace as before. Empty text after BY and `:N1-T:` do too. cobc gives the same for the forms I ran; I did not run `:N1-T:`.
- What changes is `==:TAG==`, `==TAG:==`, `==:==`, and LEADING or TRAILING with colons. The guide tells these except for point 1.
- Refusing `LEADING ==:TAG:==` is right for MF (HRLHLHCOMP02: one text-word), IBM 6.5 and GC (cobc: syntax error).
- My two earlier points are answered: `_` for GC and IBM has tests and docs, and `check` takes odd hexadecimal digits as `run` does (LIT-031).
- Note: `==:TAG:==` now also matches `: TAG :` with spaces, as in cobc. No row shows it.
- I read the replacing part, its callers, the `check` change and the related docs and rows. I did not read the rest of the 13,896-line patch again.

**T1033: PASS** (/home/demo/Workspaces/koopa-rs-t1033-setter)
- **Old programs:** 900 COBOL files give the same `batch` results with the old and the new grammar, for MF, IBM and GC.
- **SETTER:** after a GETTER with its own PROCEDURE DIVISION it now parses, with and without the last period.
- **Colons with subscripts:** `TT(1)::E(2)` and `G::E(1 2)` now parse in all the statements you listed, and `E(1 2)` parses as before.
- **Versions:** the test has 13 forms taken at level 23 and refused at 22 (MINrWe_o30Xc_kMAiR6GUg).
- **run, compiled, Java:** equal by reading, as all three use the same IR.
- **Notes:**
  - That level test has no ADD CORR, ALLOCATE or FREE.
  - `check` without `--for run` does not look at the type of such an operand in COMPUTE and INSPECT TALLYING; the author says so.
  - The diagram overview may need regenerating.

**T0992 corrections: PASS** (/home/demo/Workspaces/koopa-rs-join-t1002)
- Comment entries, NOTE and picture strings are left out of the `#` rule. The guides tell `a#` apart in en, zh and ja. The IDENTIFIERLEN reason is given only where the cut makes the difference, with six tests.
- Note: NOTE has no test of its own; for MF, `run` refuses the statement anyway.

**Proposed line for cases.md:** "A change of how text-words are split: try matching, LEADING and TRAILING each, in a dialect without an operand rule too (RM)."

## Review 4 (PASS)

08e2b16cd (T1068, T1073, T1096), second look at the product code: PASS. No dialect, release or level gets another answer than before.

By reading only, nothing compiled or run. I compared every file under `src/` and `kg/` of the commit (32 files) with the reviewed tree (`after-join.patch` applied to 145452925). Only five differ: `cobaltite-grammars/src/dialects.rs`, `cobaltite-parser/src/{parser,tokens}.rs`, `cobaltite-parser/src/preprocessing/copy_include.rs`, `cobaltite-backend/src/parser.rs`.

Confirmed:
- **Conditions:** the four new properties (`dialects.rs:859-877`) have the same conditions as the places they replace. Three are `name == "MF"`; `has_no_copy_in_comment_entries` is `name == "MF" && !word_directives.osvs`, word for word the old one.
- **Releases and levels:** neither the old nor the new conditions ask for one, so `MF:VC-x`, `MF:SX-x`, `MF:LEVEL-n`, IBM and ISO versions answer as before.
- **No dialect:** still false at all callers (`is_some_and` is kept). `RenameNames` (`copy_include.rs:692`) still takes the dialect that is there.
- **Same dialect object:** each caller asks the same one as before (`self.dialect`, `opts.dialect`, `dialect`), so nothing moved between `strict` and `dialect`.
- **Split variable:** `micro_focus` in `tokens.rs` became `joins_literals` and `words_of_micro_focus`. Both equal the old value, and each goes to the right place.

Notes, neither holds the commit up:
1. `tokens.rs:157`: `Replace::of_micro_focus` gets `has_text_words_of_micro_focus()`, but it also switches the rules for comment-entries and for the end of REPLACE (`replace.rs:71`). The result is right today; it would go wrong only if that property were changed for another dialect. Marks: C 0 (wording), M 1, R 0, G 1, U 2.
2. `preprocessing/replacing.rs:134`: `OperandRules::of(d.name)` still asks for the dialect by name, in a `match` with "MF", "IBM" and "GC". The `dialect_questions` test does not see it, because it looks for `== "MF"`, `!= "MF"`, `matches!(d.name, "` and `"MF:`. The answers are unchanged from the reviewed tree. A property in `dialects.rs` would fit the rule. Marks: C 0 (no effect on results), M 2 (the test misses any such `match`), R 0, G 2, U 2.
