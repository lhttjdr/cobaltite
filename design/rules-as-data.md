# Rules as data: directives, releases and the sets of DIALECT

## Purpose and limits

What compilers do differently is written in files, not in `if` statements for a dialect. This page is about four kinds of files and the code that turns the directives of a program into rules:

- **rule files**: how one environment (a compiler with its options) behaves;
- **files of releases**: which releases a vendor has, and which comes from which;
- **files of dialects**: what follows from whose source it is, whatever executes it;
- **files of directives**: which release has which directive, with which values, where in a source, and what it does. Micro Focus is the only vendor with one.

The formats for users, key by key, are in [semantic-rules.md](../docs/execution/semantic-rules.md). What decides where no manual tells something is in [unspecified-behaviour.md](unspecified-behaviour.md). The options of IBM and GnuCOBOL have effects in Rust, not in a file. Fujitsu and Hitachi have no options here: a line of options is not looked at.

Cases: [cases/rules-as-data.tsv](cases/rules-as-data.tsv). Rows RAD-089 onwards are the names and messages of Micro Focus 9.0: [mf-9-names.md](mf-9-names.md).

## Parts

All in `crates/cobaltite-rules`. Everything that reads a program uses it: run, compiled programs, Java, check, lint, graph and the language server. The rules are settled before a program is lowered, so the three ways of execution get the same ones.

| File | What it has |
| --- | --- |
| `rules/*.toml` | The built-in rule files, listed in `BUILT_IN` of `src/lib.rs`. Those with `-run` have the section `run` |
| `src/file.rs` | Reads rule files: `load`, `add`, `entry`, `evidence` |
| `src/lib.rs` | `Rules`, `Storage`, `Dialect`; `with_syntax` for what depends on the release |
| `src/run.rs` | `Run` (each rule can be unknown), `RunRules` (all known), `Run::for_programs` between them |
| `releases/*.toml`, `src/releases.rs` | `Vendor`, `Release`; `descends`, `meant`, `is_before_at_level` |
| `dialects/*.toml`, `src/of_dialect.rs` | `OfDialect`, given by `Rules::dialect`: found by `syntax`, kept once read |
| `src/intrinsics.rs`, `src/run_time_files.rs` | Tables by release which are no single value: the intrinsic functions; how file names are mapped and which run-time configuration file is read (Micro Focus) |
| `directives/MF.toml`, `src/directive_files.rs` | `Directives`, `InSource`, `Outcome`, `Since`; what a file can say, and its checks |
| `src/directives.rs`, `src/common_directives.rs` | Collect the directives from outside the source: `cobol.dir`, `directives.mf`, `cobopt`, `COBOPT`, the command line |
| `src/options/reading.rs` | Reads a line of options into `Setting`s |
| `src/options/mf.rs` | From a `Setting` to an `Effect`: `micro_focus`, `outcome_effect`, `by_code`; the lists of DIALECT |
| `src/options/ibm.rs`, `gnucobol.rs`, `openesql.rs` | The same for the other families, and for the directive `SQL` |
| `src/options/settings.rs` | `Settings` (state), `Effect`, `apply_passing` (order of the checks), `take` (does the effect) |
| `src/options/dump.rs` | A test: what each option does at each release, as hashes in `tests/options_dump/hashes.tsv` |
| `tests/dialect_questions.rs` | A test: the places in the code that still ask for the dialect; the list may only get shorter |
| `tests/dialect_rules.rs` | A test: every value of `dialects/*.toml` at every release |

## Data and states

### Rules

- A rule has a value or none. None is "not known" and is never filled by a guess. `"unknown"` in a file takes an inherited value back.
- `Rules::known` has for each key the value as text, the file it is from and its evidence: `measured`, `manual`, `standard`, `assumed`, `open`, or none noted.
- A value is replaced as a whole, tables too.
- A file that changes a rule also takes away the evidence its parent gave for it.

### Releases

A release has one `parent`. The first of a vendor has none. For Micro Focus the line splits after Object COBOL 4.1 into Net Express (`NE-`) and Server Express (`SX-`).

- "Since release X" means X and what comes from it by the parents (`descends`), never a comparison of numbers.
- "Since level n" (`since."level 12"`) means every release of that level or above, on both lines.
- A name of a level alone (`LEVEL-18`) `stands-for` the last release of the level, and is that release in every question.
- `checked = { storage = "pages" }`: the storage rules of the dialect hold at this release, by these pages. See "Storage rules by release" below.

### Files of dialects

`common.toml` has all keys, a file of a dialect only those which differ. The value at a release is that of the last `since` which has the key and holds, else that of the file, else that of `common.toml`. A version which is no release has the values of the last one. The parser asks the `Dialect` of cobaltite-grammars in the same way, by methods with a name for what is asked, as it reads before there are rules.

### Directives

`Since<T>` holds a first value and later ones, each with its start. `at` takes the last entry that holds for the release. `state`, `in_source`, `default` and `outcome` are such histories, each apart: what an entry does not say stays as it was.

A form of a directive is selected by a value, `other-than`, `plain`, `no-value` or `any`, with or without NO. Its state is there, missing (with why) or untold (with the code of a point). Its outcome is one of:

| Outcome | Effect |
| --- | --- |
| `nothing` | none |
| `refused` | refused, with the text |
| `outside-only` | refused in the source, taken from outside |
| `unsettled` | the point of the registry decides |
| `rules` | keys of rule files change, with evidence `manual` or `open` |
| `setting` | one field of `Settings` changes |
| `code` | a function in `by_code` computes the effect |

### Settings

`Settings` is what the directives have made so far: the `Rules` and the fields that are no rules. The state at the start of a program is the state for this program. `apply_to_file` is for the few options that count for the whole file wherever they are.

## Steps

### A rule file

1. The name is a built-in one, or a path if it ends in `.toml`, from the folder of the file that names it.
2. `format` is checked. A higher number needs a newer Cobaltite.
3. The files of `extends` are added in their order. A file that extends itself is an error.
4. The own entries replace what is there.
5. The section `evidence` comes last, so that it also counts for what is inherited. The smaller key wins over its section.

Any mistake ends the reading, with file and line. Nothing is skipped.

### From the dialect to the rules of a release

`Rules::with_syntax` puts the release into the rules of `MF` and changes what is no directive but differs by release: the sizes of binary items above 18 digits (from level 18 on), USAGE BIT (from level 14 on), and the size error of COMP of whole bytes (Net Express 3.0 to 4.0). A size that the user's rule file changed is left as it is.

### Collecting directives from outside the source (Micro Focus)

The later one wins, in this order:

1. `cobol.dir`: of the current folder, else of the folder of `COBDIR`;
2. `directives.mf`, from 9.0 on: the root folder first, the current one last;
3. the options of `cob` in `cobopt` and `COBOPT`, on UNIX;
4. `cobaltite.toml` and the command line;
5. `$SET` in the source.

`NOCOBOLDIR` in 2, 3 or 4 switches 1 off, and a later `COBOLDIR` switches it on again. `USE` and `DIRECTIVES` are replaced by the text of their file in place. Where the pages leave open whether a file counts, and it gives a directive, this is refused with what to write instead. A file that gives none stops nothing.

### A directive (`apply_passing`)

The first step that fits ends the work on this directive; the next one goes on, so that all refusals are told at once.

1. A line that cannot be read, or that ends with a period, is refused as a whole.
2. A parameter in apostrophes is refused.
3. `CONSTANT` and `DEFINE`, and `PREPROCESS` up to `ENDP`, are taken with what belongs to them.
4. The release does not have the directive (`missing_at_level`): refused, or passed over with a remark if it is in `cobol.dir` itself and the compiler of that release goes on.
5. The release does not have the value or form (`value_missing_at_level`): refused, in `cobol.dir` too.
6. No page tells whether it has it (`value_untold_at_level`): the point decides.
7. `ARITHMETIC` or `INTLEVEL` in the source, at a release whose page does not let it be there: refused if it changes the program, else taken with a warning. A low `INTLEVEL` is taken after `P64` or a higher one from outside too, where it lowers the digits.
8. The effect is computed (`micro_focus`) and taken (`take`).

`micro_focus` asks the file for the first form that matches and has an outcome at the release. A directive without one is refused without a reason.

`take` does this:

1. It keeps a copy of the settings.
2. It applies the effect.
3. It checks the pairs of directives that exclude each other, in either order: NCHAR and DBCS, and DBSPACE"MIXED" and CHARSET"EBCDIC".
4. It checks the place. An `initial` or `first-line` directive after the first line of code is refused even if it changes nothing. Any other one that is late is refused only if it changes something.
5. If 3 or 4 refuses, the copy is put back.

### DIALECT

1. The list of the dialect is chosen by the release: before level 16 the lists of the old books (`MF_OLD_DIALECTS`) for MF and ANS85, while the other dialects are refused for what they set; from 16 to 20 the list of 11.0 (`MF_DIALECTS`) with the changes of the book (`MF_DIALECT_CHANGES`); from 21 on the list of 11.0.
2. Each directive of the list is taken as if it stood by itself, at the place before all. What it would set in turn does not count, as the page tells the end result.
3. Rules that only the dialect has are set (`dialect_rules`: RM and ACU), or set back for another dialect.
4. If one directive of the list is refused, the whole DIALECT is, with the name of that directive, and the settings are as before.

RM, NORM, ACU and MS set their lists in the same way.

### Before execution

`Rules::for_programs` makes `RunRules` of `Run`. A rule without a value is, in this order:

1. decided by its point, if `POINTS` has one for the dialect: accepted with a warning, or kept as unknown with the refusal;
2. kept as unknown, if it is one of `SELDOM_NEEDED`: only a program that needs it is refused;
3. else a reason to execute no program at all. The error names the rules of this step alone: those of steps 1 and 2 are refused where a program needs them.

### Storage rules by release

`checked` of a release answers one question: do the built-in storage rules hold there? `storage_checked` in `src/lib.rs` is the only place which reads it; everything else asks this function, by the full name of the syntax. So a release is opened by its entry alone, without a condition in Rust.

| Release of Micro Focus | `checked` | Pages |
| --- | --- | --- |
| before 2.1, levels 1 to 15 | no | |
| 2.1 to 2.3 Update 2, levels 16 to 18 | yes | the Japanese books of each |
| 3.0 to 7.0, levels 19 to 21 | no | not compared |
| 8.0 | yes | HRCDRHCDIR61, 1T, 83, HRLHLHPDF40N, 40Q, HRLHLHCLANU935 (VC 8.0 ja, ED 8.0 ja) |
| 9.0, level 22 | yes | the same of 9.0 (VC 9.0 ja, ED 9.0 ja) |
| 10.0, level 23 | yes | the English pages of 10.0: 1U3j1G6nhak1523L~VSFDw (SIGN), 8EGNbV3pZV81aLSsNi05VQ (CHARSET), _KVHXWchv22AT6vWyjAYeA (MFSYNC), LB42amr2UjmCPsqZYCDhDw (SYNCHRONIZED), orn0QZ4XgkL2ETAB_kfGIw (USAGE), Db5HBKCaSkXQZ2eBDb04gA (natural boundaries) |
| 11.0; 12.0, level 24 | yes | those which `rules/MF.toml` cites; 12.0 has the same |

- **The Japanese pages of 10.0 and 11.0 are no evidence for these releases**: they are the files of 8.0 and 9.0. The entry of 10.0 names the English ones, which are its own and say of storage what those of 12.0 say. SIGN"ROCKET" is only in the page of 12.0.
- **A level has no entry of its own.** `LEVEL-22` is `VC-9.0` and `LEVEL-23` is `VC-10.0`, so they open with them. A patch which is not listed (`VC-9.0-PU3`) is the release before it, and opens too, with the warning that it is taken so. A release which a rule file of the user adds with `[release]` has no `checked`: its rule file gives the storage rules.
- **What differs between checked releases stays in `since`** of the rule files and in `src/options.rs`. An example: with a mainframe dialect a `PROCEDURE-POINTER` has 8 bytes from 8.0 on; before, that depends on COBOL370 and P64 (HRLHLHCLANU945). Opening a release changes none of these: with the entry a program does what it did with `--rules MF`.
- **No size becomes known by the entry.** `FUNCTION-POINTER` and the other usages without a size are refused at each release, with their own reason.

Who asks, and what a release without the entry does there:

| Who | Without the entry | With it |
| --- | --- | --- |
| `storage_of` in `apps/cobaltite-cli/src/main.rs`: run, compile, java, layout, rules | exit code 2 before a source is read, with the message of `storage_unknown` | the rules of the dialect |
| `check` and the editor, `unchecked_storage` and `reading.rs` | go on with a warning, `check.dialect.storage-unchecked` | no warning |
| `cobaltite_project::storage_unknown`: projects, language server, desktop, graph | run refuses the file; no offsets, lengths, hover says why | offsets and lengths |
| graph, `sizes` in `crates/cobaltite-graph/src/lib.rs` | `storage_unknown` on each program, `unknown: ["storage-rules"]` on each item, a group parameter of a method is `G?` in its id | offset and length; `G5` |
| `rules --why storage.…`, `apps/cobaltite-cli/src/rules.rs` | refused; with `--rules`, `storage_checked: false` | `storage_checked: true` |
| `of_dialect` in `apps/cobaltite-cli/tests/three_ways/ways.rs` | the program is left out | it is compared, and a difference which is none of our defects needs its line in `differences.tsv` |

The message lists the releases with an entry, in the order of the file: `storage_unknown` makes the list, nobody writes it twice. The help of `--dialect` has it by hand, as ranges, and `versions_of_the_dialects` compares it.

**The ids of the graph change where a release is opened.** `program:SHOWS/OBJECT/show(G?)` becomes `program:SHOWS/OBJECT/show(G5)`, and with it the ids of all that is inside this method. Two overloads which were `show(G?)` and `show(G?)~2` get two different ids where their sizes differ. A base of an older `format` is refused by `analyze --base`, and everything is made anew. With a base of the same format an index learns the new ids without a new word:

1. The key of a unit has the hash of the executable, so with another Cobaltite each unit is in `changed` of `changes.json`, with the new ids of its programs.
2. `delete.jsonl` deletes by unit, not by id, so no vertex with an old id stays.
3. What a user keeps outside, keyed by the id of a method with a group parameter, has to be made anew. The guide says so.

`FORMAT` of the graph stays: no field is new.

## Decisions

- **Data for what is listed, Rust for what computes.** A value that is only looked up goes into the file. What depends on the argument or on other settings names a function by `code`. A test holds that each name is known.
- **Parents and not numbers.** Net Express and Server Express have releases of the same level side by side.
- **Only what is given is checked, not what another directive sets.** DIALECT"ACU" sets SIGN"ACU"; the page of DIALECT tells that, and the check of SIGN by release would only repeat it.
- **A directive that `cobol.dir` has and the release does not is passed over** only at the releases whose pages tell that the compiler goes on: 2.1 to 2.3 and Server Express 4.0 SP2 (HHBUCHCOMP09; 10.2.6.2.1 of cycobc). A value it does not have is refused, as no page tells what happens then.
- **ARITHMETIC and INTLEVEL in `$SET`** are refused only where they change something. Their pages forbid the place and do not tell what the compiler does with one there (HRCDRHCDIR1A, HRCDRHCDIR3T). A low `INTLEVEL` after a higher one is no exception which gives a wrong result: the items of more than 18 digits are refused where they are.
- **`P64` and `INTLEVEL` keep the sizes of a rule file** which are not the built-in ones (`has_sizes` in `file.rs`): their pages tell how many digits there are, not the bytes of fewer. `IBMCOMP` and `NOIBMCOMP` tell the bytes, so they replace them, as any option counts before the files.
- **An initial directive is refused late also when it changes nothing**, as its page ties it to the place (HRCDRHCDIR0X).
- **Rules of the dialect are found by the syntax and are not part of `Rules`.** A rule file can take `run` from IBM and `syntax` from Micro Focus; a section of the file would then follow the wrong one. A user cannot set them, as they are not how a compiler was configured.
- **`Rules::dialect_for_texts`** gives the name for a message which cites a page. `dialect_questions` counts its uses, so that nothing is decided by it unseen.
- **The platform is never taken from the machine Cobaltite runs on.** It need not be the one the program was made for.
- **Hashes for all effects.** The number of options times releases is too large for tests by hand. A changed hash shows an effect nobody meant; the head of `dump.rs` tells which combinations are left out.
- Why the lists of DIALECT are in Rust and not in `directives/MF.toml` is not recorded.

## Refusals

| What | Where | Code |
| --- | --- | --- |
| A mistake in a rule file, a file of releases or of directives | when it is read | none, an error with its line |
| A release that is not in the file | `--dialect`, `syntax` | none |
| A release without `checked`, where no `--rules` or `rules` gives the storage rules | `storage_of` and `cobaltite_project::storage_unknown`, before a source is read; `check` warns | none; the warning is `check.dialect.storage-unchecked` |
| A directive, value or form the release does not have | `apply_passing` | none, with the page |
| SSRANGE"2" before 3.0, COMP-6"3" before 2.2 Update 2 | the same | UDI073, UDI074 |
| A form whose effect no page tells | `outcome_effect`, `by_code`, `take` | the `UDI` point of the form |
| A directive at the wrong place | `take` | none, with the page |
| A program that needs a run rule without a value | when it is lowered | the point of `POINTS`, if there is one |

## To change something

| Change | What to touch |
| --- | --- |
| A new release of a known level | `releases/<vendor>.toml` |
| A release whose storage pages were read | its `checked` in `releases/<vendor>.toml`; the list in `tests/releases.rs` and in `dialect_with_a_version` of cobaltite-project; the help of `--dialect`; the line `storage_checked()` of the hashes; the lines which programs of the tests at this release need in `three_ways/*.tsv`; README, `docs/dialects/compatibility/README.md`, `docs/dialects/dialect-versions.md` and `docs/using/strict.md` in three languages |
| A new level | also the lists of `dump.rs`, `directives/MF.toml`, and `apps/cobaltite-lsp/src/words.rs` for a new table of words |
| A directive or value | `directives/MF.toml`, the list in `tests/options_dump/mf.txt`, then the hashes anew with `COBALTITE_WRITE_OPTIONS_DUMP=1` |
| A new run rule | `run_rules!` in `run.rs` and the `-run` files. A rule without a value in a dialect needs a point or a place in `SELDOM_NEEDED` |
| A question for the dialect in other code | none: make it a rule, in `dialects/common.toml` and `of_dialect!` if it follows from the source, else in `run_rules!`. `dialect_questions` fails otherwise |

## Known limits

- Micro Focus is the only vendor with a file of directives.
- Levels 13 to 15 have no list of directives of their own: they have what levels 12 and 16 both have.
- The settings of a program are those before it, so a directive whose page allows it anywhere is refused inside a program if it changes something. Exceptions are those followed by statement: SPZERO, DBSPACE and BINLIT.
- The storage pages of 3.0 to 7.0 were not compared, so these releases need `--rules`.
- The hashes do not cover two options before another one, nor policy and platform together.
