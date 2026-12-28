---
id: T0693
title: Micro Focus - FILETYPE"21" accepted; only indexed files of RM format are refused, at OPEN (split a)
state: merged
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.6
actual_min: 202
progress: 100
depends: [T0690]
claims: [crates/cobaltite-rules FILETYPE and IDXFORMAT arms and their MF.toml records, crates/cobaltite-ir/src/files.rs, crates/cobaltite-ir/src/lower.rs, docs (en, zh, ja), reference pages of T0687]
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0693-mf-filetype21
branch: t0693-mf-filetype21
commits: []
started: 2026-12-27 19:49
updated: 2026-12-28 11:22
---

## Brief

By GUID-8F9ACEE9 and GUID-D5474B13, DIALECT"RM" makes only indexed files RM format; sequential, line sequential and relative files keep the formats of the File Handler unless extfh.cfg has INTEROP=RM. sjz1742952238557 is worded for all files: record the conflict. Brings the evidence text and the pages of T0687 into the repo.

Evidence: tasks/T0687-rm-file-formats-research.md, Result. Tests name the page IDs; docs in three languages.

## Time

- 2026-12-27 19:49 → 20:01 (12 min) runtime-engineer
- 2026-12-28 01:25 → 02:53 (88 min) runtime-engineer
- 2026-12-28 04:18 → 04:46 (28 min) runtime-engineer
- 2026-12-28 08:55 → 09:43 (48 min) runtime-engineer
- 2026-12-28 10:09 → 10:25 (16 min) runtime-engineer
- 2026-12-28 11:12 → 11:22 (10 min) runtime-engineer

## Log

- 2026-12-26 17:26 pm: created from the split of T0598.
- 2026-12-27 20:01 runtime-engineer: PAUSED by the user, not finished. Nothing was compiled, run or committed. The code and its tests are written; docs, inventory, reference pages and self-check are not. Patch: C:/Users/lhttjdr/.cobaltite/patches/T0693.patch, against the index of the worktree (tree 79146f76f = main 07a061646 with ten patches); `git apply --check` passes. The worktree has the same, unstaged.

### Done (code and tests, by reading only)

- cobaltite-rules: `FILETYPE"0"` and `"21"` are taken and set `file_type` and `index_format` (options.rs, dump.rs); other values stay refused. directives/MF.toml: `"21"` from 2.2 Update 2 on.
- cobaltite-ir files.rs: FILE STATUS with FILETYPE"21" is refused at its clause. The refusal at OPEN (and SORT/MERGE USING/GIVING) of an indexed file was there already (`check_index_format`); only its text for 21 is longer. It is no registered point, so it has no other level. The OPEN of the runtime is not touched (T0844).
- DIALECT"RM": FILETYPE"21" was the last refused directive of its list, so the settings are now taken from 2.3 Update 2 on. Running such a program stays refused, by `Settings::why_not_run` (options.rs), asked in lower.rs.
- Tests: `filetype_sets_idxformat_hrcdrhcdir37_nip1742952235334`; mf_run_time_directives.rs, three `filetype_21_*` / `file_status_with_filetype_21_*`; java micro_focus.rs `filetype_21_guid_8f9acee9_nip1742952235334_bkcgcgrmscs003`; compile.rs `filetype_21_refused_when_compiling_as_run_does_*` and the case compile/filetype-21-mf; the DIALECT"RM" tests adapted and renamed `..._guid_ffb75d4d_sjz1742952238557`.

### Found

- HRCDRHCDIR37, nip1742952235334: FILETYPE"n" sets IDXFORMAT"n"; DIALECT"RM" sets FILETYPE"21"; $SET anywhere. 21 is on the page from 2.2 Update 2 on; 2.1 to 2.2 Update 1 have 12-255 reserved, cyadir of Server Express 15-255.
- GUID-8F9ACEE9, GUID-D5474B13: sequential and relative files stay with the File Handler unless INTEROP=RM (T0694). Conflict: sjz1742952238557 / GUID-DE0AF376 asks for FILETYPE"21" for existing RM files without naming an organization. The pages which name it are followed.
- BKCGCGRMSCS003 (2.3 U1 to 11.0), uxs1742952241456 (12.0), HRLHLHDRMF01U923 (2.3 on): with FILETYPE"21" the statuses are always those of RM/COBOL (9/065 is 93, 9/068 is 99). Not done (T0598), hence the refusal of FILE STATUS.
- sjz1742952238557 has about 45 behaviours of DIALECT"RM" beyond its list (T0599); some would differ silently, hence `why_not_run`. Remove it when they are done.
- Side effects: FILETYPE"0" now sets IDXFORMAT"0", so it wins over IDXFORMAT of extfh.cfg; and `$SET FILETYPE"0"` inside a program is now refused ("not before a program"), as IDXFORMAT"0" is. The second stops programs which run on main: decide when going on.
- Doubts: "other than indexed files" need CALLFH by the FILETYPE page (GUID-8F9ACEE9 followed); a run-time error shows 9/065, not the RM number. FILETYPE"3", "4", "8", "12", "17" might be taken in the same way.

### Left

1. Read the code once more for compile errors; the last edits (`why_not_run`) were made just before the pause.
2. docs/unspecified-inventory.tsv: line numbers of options.rs, cobaltite-ir files.rs and lower.rs have moved.
3. Docs en/zh/ja, none begun: compatibility/options.md (FILETYPE row), option-effects.md (FILE STATUS and DIALECT"RM" bullets, names of the two renamed tests, "FILETYPE other than "0""), execution.md (after the paragraph on the directive IDXFORMAT), README.md (paragraph "The directives of 2.1 to 2.3 Update 2": FILETYPE"21" from 2.2 Update 2; why DIALECT"RM" is refused); evidence/micro-focus.md (mf-dialect-rm-bs2000: lead and the two RM rows), evidence/README.md (T0592 section, and the text in the Result of T0687).
4. Pages in C:/Users/lhttjdr/.cobaltite/pending-reference/T0687 into reference/ with README.md, SHA256SUMS and S3; not wotsit.org, Tek-Tips, rm-decode. The VC230U2 ones were 404.
5. hashes.tsv, on EC2: `COBALTITE_WRITE_OPTIONS_DUMP=1 COBALTITE_GOLDEN=full cargo test --locked -p cobaltite-rules --lib options::dump`. Expected: rows mf FILETYPE"0", FILETYPE"21", DIALECT"RM"; new rows `(none) file_type`; the `after` column of most mf rows.
6. EC2: `cargo check --locked --workspace --tests`; then `cargo test --locked --no-fail-fast` with `-p cobaltite-rules`; `-p cobaltite-interp --test mf_run_time_directives --test micro_focus_dialects --test micro_focus_conventions --test micro_focus`; `-p cobaltite-semantics --test model --test options`; `-p cobaltite-java --test micro_focus`; `-p cobaltite-parser --test issues --test dialects`; `-p cobaltite-cli --test compile --test check_for --test rules --test guide_directives --test graph --test unspecified`.
7. Self-check of .claude/rules/testing.md, new patch.

- 2026-12-27 20:01 pm: paused by the user. On resuming: `$SET FILETYPE"0"` in a program goes on running as on main, unless a page forbids it; DIALECT"RM" stays not run until T0598 and T0599. Bring T0693.patch onto main first.
- 2026-12-28 01:25 runtime-engineer: resumed; read Left items and T0687 Result, reread the changed code against types/helpers and the tests (files.rs child_named/error, lower.rs Error/position/parent, options.rs Settings/Effect/place arm); read the FILETYPE pages of 2.1 to 2.2 U2 to confirm 21 from 2.2 Update 2 on.
- 2026-12-28 02:53 runtime-engineer: PM decision on `$SET FILETYPE"0"` in a program: the Effect::FileType arm does nothing at Place::InProgram, so a program with it runs as on main; added options.rs assertions and interp test `filetype_in_a_program_hrcdrhcdir37`; also compile case `filetype-0-extfh-mf` (FILETYPE"0" wins over extfh.cfg IDXFORMAT=3).
- 2026-12-28 02:53 runtime-engineer: inventory: docs/unspecified-inventory.tsv remapped from main's file to the new lines of options.rs, cobaltite-ir files.rs and lower.rs (81 rows, diff 81/81, only the site column).
- 2026-12-28 02:53 runtime-engineer: docs en/zh/ja written: compatibility/options.md FILETYPE row; option-effects.md FILE STATUS and DIALECT"RM" bullets, renamed tests, FILETYPE other than "0"/"21", test lists; execution.md FILETYPE paragraphs after IDXFORMAT, DIALECT"RM" sentences, COBDATA sentence; compatibility/README.md 2.1-2.3 paragraph; evidence/micro-focus.md mf-dialect-rm-bs2000 lead, two RM rows, Stored; evidence/README.md T0592 lead and new rm-cobol-file-formats record.
- 2026-12-28 02:53 runtime-engineer: reference: 59 pages of pending-reference/T0687 copied to reference/ of the main checkout (51 micro-focus pages: 10+10+23 from mf/ into visual-cobol-{5.0,8.0,11.0}-ja and 8 from last/ into 11.0; 6 extend 9.2.5 pages into acucobol/acucobol-gt-9.2.5/rm-cobol/; RM/COBOL 12.20 User Guide and CodeBridge guide into rm-cobol/); sources.tsv lines added (10+10+31, and BKCGCGRMSCS003); worktree reference/README.md 4 rows and SHA256SUMS 59 lines, hashes checked against the copied files. Not stored: wotsit.org, Tek-Tips, rm-decode (decision), Liant old guides/FAQs (all rights reserved, cited only), VC230U2 404s, mf-toc (already in reference), supp1220.pdf (HTML misnamed), a_BKTRTRAREMS004 (not fetched). S3 backup left to the PM.
- 2026-12-28 02:53 runtime-engineer: self-check of .claude/rules/testing.md "Before reporting" by reading twice: no compile errors found; every refusal added or moved has a test at its place; no registered unspecified point added; no program which runs on main stops or changes (FILETYPE"0" in a program stays a no-op; FILETYPE"21" and DIALECT"RM" were refused on main), so docs/using is unchanged; docs cite page IDs all named in code/tests (simulated manual_pages ids); CJK spacing checked; patch T0693.patch renewed (1796 lines, 43 files, whole diff of the worktree against main; `git apply --check` on main passes). Nothing compiled or run, no commit.
- 2026-12-28 02:53 runtime-engineer: state blocked: needs EC2. Run first `COBALTITE_WRITE_OPTIONS_DUMP=1 COBALTITE_GOLDEN=full cargo test --locked -p cobaltite-rules --lib options::dump` and commit the regenerated crates/cobaltite-rules/tests/options_dump/hashes.tsv: expected new rows `(none) file_type` for mf, ibm, gc and iso; changed `mf FILETYPE"0"`, `mf FILETYPE"21"`, `mf DIALECT"RM"` (alone/under); changed `after` column of mf rows whose effect after DIALECT"RM" differs (full golden). Then `cargo check --locked --workspace --tests`; `cargo test --locked --no-fail-fast` with `-p cobaltite-rules` (includes manual_pages); `-p cobaltite-interp --test mf_run_time_directives --test micro_focus_dialects --test micro_focus_conventions --test micro_focus`; `-p cobaltite-semantics --test model --test options`; `-p cobaltite-java --test micro_focus`; `-p cobaltite-parser --test issues --test dialects`; `-p cobaltite-cli --test compile --test check_for --test rules --test guide_directives --test graph --test unspecified`. Progress 85% = Left 1-5 and 7 done; EC2 tests and writing hashes.tsv left.
- 2026-12-28 04:46 runtime-engineer: review fixes (1, 2): reference/README.md rows and docs/evidence/micro-focus.md (en/zh/ja) now say the ten RM/COBOL pages are in all three sets and BKCGCGRMSCS003, GUID-D5474B13, the conversion/utility pages and the REBUILD pages only in 11.0; the acucobol-gt-9.2.5/rm-cobol row has the Wayback capture timestamps (003 20250320012417, 005 20250425131743, 006 20250327041952, 007 20250425132735, 008 20250420093659; acu925b has no Wayback capture and is from the live page), and reference/acucobol/acucobol-gt-9.2.5/rm-cobol/sources.tsv now has the six lines (main checkout, ignored).
- 2026-12-28 04:46 runtime-engineer: review fixes (3, 4, 5): execution.md COBDATA bullet (en/zh/ja) now refuses only an `IDXFORMAT` other than "0"/"8", which `FILETYPE"21"` sets too, at OPEN (no `FILETYPE"8"`); the FILE STATUS with FILETYPE"21" test covers indexed too (refused; IDXFORMAT"21" refused at OPEN; plain runnable lowered ok); directive_files.rs no longer asserts FILETYPE"11" at LEVEL-1 and its comment notes no page names it before level 11 (no behaviour change). T0693.patch renewed (1813 lines, 43 files; applies cleanly to main). Progress 90% = review fixes folded; EC2 tests, hashes.tsv and commit left.

- 2026-12-28 09:43 pm: paused by the user; box stopped; patches as last renewed in C:/Users/lhttjdr/.cobaltite/patches/.

## Result

Left 1-7 answered in the log of 2026-12-28 02:53; review points 1-5 folded in the log of 2026-12-28 04:46; first EC2 results in the log of 2026-12-28 09:05 to 11:22. Worktree `C:/Users/lhttjdr/Workspace/koopa-rs-t0693-mf-filetype21` (branch t0693-mf-filetype21, on main cee675998): code, tests, docs (en/zh/ja), inventory, regenerated `crates/cobaltite-rules/tests/options_dump/hashes.tsv`, reference README/SHA256SUMS; not committed yet. Patch: `C:/Users/lhttjdr/.cobaltite/patches/T0693.patch` (whole diff against main, 2512 lines, 44 files; applies cleanly to main). Reference pages of T0687 are copied into `C:/Users/lhttjdr/Workspace/koopa-rs/reference/` (ignored by git) with their `sources.tsv` lines (including the six acucobol pages); S3 sync is the PM's.

On EC2 so far: `options::dump` regenerated hashes.tsv (4 new `(none) file_type` rows, 133 mf rows changed), `cargo check --locked --workspace --tests` 0 warnings, `cobaltite-rules` all green, semantics (46+15) and java micro_focus (128) green; interp `mf_run_time_directives` had one failure (`filetype_21_leaves_other_than_indexed_files_guid_8f9acee9_guid_d5474b13`, line sequential needs the platform in rules) fixed with `shown_on_the_platform`; the other three interp targets green (190/27/23). Still to run on the next box start: the fixed `mf_run_time_directives`, `-p cobaltite-parser --test issues --test dialects`, and `-p cobaltite-cli --test compile --test check_for --test rules --test guide_directives --test graph --test unspecified`; then commit with the Claude Code trailer. No user guide change: no program that runs on main stops or changes.

## Review

Verdict: **PASS** (reading review; ready for EC2; nothing compiled or run yet).

Checked by reading:
- T0693.patch applies to main 47bd2243f (`git apply --check`) and contains nothing of T0690.
- Code: FILETYPE"0"/"21" taken from 2.2 Update 2 (VC-2.2-U2 checked against the ED 2.2 U2 page: 21 RM, 22-255 reserved; 2.1 to 2.2 U1: 12-255 reserved); `$SET FILETYPE"0"` in a program is a no-op (`Effect::FileType(0)` arm), FILETYPE"21" there refused "not before a program"; FILE STATUS with FILETYPE"21" refused in `describe_file`; indexed OPEN/SORT/MERGE refused through `check_index_format` (message for 21 longer); sequential/relative untouched (`index_format` filtered to indexed); `DIALECT"RM"` settings taken 2.3 U2+ and `why_not_run` refused at top-level programs in lower.rs (shared by run, compile, Java). No program that runs on main stops or changes.
- Tests: every new refusal is reached at its place in options.rs, cobaltite-interp, cobaltite-java (with `check_groups_by` cross-check) and cobaltite-cli compile; `mf_directives.rs` and `directive_files.rs` updated; test helpers/insertion points checked for compile errors and stolen `#[test]`.
- Inventory: all 81 changed rows of `docs/unspecified-inventory.tsv` point to the same source line content as before, in options.rs / files.rs / lower.rs.
- Reference: 59 SHA256SUMS lines match the 59 copied files; the 51 micro-focus pages are in their folders' `sources.tsv`; all 59 are vendor manuals (amc.rocketsoftware.co.jp, docs-be.rocketsoftware.com, Wayback of microfocus.com docs). `reference/` is gitignored (`/reference/*`), so they do not enter the public repo; only `reference/README.md` rows and hashes are committed. Community sources (wotsit.org, Tek-Tips, Liant, rm-decode, comp.lang.cobol) are cited only, not stored.
- Docs: en/zh/ja changed together; conclusions only and no new task ids in added lines; CJK spacing checked; compatibility/options.md FILETYPE row updated in all three; anchors exist; cited page IDs all named in code/tests. No vendor compiler comparison added.

Pending on EC2 (already in Left/log, not defects): compile checks, the test list, regenerating `crates/cobaltite-rules/tests/options_dump/hashes.tsv` (expected new `(none) file_type` rows for mf/ibm/gc/iso; changed mf FILETYPE"0", FILETYPE"21", DIALECT"RM" rows and the `after` column), then commit.

Doubts (minor, fixable in the same commit):
1. `docs/evidence/micro-focus.md` (en/ja/zh) says "the RM/COBOL pages of each set (BKCGCGRMSCS003, GUID-8F9ACEE9, GUID-D5474B13 and others)"; GUID-D5474B13 is only in visual-cobol-11.0-ja (not 5.0/8.0). `reference/README.md` groups it the same way.
2. The six `acucobol/acucobol-gt-9.2.5/rm-cobol/` pages have no `sources.tsv`/`toc.tsv` and the README row has no Wayback capture timestamp, unlike neighbouring rows.
3. execution.md (en/ja/zh) COBDATA bullet says "an `IDXFORMAT` or `FILETYPE` other than `"0"` and `"8"` is refused where an indexed file is opened": `FILETYPE"8"` is not a value of the page and other FILETYPE values are refused at the directive; only `"21"` is refused at the OPEN.
4. `file_status_with_filetype_21_refused_*` covers sequential, line sequential and relative, not indexed (same clause before the OPEN).
5. `directive_files.rs` asserts `("FILETYPE", Some("11"), "LEVEL-1", ...)`; no page before level 11 is named for that value (no behaviour change from main: unknown forms pass at all releases).
- 2026-12-28 05:54 runtime-engineer: EC2 round: `box.sh status` says stopped and `ec2.sh t0693-mf-filetype21` times out on ssh to 35.79.226.2; `box.sh admit` says the box is stopped. Nothing run, nothing committed; the log in ec2.md notes it; needs the PM to start the box (only PM runs up).
- 2026-12-28 09:05 runtime-engineer: EC2: `COBALTITE_WRITE_OPTIONS_DUMP=1 COBALTITE_GOLDEN=full cargo test --locked -p cobaltite-rules --lib options::dump` ok; hashes.tsv copied back (136 insertions, 132 deletions: new `(none) file_type` rows for mf/ibm/gc/iso, 133 changed mf rows); `cargo check --locked --workspace --tests` 0 warnings; `-p cobaltite-rules` all test results ok (exit 0).
- 2026-12-28 09:30 runtime-engineer: EC2 test groups: semantics (46+15) and java micro_focus (128) green; interp mf_run_time_directives 1 failed (`filetype_21_leaves_other_than_indexed_files_guid_8f9acee9_guid_d5474b13`: LINE SEQUENTIAL write needs the platform in the rules, BKFHFHORGSS005); other three interp targets green (190/27/23); parser and cli groups did not run (box stopped, ssh closed).
- 2026-12-28 11:22 runtime-engineer: fixed the failed test with `shown_on_the_platform` in mf_run_time_directives.rs (rules platform Windows on Windows, Unix otherwise); not rerun on EC2 (box stopped by the PM, waiting for the next start). Worktree staged (44 files, hashes.tsv included); T0693.patch renewed (2512 lines, applies cleanly to main). No options.rs or MF.toml code lines changed since 04:46 (T0690-3 base unaffected). No commit; state blocked needs EC2.
