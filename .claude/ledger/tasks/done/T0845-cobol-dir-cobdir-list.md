---
id: T0845
title: Micro Focus - cobol.dir and cobopt are left out in silence when COBDIR is a list of folders
state: merged
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.4
started: 2026-12-27 15:35
actual_min: 13
progress: 100
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0845-cobdir
branch: t0845-cobdir
depends: []
claims: [directives.rs gather_with]
commits: [aabcc88b9]
---

## Brief

`gather_with` in directives.rs looks for `etc/cobol.dir` and `etc/cobopt` below the whole value of COBDIR. With a list (`/a:/b`, `C:\a;C:\b`), usual on real installations, the file is not found and its directives are not set, without a word: wrong result in silence.
Research first: what the manuals say of cobol.dir / cobopt with a list (Server Express, 2.x, Net Express, COBDIR pages). Then: each folder in the order the pages give; if they are silent (search recorded in docs/evidence/README.md), the rule which patches/T0834-T0836-T0837.patch has for extfh.cfg: none found, go on; one or more found and it would count, say so and refuse, with what to set instead.
Same in check, analyze, run, compile, java. Tests with `:` and `;`; guide in en/zh/ja. Code first; the base is main 2e8aa757f.

## Time

- 2026-12-27 15:35 → 2026-12-27 15:48 runtime-engineer (13 min)

## Log

- 2026-12-27 15:26 pm: created from T0837.
- 2026-12-27 15:48 runtime-engineer: needs EC2. Code, tests and docs written, not compiled, not committed: patches/T0845.patch (on 2e8aa757f).
  - No page tells whether cobol.dir, cobopt or a file of USE is looked for in each path of a list (docs/evidence/README.md#mf-cobdir-list in the patch). So: none found, go on; found and it would count, refused with what to do. cobsql.dir is looked for along the list, as its page says.
  - To run, all with --locked --no-fail-fast: -p cobaltite-rules --lib directives; -p cobaltite-rules --test manual_pages --test docs_contents --test mf_directives --test dialect_questions --test unspecified; -p cobaltite-interp --test cobsql; -p cobaltite-semantics --test options; -p cobaltite-parser --test speed --test dialects; -p cobaltite-project; -p cobaltite-cli --test guide_directives --test guide_copybooks --test copybooks --test project --test mf_tabs; then check --workspace --tests for warnings.
  - To look at on the box: the exit code and the place of the message of analyze (guide test cobdir_with_several_folders_...); compile refuses before it needs clang.
  - Patch T0834-T0836-T0837: git apply --check on this worktree fails in apps/cobaltite-cli/tests/unit_test.rs:589 alone, a file which T0845 does not touch.

- 2026-12-27 16:04 runtime-engineer: the four points of the review corrected, patches/T0845.patch saved again (time counted in T0847): (1) the four literals take ..Default::default(); (2) refused only where a file of the list gives a directive, every folder looked at, for cobol.dir, cobopt and USE, with tests; (3) guide: copy the cobol.dir of another folder first; (4) NOCOBOLDIR in cobaltite.toml run with a list. Also: HHBUCHCOMP09 of 2.3 names $COBDIR itself too, not only 2.1 to 2.2 Update 1.

- 2026-12-27 17:37 pm: merged with batch 288, main 279f4e789.

## Result

Committed with T0847 as aabcc88b9. Tests: check --workspace --tests 0 warnings; rules lib directives 24, dialect_questions 2, docs_contents 3, manual_pages 3, mf_directives 4, unspecified 21; interp cics_options 22, cobsql 19; semantics calls 23, model 46, options 15; parser dialects 191, speed 4; project 53; cli guide_directives 6, project 11, graph 66 (2 ignored), bin 15, copybooks 11, guide_copybooks 5, rules 6, mf_tabs 3, detect 1: all passed. No full suite, no NIST.
Depends on T0837 for `run`: main refuses every run with a COBDIR list at extfh.cfg; the guide test names EXTFH and COBCONFIG for its runs with a list, so it is green with and without T0837. The guide's "nothing changes" for such a list holds for `run` only once T0837 is in.

A COBDIR with several paths (`;` or `:`): refused where one of them has etc/cobol.dir (not with NOCOBOLDIR or one in the current folder), etc/cobopt (UNIX alone) or the file which USE or DIRECTIVES names (not if it is in the current folder or has its whole path). Programs which run on main today without these directives are refused then.

### Review

Verdict: **RETURNED** (patch T0845.patch on 2e8aa757f; by reading, nothing compiled or run).

1. **It does not compile (confirmed by reading).** `Directives` has a new field `cobdir_list`, and four literals without `..Default::default()` are not in the patch: `apps/cobaltite-cli/src/detect.rs:294` (tests of the binary), `crates/cobaltite-interp/tests/cics_options.rs:28`, `crates/cobaltite-semantics/tests/calls.rs:553`, `crates/cobaltite-semantics/tests/model.rs:697`. The three test binaries and the unit tests of the CLI fail to build; `guide_directives` alone would not show it.
2. **A cobopt which sets no directive is refused.** The rule is "and it would count". 10.2.2.1.1 of cycobc (Server Express 4.0 SP2) gives lines of a cobopt which are no options of the compiler: `set COBCPY=...`, `cobextn: .ext`. Cobaltite takes only `-C` from it (`directives_of_cob`), so with such a file, or an empty one or one of comments, the result is the same whichever folder is right; today such a program runs, with the patch it stops. The same for a cobol.dir without a directive. Refuse only if a file of the list gives a directive (look at every folder, not only at the first which has the file), with a test.
3. Tests of the remedies: `directives = ["NOCOBOLDIR"]` in cobaltite.toml is in the guide and not run with a list. Small.
4. Guide, `cobopt`: "That settles `cobol.dir` too" holds only if the cobol.dir which counts is in the same folder; that of the other folder is then left out in silence. Say so, or tell to copy it to the current folder first (en, zh, ja).

In order:
- **The manuals are silent.** HHBUCHCOMP09 (8.0, 11.0) and cycobc name one place, `$COBDIR/etc`. The page with an order (vpw1742952351254) is of cobsql.dir alone: COBSQL looks for it "along the COBDIR path", and "COBOL does not read the cobsql.dir file". It cannot carry cobol.dir. My own search of the 721 pages with COBDIR, for cobol.dir or cobopt near path, along, each or list, found nothing else.
- No list without such a file is refused; the whole value is looked at first, so a folder with `:` or `;` in its name still works, and a drive letter parts nothing.
- The remedies in the messages work as written: the current folder comes first for cobol.dir and for USE, NOCOBOLDIR is read before the look, a whole path is not joined to a folder.
- check, lint, run, compile and java go through `Directives::gather` in main.rs, those with a project and analyze through cobaltite-project; the guide test runs each of them. The exit code of analyze is to be seen on the box.
- en, zh and ja changed together.

**Second look, 2026-12-27: PASS** (patch of 15:56; by reading, nothing compiled or run). The four points are closed:

1. All literals of `Directives` in crates and apps have `..Default::default()` or are in directives.rs itself; none is left outside the patch.
2. `look` and `find` go through every folder of the list and refuse only for a file which gives a directive; tested for cobol.dir, cobopt and USE, with `;` and `:`.
3. `directives = ["NOCOBOLDIR"]` in cobaltite.toml is run with both lists.
4. The guide tells to copy the cobol.dir of another folder first (en, zh, ja).
