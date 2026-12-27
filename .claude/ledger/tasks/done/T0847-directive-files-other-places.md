---
id: T0847
title: Micro Focus - directive files missed in silence - cobol.dir and cobopt in COBDIR itself (older products), COBOPT as a path, directives.mf
state: merged
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.5
started: 2026-12-27 15:49
actual_min: 47
progress: 100
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0845-cobdir
branch: t0845-cobdir
depends: [T0845]
claims: [directives.rs]
commits: [aabcc88b9]
---

## Brief

Found in T0845. Directives which a compiler would take are left out without a word:
1. Server Express 4.0 SP2, COBOL for UNIX 3.2, 2.1 to 2.2 Update 1: cobol.dir is in $COBDIR itself (3.2 also cobopt); Cobaltite looks only in etc. Look where the page of the version says; without a version, by the rule for the default version, and say so if the other place has a file.
2. COBOPT may be the path of an options file (cyaenv): read it as the page says.
3. directives.mf (contents of Enterprise Developer 9.0): find what it is; handled, or named as not read when it is there.
Tests for each version side, page IDs, guide en/zh/ja. Code first, on top of T0845.patch, saved as T0847.patch.

## Time

- 2026-12-27 15:49 → 2026-12-27 16:04 runtime-engineer (15 min, with the review of T0845)
- 2026-12-27 16:10 → 2026-12-27 16:42 runtime-engineer (32 min)

## Log

- 2026-12-27 15:50 pm: created from T0845.
- 2026-12-27 15:49 runtime-engineer: started on the PM's message; the owner field said grammar-engineer, changed.
- 2026-12-27 16:04 runtime-engineer: needs EC2. Code, tests and docs written, not compiled, not committed: patches/T0847.patch, to be applied after patches/T0845.patch (on 2e8aa757f). Beyond the claims: cobaltite-project/src/lib.rs and cobaltite-cli/src/main.rs (they pass the version), reference/README.md and SHA256SUMS (31 pages added to reference/, backup synced).
  - To run: -p cobaltite-rules --lib directives; -p cobaltite-rules --test manual_pages --test docs_contents --test mf_directives --test dialect_questions --test unspecified; -p cobaltite-interp --test cobsql --test cics_options; -p cobaltite-semantics --test options --test calls --test model; -p cobaltite-parser --test speed --test dialects; -p cobaltite-project; -p cobaltite-cli --bin cobaltite detect; -p cobaltite-cli --test guide_directives --test guide_copybooks --test copybooks --test project --test mf_tabs --test rules --test detect; then check --workspace --tests for warnings; all with --locked --no-fail-fast.
  - To look at on the box: exit code and message of analyze; compile refuses before it needs clang; inputs now have directives.mf of each folder above and MFCROW_DISABLE.
- 2026-12-27 16:13 runtime-engineer: the five points of the review corrected; patches/T0847.patch saved, ready for the second look; tests started on the box.
- 2026-12-27 16:42 runtime-engineer: the tests on the box found a defect which the review did not see: `--dialect MF` without a version reached the lookup as MF:12.0, so a cobol.dir in $COBDIR itself was still passed over in silence. Corrected in main.rs (the dialect as given counts for the lookup, as in a project), after the PASS. Test corrections: `dialect = "mf"` in the projects, exit code 0 of analyze (as its page says), a source for check --project.

- 2026-12-27 17:37 pm: merged with batch 288, main 279f4e789.

## Result

Committed with T0845 as aabcc88b9; tests in T0845. gather_for takes the version of the rules. cobol.dir: $COBDIR itself at 3.2, SX4.0SP2, SX5.0, 2.1 to 2.2U1, 2.3; $COBDIR/etc at 2.2U2, 2.3U1 and later. cobopt: $COBDIR at 3.2, etc from SX4.0SP2 on. Refused, if the file gives a directive: either place where no page was found; $COBDIR itself without a version; etc/cobol.dir at 2.3 (its page disagrees with those of 2.2U2 and 2.3U1). COBOPT as the path of a file is read; a missing one is an error. directives.mf (from 9.0 on) is not read: refused where one with a directive would count, off with MFCROW_DISABLE=Y or true.

### Review

Verdict: **RETURNED** (T0847.patch after T0845.patch on 2e8aa757f, equal to the worktree; by reading, nothing compiled or run).

1. **The remedy NOCOBOLDIR drops the file which counts (confirmed by reading).** directives.rs, `instead` of cobol.dir: "put it in the current folder ... if it counts, or give NOCOBOLDIR if it does not". `look` looks at the other place first, so it refuses also where both places have a file. MF:2.3 with `$COBDIR/cobol.dir` (NOMF) and `$COBDIR/etc/cobol.dir` (OSVS): if that of etc does not count, NOCOBOLDIR leaves out NOMF too, in silence. The same without a version (own file refused, that of etc lost) and where no page was found. `place_of_cobol_dir_by_version_hhbuchcomp09` even has it as right (`place-none`, NOCOBOLDIR gives only NOCOBOLDIR). Say it as the message for a list does: put the cobol.dir which counts in the current folder, or NOCOBOLDIR if none counts. Test with both files.
2. **The remedy for cobopt drops cobol.dir in silence.** Message and guide: "set COBOPT to its path, and COBDIR to a folder without a cobopt". The cobol.dir of the old COBDIR is then not read (no version, `$COBDIR/cobopt` and `$COBDIR/etc/cobol.dir`: refused, remedy followed, the directives of cobol.dir are gone). It is point 4 of the review of T0845 again. The message also says nothing for a cobopt which does not count, or for a COBOPT which has options already. Tell to copy cobol.dir to the current folder first (en, zh, ja). No test runs this remedy; the unit test only looks for its words.
3. **Guide: messages without a row or a remedy.** The table of directives.md has no row for the cobol.dir message of 2.3 and none for the two of cobopt (no version; no page). The remedies below are for "a version whose page was not found", so MF:2.3 has none. Neither is run through the command: guide_directives.rs has no 2.3 and no refused cobopt by version (only the unit tests reach them). Add rows, the remedy for 2.3 and the runs, alone and in a project.
4. Small: a `directives.mf` whose blocks are only for other sources (`[*.psb]`, `[*.dbd]`, `[*.mfs]`, as in the example oex1742953089935 of 12.0) stops every COBOL program, though nothing changes for it. options.md says "where one would count". Either leave out blocks whose patterns can only match such extensions, or say in the guide that any directive in the file counts.
5. Small: `docs/ai/graph-export/units.md` (en, zh, ja) names only `cobol.dir` and `$COBDIR/etc/cobopt` among the paths probed: `$COBDIR/cobol.dir`, `$COBDIR/cobopt`, the file of COBOPT and `directives.mf` of each folder above are missing. No test has them in the key: extend `index_key_has_cobol_dir_and_rule_files` (project.rs), a new directives.mf and a changed file of COBOPT.

In order:
- **Places by version, read in the pages:** system-reference-1-39 (3.2: `$COBDIR`, cobopt too); cycobc of SX 4.0 SP2, 5.0, 5.1 (`$COBDIR`; cobopt in etc); HHBUCHCOMP09 of 2.1, 2.2, 2.2U1 and 2.3 (`$COBDIR`), of 2.2U2, 2.3U1, 2.3U2 and 3.0 to 11.0, and dee1742952353017 of 11.0 and 12.0 (etc). cyadir of OC 4.1 and SX 1.0 to 2.2 SP1 tells no place.
- **Refusing etc/cobol.dir at 2.3 is right:** its page disagrees with those before and after it. That in `$COBDIR` itself is read, as its page says.
- COBOPT as a path: cyaenv, cycobc, system-reference-1-39 and -2-78. COBOPT with options, `set` or `cobextn:` goes as before. MFCROW_DISABLE: Y in 9.0, true in 12.0.
- directives.mf: the folders above up to `@root`, from 9.0 on; 8.0 and older not.
- Not stopped: no such file, a file without a directive in the other place, NOCOBOLDIR, one in the current folder. A `cobopt` without a directive and without `platform` is still an error with one folder, as on main (semantic-rules.md).
- check, lint, run, compile and java take gather_for in main.rs, projects and analyze that of cobaltite-project, with the version in its key; every file and MFCROW_DISABLE are told to the inputs.
- No compile error found; nothing outside the patch calls what changed. No `#[test]` taken. en, zh and ja changed together; the search is recorded.

**Second look, 2026-12-27: RETURNED for one line of a test** (T0847.patch of 16:13; by reading, nothing run by the reviewer). The five points are closed in code, messages, guide (en, zh, ja) and tests.

1. **`place_of_cobopt_by_version_guid_bc811861` must fail** (directives.rs:999): it looks for "set COBOPT to its path", but the message now says "set COBDIR to a folder without a cobopt, and COBOPT to the path of the cobopt which counts". Change the assertion to the new words. With that, and the tests green, it is a PASS; no third look is needed.
2. Save the patch again: the English `units.md` of the worktree is newer than that of the patch, which leaves out `cobol.dir` in the current folder.
