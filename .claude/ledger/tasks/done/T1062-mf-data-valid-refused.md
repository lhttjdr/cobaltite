---
id: T1062
title: Data descriptions - valid forms refused
short: 数据描述：合法写法被拒
state: merged
priority: high
size: S
estimate_h: 6
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1003-295
branch: t1003-295 (T1003, T0917, T1062, on b294-fix-rest f8c6d4dc7: merge bc23307db, then 14c878a8b)
depends: [T0917]
claims: [crates/cobaltite-semantics (data, level 78), crates/cobaltite-ir]
progress: 100
batch: 295
---

## Brief

From the audit T0917 (tasks/T0917-*.md, defects with pages; rows in design/cases/data-descriptions.tsv of its worktree). About 30 rows. First: level 78 LENGTH/START OF a qualified or subscripted name, USAGE of a group with nonnumeric items, an item after a variable table, VALUE without PICTURE, level 88 of COMP-1. Also the message 'the length of X is not known' for unsupported usages (about 14 rows): it must name the usage and say not yet.

## Log
- 2026-12-29 11:25: code written, NOT COMPILED, not committed: worktree koopa-rs-t1062-295 (staged), copy ~/.cobaltite/patches/batch295/t1062.patch, on t1003-t0917-on-13602f916.patch.
  - Written, no longer defect rows: DAT-028, 031 (FLOAT-SHORT, FLOAT-LONG), 051 (nonnumeric items in a COMP or COMP-3 group), 130 (RENAMES of a level 66, from level 11), 173 (88 of COMP-1), 188 (no PICTURE, from level 12), 195 (the item after the table), 203, 206, 207, 298, 299, 303 (level 78). New rows 362 to 366. The message names the usage or clause (261 to 263, 267, 278 to 281).
  - 361 and the whole group of 195 (now 362) are unsettled, not refused by mistake: HRLHLHPDF40F has two rules for the length.
  - Left: 156 to 160 (table VALUE FROM), 152, 153 (external floating-point), 196 and 310 (Java), 252, 260 and 353 (ANY LENGTH), 067 to 070, 077 and 268 (USAGE BIT compiled and Java), 284; and the rows of program-structure.tsv. 166 and 167 (SET TO FALSE) come with T0928 and T1004.
  - On a machine: hashes.tsv, the diagram overview (Cobol.kg changed), golden full, semantics, interp, cli data_cases.

- 2026-12-29 11:45: joined tree /home/demo/Workspaces/koopa-rs-t1003-295, branch t1003-295 on 13602f916: T1003 ce7ae7d83, T0917 145452925, T1062 99a19be37. Copies: ~/.cobaltite/patches/batch295/joined. NOT COMPILED since 11:18 (T1062: never); the grammar was loaded with --grammars by the binary of 00:53 and parses the new forms. The commits are made before the machine, as the PM asked.
  - More rows done: DAT-156 to 160, 252; STR-002, 003, 039, 046, 047, 129, 137, 138. The state ok and the ways "yes" in the tables are expected, not measured: correct them from the run.
  - DAT-088 is no point: 40N counts only unused positions between the boundaries which delimit the item itself, none here; the FILLER of CLANU936 is before it. State ok, docs/evidence/micro-focus.md#mf-sync-redefined.
  - DAT-361 is no point: GUID-C0AA0079 tells that nested DEPENDING ON needs ODOSLIDE. Refused. DAT-327 (the elements of such a table, executed without ODOSLIDE) does not fit that page: to be decided with T1063.
  - DAT-362: point UDT069, refused at every level, as no value is recorded; docs/evidence/micro-focus.md#mf-group-with-items-after-odo.
  - Left, still state defect: STR-059, 060, 095 and DAT-284 (use ebcdic_order and INITIALIZE TO VALUE of T1049, 8635004dc, which is not in this base); STR-165, 166 (ADDRESS OF PROGRAM: NULL if the program is missing needs a new form of Address::Program in the four back ends); STR-189 (CHAIN with CHAINING), 197, 198 (EXEC of a text-name), 044, 045 (functions, T0966); compiled or Java only: DAT-077, 196, 268, 310, STR-062, 088, 110 to 112, 134, 201; DAT-152, 153 (external floating-point), 260, 353 (ANY LENGTH), 067 to 070 (no page tells the size).
- 2026-12-29 11:58: Review 1 answered in 22171cf94 (tree koopa-rs-t1003-295; patch 0004 of joined). NOT COMPILED.
  - Point 1: `micro_focus_has_function` (mf_has, "not known" for the levels 13 to 15). `function_without_word` keeps returning an undeclared name, so that the message is "Micro Focus ... does not have" and not a general one; a declared one never gets there.
  - Point 2: tests for item, condition, index, constant, procedure, file, mnemonic name, alphabet, class and a nested program; files and the others are refused now too.
  - Notes: execution.md (en, zh, ja), the sentence on older versions. DAT-327: with T1063.
- Commands for the machine, in this order, in the joined tree:
  1. `cargo check --locked --workspace --tests` (0 warnings)
  2. generated files: `COBALTITE_WRITE_UNSPECIFIED=1 cargo test --locked -p cobaltite-java --test unspecified`; `COBALTITE_WRITE_OPTIONS_DUMP=1 cargo test --locked -p cobaltite-rules --lib options_do_what_they_did`; `COBALTITE_WRITE_OVERVIEW=1 cargo test --locked -p cobaltite-parser --test diagrams syntax_diagram_overview`; copy back crates/cobaltite-java/src/Unspecified.java, the options dump, docs/{,zh/,ja/}dialects/syntax-diagrams{.md,/} and amend
  3. `cargo test --locked --no-fail-fast -p cobaltite-cli --test data_cases --test arithmetic_cases --test strings_cases --test control_cases --test check_for --test json --test unspecified --test three_ways --test compile`
  4. `cargo test --locked --no-fail-fast -p cobaltite-rules -p cobaltite-grammars -p cobaltite-parser -p cobaltite-runtime -p cobaltite-semantics -p cobaltite-ir -p cobaltite-interp -p cobaltite-java -p cobaltite-llvm -p cobaltite-native -p cobaltite-description`
  5. `COBALTITE_GOLDEN=full cargo test --locked --release --no-fail-fast -p cobaltite-cli --test golden`
  6. `tools/dev/precheck.sh 13602f916`
- 12:29 The tree is on b294-fix-rest: merge bc23307db (f8c6d4dc7 into t1003-295), 16 conflicts. Not compiled, not tested; precheck.py text f8c6d4dc7 prints nothing.
  - Group with items after a table DEPENDING ON, NOODOSLIDE: batch 294's rule holds (all occurrences, HRLHLHPDF40F). UDT069 is retired, DAT-362 runs, DAT-361 has 294's message, the Java test of the point is removed.
  - PROBE67 was taken twice: that of run.moved-floats is PROBE69. Rules missing for Fujitsu: 81. Native metadata: version 46.
  - Owed on a machine: cargo check; COBALTITE_WRITE_UNSPECIFIED=1 (Unspecified.java); options dump; diagram overview; the DAT and STR tables, three_ways; golden full (Cobol.kg).
  - Decided for DAT-327, not in this tree (its row still says ok): refuse, with T1063 (GUID-C0AA0079).
- 12:53 On i-0cf62056fb373ce80, uncommitted on bc23307db. cargo check: 7 errors, corrected. MF.toml had no first value for picture-from-value. Unspecified.java and the overview are current; the options dump is new. rules, semantics, interp (micro_focus, probes, programs, markup) and java (micro_focus, unspecified): green but dialect_questions.
  - dialect_questions: 6 rules in place of the questions (types.functions-by-repository, optional-procedure-division, programs-named-by-file, table-values, texts-in-binary-groups, renames-of-renames), documented and tested.
  - Found: RENAMES of a level 66 ran for Net Express 3.0 and 3.1, whose lrpdf4 forbids it. Refused there now; Server Express from 2.0 on, all from level 12 on.
  - Review 2: the three points are corrected (symbolic character and mnemonic name with the name of a function; the tests of the group; data-descriptions.md and the search record).

- 2026-12-29 13:25: 14c878a8b on the merge bc23307db, green. The three points of review 2 are done. The tables, run on the merged tree for the first time, showed more, corrected in the same commit:
  - COMPUTE of a COMP-1/COMP-2 item alone was still refused (`identifierAtom` in `float_alone`).
  - A program of sentences alone (STR-003) ran, did nothing and ended with status 0: now refused with its own message; the row is a defect again.
  - Java: a program without a Procedure Division panicked (STR-039); VALUE with FROM which leaves out elements was refused (DAT-157, 159, 160).
  - Six rules in place of dialect questions; RENAMES of a level 66 not for OC 4.1, NE 3.0 and 3.1. Rows DAT-161 to 164, 173, 284, 329, 352 brought up to date.
  - Tests: precheck against f8c6d4dc7 ok; golden full (before the last corrections, which were in tests only) 510 + 459 + 2 files, 0 differ. Not run on this tree: strings_cases, call, control, file and directive tables, three_ways, NIST, Oracle.
- 2026-12-29 13:41: d4e047ff3 on 14c878a8b, the point of the second look. RENAMES of a level 66: false for SX-2.0, true from SX-2.2 (2.0.11 SP1 is no release here) and level 12. functions-by-repository: from NE-3.1, SX-2.0 and level 12 (lrpdf2); not OC 4.1, NE 3.0. programs-named-by-file: every release (lrcpro of OC 4.1, HP MPE/iX 5.0), no since. Evidence: docs/evidence/micro-focus.md#mf-structure-by-release. Tests: rules all, micro_focus 231, data_cases 4 (DAT-367, 368 new).
- 2026-12-29 14:01: DAT-166 to 168 red on batch295 82e4e6451: the rows were old, SET TO FALSE came with dfcfa0ae2 and is right by HRLHLHPDFC03. Patch ~/.cobaltite/patches/batch295/dat-166-168-set-to-false.patch, data_cases 4/4 with it.
- 2026-12-29 14:23: daec399af on 61de52956 (branch moved-floats-295): run.moved-floats, assumed for IBM since ce7ae7d83, was named for every program; now only where a COMP-1/COMP-2 item gets a number other than 0. cli input 56, rules 7, probes 2, cobaltite-rules all green. Oracle statements_of_pro_cobol not run.

## Time
- 2026-12-29 11:26 → 11:45 runtime-engineer (19 min), code only
- 2026-12-29 11:12 → 11:25 runtime-engineer (13 min), code only, T1003 and T0917 corrections among it
- 2026-12-29 12:23 → 12:30 runtime-engineer (7 min), merge onto b294-fix-rest, code only
- 2026-12-29 12:31 → 2026-12-29 13:25 runtime-engineer, runs on the pool machine (54 min)

## Result

14c878a8b in t1003-295 (T1003, T0917, T1062 on f8c6d4dc7), for batch 295. Still defects: STR-003 (sentences alone, refused), DAT-284 in Java and check.

## Notes for others

- STR-003: to execute it, the program node has to stand for the Procedure Division wherever "procedureDivision" is looked for (semantics, ir, java, graph).

## Review 1 (RETURN)

T1062 (99a19be37): RETURN. Read only; nothing was compiled or run. Two points hold it up, both in the new refusal of function names, plus the machine run that is still owed. I found no compile error in the parts I followed; `cargo check` decides.

**Confirmed**

1. **Valid code is refused with a false message** (`crates/cobaltite-ir/src/lower.rs:1761`, through `takes_without_function`, `crates/cobaltite-semantics/src/lib.rs:356`).
   - The check uses `is_intrinsic`, `crates/cobaltite-rules/src/lib.rs:169`. That list joins ISO 2023, IBM 6.4 and GnuCOBOL 3.2; it is not the list of Micro Focus.
   - HRLHLHPDF206 forbids only "the names of the intrinsic functions", those "defined in the topic Intrinsic Functions".
   - Failing program, MF: `REPOSITORY. FUNCTION ALL INTRINSIC.` with `01 CURRENCY-SYMBOL PIC X VALUE "E".` and `DISPLAY CURRENCY-SYMBOL`. It is told "CURRENCY-SYMBOL cannot be a name of the program, as the REPOSITORY paragraph has it as an intrinsic function (HRLHLHPDF206)".
   - `SUBSTITUTE`, `CONCAT`, `MODULE-NAME`, `LOCALE-DATE` and `EXCEPTION-STATUS` fail the same way: none is in `OF_MF`/`OF_1989`. So does `ULENGTH` below level 18.
   - Correction: ask `mf_has(level, name)` (`crates/cobaltite-ir/src/functions.rs`), also in `function_without_word`. Levels 13 to 15 need the "not known" answer (`mf_without_book`). Test one name that MF does not have, and one below and at its level.

2. **The refusal is tested for data items only** (`lower.rs:1754-1758`).
   - The code and the guide (`docs/using/strings-functions.md:118`, zh and ja too) name an item, a condition, an index, a constant and a procedure. The tests have `MIN` and `RANGE`, both items.
   - No test reaches the other four kinds, nor a nested program under the paragraph of the outer one (`outwards()`).

**Owed before the merge** (the task file says so itself)
- The changed DAT and STR rows say `ok` and `yes` without a run. Set them from the run.
- `Unspecified.java`, the options dump and the diagram overview are not generated, so their tests should be red until then. Golden full has not run, and `Cobol.kg` changed.

**The points you asked about**
- **REPOSITORY refusal:** right by the page for real MF function names. Only programs with such a paragraph are stopped, and the guide gives message and remedy.
- **UDT069:** right. HRLHLHPDF40F has both rules: always the maximum with NOODOSLIDE, and only the present part for a sending group. DISPLAY, MOVE and IF are tested at the default and at three non-default settings. Items of the group, and groups with the table at the end, are not caught.
- **DAT-088:** supported for this item, which fills its boundaries (HRLHLHPDF40N, HRLHLHCLANU936). An item shorter than its boundary has no row.
- **DAT-361:** supported by GUID-C0AA0079 (VC 11.0 ja).
- **Grammar:** every new branch has `%only(MF)`; other dialects keep the old `dataName` or literal branch. The screen code reads the qualified CURSOR and CRT STATUS names through `special_item`, but STR-129 has no ACCEPT that uses them.
- **Misspelt division header:** `PROCEDURE DIVSION.` stops as "Incomplete parse" in the build of 00:53, which lacks this change. The new "no Procedure Division" rule comes after parsing, so it should not hide that.

**Doubt**
- DAT-327 is `ok`: it runs the elements of a nested DEPENDING ON table without ODOSLIDE, while GUID-C0AA0079 says ODOSLIDE must be set. The page does not support `ok`. Decide it with T1063, as the task says, and until then do not mark it settled.

**Notes**
- `docs/dialects/compatibility/execution.md:668`: "So is the whole group in other statements … UDT069" follows the sentence on nested tables, so it reads as if those were UDT069. `docs/evidence/micro-focus.md:2545` and DAT-361 say they are not. Name the group with items after the table; check zh and ja.
- The page says "user-defined word", but names of files, mnemonic names and alphabets are not checked. Say so or add them.
- "Older versions of Cobaltite ran them" in the guide is history; the docs rule wants only what holds now.

Proposed line for `cases.md`: "A refusal or rule by a list of names (functions, reserved words): is it the list of this dialect and level, or one joined from all dialects? Test a name that only another dialect has."

## Review 2 (RETURN)

T1062, second round (22171cf94): **RETURN, one point.** Merge bc23307db: **RETURN, two points.** Read only; the new tree was not compiled or run. Where I say "old binary", I ran a small program with the main checkout's build of 00:53, which has neither change.

**T1062, 22171cf94**
Both points of review 1 are answered. The list is now that of Micro Focus by level, with "not known" for levels 13 to 15. Each kind of name and the contained program has a test.

1. **Confirmed by reading: valid code that runs today is refused, with a false message** (crates/cobaltite-ir/src/functions.rs, `function_without_word`, `is_declared`).
   - `is_declared` leaves out every `Definition::Other`. A symbolic character is one, so its name is taken as a function. `value` (operands.rs:839) asks for functions before it looks at symbolic characters (operands.rs:922).
   - Program: `special-names. symbolic characters substitute is 66. repository. function all intrinsic. procedure division. display substitute.`
   - The old binary shows `A`. The new code says "FUNCTION SUBSTITUTE, which Micro Focus does not have". The guide says `SUBSTITUTE` is free (docs/using/strings-functions.md, zh, ja; HRLHLHPDF206).
   - To do: leave out only the kinds "intrinsic function" and "function", which the REPOSITORY paragraph itself makes. Test a symbolic character with such a name. The same name as a switch condition is not affected (conditions.rs asks for the switch first).
   - This was visible in round 1: missed before.

**Merge bc23307db**
I compared the lines of every file changed on either side, and the `fn` names of the changed Rust and Java files. Nothing is lost without a reason:
- The only lines missing are those of UDT069, the renamed probe, the counters, and one COMP-6 assertion that 294 had replaced.
- PROBE67 and PROBE69 are both there with the right programs. Fujitsu 81 and VERSION 46 are right. There are no conflict markers.
- `slides`, `is_whole` and `has_more_behind` are 294's, unchanged.
- UDT069 is left only in `[retired]`. DAT-361 has 294's message. DAT-362 (`Z`, `0006`) follows from HRLHLHPDF40F.

1. **Confirmed: the new test will be red** (crates/cobaltite-interp/tests/micro_focus.rs:1516 and 1518).
   - It parses in fixed format, but these two lines end at columns 98 and 116, so the text after column 72 is cut.
   - The old binary on the same sources says `LENG is not defined` (1516) and `I is not defined` (1518).
   - To do: split them with `\n`.
   - Also, 1518 proves nothing: `OTHER` comes out with 2 occurrences as well as with 5. Choose values that are equal only with all occurrences.
2. **Confirmed: design/data-descriptions.md:49 says the opposite of the merged rule.** It gives a sending group "the length of the occurrences in use" and says the NOODOSLIDE sentence is only "about the place of the items behind the table". The code, DAT-362 and design/tables-sort.md:54 say all occurrences where something follows in the record. Rewrite it like tables-sort.md:54.

**Do DAT-362, T1106 and T1105 say the same?**
- **Rule and code: yes.** All occurrences where something follows the table in its *record*, otherwise the count. DAT-362, FILES-873 and T1105's overlap result all follow from it. FILES-874 (ODOSLIDE) and FILES-115 (table at the end) are the other side of it.
- **Words: not everywhere.**
  - T1105's json-tables.md:46 (en, zh, ja) still says "a group which ends with the table". That is the open point of its review 1; it must say "record".
  - design/json-after-odo.md:32 says "The group has all occurrences … in every statement", without "where something follows in the record". Correct it with T1105.
  - Until T1105 is in, this tree also says that no page settles the unused room (UXJ031): execution.md:671, json-tables.md:46 and JOD-014. T1105 changes these places, so put both in the same batch.
- T1105 sets VERSION 48 and T1075 part 2 sets 47. Check the number again when they are joined.

**Notes**
- The merge dropped the evidence section `mf-group-with-items-after-odo`. Its places are not all in `mf-noodoslide-initialize`: language-reference-35 of HP MPE/iX 5.0, the SQLDA examples, and the web search in three languages. Move them there in two lines, as they save a second search.
- DAT-327 still says `ok` against GUID-C0AA0079, as the task file already says (T1063).
- Still owed on a machine: `Unspecified.java`, the options dump, the diagram overview, golden full, and the `yes` and `ok` marks of the DAT and STR rows.

**Findings outside:** none new.

**Proposed line for cases.md:** "A test in fixed format: does each line end by column 72? What is behind it is cut, and the test then checks another program."

Programs: /tmp/claude-1000/s/124976812947/scratchpad/mrg/ (sym.cbl, sw.cbl, x0.cbl to x3.cbl)

## Review 3 (RETURN)

T1062 with T1003, T0917 at 14c878a8b, second look by reading: RETURN, small. One point holds it (1). The code is otherwise right in everything you asked about.

**Holds**
1. `renames-of-renames` is true for release SX-2.0, against that release's own book. Marks C 4, M 1, R 2, G 0, U 6.
   - Page: `reference/micro-focus/server-express-2.0/lrpdf4.htm` has only "cannot rename another 66 level entry". "May" first comes in `server-express-2.0.11-sp1`. The comment in MF.toml says the same, but its rule below has `[since."SX-2.0"]` true.
   - The same claim, "Server Express from 2.0 on", is in the compatibility README (:909 ff.) and semantic-rules.md (en, zh, ja). The tests pin it: rules `files.rs` ("SX-2.0", true) and `micro_focus.rs` ("MF:SX-2.0").
   - Correct it either way: make SX-2.0 false, or say in rule and docs that SX-2.0 stands for 2.0.11 SP1.
   - In the same change:
     - Add a case row by release (DAT-130 and DAT-366 have only ED 2.1).
     - Put the search into docs/evidence; it is only in the rule's comment.
     - Name the rule or page in the refusal. It says only "R is not in this record, so it cannot be renamed".
   - No program that ran on main stops: main refuses RENAMES of a level 66 for MF.

**Six rules, other dialects and releases**
- No built-in dialect gets another answer: all six are false in common.toml and true in MF.toml, and no other built-in dialect extends MF. By release, only `renames-of-renames` changes.
2. Two rules are true for every MF release, but the oldest books do not show them. Unchanged by this commit, missed before; does not hold. Marks C 4, M 0, R 2, G 0, U 6.
   - `functions-by-repository`: "without being preceded by the word FUNCTION" is in Net Express 3.1 and Server Express 2.0 and later. I did not find it in Object COBOL 4.1, 4.1.20, 4.2, Net Express 3.0 or Server Express 1.0.
   - `programs-named-by-file`: "basename" is in Net Express 3.0 and Server Express 1.0 and later. I did not find it in Object COBOL 4.1, 4.1.20 or 4.2.
   - This is a doubt: I searched only the `lrpdf*` chapters (and `lrclan*` for the first).

**Review 2: all three points answered**
- Symbolic character and mnemonic name are accepted, with tests at VC-12.0. The test lines are split, and the third case now proves its point. design/data-descriptions.md agrees with design/tables-sort.md. The evidence places are in docs/evidence/micro-focus.md:2719 ff.

**Four corrections: right**
- COMPUTE of a COMP-1/2 item alone: limited to MF by `floating_of_micro_focus`; the extra `value()` call has no side effect that I found.
- Java without a Procedure Division, and Java VALUE with FROM: right. No use of the old `.value` is left.
- STR-003 hits no program that ran, in any dialect. The refusal applies only to MF. The old binary already refuses sentences alone in mf, gc, ibm and rm ("is not a program"), and fujitsu and hitachi have no run rules. The message is tested in run, java and compile.
- After data, a misspelt or missing Procedure Division header still stops with "Incomplete parse" in my 5 trials, so such a program does not silently do nothing.

**Notes (do not hold)**
- A user's rule file with `syntax = 'MF'` that does not extend MF now gets false for the six rules. Marks C 4, M 0, R 1, G 0, U 2.
- cobc 3.2 runs a program of sentences alone with `-std=mf` and `-std=ibm` (warning) and refuses it by default; ours refuses it for GC. Marks C 6, M 0, R 2, G 0, U 2.

**Not run:** no build or tests; the green pool run is the task file's claim. The old binary has no storage rules for old MF releases, so the answers by release come from reading only.

**Proposed line for cases.md:** "A rule with `since`: open the book of the first release named and the one before it; the text must change exactly there (a service pack is not its base release)."
- 2026-12-29 13:42 pm: read d4e047ff3 against the one point of the second look (releases of RENAMES of a level 66 and functions by REPOSITORY): answered, tests at each release named; merges into batch295 without a conflict. ready-to-merge.
- 2026-12-29 15:58 pm: merged with batch 295 (c4fe90c5e), full test and rerun of what was red are green, pushed.
