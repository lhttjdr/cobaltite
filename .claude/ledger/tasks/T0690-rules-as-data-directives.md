---
id: T0690
title: Rules as data - the directives and their versions into rule files; options.rs split by vendor
state: blocked
priority: high
owner: runtime-engineer
size: L
estimate_h: 2.3
actual_min: 362
progress: 100
started: 2026-12-27 18:20
depends: [T0689, T0697]
updated: 2026-12-28 09:43
claims: [crates/cobaltite-rules/src/options.rs, crates/cobaltite-rules/src/options, crates/cobaltite-rules/directives, crates/cobaltite-rules/src/directive_files.rs]
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0690-rules-steps
branch: t0690-rules-steps
---

## Brief

Each directive with its values, the versions which have them, the page ID, what it sets and why it is refused as one record of data; options.rs split into modules. To be made precise, and split, by T0688.

Raised by the user on 2026-12-26: flaws of the design are fixed early, before more is built on them. No behaviour changes: every message, value and refusal stays the same, proved by the existing tests and by a comparison of the tables before and after.

## Time

- 2026-12-27 18:20 → 2026-12-27 18:30 runtime-engineer: 10 min, step 1
- 2026-12-27 18:45 → 2026-12-27 19:00 runtime-engineer (second author): 15 min, step 2
- 2026-12-27 19:05 → 2026-12-27 19:10 runtime-engineer: 5 min, the two points of the review of step 2
- 2026-12-28 01:33 → 2026-12-28 03:34 runtime-engineer: 121 min, steps 3, 4 and 5
- 2026-12-28 05:10 → 2026-12-28 05:37 runtime-engineer: 27 min, the review return of steps 3 to 5
- 2026-12-28 05:37 → 2026-12-28 05:49 runtime-engineer: 12 min, waiting for the box to answer
- 2026-12-28 08:50 → 2026-12-28 11:42 runtime-engineer: 172 min, EC2 check and tests, fixes

## Log

- 2026-12-26 17:15 pm: created on the user's request.
- 2026-12-26 17:30 pm: scope: steps 5 to 8 of tasks/done/T0688-rules-as-data-design.md, section 6.
- 2026-12-27 18:21 runtime-engineer: base of T0690-1.patch, the state with T0697 uncommitted, as a tree in the repository: 7a28891999e4f3620378b4f43901d24ae1e9c15c (on HEAD 07a061646).
- 2026-12-27 18:30 runtime-engineer: split into 5 steps (below). Step 1 written, NOT COMPILED, no cargo was run; blocked: needs EC2. progress 25: 1 step of 5, the larger ones are 3 and 4.
- 2026-12-27 18:30 runtime-engineer: checked without Rust: a node script with the old tables and conditions and one with the new records give the same reason or none at all 54 releases and levels, for the 213 directives and every value of the 22 conditions, with and without NO (557,401 comparisons); it is a model of the Rust, not the Rust. The texts were copied by script. The proof is options::dump on EC2, without writing hashes.tsv.
- 2026-12-27 18:37 runtime-engineer: T0690-1.patch renewed on the corrected T0697: from tree cd822d2ec83069f96f3edf3bf960290c36edabb6 to bdb96fd192e80a1e4c8b7a94e3270b921b1f0f36; it applies on the result of the script. Its content is the same.
- 2026-12-27 19:00 runtime-engineer (second author): step 2 and the two points of the review written, NOT COMPILED, no cargo was run; blocked: needs EC2. T0690-2.patch goes from tree bdb96fd192e80a1e4c8b7a94e3270b921b1f0f36 to 056bb5150b5aa515b99fb65ac1d4702d04bca880; applied on the first it gives the second.
- 2026-12-27 19:00 runtime-engineer (second author): old and new compared by a node script, a model of the Rust and not the Rust: 54 releases, 1024 names, 212 values, 11,833,398 comparisons of place, value, untold and default. 841 differ, all in the place of 13 forms with NO: NOALPHALITCONT, NOAPOST, NOARITHMETIC, NOASSIGN, NOBINLIT, NODIALECT, NOIDXFORMAT, NOINTDATE, NOLITVALSIZE, NOPROTOTYPE, NOQUOTE, NOREMAINDER, NOSWITCHTYPE. By reading, no arm of `micro_focus()` takes them, so they are refused before the place is looked at. Each is a line of mf.txt, so options::dump decides it.
- 2026-12-27 19:10 runtime-engineer: the two points of the review of step 2 done, NOT COMPILED: the left-over comment is gone; `apply_passing` compares ARITHMETIC, INTLEVEL and NOINTLEVEL without hyphens, before and after the first program (tests: micro_focus_arithmetic_not_in_set_with_a_hyphen_cyadir_hrcdrhcdir1a, micro_focus_intlevel_not_in_set_hrcdrhcdir3t in options.rs, intlevel_in_set_hrcdrhcdir3t in cobaltite-semantics). T0690-2.patch RENEWED: from tree bdb96fd192e80a1e4c8b7a94e3270b921b1f0f36 now to 88306cebae0bc50ea5e9011bd4251c70a0082581; it applies. That tree is the index of koopa-rs-t0704-mf-directives.

### Steps

Each is a patch of its own, tested by options::dump without the write variable and the tests of cobaltite-rules.

| Step | What | Hours, guessed |
| --- | --- | --- |
| 1 | directives/MF.toml and its reader (`has`, `why`, `since`, forms): which release has which directive and value. MF_LEVELS, MF_LEVELS_16_TO_19, MF_CAME_WITH, MF_GONE_WITH and 20 texts go out of options.rs | done, unproved |
| 2 | place in $SET (ANYWHERE, INITIAL, INITIAL_EARLY; ARITHMETIC, DBSPACE, INTLEVEL by release), values which no page tells (UDI073, UDI074), defaults by release (NOFASTINIT, NOPRESERVECASE, OEM, NODBCS), DIALECT before level 11, RM, DBSPACE"MIXED" | done, unproved |
| 3 | forms without effect, refused, points, managed, defaults. The scans of tests/unspecified.rs must then read the data too | 0.7 |
| 4 | forms which set rules and settings; those which compute stay Rust, by `code` | 1.0 |
| 5 | options.rs split: reading, settings, mf, ibm, gnucobol, openesql. Moves only; needs options.rs alone | 0.3 |

### Which tasks can start when

| Task | After | Why |
| --- | --- | --- |
| T0691 | any time for `Rules::family()` and `run.markup`; step 1 for what depends on the release | it needs `since` in rules/*.toml, which is not there: the reader of step 1 (`Since`, `later` in directive_files.rs) can be used for it |
| T0693, T0704, T0705, T0706 | step 1, if merged before step 3 starts; else after step 4 | each changes a few arms of `micro_focus()`, which steps 3 and 4 move |
| T0707 | step 1 for the runtime, Java and native; its one arm as the line above | |
| T0710 | T0704 to T0707, and the lists of DIALECT where they are then | steps 1 to 5 do not move the lists |
| T0708, T0709 | T0710, T0708 (their own `depends`) | |

During steps 3 to 5 options.rs is closed to others.

### To run on EC2, step 1

On the tree of T0697, after its own tests; T0690-1.patch applies on it.
1. `COBALTITE_GOLDEN=full cargo test --locked -p cobaltite-rules --lib options::dump`, WITHOUT COBALTITE_WRITE_OPTIONS_DUMP: hashes.tsv is unchanged and must stay so.
2. `cargo check --locked --workspace --tests`: no new warnings.
3. `cargo test --locked --no-fail-fast -p cobaltite-rules` (new: --test directive_files; dialect_questions has 18 lines less; manual_pages, as docs changed).
4. `cargo test --locked --no-fail-fast -p cobaltite-cli --test guide_directives --test rules --test detect`.

### To run on EC2, step 2

On the tree of T0690-1.patch, after the tests of step 1; T0690-2.patch applies on it.
1. `COBALTITE_GOLDEN=full cargo test --locked -p cobaltite-rules --lib options::dump`, WITHOUT COBALTITE_WRITE_OPTIONS_DUMP: hashes.tsv and mf.txt are unchanged and must stay so.
2. `cargo check --locked --workspace --tests`: no new warnings.
3. `cargo test --locked --no-fail-fast -p cobaltite-rules` (new tests in --test directive_files and --test unspecified; dialect_questions has 3 lines less; manual_pages, as docs changed).
4. `cargo test --locked --no-fail-fast -p cobaltite-cli --test guide_directives --test rules --test detect --test unspecified`.
5. `cargo test --locked --no-fail-fast -p cobaltite-interp --test micro_focus_defaults --test micro_focus_values --test micro_focus_dbcs`.
6. `cargo test --locked --no-fail-fast -p cobaltite-semantics --test options -- arithmetic_in_set_cyadir_hrcdrhcdir1a intlevel_in_set_hrcdrhcdir3t`.

- 2026-12-28 03:28 runtime-engineer: steps 3, 4 and 5 written, NOT COMPILED, no cargo was run; blocked: needs EC2. progress 100: all five steps of the table are written (steps 1 and 2 proved on EC2, 3 to 5 not yet). T0690-3.patch is the diff against the index tree c0d8d8415, new files included; it applies on it. Step 3: forms with nothing, refused, outside-only, unsettled point, managed and the defaults moved from options.rs into directives/MF.toml, with plain, no-value and any selectors; forms_and_defaults and wanted names/values checked against tests/options_dump/mf.txt (1,573 strings, 0 missing, hashes.tsv and mf.txt unchanged); tests/unspecified.rs reads unsettled codes from directives/*.toml too. Step 4: forms with rules and setting moved; what computes stays in options.rs by code (42 codes), plus setting_effect; tests/directive_files.rs reads outcomes and selectors, dump.rs checks every setting and code is known. Step 5: options.rs is now the root of modules reading, settings, mf, ibm, gnucobol, openesql in src/options/, moves only; dump.rs words_of reads all modules.
- 2026-12-28 03:28 runtime-engineer: checked without Rust: a node model of the old micro_focus arms and of the new outcome lookup over 1,132 names x 118 argument lists: 128,645 comparisons, 0 differences after excluding 16 forms of arms whose union of tuples or flags the model does not read (they were checked by hand against the old arms); presence in MF.toml old against new over 47,619 checks of has, missing and untold form states: 0 differences; since keys in release order; selectors with no duplicate from the reader's twice rule. docs/unspecified-inventory.tsv sites updated to MF.toml or options/*.rs (64 rows). docs/execution/semantic-rules.md and option-effects.md in en, zh and ja updated; MF.toml header. The code is not compiled; rustfmt parsed the changed Rust files.
- 2026-12-28 03:28 runtime-engineer: to run on EC2, on the tree of T0690-3.patch after T0693: (1) `COBALTITE_GOLDEN=full cargo test --locked -p cobaltite-rules --lib options::dump` without COBALTITE_WRITE_OPTIONS_DUMP: hashes.tsv and mf.txt unchanged; (2) `cargo check --locked --workspace --tests`: no new warnings; (3) `cargo test --locked --no-fail-fast -p cobaltite-rules` (new: outcomes_of_forms_are_read in directive_files, settings_and_codes_of_the_file_are_known in dump); (4) `cargo test --locked --no-fail-fast -p cobaltite-cli --test guide_directives --test rules --test detect --test unspecified`; (5) `cargo test --locked --no-fail-fast -p cobaltite-interp --test micro_focus_defaults --test micro_focus_values --test micro_focus_dbcs`; (6) `cargo test --locked --no-fail-fast -p cobaltite-semantics --test options -- arithmetic_in_set_cyadir_hrcdrhcdir1a intlevel_in_set_hrcdrhcdir3t`.

## Notes for others

- PM: step 2 moves lines of options.rs again: 63 numbers in docs/unspecified-inventory.tsv changed. The arm of COPYPATH and `copy_path_without_effect` are untouched, for T0850.
- PM: the message on a late ARITHMETIC says "最初の行" also at 2.1 and 2.2 Update 2 to 4.0, whose pages have "初期". Kept, as step 2 changes no behaviour. The places of the others, but DBSPACE and INTLEVEL, are by the page of 11.0 at every release.
- PM: still in Rust: `retries_unless_rm`, `sees_record_locks`, `intlevel_counts` (effects, step 4), and the places of CICSECM, REWRITE-LS and SOURCE-ENCODING. With steps 3 and 4 done, what is left in Rust is what computes, by code; the forms of DIALECT, and the defaults tables, are data.
- PM: step 5 split options.rs into src/options/{reading,settings,mf,ibm,gnucobol,openesql}.rs; public items are reexported from options.rs; other tasks which name options.rs lines (tools, T0707 HOSTFD arm, open patches) must rebase on the new files. `crates/cobaltite-rules/src/options` claim added.

- PM: steps 3 and 4 of T0689 (`since` in rules/*.toml with `with_syntax` and STORAGE_CHECKED; the lists of DIALECT, ACU, RM, NORM, MS) are open in its log, but the task is merged, and I found no other task for them. T0691, T0698 and T0710 build on them.
- PM: options.rs is 243 lines shorter, so 63 places in docs/unspecified-inventory.tsv have new line numbers. Another branch which moves lines of options.rs, or changes one of the tables which went, conflicts there: its change goes into directives/MF.toml.
- PM: five rows of tools/mf-manuals/ja-40-60-directive-changes.tsv name lines of options.rs; I did not check or change them.
- 2026-12-27 20:09 runtime-engineer: options::dump on tree 88306ceba (T0697, steps 1 and 2) passes with COBALTITE_GOLDEN=full and without the write variable: 6 passed, no row differs. Proof of T0697 for the rules too.
- 2026-12-27 20:43 runtime-engineer: union of the lists on EC2 (tree ab7047a42): check 0 warnings; 14 library crates and 14 test targets of the CLI; 3 failures in all, all of them tests and corrected; those three and cobaltite-rules rerun green. No correction; the patches are unchanged. In the chain their trees are 29afb9717 and a6825d0a1.

- 2026-12-28 01:25 pm: batch 290, code first; dispatched, the box is off.
- 2026-12-28 05:37 runtime-engineer: review return fixed, NOT COMPILED, no cargo was run; blocked: needs EC2. T0690-3.patch renewed (applies on the index tree c0d8d8415). Point 1: the 48 [X]/[NOX] pairs merged into no = true forms under the base (FCD3 plain nothing + NO no-value refused; CANCELLBR plain nothing + NO no-value nothing; DBCSSOSI any nothing + NO any nothing; JVMCLASSPATH any refused + NO plain nothing; 44 without-effect pairs any + NO any nothing); a built-in test no_twin_is_a_form_of_the_base pins it. Point 2: directive_files::form() finds the state of NO forms with Kind Plain too (NOPRINT-EXT and NO-SOURCETABSTOP refused before VC-2.3-U1 again). Point 3: ASSIGN-PRINTER's no-value refused form removed; code = "assign-printer" handles 0, 1 and more arguments. Point 4: micro_focus guard exempts NOCOMS85 plain as well as COMS85 plain (DIALECT"MF" at MF taken again). Point 5: tests/unspecified.rs scan points at crates/cobaltite-rules/src/options (the directory). Point 6: docs en/zh/ja and MF.toml header name src/options/mf.rs for outcomes/setting_effect and src/options/settings.rs for Settings. Point 7: 11 retired inventory rows set to the lines the review named, UDI046 to the unsettled-why line; MF.toml sites recomputed after the merge. Point 8: dead value forms LANGLEVEL"24", REPORTLINE"256", SYMBSTART"1", SYSPUNCH"132" removed. Rechecked by scripts: 455 directives, 964 forms, 0 pairs, 0 selector/twice errors, since order 0 errors, 122,173 old-arm/model comparisons with 0 non-artifact differences, 47,457 presence checks 0 differences, 1,570 wanted mf.txt strings 0 missing; rustfmt parsed changed Rust files.
- 2026-12-28 05:49 runtime-engineer: the box reports stopped at 05:47 and 05:49 (ssh timeout to 35.79.226.2); no test was run, no commit made. T0690-3.patch is renewed and applies on index tree c0d8d8415. blocked: needs the box up for the EC2 list in the log.

- 2026-12-28 09:43 pm: paused by the user; box stopped; patches as last renewed in C:/Users/lhttjdr/.cobaltite/patches/.
- 2026-12-28 11:42 runtime-engineer: EC2 08:50 round: cargo check --locked --workspace --tests green (0 warnings after fixes). Fixes: tests/unspecified.rs root().join; gnucobol.rs GNUCOBOL_CALLFH empty line removed (warning: multiple lines skipped by escaped newline); knows_setting/knows_code #[cfg(test)] and reexport only under cfg(test) (dead_code); dialect_questions.tsv CALL_CONVENTION_1024_CAME_WITH_2_1 moved to options/reading.rs; 6 page IDs lost with deleted micro_focus comments restored as MF.toml comments (BKUSUSCOMPUS2, GUID-333747C2, GUID-941DC9BB, GUID-9803B53C, GUID-AFB39961, HRCDRHCDIR0H); docs/unspecified-inventory.tsv trailing blank lines removed (every_point_has_a_row_in_the_inventory failed) and MF.toml sites recomputed. cobaltite-rules tests: 130/131 lib passed; options::dump fails on exactly 8 rows, all from T0693's pending hashes ((none) file_type for mf/ibm/gc/iso; mf DIALECT"RM", DIALECT"rm", FILETYPE"0", FILETYPE"21"); tests/directive_files.rs 8 passed, unspecified_sql still to rerun after blank-line fix, manual_pages to rerun after page-ID comments, unspecified points_without_values_are_refused_at_every_level still failed at codes assertion; its cause is not yet known (offline simulation gives 67 codes with all five required). Patch renewed at 11:42 (applies on c0d8d8415); box stopped at 11:10, waiting for PM to start it for the rerun and commit.

## Result

Steps 3 to 5 are code complete and unproved, after one review return fixed: C:/Users/lhttjdr/.cobaltite/patches/T0690-3.patch, diff against tree c0d8d8415 (main cee675998 with T0693 applied); it applies on it. Not compiled; needs EC2.

Step 1 is code complete and unproved. C:/Users/lhttjdr/.cobaltite/patches/T0690-1.patch, from tree cd822d2ec83069f96f3edf3bf960290c36edabb6 to bdb96fd192e80a1e4c8b7a94e3270b921b1f0f36. Uncommitted in the worktree, on top of T0697.

Differs from the design: `has = true/false` with `why` in place of `absent` and `gone`, one key for both; `why` names a text of `[why]`, as several directives share one; `only` and `on` are not there, as nothing needs them yet. A directive which all releases have has no record until steps 3 and 4.

Step 2 is code complete and unproved: C:/Users/lhttjdr/.cobaltite/patches/T0690-2.patch. New keys `page`, `set`, `set-why`, `default`, and `point` in forms. `lists_of_options_are_whole` also wants the values, NO forms and defaults of the file; the reader refuses values not in capitals, and `[NOA]` with `[A]` in either order. ja-40-60-directive-changes.tsv keeps only what the manuals say; its three columns on Cobaltite are gone.

## Review

### Step 1, 2026-12-27

2026-12-27 18:45 reviewer: **PASS** for step 1 (T0690-1.patch), with two points for step 3. By reading and by scripts; nothing compiled, so options::dump on EC2 is still the proof.

Checked and right:
- The patch applies on tree cd822d2ec and gives bdb96fd19.
- No change of behaviour: my own model, written from the Rust and the data without the script of the author, takes the old tables, conditions and texts from options.rs and the new ones from MF.toml. Without a version and at all 53 releases and levels, each name with and without NO, 35 values: 898,128 comparisons of the whole text, 0 differ. `only_up_to_level_12` is the same for every name.
- `MF` alone and an unknown version are the last release, as before. LEVEL-n goes by `meant`, both lines of level 12 by `since."level 12"`, as decided in the reviews of T0689.
- options::dump sees the moved arms: every directive of the file (alone, with NO, with "1") and every value which the old arms named is a line of mf.txt, compared at each release and place with the text of the refusal. hashes.tsv and mf.txt are not in the patch.
- Mistakes in the file are errors with their line, and a panic at first use for the built-in file. Messages and lines of the test were followed by hand. A wrong name of a directive fails lists_of_options_are_whole.
- Compile errors: none found (borrows, closures, lifetimes, toml_edit 0.25.21).
- unspecified-inventory.tsv: all 63 changed places point to the same line of code as before. dialect_questions.tsv has the 4 constants which are left. 213 directives is right. en, zh, ja agree, spacing is right.

For step 3, before the first arm of `micro_focus()` moves:
1. src/options/dump.rs, `lists_of_options_are_whole`: it asks for the names of the file, not for the values and NO forms of `[[X.form]]`. Today none is missing in mf.txt. But the values of `micro_focus()` are found by `words_of`, which reads Rust: each arm which goes into the data leaves this check, and a new, misspelt or lower-case value in the file is told by nothing. Add the forms of the file to `wanted`, and let the reader refuse a value which is not in capitals.
2. src/directive_files.rs, `directive`: `[A]` and then `[NOA]` is an error, `[NOA]` and then `[A]` is not. Check both ways, with a line in the test.

Format for the next tasks: good for T0853 (`Since` and `later` are generic, but private: make them pub(crate)) and for T0704 to T0707. T0698 needs more: a `page` for each record (`rules --why` shows it, today it is only inside the texts of `[why]`), the place of each statement, and a file whose name is not that of the vendor. All can be added without a change of what is there.

Not of this patch: tools/mf-manuals/ja-40-60-directive-changes.tsv has old line numbers of options.rs, and says that SSRANGE"3" is taken at every level, which does not hold.

### Step 2, 2026-12-27

2026-12-27 19:10 reviewer: **PASS** for step 2 (T0690-2.patch, tree bdb96fd19 → 056bb5150), with two small points to do before the EC2 run. By reading and by a script; nothing compiled, so options::dump on EC2 is still the proof.

To do:
1. src/options.rs:3970: the constant DIALECT_CAME_WITH_LEVEL_11 went, its doc comment stayed and is now the start of that of `MF_11_WITHOUT_BOOK_NE_3`. Remove the two lines.
2. src/options.rs, `apply_passing` (`s.name == "ARITHMETIC"`, and the names INTLEVEL and NOINTLEVEL) compares with the hyphens, while `micro_focus()` and the file do not count them. `$SET ARITH-METIC"MF"` after the first line of code at a release with `never` (LEVEL-1 to 15, 2.2, 2.2 Update 1): refused before by INITIAL, now taken without a word, as `late_initial` has nothing for `Never` and `does_same` holds. Older than this patch: before the first program a value which changes something (`ARITH-METIC"OSVS"`, `INT-LEVEL"4"`) is taken there in $SET. Compare without hyphens, with a test. options::dump has no such spelling.

Checked and right:
- The two points of step 1 are done, with tests: `forms_and_defaults()` is in `wanted`, values not in capitals are errors, `[NO-A]` then `[A]` is an error.
- No other change of behaviour: my own model takes the old tables, conditions and texts from options.rs and the new ones from both MF.toml. Without a version and at all 53 releases and levels, 1587 names (with NO, with hyphens), 33 values: 2,999,646 comparisons. Missing directives, missing and untold values with their texts and codes, and the four defaults: 0 differ. Places with the text of a late one: 841 differ, all of the 13 NO forms.
- The 13 NO forms: true on every way in. `micro_focus()` has no arm for them, with or without a value, and they are in no list of defaults or of those without effect, so each is `Refused("")`. `take` returns that before it looks at the place, for $SET, the command line, project and cobol.dir. `NOARITHMETIC` does not enter the branch for `never`. In lists of DIALECT (NOQUOTE, NOAPOST) nothing changes, as they are taken as before all.
- DIALECT up to level 10, DIALECT"RM" and DBSPACE"MIXED" before 2.3 Update 1 are now refused in `value_missing_at_level`: values are upper case by then, no list sets them, `apply_to_file` takes only HOSTARITHMETIC, and cobol.dir does not pass them over, as before.
- options::dump sees each moved fact: every name of the file, with NO too, every form and default is a line of mf.txt, compared at each release and place with the text; defaults are in the rows without options, DBCS by `dbcs_level_noticed`. hashes.tsv and mf.txt are not in the patch.
- Compile errors: none found.
- Inventory: 63 changed places, each on the same line of code as before. UDI073 and UDI074 stay at `value_untold_at_level`; the walk of tests/unspecified.rs reads their codes from directives/*.toml. dialect_questions.tsv: the 3 lines are the 3 constants which went.
- Docs: en, zh, ja agree, spacing right, no history or task ids added.

For the EC2 list: add `-p cobaltite-semantics arithmetic_in_set_cyadir_hrcdrhcdir1a`, as the place of ARITHMETIC moved. Without effect: tools/rename-mf-versions.js:78 still names NODBCS_ON_EVERY_PLATFORM.

- 2026-12-27 21:43 pm: steps 1 and 2 merged with batch 289, main 3d3c97cf4; the rest is paused by the user.

### Steps 3 to 5, 2026-12-28

2026-12-28 reviewer: **RETURNED** for steps 3 to 5 (T0690-3.patch). Read and scripts only; nothing compiled.

1. **directives/MF.toml cannot be parsed: 48 directives exist as both `[X]` and `[NOX]` tables.** `directive_files::directive` rejects the second table (`"NOBRIEF is there already, as BRIEF"`, `"NODBCSSOSI is there already, as DBCSSOSI"`, `"CANCELLBR is there already, as NOCANCELLBR"`, `"FCD3 is there already, as NOFCD3"`, `"NOJVMCLASSPATH is there already, as JVMCLASSPATH"`), so `Directives::parse` fails and `micro_focus()` panics in its `LazyLock`: every Micro Focus test and `options::dump` fails at once. The 48 pairs: BRIEF/NOBRIEF, CHANGEMESSAGE/NOCHANGEMESSAGE, COBIDY/NOCOBIDY, CONFIRM/NOCONFIRM, COPYLBR/NOCOPYLBR, COPYLIST/NOCOPYLIST, COPYLISTCOMMENT/NOCOPYLISTCOMMENT, DATE/NODATE, ECHO/NOECHO, ECHOALL/NOECHOALL, ERRLIST/NOERRLIST, ERRQ/NOERRQ, FLAGMIG/NOFLAGMIG, FLAGQ/NOFLAGQ, FLAGSINEDIT/NOFLAGSINEDIT, FORM/NOFORM, GNT/NOGNT, HIDEMESSAGE/NOHIDEMESSAGE, IMPLICITSCOPE/NOIMPLICITSCOPE, INFORETURN/NOINFORETURN, INT/NOINT, LIST/NOLIST, LISTWIDTH/NOLISTWIDTH, LW/NOLW, MAXERROR/NOMAXERROR, MOVELENCHECK/NOMOVELENCHECK, OBJ/NOOBJ, OPT/NOOPT, PREPLIST/NOPREPLIST, PRINT/NOPRINT, PROFILE/NOPROFILE, QUERY/NOQUERY, RAWLIST/NORAWLIST, REF/NOREF, REFNO/NOREFNO, SEQCHK/NOSEQCHK, SETTING/NOSETTING, SHOWDIR/NOSHOWDIR, STDERR/NOSTDERR, SUPFF/NOSUPFF, TIME/NOTIME, VERBOSE/NOVERBOSE, WARNING/NOWARNING, ZEROSEQ/NOZEROSEQ (MF.toml:5670-6216) plus FCD3/NOFCD3 (5063, 5676), CANCELLBR/NOCANCELLBR (5099, 5670), DBCSSOSI/NODBCSSOSI (5619, 5625), JVMCLASSPATH/NOJVMCLASSPATH (5682, 5688). Give each NO form as `no = true` under the base table (as ALIGN and 64KPARA do), keeping the asymmetric cases: FCD3 plain nothing + NO no-value refused; CANCELLBR plain nothing + NO no-value nothing; DBCSSOSI any nothing + NO any nothing; JVMCLASSPATH any refused + NO plain nothing (NO only at 0 arguments, old arm `is_plain`).

2. **NOPRINT-EXT and NO-SOURCETABSTOP are accepted before 2.3 Update 1 instead of refused.** MF.toml:3855-3861 and 4617-4623 have `no = true, plain = true, has = false, why = ..., since."VC-2.3-U1" = { has = true }, setting = ...`. Adding `plain = true` changes `Kind` from `NoValue` to `Plain`; `Directives::form` (directive_files.rs:341-343) finds the missing/untold state of a NO form with no value only for `Kind::NoValue`, so `value_missing_at_level` returns `None`; `outcome()` ignores the form state and returns the top-level `setting`, and `NOPRINT-EXT`/`NO-SOURCETABSTOP` at VC-2.1..VC-2.3 are taken (PrintExtension(None)/TabStop(None)) where old refused "which came with Visual COBOL and Enterprise Developer 2.3 Update 1 ... (HRCDRHCDIR58 / HRCDRHCDIRCE of Enterprise Developer 2.3)". Tests `micro_focus_values_by_product_hrcdrhcdirce_61_1z_5h_1u_2p_58` (options.rs:1259-1292) and `micro_focus_values_by_product_in_cobol_dir_hrcdrhcdirce_61` (1665-1692) fail; options_dump rows NOPRINTEXT/NOSOURCETABSTOP differ. Note that simply dropping `plain` back to `no = true` (NoValue, which matches 0 and >1 arguments) would also make `NOPRINTEXT(a,b)`/`NOSOURCETABSTOP(a,b)` accepted where old refused (old arm has `is_plain`, 0 arguments only); either teach `form()` to find the state of `no = true` + `plain = true`, or separate the state-only form from the outcome form without a duplicate selector.

3. **`ASSIGN-PRINTER()` is refused.** MF.toml:420-422 puts `no-value = true / refused = "as it has the name of a file, or the empty value () or \"\" (HRCDRHCDIR1E)"` before the `any = true / code = "assign-printer"` form. Zero arguments match `no-value`, so the code's branch `None if is_plain && s.text.ends_with(')') => Effect::NamesPrinterFiles(true)` (mf.rs:1536) is unreachable and `ASSIGN-PRINTER()`, `assignprinter ()` lose `names_printer_files` and are refused; old accepted them (options.rs:3014, and options_dump/mf.txt:153-155 rows `ASSIGN-PRINTER()`, `ASSIGN-PRINTER() NOASSIGN-PRINTER`, `ASSIGN-PRINTER() PRINT-EXT"PRN"`). Remove the `no-value` form; `code = "assign-printer"` already handles 0, 1 and >1 arguments exactly as the old arms did.

4. **NOCOMS85 is refused at VC-11.0, VC-12.0, LEVEL-24 and MF.** mf.rs:1655 moves the `only_up_to_level_12` check before the data lookup and exempts only `name == "COMS85" && is_plain`; for `NOCOMS85` (is_plain) `only_up_to_level_12("NOCOMS85")` is true (the helper resolves NO to COMS85) and it returns "which none of the 430 pages of the directives of Visual COBOL 11.0 has (HRCDRHCDIR01), nor its contents". Old arm `("NOCOMS85", _) if is_plain => Effect::None` (old options.rs:4874) was before the old check at 4939; data says `no = true / plain = true / nothing`. `$SET NOCOMS85` at those releases is now refused, and `DIALECT"MF"` at MF (its list sets NOCOMS85, mf.rs:312) is now refused as a whole; options_dump row 1819 and options.rs:580 fail. Exempt `NOCOMS85` with `is_plain` too (the check cannot simply move after the data lookup: all the other only-up-to-12 names now have `nothing`/`refused` outcomes in the file and must still get the 430-pages refusal first).

5. **tests/unspecified.rs:599 was not updated for the split and fails.** `points_without_values_are_refused_at_every_level` still scans only `crates/cobaltite-rules/src/options.rs` for `unsettled(` / `unsettled_why(`; after the split all such calls are in `src/options/{reading,settings,mf,ibm,openesql}.rs`, and the test's `codes.contains("UDI059")` fails because UDI059 now appears only in `reading.rs:328` (not in the 27 TOML `unsettled` codes). It also stops checking the value-less points that remain in Rust code (UDI003, UDI004, UDI005, UDI006, UDI008, UDI009 to UDI011, UDI013, UDI015, UDI038, UDI040, UDI059, UDI060, UDI063, UDI064, UDI066, UDI065, UDI070 to UDI072). Point the place to the folder `crates/cobaltite-rules/src/options` (the loop already handles a directory), keeping the skip of `Effect::Unsettled(unsettled_why(decision`.

6. Minor, docs: `docs/{,zh/,ja/}execution/semantic-rules.md` and the MF.toml header say what computes and the settings are in `src/options.rs`; after step 5 `outcome_effect`, `setting_effect`, `by_code`, `knows_setting`, `knows_code` and the other `code` functions are in `src/options/mf.rs` (and helpers in reading/settings/ibm/openesql). Say `src/options.rs` as the module or name the files.

7. Minor, inventory: 11 retired rows in docs/unspecified-inventory.tsv (lines 344-355) point to shifted, unrelated lines of the new options.rs: UDI041 :2411 (OLDCOPY at 2421), UDI042 :2420 (2430), UDI043 :2422 (2432), UDI044 :2424 (2434), UDI045 :2425 (2435), UDI047 :2427 (2437), UDI048 :2432 (2442), UDI049 :2433 (2443), UDI050 :677 (687 or 2902), UDI051 :3141 (3157), UDI052 :3160 (3170). Check UDI046 (MF.toml:2856 is `unsettled = "UDI036"`, the text is on 2857).

8. Nit: forms after `other-than = []` are unreachable: LANGLEVEL `value = "24" nothing` (MF.toml:3069), REPORTLINE `value = "256"`, SYMBSTART `value = "1"`, SYSPUNCH `value = "132"`; outcome is the same through the `code` arm, so no behaviour change, but the LANGLEVEL one reads as if "24" were nothing rather than MfLevel(24).

Checked and right:
- Step 5 is moves only: all functions, structs, enums and constants of old options.rs are byte-identical in the new modules (only `pub`/`pub(crate)` changed; `ISO2002`/`ANS74`/`COMP5_PORTABLE` only lost the space after `=`), all doc comments came along, no moved private item is used outside its module, all public items and the crate-internal names other crates use (`options::settings`, `open_esql`, `cics_ecm`, `ibm`, etc.) are reexported, and dump.rs reads all modules.
- The 42 `code` arms are all present and in `knows_code`; every TOML setting key/value has an arm in `setting_effect` and every setting key is in `knows_setting` (168 pairs checked); no arm lost. `code = "dialect"`, `mf-level`, `p64`/`no-p64`, `no-cobol370`, `defaultbyte`, `copy-path`, `flag-std`, `mfsync`, `ooctrl`, `prototype`, `trunc-inc`, `currency-sign` reproduce the old guards and texts; the 16 release-changing outcomes are COMP5-BYTE-ORDER, COMS85 and RTNCODE-SIZE"8" and those three reproduce the old guards at every release. Dead forms do not change outcome.
- The second and third bugs above aside, the data move matches the old arms by reading: managed, without-effect, 64K list, defaults (all 124 MF_DEFAULTS/MF_PAGE_DEFAULTS entries), real forms, NO forms (including old `None` = 0 or >1 arguments as `no-value`), points, outside-only and the two NO forms with state.
- `wanted` in dump.rs: 1,574 strings from names/NO/forms/defaults all present in mf.txt; hashes.tsv and mf.txt untouched.
- T0693: FILETYPE"21" state and `setting = { file_type = 21 }`, FILETYPE"0" and other-than are in the data; T0693's tests and docs untouched.
- Docs en/zh/ja agree, CJK spacing right, no history or task ids added; no vendor comparison; Cargo.lock untouched.
