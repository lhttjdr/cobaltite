---
id: T0697
title: Rules as data - new names of the Micro Focus versions (step 2)
state: merged
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.6
actual_min: 15
progress: 100
depends: [T0689]
updated: 2026-12-27 20:43
---

## Brief

MF:2.3U2 becomes MF:VC-2.3-U2 and so on (section 5): by a script, alone, right after a batch is merged and before new worktrees are made. No aliases. Design: tasks/done/T0688-rules-as-data-design.md.

## Time

- 2026-12-27 17:41 → 17:46 runtime-engineer (5 min; ended by the usage limit, the end is the last file written)
- 2026-12-27 18:15 → 18:19 runtime-engineer (4 min)
- 2026-12-27 18:31 → 2026-12-27 18:37 runtime-engineer (6 min, review points)

## Log

- 2026-12-26 17:27 pm: created from the design; the user agreed to it.
- 2026-12-26 17:53 runtime-engineer: script written: tools/rename-mf-versions.js, in the worktree and patch of T0689 (time counted there). NOT run on the branch. Tried on a copy in the scratchpad: 287 files, 3212 lines, no problem reported, `--check` clean after it. The result was not compiled. Blocked until T0689 is proved and merged.
- 2026-12-26 18:16 runtime-engineer: review points done (time counted under T0689). NOT run on the branch, nothing compiled. On a fresh copy of the worktree with all patches of T0689: 291 files, 3229 lines, ends with 0; a second --write changes nothing and ends with 0; --check ends with 0; with one line made unknown, --write reports the problem, writes nothing and ends with 1.
  - detect.rs: "from LEVEL-13 on", "VC-2.1 to VC-5.0" instead of "MFLEVEL ...". Tests for the text of today, which the script changes with it: versions_are_named in detect.rs, tests/detect.rs of the CLI.
  - Bare names in prose next to `MF:18` (diagrams.md en, zh, ja; project tests.rs; interp micro_focus_dbcs.rs) are changed too.
  - Tokenizer of .kg files (bash_style_tokens, cobaltite-core separation.rs), by reading: `VC-2.3-U2` is NOT one word. It is `VC-`, `2`, `.`, `3`, `-`, `U`, `2`. The rule `word` of the kg grammar joins `VC-2` and stops at the point, so `version` needs the edit of grammar.rs, which the script makes; with it the whole name is read. Test with the real tokenizer: marks_name_a_whole_product (kg tests/smoke.rs), whose names the script changes, so it proves this after the rename.

- 2026-12-26 18:56 runtime-engineer: script committed as 14e0a0f49 in t0689-rules-data (time counted under T0689). Not run on the branch. On a copy of d65caeefe --write and --check end with 0 (292 files, 3231 lines). The renamed code was not compiled.
- 2026-12-27 18:19 runtime-engineer: written and run on 07a061646 in koopa-rs-t0697-mf-names, nothing compiled, nothing committed. State blocked: needs EC2. Progress 80 % by the steps of the brief: all but the tests.
  - Script: main had 2 lines it did not know (grammar.rs, one more `MF:{level}` in the parser tests), and about 120 which it did not report: names without `MF:` in directives.rs (place of cobol.dir and cobopt, directives.mf), lib.rs, options.rs, dialects.rs of the grammars, guide_directives.rs and four tests of parser/tests/dialects.rs. All have rules now. A second --write changes nothing, --check ends with 0. --check also lists bare names and levels in the Rust files where the versions of Micro Focus are.
  - Old names: `was` in releases/MF.toml, read by `releases::renamed`; no lookup takes it. The message has the new name for --dialect, `dialect` and `syntax` of cobaltite.toml ([source] and [[override]]) and `syntax` of a rule file. Tests: rules/tests/old_names.rs, cli/tests/guide_versions.rs, three cases in rules/tests/releases.rs.
  - User guide: docs/using/versions.md (en, zh, ja), linked from docs/README.md; `was` in semantic-rules.md. The script leaves the guide and the two test files alone (KEPT).
  - The column of names in the output of `dialects` is 13 wide, as the names are longer.
  - Patches in C:/Users/lhttjdr/.cobaltite/patches: T0697.patch (all of it, on 07a061646) and T0697-by-hand.patch (the script and what was written by hand, on the old names).
- 2026-12-27 20:09 runtime-engineer: options::dump on tree 88306ceba (with T0690 on top) passes without writing the hashes.
- 2026-12-27 20:43 runtime-engineer: union of the lists on EC2 (tree ab7047a42): check 0 warnings; 14 library crates and 14 test targets of the CLI; 3 failures in all, all of them tests and corrected; those three and cobaltite-rules rerun green. Corrected: guide_versions.rs wrote dialect = "MF" in cobaltite.toml, which takes "mf". T0697.patch and T0697-by-hand.patch renewed. The diagram overview is unchanged.

- 2026-12-27 21:43 pm: merged with batch 289, main 3d3c97cf4.

## Result
At the merge of this round (the other branches have the old names):
1. Merge the other branches first. Then `git apply T0697-by-hand.patch` on the result, not T0697.patch, which only fits 07a061646. It is not to be committed alone: MF.toml is an error until the script ran.
2. `node tools/rename-mf-versions.js`: a "problem" is a line which a branch changed; correct its rule. "6 times instead of" is a count to change.
3. `--write`, then `--check`. It must end with 0. "may be an old name" is a bare name which a branch brought: give it a rule in BARE, or, if it is none, a line in ALLOWED. Look by eye only for levels alone without `MF:` (`"12"`), which it does not see.
4. A branch which is merged after that: run the script again, it only changes what is old.
5. When all are in: delete tools/rename-mf-versions.js, in the same batch.

EC2, for the task alone (worktree as it is):
- `cargo check --locked --workspace --tests`, no new warnings.
- `cargo test --locked --no-fail-fast -p cobaltite-kg -p cobaltite-rules -p cobaltite-grammars -p cobaltite-project -p cobaltite-parser -p cobaltite-semantics -p cobaltite-ir -p cobaltite-runtime`. In it: marks_name_a_whole_product (kg smoke: hyphens in marks), options::dump (must pass without writing the hashes), old_names, releases, dialect_questions, manual_pages.
- `cargo test --locked --no-fail-fast -p cobaltite-interp -p cobaltite-java -p cobaltite-backend -p cobaltite-lsp`
- `cargo test --locked --no-fail-fast -p cobaltite-cli --test guide_versions --test guide_directives --test guide_strict --test guide_assign --test guide_copybooks --test rules --test detect --test input --test compile --test project --test two_runs --test copybooks` and the unit tests (`--bins --lib`).
- `COBALTITE_GOLDEN=full cargo test --release --locked -p cobaltite-cli --test golden`, as grammars changed.
- `COBALTITE_WRITE_OVERVIEW=1 cargo test --locked -p cobaltite-parser --test diagrams syntax_diagram_overview`: expected without a difference, else copy the pages back.
- GUI: `npm ci && ./node_modules/.bin/tsc --noEmit` (api.ts has the names).

## Result of the first writing (2026-12-26; its steps are replaced by those above)

How to run it (after the merge of T0689, before new worktrees):
1. `node tools/rename-mf-versions.js` tells what it would do, `--diff` shows each line. It must report no "problem": another task may have changed a line it needs.
2. `node tools/rename-mf-versions.js --write`, once.
3. `node tools/rename-mf-versions.js --check` must end with 0. Read its "look at" lines: only `words =` of MF.toml, the second column of the table in dialects.rs, the book versions of diagrams.rs and "SX5.1" may be there.
4. EC2: `COBALTITE_GOLDEN=full cargo test --locked -p cobaltite-rules --lib options::dump` must pass without writing the hashes, as they do not have the names; then the workspace tests, golden full, and the diagram overview with COBALTITE_WRITE_OVERVIEW=1.
5. Delete the script in the same commit.

It also changes code which knew the form of the names: hyphens in marks of the kg grammar (`MF<VC-2.3-U1`), "level 18" in the text of UDI007, the title of levels without a product, and "Micro Focus level X" to "Micro Focus X" in the refusal of functions (functions.rs), so that text changes.

It leaves alone: reference/, testdata/, vendor/, .claude/; file names of words/mf and `words =`; titles of products and manuals, page IDs; book versions of the diagram specs (`@2.1-2.2U2`, `versions:`); tools/mf-manuals; versions of Oracle, IBM, ISO, Fujitsu; levels in marks (`MF>=19`); prose such as "2.3 Update 2"; names which never were (`MF:2.4`, `MF:25`). `MF:<old>` inside docs/evidence is changed too, as it is our option and no quotation.

## Notes for others

- `syntax` of a rule file is checked by T0689-syntax-check.patch (T0689), so an old name there is an error which lists the valid ones. Merge that before the rename.

## Review

- 2026-12-26 18:20 reviewer: script **PASS** (read and tried on a scratch copy, result not compiled); details in T0689, "## Review". Whether `.kg` marks take the hyphens is shown only by marks_name_a_whole_product after the rename.

### Review 2026-12-27

2026-12-27 18:30 reviewer: **RETURNED**, small points. By reading and by running the script on scratch clones; nothing compiled.

Checked and right:
- `T0697-by-hand.patch` on 07a061646, then the script, gives exactly the tree of `T0697.patch` (328 files, 4079 lines); `--check` ends with 0.
- Searched for missed and for wrongly changed names in kg, rs, toml, tsv, args, md, GUI, Java: none that matters. Oracle and IBM versions, titles, page IDs, word tables and book versions are as they were. The VS Code extension has no such names.
- Levels in marks stay numbers and still resolve (`micro_focus_level` takes `19` and `LEVEL-19`). STORAGE_CHECKED, `MappingVersion::of`, `Edition::of`, the places in directives.rs, the lists of DIALECT and UDI007 agree with the new names. The keys of the index have the hash of the program, so they change with any build.
- Merge plan with the tracked changes of T0844 and T0850 as they are now, and with T0851.patch and T0852.patch: applies, the script changes also the two `product_before` of T0850, `--check` ends with 0. New files of T0850 and T0844 were not in this trial.

To do:
1. Old name in a grammar of the user: `[parser] grammars` or `--grammars` with `MF<2.3U1` gives only ``rule X: unknown dialect `MF<2.3U1` `` (crates/cobaltite-grammars/src/lib.rs:291), without the new name. The guide names this place (versions.md, second bullet), but not the message. Add the new name, a test which loads such a grammar, and the row in the table (en, zh, ja).
2. crates/cobaltite-project/src/lib.rs:758: the new message of `syntax_of` has no test at its place; guide_versions reaches only main.rs, config.rs and releases.rs. A test in project/src/tests.rs with `ParserSettings { syntax: "MF:2.3U2" }`.
3. The guide says that only the output of `detect` and `dialects` has the names. The JSON which the indexer reads has them too: `storage_unknown` of the programs (tests/graph.rs:3142 checks it). Also the texts of diagnostics (storage rules not known; functions a version lacks). Say so in versions.md (en, zh, ja).
4. The script does not fail loudly for bare names outside its rules. Tried: `micro_focus_product_before(v, "5.0")` in interp/src and parser/src, `matches!(v, "5.0")` in grammars/src/dialects.rs, and `["3.0", "12"]` in parser/tests/dialects.rs stay old, with no "look at" line and exit 0. In src that is a silent wrong result, as `is_before_at_level` gives false for a name it does not know. Let `--check` list `product_before(` with an old name in every crate, and the other bare names in grammars, parser and interp. Also `"MF:2."` (a prefix) becomes `"MF:LEVEL-2."`.

Doubt, not required: the refusal of functions now reads "Micro Focus LEVEL-20 does not have" (ir/src/functions.rs), while UDI007 says "level 20" for the same thing. "level 20" is plainer.

### Answer to the review, 2026-12-27 18:37 runtime-engineer

All four points and the wording done; NOT COMPILED, no cargo was run.
1. grammars/src/lib.rs with `renamed_mark` in dialects.rs: "unknown dialect `MF<2.3U1`, it is now called `MF<VC-2.3-U1`". The rule `version` of the kg grammar takes the last word of `SX4.0SP2` again, which the rename had taken away: without it that mark was an error of syntax, without the new name. Test in guide_versions.rs, by --grammars and by [parser] grammars, with `MF<2.4` (no new name) and the new names; row in versions.md (en, zh, ja).
2. crates/cobaltite-project/tests/old_names.rs, new. Not in src/tests.rs, as the script would change the old name there; the script keeps this file.
3. versions.md (en, zh, ja): the lists of detect and dialects, `storage_unknown` in the JSON, the messages.
4. --check fails, no longer "look at", for each bare old name which is not in the list ALLOWED: `product_before(` and the like in every crate, bare names also in grammars, parser and interp, `"MF:2."`, which --write leaves alone. The four places of the review are found, exit 1. Levels alone, as `["12", "14"]` or `matches!(v, "12")`, are still not seen: too many numbers have that form.
5. Refusal of functions: "Micro Focus level 20 does not have", as before the rename; a product by its name, "Micro Focus VC-2.2-U1".

Found by the new check: T0850 as it is now has five lines `at(text, "10.0")` in the tests of directives.rs which stayed old in silence. The script has a rule for them.

Checked on scratch clones: T0697-by-hand.patch on 07a061646 and then the script give the tree of T0697.patch (cd822d2ec83069f96f3edf3bf960290c36edabb6; 328 files, 4079 lines), a second --write changes nothing, --check ends with 0. With the tracked changes of T0850 and T0844 of now and T0851.patch and T0852.patch: applies, 4089 lines, --check ends with 0; their new files were not in it.

On EC2 besides the tests logged before: `-p cobaltite-project --test old_names`, `-p cobaltite-cli --test guide_versions`, `-p cobaltite-kg`, `-p cobaltite-interp --test programs`, `-p cobaltite-grammars`.

### Second look, 2026-12-27

2026-12-27 18:45 reviewer: **PASS**. By reading and by running the script on a scratch clone; nothing compiled.

- Points 1 to 4 and the wording are done, each with its test at its place: guide_versions (`--grammars` and `[parser] grammars`), project/tests/old_names.rs, versions.md in the three languages.
- T0697-by-hand.patch on 07a061646 and then the script give tree cd822d2ec, the same as T0697.patch (328 files, 4079 lines). A second --write changes nothing, --check ends with 0, also in the worktree.
- --check with planted lines: the places of point 4 and `product_before(v, "12")` in cobaltite-java are all found, exit 1. Levels alone are still not seen, as the answer says.
- The late fix (`version` in kg/src/grammar.rs): no valid mark is read otherwise. The branch for numbers is as it was. In that for words only an optional last word without a space is new against the first form of the rename; the helper `word` already takes all letters, digits and hyphens before it, so nothing is left for it in `VC-2.3-U1`, `NE-5.0` or `SX-4.0-SP2`, and a space ends the mark. It takes only `SX4.0SP2` and the like, which are errors afterwards. marks_name_a_whole_product proves it on EC2.
