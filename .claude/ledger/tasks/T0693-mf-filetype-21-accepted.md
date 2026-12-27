---
id: T0693
title: Micro Focus - FILETYPE"21" accepted; only indexed files of RM format are refused, at OPEN (split a)
state: running
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.6
actual_min: 12
progress: 50
depends: [T0690]
claims: [crates/cobaltite-rules FILETYPE and IDXFORMAT arms and their MF.toml records, crates/cobaltite-ir/src/files.rs, crates/cobaltite-ir/src/lower.rs, docs (en, zh, ja), reference pages of T0687]
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0693-mf-filetype21
branch: t0693-mf-filetype21
commits: []
started: 2026-12-27 19:49
updated: 2026-12-28 01:25
---

## Brief

By GUID-8F9ACEE9 and GUID-D5474B13, DIALECT"RM" makes only indexed files RM format; sequential, line sequential and relative files keep the formats of the File Handler unless extfh.cfg has INTEROP=RM. sjz1742952238557 is worded for all files: record the conflict. Brings the evidence text and the pages of T0687 into the repo.

Evidence: tasks/T0687-rm-file-formats-research.md, Result. Tests name the page IDs; docs in three languages.

## Time

- 2026-12-27 19:49 → 20:01 (12 min) runtime-engineer
- 2026-12-28 01:25 → (open) runtime-engineer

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
