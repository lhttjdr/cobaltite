---
id: T0689
title: Rules as data - the DIALECT lists of Micro Focus into rule files
state: merged
priority: high
owner: runtime-engineer
size: M
estimate_h: 2.6
actual_min: 69
progress: 100
started: 2026-12-26 17:31
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0689-rules-data
branch: t0689-rules-data
updated: 2026-12-26 19:41
depends: [T0688]
commits: [984fa29d3, 14e0a0f49, d65caeefe, f6184b768, 9ca07e7c5]
---

## Brief

The user put this before T0692 and T0598, T0599.

MF_DIALECTS, MF_DIALECT_CHANGES, MF_OLD_DIALECTS and what the directives ACU, RM, MS and the like set go into data files, by version and with the page ID of each list. To be made precise by T0688.

Raised by the user on 2026-12-26: flaws of the design are fixed early, before more is built on them. No behaviour changes: every message, value and refusal stays the same, proved by the existing tests and by a comparison of the tables before and after.

## Time

- 2026-12-26 17:31 → 2026-12-26 17:53 runtime-engineer: 22 min, with the script of T0697
- 2026-12-26 18:01 → 2026-12-26 18:16 runtime-engineer: 15 min, review points, with those of T0697
- 2026-12-26 18:20 → 2026-12-26 18:25 runtime-engineer: 5 min, second review, A to C
- 2026-12-26 18:37 → 2026-12-26 18:56 runtime-engineer: 19 min, EC2: baseline, tests, commits
- 2026-12-26 19:33 → 2026-12-26 19:41 runtime-engineer: 8 min, prototype question of the batch

## Log

- 2026-12-26 17:15 pm: created on the user's request.
- 2026-12-26 17:30 pm: scope: steps 0, 1, 3, 4 of tasks/done/T0688-rules-as-data-design.md, section 6; batch 282: steps 0 and 1 (plus the script of T0697), code first without the box.

- 2026-12-26 17:31 runtime-engineer: started steps 0 and 1; read the design T0688.
- 2026-12-26 17:53 runtime-engineer: steps 0 and 1 written, NOT COMPILED, no cargo was run (box off, start not approved). Uncommitted in the worktree; patches C:/Users/lhttjdr/.cobaltite/patches/T0689.patch (all) and T0689-step0.patch (dump alone, for the old code); both pass `git apply --check` on bcccd3e02. progress 45: steps 0 and 1 of 0, 1, 3, 4, unproved.
- 2026-12-26 17:53 runtime-engineer: checked without Rust (node scripts): words, titles, levels, stands-for and order of releases/MF.toml equal the old tables of HEAD; the list of the guard was made by a script with the same algorithm, 92 questions.
- 2026-12-26 17:53 runtime-engineer: where the files differ from the design, so that behaviour stays: (1) a level with products is `stands-for = "<product>"`, no release of its own, as `MF:18` gives `MF:2.3U2` today; (2) `parts`, `[line.*]` and the ED names are not there, as nothing reads them yet, and the loader refuses unknown keys; (3) `title` is a key of each release; (4) `BUILT_IN` stays by hand, as a sorted list would change the order in "there are no rules ...".

- 2026-12-26 18:16 runtime-engineer: review points 1 to 8 done, NOT COMPILED, no cargo was run. progress stays 45: the steps are the same, still unproved. Blocked: needs EC2.
  - Dump (1, 2): lists 3307 (MF), 1183 (IBM), 48 (GC), 11 (`Line::Other`), made from the constants and from the words of the functions; `lists_of_options_are_whole` checks both against options.rs (the same algorithm in a node script found nothing missing). New: the options inside CICSECM, all of SQL(...), CICS and XOPTS, COBSQL by platform; ISO; CBL/PROCESS for MF, GC, ISO; $SET for IBM, ISO; `apply_to_file`; a column `under` with the policy `measured`, `unguaranteed` and with Windows, Unix.
  - Guard (4): 92 places. New: names of dialects compared, versions of every dialect, `is_exact`, the API of releases, functions given without a call, constants of any visibility and statics.
  - Loader (5): the three mistakes are errors with their line, with tests; the same name twice is one of TOML.
  - `descends` (6) resolves `stands-for` on both sides; `is_before_at_level` answers as before.
  - Docs (7), en, zh, ja: a new table of words and a new level still need Rust until T0690.
  - Unknown version in `syntax` (3): own patch. `mf:12` is stored as `MF:12`; a version of a dialect without a file (GC:3.2) is refused. CHANGE OF BEHAVIOUR: a rule file with an unknown MF version was silently read as the latest one with --dialect.

- 2026-12-26 18:25 runtime-engineer: second review, A to C done in src/options/dump.rs, NOT COMPILED, no cargo was run. progress stays 45. Blocked: needs EC2.
  - A: BS2000-OFFLOAD in DIALECTS; mf.txt had its line already.
  - B: Settings, Flags, Rules, Storage, Sync, Provided, Run and Known are written by their fields, each with its name, and for an option only the fields it changes. "(none)" is now one row for each field, with what the policy and the platform change in the column `under`. A new field must be named in the dump (else the tests of cobaltite-rules do not compile), adds rows and leaves the hashes of all options which do not set it. One without effect, as the origin of a value, goes after `without`. Still written as a whole: OpenEsqlOptions, Cobsql, SqlLogin, Policy.
  - C: a row `(none) storage_checked()`, and the test storage_of_fujitsu_is_checked_at_10_2_b1wd_1361_03z0, in dump.rs so that it also runs on the old code.
  - T0689-step0.patch and T0689.patch renewed; T0689-syntax-check.patch is unchanged. In order they give the worktree again.
- 2026-12-26 18:25 runtime-engineer: for step 3: `since."level 11"` of the design (section 4) covers both lines, so the format needs no addition; the loader refuses a `stands-for` name as a key of `since` or `only` and points to `level 11`. Details and the test wanted: ## Review, second look.

- 2026-12-26 18:56 runtime-engineer: EC2 round. Steps 0 and 1 proved and committed; progress 50: steps 0 and 1 of 0, 1, 3, 4.
  - Baseline of 18:39 from bcccd3e02 with step 0 alone: hashes.tsv, 10505 rows, sha256 281f335b17ec056531870e2008cc7779028061d0f7f7810c7d42ace90ee6b778. Writing it takes 7 s, so nothing had to be cut.
  - The new code gives the same hashes with COBALTITE_GOLDEN=full and without the write variable, before and after the syntax check.
  - No fix was needed to compile. Changed since the review: only the docs of semantic-rules.md (en, zh, ja), where the task ids and the sentence on what moves step by step are gone.
- 2026-12-26 19:41 runtime-engineer: 9ca07e7c5 in t0689-prototype-rule, on the batch tip df4ff02b0: the questions of T0677 in cobaltite-semantics are the setting `prototypes_are_no_programs`, which Settings::new takes from the rules. A setting and not a key of rule files, so that a rule file of the user with `syntax = "MF"` acts as before. hashes.tsv written anew: 4 rows added, `(none) prototypes_are_no_programs` for mf, ibm, gc, iso; all others identical; sha256 386b329f3e36c388bfc8223507f6ef47c05848abbb81566102070bdf10acf3df. Tests: check 0 warnings; rules and semantics 465/465, interp micro_focus_prototypes 26/26, golden sample 3/3.

## Result

**Done, in review.** 984fa29d3 step 0 with the baseline; 14e0a0f49 the script of T0697 (not run); d65caeefe step 1; f6184b768 the check of `syntax`. Tests: `cargo check --workspace --tests` 0 warnings; at d65caeefe rules, grammars, project, kg 311/311, parser (dialects, reserved, detect, diagrams) 214/214, CLI (rules, copybooks, detect) 13/13 and versions_are_named; at f6184b768 rules and project 272/272, CLI (rules, detect) 7/7. Not run: the workspace, golden full, NIST (batch). Steps 3 and 4 are open.

What follows was written before the round.


Steps 0 and 1 and the check of `syntax` are code complete and unproved: nothing was compiled, the proof (options before and after equal) needs EC2.

Patches in C:/Users/lhttjdr/.cobaltite/patches, all on bcccd3e02: T0689-step0.patch (the dump alone, for the old code); T0689.patch (all, with step 0); T0689-syntax-check.patch (on top of T0689.patch). Applied in this order to a copy they give the worktree, which has all of it, uncommitted.

To run on EC2, in this order:
0. If another branch of this batch changes an option (or a field of Settings or Rules), the baseline of 1 is written from the merged main without T0689, plus T0689-step0.patch, not from bcccd3e02. A new field there must first be named in write_settings or write_rules of dump.rs, and a new option in tests/options_dump; the compiler and lists_of_options_are_whole say which. T0663, T0676, T0677, T0685 and T0686 touch neither, by their patches of 18:19.
1. The baseline, on bcccd3e02 with only T0689-step0.patch: `COBALTITE_WRITE_OPTIONS_DUMP=1 cargo test --locked -p cobaltite-rules --lib options::dump`. `lists_of_options_are_whole` must pass there too. Copy crates/cobaltite-rules/tests/options_dump/hashes.tsv into this worktree, note its sha256 and the time here. Never write it from the new code: that would prove nothing.
2. The time: about 13 million effects with the write variable or COBALTITE_GOLDEN=full, 2 million without. If it is too slow in a debug build, first try `--release` (the hashes are the same), then take BeforeAll out of PLACES_AFTER_OTHERS, which halves it, and say so in the heading of dump.rs. The baseline must then be written anew.
3. T0689.patch without the syntax check: `COBALTITE_GOLDEN=full cargo test --locked -p cobaltite-rules --lib options::dump` must pass WITHOUT the write variable. Until hashes.tsv is there, options_do_what_they_did fails by design, so do not commit before.
4. `cargo check --locked --workspace --tests`: no new warnings.
5. `cargo test --locked --no-fail-fast -p cobaltite-rules -p cobaltite-grammars -p cobaltite-project -p cobaltite-kg`.
6. `cargo test --locked --no-fail-fast -p cobaltite-parser --test dialects --test reserved --test detect --test diagrams`; `-p cobaltite-cli --test rules --test copybooks --test detect`, and `-p cobaltite-cli versions_are_named`.
7. Commit. Then T0689-syntax-check.patch, a commit of its own: `-p cobaltite-rules` (versions_in_syntax, and the dump again), `-p cobaltite-cli --test rules` (unknown_version_in_a_rule_file), `-p cobaltite-project`. Golden full in the batch.

Not covered by the dump (also in the heading of src/options/dump.rs):
- policy and platform at another place than the first of the family, together, or after other options; single points of the policy;
- after others: Outside and BeforeAll alone, after one other option, not after two;
- CBL/PROCESS of MF, GC and ISO and $SET of IBM and ISO: only the options of gc.txt, as the code there looks at SOURCEFORMAT alone;
- Fujitsu and Hitachi, for which no option is taken; storage_checked of Fujitsu has a test by hand.

## Notes for others

- Step 3 (T0689): level 11 stands for SX2.2 and level 12 for NE5.1, two lines, so `since."SX2.2"` does not hold for MF:12. Use `since."level 11"`, which holds on both; `since."11"` must be an error of the loader which names it (log, 2026-12-26). Pinned so far in tests/releases.rs: the two lines.
- PM: `syntax = "gc"` in lower case, of a dialect without a file of releases, is still stored as written and then not recognised by Family::of; `mf`, `ibm`, `iso`, `fujitsu` now are. Not in the request, not changed.
- PM: the counts in tests/dialect_questions.tsv are those of this branch. If other tasks of the batch add or remove questions, rewrite with `COBALTITE_WRITE_DIALECT_QUESTIONS=1` at the merge and read the diff.

## Review

2026-12-26 18:01 reviewer: steps 0 and 1 **RETURN** (1, 2, 3), script of T0697 **RETURN** (4). Read only, nothing compiled; no compile error found by reading (build.rs, LazyLock statics, toml_edit 0.25.21 API and spans checked against its source).

Must fix before the baseline is written:

1. The dump leaves out most directives without effect, though the heads of the lists say "those which the code names". By script: 64 of the 73 names of MF_WITHOUT_EFFECT (ALIGN, ANIM, BELL, BOUND, CHECK, LIST, OPT, REPOSITORY, SERIAL ...), CONVERTRET, PERFORMOPT and JVMCLASSPATH are in no line of tests/options_dump/mf.txt; 91 of 93 of IBM_WITHOUT_EFFECT (AFP, ARCH, LIST, NUMPROC, OPT ...) and 27 of 31 of CICS_WITHOUT_EFFECT have no line of their own in ibm.txt. Many of them have rules by place too (21 names of INITIAL). Scenario: a later step drops BOUND from the list or makes it valid in a late $SET; its effect changes and the hashes stay equal. `lists_of_options_are_whole` (src/options/dump.rs:301) checks only duplicates and the AFTER options. Add the names with NO form and values, and let that test go through the constants (MF_WITHOUT_EFFECT, MF_MANAGED, MF_LEVELS, INITIAL, IBM_WITHOUT_EFFECT, CICS_* ...). Renew T0689-step0.patch: the baseline must be made with the full lists.
2. The dump does not cover, and "Not covered" does not say: the policy (only `refuse`, so values and warnings of `measured` and `unguaranteed` are unseen; src/options/dump.rs:144); the platform (only in dbcs_level; `p64_return_code`, options.rs:1113, branches on it when P64 is applied); `Line::Other` (PROPAGATE, TURN, CALL-CONVENTION; options.rs:2406); Family::Standard (ISO); CBL/PROCESS of Micro Focus and GnuCOBOL; most options inside SQL(...). None of these matters for step 1. Policy and platform do for steps 5 to 7: add them now (the MF list alone, one non-default level and both platforms), or write them down as not covered.
3. PM decision, not done yet: an unknown version in `syntax` of a rule file. It belongs into crates/cobaltite-rules/src/file.rs:296 (`"syntax" => put!(rules.syntax, text)`), with a function in releases.rs which looks the version up by `Vendor::find`, not by `micro_focus_level` (that one parses numbers, so `MF:12` would still pass after the rename). There `entry` adds the file and line, and it holds for --rules, cobaltite.toml and `extends`, also with --dialect (main.rs:850 skips the check then). A version of a dialect without a file (GC:3.2) is an error too; unknown dialect names stay with Dialect::from_name. Mind the case: `mf:12` is not seen by `strip_prefix("MF:")` or Family::of, so store the name as the file has it or refuse it. The message lists the valid names. Do it in T0689, as a commit of its own (it is a change of behaviour), with a test in cobaltite-rules (message and line) and one with --dialect in cobaltite-cli tests/rules.rs.

Must fix in tools/rename-mf-versions.js:

4. apps/cobaltite-cli/src/detect.rs:276 puts "MFLEVEL " before the version: after the rename `detect` says "from MFLEVEL LEVEL-13 on" or "MFLEVEL VC-2.1 to VC-5.0". No EXACT entry changes it, and no test in the CLI has the text. Add the entry and a test.

Smaller:

5. Guard (tests/dialect_questions.rs:14): the list equals my own count (60 lines). It misses questions which exist: cobaltite-ir registers.rs:32 (`s == "RM" || s.starts_with("RM:")`, named in the design), `d.name == "MF"` (parser basis.rs, copy_include.rs, sql_include.rs, cli), `is_exact()` for GnuCOBOL (ir markup.rs:273), a function passed without a call (`is_some_and(is_micro_focus)`), and the new API itself: `releases::micro_focus()`, `descends`, `is_before_at_level`. In cobaltite-rules `pub(crate) const` and `static` get past line 90. So a new question in one of these forms is not caught. Add at least the new API, `.name == "MF"` and `starts_with`.
6. Deviation 1 (`stands-for`) keeps the behaviour, but `Vendor::descends` (src/releases.rs:104) answers false for such a name, and tests/releases.rs:67 pins it ("18" does not descend from "2.3"). In step 3 `since."2.3"` would silently not hold for `MF:18`, which is 2.3U2. In the design LEVEL-18 had a parent. Resolve stands-for in `descends` (keep `is_before_at_level` as it is), or resolve the name before any statement is looked up, with a test. It also answers false for an unknown name. Deviations 2, 3 and 4 are sound.
7. Loader: unknown field, unknown parent, cycle (a parent must be above) and a name twice in another case are refused and tested. Not refused: `vendor` which differs from the file name; a Micro Focus release without `words` (then `micro_focus_table("")` panics, dialects.rs:788); a `stands-for` which is not the latest of its level (add 12.1 at level 24, and `MF:24` stays 12.0). A test over the built-in files is enough. The exact same name twice is an error of TOML; no test has it.
8. docs/execution/semantic-rules.md (en, zh, ja), "A new release needs a few lines there, and no Rust": not true yet. A new table of words also goes into apps/cobaltite-lsp/src/words.rs:49 by hand, and a new level into the masks of options.rs. Say so until T0690.
9. Script, minor: --write also writes when it reports problems, so a changed main gives half a rename: collect first, write only without problems. A second --write changes nothing (tried on a copy), but reports 4 "no line" problems and ends with 1. "2.3U2" without MF: stays in prose, as "`MF:LEVEL-18` stands for 2.3U2" (docs/dialects/compatibility-notes/diagrams.md:25, zh, ja) and project tests.rs:384.

Checked, nothing wrong:
- All versions, levels, tables, titles and stands-for of the removed constants are in releases/*.toml, and the hand-written tests repeat them.
- `micro_focus_product_before` now says no across Net Express and Server Express (it said yes by the order of the table); no caller or mark names a product of these lines, so nothing changes.
- The script changes no manual title, page ID or anything in reference/ in the 3220 lines it lists as far as I read them (all bare names, a sample of the `MF:` ones); the scratch copy ends with --check 0.
- Trailing lines of docs/unspecified-inventory.tsv, CJK spacing, no vendor comparison, no lost #[test], no dependency change.

Doubt: the hyphens in marks (EXACT for cobaltite-kg grammar.rs) need the tokenizer to read `VC-2` as one word; tests/smoke.rs will show it. The full dump makes about 9 million effects in a debug build; measure its time in the first run.

2026-12-26 18:20 reviewer, second look (nothing compiled): steps 0 and 1 **RETURN**, three small points in dump.rs before the baseline (A, B, C); T0689-syntax-check.patch **PASS**; T0697 script **PASS**.

A. `lists_of_options_are_whole` fails as it is, on the old code too: MF_DIALECTS has BS2000-OFFLOAD (options.rs:3516, changes by book 3961 to 3966) and DIALECTS of dump.rs:48 does not. It is the only miss in my own port of the test. Add it: without it neither its list at each release nor the options after it are in the hashes, and step 4 moves just these.
B. The hashes are those of the derived `Debug` of Rules, Known and Settings. A new field in one of them changes the hash of nearly every option while nothing it does changes, and step 3 plans one ("origin of each value"). The baseline could then not be compared any more, or would be written from the new code. Now: write `known` in `write_rules` by its parts (key, value, file, evidence), with `known` empty in the printed Rules. In the heading: steps 3 to 8 add no field to Rules or Settings; if one is needed, it comes alone in a commit before, and the hashes are written anew there. The same holds if another task changes an option before the merge: write the baseline from the main it is merged into.
C. STORAGE_CHECKED goes into data in step 3, and nothing in the dump sees it. Add `crate::storage_checked(syntax)` for each release to the row "(none)"; FUJITSU:10.2 needs a line in a test by hand, as Fujitsu is no family here.

With A to C it is complete enough to be written once. Checked:
- By my own scripts every option of the constants, every name and value in the functions, and all 336 pairs of name and value in the match arms of options.rs have a line. `call_convention_of_micro_focus` is seen through DEFAULTCALLS, `mf_has_communication` through COMS85.
- What the heading leaves out is acceptable for steps 3 to 8.
- T0689-step0.patch has dump.rs, the four lists and, in options.rs, `mod dump;` and one comment in a test (it names releases/MF.toml, which the old code does not have; harmless). No other code. The three patches give the worktree, file by file.

First review: 1 done but for A; 2 done; 3 done in the right place, by `find`, with tests for message, line, `extends` and --dialect; 4 done; 5 done, 92 places are my count too; 6, 7, 8, 9 done. Script on a fresh copy: --write 0, again --write 0 with no change, --check 0.

Question for step 3, "from level 11 on, on both lines": the design has it, section 4, `since."level 12"` = "the first release of level 12 or above on each line". So `since."level 11"` holds for NE3.0, SX2.0 and all after them, MF:12 included. No addition to the format is needed. To build it:
- `since."level N"` holds where the level of the release (after `meant`) is N or more; the loader already refuses a level below that of the parent, so this is the same as "descends from the first of its line". `MF` alone is `latest`, not "no level".
- Of two `since` which both hold, the one nearer on the way up the parents wins; two at the same release (`level 18` and `2.2U2`) are an error.
- A key of `since` or `only` which is a `stands-for` name (`since."11"`, later `LEVEL-11`) must be an error of the loader which names `level 11`: it would mean SX2.2 alone, and look right. LEVEL-13 to 15 and 1 to 9 are releases and stay allowed.
- A test: `since."level 11"` at OC4.1 (no), NE3.0, SX2.0, MF:11, MF:12, 2.1, MF (yes).
- 2026-12-26 20:39 pm: merged with batch 282, main bb79e92c7.
