---
id: T1062
title: Data descriptions - valid forms refused
short: 数据描述：合法写法被拒
state: running
priority: high
size: S
estimate_h: 6
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1003-295
branch: t1003-295 (T1003, T0917, T1062, on b294-fix-rest f8c6d4dc7: bc23307db)
depends: [T0917]
claims: [crates/cobaltite-semantics (data, level 78), crates/cobaltite-ir]
progress: 85
batch: 294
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

## Time
- 2026-12-29 11:26 → 11:45 runtime-engineer (19 min), code only
- 2026-12-29 11:12 → 11:25 runtime-engineer (13 min), code only, T1003 and T0917 corrections among it
- 2026-12-29 12:23 → 12:30 runtime-engineer (7 min), merge onto b294-fix-rest, code only
- 2026-12-29 12:31 → (open) runtime-engineer, runs on the pool machine

## Result

## Notes for others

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
