# Micro Focus: the default of CASE by level and platform

Cases: [cases/mf-directives.tsv](cases/mf-directives.tsv), MDR-095 and MDR-629 to MDR-642; [cases/calls.tsv](cases/calls.tsv), CALLS-251, CALLS-1315, 1327, 1335 to 1337, 1353, 1354, 1359 and CALLS-1770 to CALLS-1784; [cases/graph-and-dataflow.tsv](cases/graph-and-dataflow.tsv), GRF-143 to GRF-146; [cases/rules-as-data.tsv](cases/rules-as-data.tsv), RAD-073. What `CASE` does when its letters count is in [mf-names-of-programs.md](mf-names-of-programs.md); the other default by platform, `P64`, is in [mf-p64.md](mf-p64.md). Evidence: [mf-case-default](../docs/evidence/micro-focus.md#mf-case-default).

## Purpose and limits

Where neither the source nor a rule file names `CASE` or `NOCASE`, which value `run.program-names` has, by level and platform, for Micro Focus. This page is slice 1: platform UNIX, level 16 or later or `MF` alone. Windows, no platform, and levels 16 and 17 on Windows are slices after the setting of the platform in a project; they stay as before here. What `CASE`, `NOCASE`, `FOLD-CALL-NAME` and `DIALECT` do when given is not repeated: [mf-names-of-programs.md](mf-names-of-programs.md).

- Not here: `P64` and the other defaults of a platform ([mf-p64.md](mf-p64.md)); `CASEPATH`, `MAPNAME` and `TRUNCCALLNAME`; the names of files without `PROGRAM-ID` (the file-name design page).
- The platform is named only by a rule file (`platform = "unix"`). Until a project file or a command-line option names it, a run has no platform.
- `CHAIN` takes its name as `CALL` does, and so does `WHENEVER ... DO CALL` of Pro*COBOL: both follow the default. `LINK` and `XCTL` of CICS find a program in any letters; `INVOKE` and the names of classes and methods are not concerned.

## The statements which find a program by name

Each has a row in "Programs which change", or a reason why nothing changes.

| Statement or place | Rows |
| --- | --- |
| `CALL`, literal and item; `WHENEVER ... DO CALL` | CALLS-1770, 1771, 1775, 1778 |
| `CANCEL` | CALLS-1772 |
| `CHAIN`, literal and item, with and without `ON EXCEPTION` | CALLS-1853, 1855, 1864 |
| `SET ... TO ENTRY` | CALLS-1773 |
| `ADDRESS OF PROGRAM` | CALLS-1774 |
| call prototypes and `AS` names | CALLS-1776, 1778 |
| `active` and `finalize` of an `entryCallback` | CALLS-1775 |
| the answers of `[[calls]]` in the description of the input | CALLS-1783 |
| the name of a source file (`CALL`, `CANCEL`) | CALLS-1564 |
| `LINK`, `XCTL` of CICS | none: any letters, as before (CALLS-1636 to 1638) |
| `INVOKE` | none: names of classes and methods |
| `INPUT` and `OUTPUT PROCEDURE` of `SORT` and `MERGE`, `PROCESSING PROCEDURE` of XML | none: they name paragraphs and sections of the program |
| routines of the library and of the run-time system | none: their names are those of the routines (CALLS-1429) |

## What the pages say

The Default / 省略値 / デフォルト property of `CASE` in each book read:

| Level | Books | Default |
| --- | --- | --- |
| 1 to 12 | Object COBOL 4.1, Object COBOL Developer Suite 4.1.40 and 4.2, Server Express 1.0, 2.0, 2.0.11 SP1 and 2.2 SP1 (`cyadir`, Environment: All); Server Express 4.0 SP2, 5.0, 5.1 Japanese (`cyadir`) | `NOCASE` |
| 13, 15 | no page of `CASE` read; the release notes of Studio Enterprise Edition 6.0 and Visual COBOL 2010 R4 Update 1 were searched for the default (`docs/evidence/micro-focus.md`, "Release notes and lists of changes searched for all nine rules") and none changes the default of `CASE` | no page; stays `NOCASE` (D-B) |
| 14 | REUZE Developer 6.0d, rhcdir1r in reference/micro-focus/reuze-developer-6.0d/t0424/rhcdir1r.htm (Default `NOCASE`, Phase Generate) | `NOCASE` |
| 16 | Enterprise Developer 2.1 and 2.2 Japanese (HRCDRHCDIR1R (ED 2.1 ja), (ED 2.2 ja)) | `CASE`, no platform named |
| 17 | Enterprise Developer 2.2 Update 1 Japanese (HRCDRHCDIR1R (ED 2.2 U1 ja)) | `CASE`, no platform named |
| 18 to 24 | Enterprise Developer 2.2 Update 2 to 11.0 and Visual COBOL 2.3 Update 2 to 11.0 Japanese (HRCDRHCDIR1R (ED 2.2 U2 ja), (VC 11.0 ja)) | `NOCASE` on Windows, `CASE` on UNIX |
| 20 to 24 | The Visual Studio books of 5.0 to 11.0; Visual COBOL 12.0 Visual Studio (`psk1742953135620_2`, saved, Default `NOCASE`) | `NOCASE` (Windows product) |

- **Two pages contradict, and do not make a point of the policy for this slice.** HRCDRHCDIR1R of Enterprise Developer 2.1 to 2.2 Update 1 has `CASE` and names no platform; of 2.2 Update 2 on it has `NOCASE` Windows and `CASE` UNIX. The Visual COBOL 12.0 Visual Studio page saved has `NOCASE`; the Eclipse page `ZI9nTLkvEcSySgtPj1DL6w` is only in the book list and is not saved in `reference/`. The rule here uses the level and the platform given and the saved pages: on UNIX levels 16 and 17 give `CASE`, as the later pages do, and `MF` alone is the last level 24 whose pages are saved (Visual COBOL 11.0 and Enterprise Developer 11.0); the page of levels 16 and 17 is not said to name UNIX, and no claim rests on the unsaved Eclipse page.
- **HRLHLHPDFX02 contradicts its Japanese copies** (English "case-insensitive manner", 26 Japanese editions "区別される") for contained programs; settled as any-case by the letters design page. It does not touch the default outside.
- **HP MPE/iX 5.0** has an example of `program-id. mainprog.` whose letters count (`user-guide-24`) while its system reference has `NOCASE` as the default (`system-reference-2-33`); the example is the only one with a result, and no version is named.
- **No page tells** a note of the change of the default between 12 and 16, or an example with its result at a version whose default is `CASE`.
- **Phase Generate and `.int`:** no page tells what `CASE` does in the phase Generate or for a `.int` file. The community answer KB 3791 (`community/why-does-int-give-a-163-errror-and-gnt-does-not-3272.html`) says directives of the Generate phase have no effect in `.int`, and a compiled program takes the names of the generated code. The guide says that `run` takes the names of the generated code and claims no page for it; a program whose names depend on the phase is outside this design.

## Parts

| Part | Where | Used by |
| --- | --- | --- |
| The default rule `case_is_default(given)` | `crates/cobaltite-rules/src/options/mf.rs`, beside `p64_by_platform` | `Settings::new` |
| `Settings::new` sets the default before all directives | `crates/cobaltite-rules/src/options/settings.rs` | run, compiled programs, Java, check, lint, graph, the input description; through `OptionsSoFar::new` of `crates/cobaltite-semantics/src/options.rs` |
| `run.program-names` in the built-in file | `crates/cobaltite-rules/rules/MF-run.toml` | base value `any-case`, with its evidence `assumed` |
| The directives `CASE`, `NOCASE`, `FOLD-CALL-NAME` and `DIALECT` | `crates/cobaltite-rules/directives/MF.toml`, `directive-sets/MF.toml`, `Settings::fold_names_of_programs` | override the default |
| What the value means for a name | `crates/cobaltite-rules/src/run.rs` (`ProgramNames`), `crates/cobaltite-runtime/src/letters.rs`, the interpreter, native runtime and Java | [mf-names-of-programs.md](mf-names-of-programs.md) |
| `does_same` of a late directive | `crates/cobaltite-rules/src/options/settings.rs` | accepts a directive which changes nothing |
| The Options dump | `crates/cobaltite-rules/src/options/dump.rs`, `crates/cobaltite-rules/tests/options_dump/hashes.tsv` | proves no other option changed |
| `cobaltite rules` and `cobaltite rules --why` | `apps/cobaltite-cli/src/rules.rs` | reads the rule files only, not `Settings::new`; stays as it is |

## Data and states

| Platform | Level | `run.program-names` before any directive | Evidence and assumed warning |
| --- | --- | --- | --- |
| `unix` | none, or 16 to 24 | `same-case-outside` (`CASE`) | Manual, HRCDRHCDIR1R; set by `Settings::new`; the run does not name `run.program-names` as assumed |
| `unix` | 0 to 12, 13, 14, 15 | `any-case` (`NOCASE`) | built-in `MF-run`; the pages give `NOCASE` (cyadir; `rhcdir1r` of REUZE Developer 6.0d; for 13 and 15 no page of `CASE`, release notes searched), so the run does not name it assumed |
| `windows` | 0 to 15, 18 to 24 | `any-case` (`NOCASE`), as before | built-in `MF-run`; the pages give `NOCASE` on Windows, so it is not named assumed |
| `windows` | 16, 17 | `any-case` (`NOCASE`), as before | the page names no platform (it gives `CASE`), so the run names `run.program-names` as assumed where the program uses it |
| none | 0 to 15 | `any-case` (`NOCASE`), as before; not named assumed | built-in `MF-run`; the pages give `NOCASE` |
| none | none, or 16 to 24 | `any-case` (`NOCASE`), as before; assumed; the run names `run.program-names` where the program uses it | built-in `MF-run`; the platform is not told (levels 16 and 17 name none; from 18 the page gives Windows and UNIX) |
| another dialect's rules | any | its own value | built-in rules of the dialect |

- The family of the rules is Micro Focus, not the dialect named after it: GnuCOBOL, IBM and ISO 1985 with `platform = "unix"` keep their own values (ISO 1985 has `any-case` too, so without the family condition a test would turn red); `DIALECT"ACU"` and `--dialect ACU --rules unix.toml` are Micro Focus and follow it.

- The value is set only when all hold: the family is Micro Focus; `case_is_default(&rules)` is true; the platform is `unix`; the rule is the built-in `MF-run.toml` value (`is_built_in(&rules, "run.program-names")`); and its value is `any-case` (`ProgramNames::AnyCase`).
- `case_is_default(given)` in `mf.rs` is `!matches!(level_of_micro_focus(given), Some(0..=15))`: the same edges as `p64_by_platform` (level none or 16 and more). It is a separate function so that the slices for Windows and for a platform not told change it without changing `P64`.
- The default is written with `settings.change(&[("run.program-names", ProgramNames::OuterCase.value())], Evidence::Manual, "CASE")`, exactly as the directive `CASE` writes it: `change` parses TOML, and `ProgramNames::OuterCase.value()` is the string `"\"same-case-outside\""`; the known entry has file `"CASE"`, evidence Manual, so `Rules::assumed()` does not name `run.program-names` any more. Its value is `ProgramNames::OuterCase`.
- A user rule file which names `run.program-names` keeps its value and evidence: `is_built_in` sees the user's file, not `MF-run.toml`, and the value test `Some(ProgramNames::AnyCase)` keeps any other value too. A rule file which says nothing about it has the built-in entry, so the default applies.
- `Settings::new` sets the default before the directives from outside the source (`cobol.dir`, `cobaltite.toml`, `--directives`), before those of the source, and before `FOLD-CALL-NAME`; `fold_names_of_programs` then folds `same-case-outside` to `upper-case-but-set` or `lower-case-but-set` as it does with a written `CASE`. `NOFOLDCALLNAME`, `DIALECT"ENTCOBOL"`, `DIALECT"ANS85"` and `DIALECT"MF"` leave or return the value exactly as with a written `CASE`.
- `does_same` compares Settings with `Rules::known` cleared, so a `$SET CASE` inside a program under the default changes nothing and is accepted; a `$SET NOCASE` inside a program changes the value and is refused with the existing late-directive message.

## Steps

1. A source's settings are made by `OptionsSoFar::new`, which starts from `Settings::new(rules)`. `Settings::new` sets the default `CASE` there when the five conditions above hold.
2. The directives from outside the source are applied in their order, then those of the source, then `FOLD-CALL-NAME` with `CASE`/`NOCASE` (in any order), and `DIALECT` with its lists. Any given `CASE`, `NOCASE`, or user rule value wins over the default. A late directive is compared with `does_same` against the settings before it.
3. Every reader takes the value from these settings: `run.program-names` of `p.settings.rules` in run, compiled programs, Java, check, lint, graph and the input description. No reader has a default of its own.
4. `run` takes the names of the generated code: a program whose names come from a generated `.int` is found by its letters there; the guide says so (section "The default on UNIX" of `docs/using/program-names.md`) and cites KB 3791 only, claiming no page.
5. The Options dump of the rules crate computes `Settings::new` for each release and platform; `COBALTITE_WRITE_OPTIONS_DUMP=1 cargo test -p cobaltite-rules --lib options::dump` on the joined tree writes `hashes.tsv` anew. Rows of Micro Focus at level 16 and more and of `MF` alone under `UNIX` change; rows of the other platforms, levels and dialects do not. The hashes are regenerated there and not copied from another tree.
6. `cobaltite rules` and `cobaltite rules --why` print the rule files without `Settings::new`; they continue to show `any-case` from `MF-run.toml` (a decision: the command describes the files, not a run). The guide says so.
7. The default is applied on the read of every source, so a program of another file in the same run has its own value; a NOCASE caller and a default CASE program of one run ask for different names (`CALL "sub"` of `S` with NOCASE finds it; with the default CASE it does not).

## Decisions

- **D-A: `cobaltite rules` and `--why` stay as they are.** They show rule files, so they keep `any-case` for `run.program-names` and `4` for `storage.address`. The guide says so in `docs/using/rule-files.md` ("Where a value is from": `cobaltite rules` shows the rule files and not the defaults which `Settings::new` adds to a run); the comment in `MF-run.toml` says it; the evidence row of the assumed rule says it.
- **D-B: levels 13 and 15 stay `NOCASE`, no new point.** No page of `CASE` gives their default; the release notes of Studio Enterprise Edition 6.0 and Visual COBOL 2010 R4 were searched (`docs/evidence/micro-focus.md`, "Release notes and lists of changes searched for all nine rules") and none changes the default of `CASE`. The guide claims no page of `CASE`; the evidence section gets a line.
- **D-C: slice 1 is level 16 or more and `MF` alone, platform UNIX.** Windows levels 16 and 17 (the page names no platform) and the platform not told are later slices, after a project or command-line setting of the platform; no new UCA code or policy level here.
- **D-D: the guide tells users before the merge.** It names each affected program, the missing-program result (`ON EXCEPTION`, the run ends, `CANCEL` no effect, `SET` gives the error-procedure address whose `CALL` ends the run, `ADDRESS OF PROGRAM` gives NULL), the `FOLD-CALL-NAME` combination, the readers that still take any letters, and the remedies.
- **D-E: no new refusal code.** The only refusal this slice reaches newly is the existing late-directive one for `$SET NOCASE` inside a program; its message and remedy are unchanged.
- **With `CASE`, the names are those of `mf-names-of-programs.md`**: a `PROGRAM-ID` without quotation marks is as written; `SET ... TO ENTRY` and `ADDRESS OF PROGRAM` keep their condition (UCA082 only with `NOCASE` and `FOLD-CALL-NAME"LOWER"`). This design rests on the design of the names with `CASE` in [mf-names-of-programs.md](mf-names-of-programs.md) for the names themselves.

## Refusals

None new. On UNIX level 16 or more with `MF` alone, a `$SET NOCASE` behind the start of a program now changes the setting and is refused as before with `not supported: the option NOCASE, which is not before a program: its page lets it be in any $SET (HRCDRHCDIR1R), but only one before a program is done here`. The program runs on main today (where the default is `any-case` and the directive changes nothing); its remedy is to move `NOCASE` before the program or outside it, or to keep the default `CASE`, or to set `NOCASE` in a rule file. A `$SET CASE` behind the start is accepted, as it changes nothing.

## Programs which change

With `platform = "unix"`, level 16 or more or `MF` alone, and no `CASE`, `NOCASE` or rule value of `run.program-names` (after the design for the names with `CASE`):

| Source | Before | Now | What to do |
| --- | --- | --- | --- |
| a separate program or `ENTRY` named in other letters, with `ON EXCEPTION` (CALLS-1770, 1775) | found | the phrase runs | write the same letters, or `NOCASE` in all files |
| the same without a phrase (CALLS-1770) | found | the run ends: `there is no program "…"` | the same letters, or `NOCASE` |
| `CANCEL` in other letters (CALLS-1772) | cancelled | does nothing | the same letters, or `NOCASE` |
| `SET ... TO ENTRY` in other letters (CALLS-1773) | found | gives the error-procedure address; its `CALL` stops with HRLHLHPDFC03 | the same letters, or `NOCASE` |
| `WHENEVER ... DO CALL` (Pro*COBOL) in other letters (CALLS-1770) | found | `DO CALL` is a `CALL` without a phrase: the run ends with `there is no program "…"` | the same letters, or `NOCASE` |
| a call prototype or a program `AS` name in other letters (CALLS-1776, 1778) | found | it counts only for its name as written; `CALL "F"` of prototype `f` does not count, `pp AS "sub"` calls `sub` | the same letters, quotation marks in the prototype, or `NOCASE` |
| `MAPNAME` with `sub-1` and `CALL "sub-1"` or `CALL "SUB-1"` (CALLS-1302, 1303, 1777) | both CALLs found `sub-1` (NOCASE default: `sub-1 N=1` and `sub-1 N=2`) | `CALL "sub-1"` maps to `sub01` and finds it (`sub-1 N=1`); `CALL "SUB-1"` maps to `SUB01`, which is not `sub01`: the run ends `there is no program "SUB01"` | `CALL "sub-1"`, or `NOCASE` |
| `TRUNCCALLNAME"8"` with `abcdefghij`/`abcdefgh` (CALLS-1330, 1331, 1777) | as with `CASE` written | as with `CASE` written: `CALL "abcdefghij"` of `abcdefghij` is refused before the run (the cut name is the name of the program); `CALL "abcdefghij"` with `abcdefgh` only finds the cut name or stops at the statement | another name, or `NOCASE` |
| `active` and `finalize` of an `entryCallback` in other letters (CALLS-1775) | true by any letters | by the letters of the name as written: `active` of `sub` is true for `"sub"`, false for `"SUB"` | the same letters, or `NOCASE` |
| `ADDRESS OF PROGRAM` in other letters (CALLS-1774) | found | NULL with its warning | the same letters, or `NOCASE` |
| `CALL` of an item whose value has other letters (CALLS-1771) | found | not found | the value in the same letters, or `NOCASE` |
| a file without `PROGRAM-ID` called in other letters (CALLS-1776) | found | not found (the file name is as written) | the file name as written, or `NOCASE` |
| two programs whose names differ only in letters (CALLS-1777) | stopped: several programs | each by its letters | nothing, or make the names differ in more |
| `PROGRAM-ID. sub.` without quotation marks and `CALL "SUB"` (CALLS-1778) | found (NOCASE default, on the tree after the CASE names design) | not found: phrase or run ends; `CALL "sub"` still finds it | write `CALL "sub"`, or `NOCASE` |
| `FOLD-CALL-NAME"UPPER"` with `SET ... TO ENTRY "sub"` of `sub` (CALLS-1337, 1781) | found | stops at `CALL P` with HRLHLHPDFC03 | the same letters in the `SET`, or `NOFOLDCALLNAME` |
| `FOLD-CALL-NAME"LOWER"` with `SET ... TO ENTRY "SUB"` or `"ENT"` (CALLS-1335, 1353, 1354, 1781) | stopped with UCA082 | stops at `CALL P` with HRLHLHPDFC03 | the same letters in the `SET`, or `NOFOLDCALLNAME` |
| `DIALECT"ENTCOBOL"` or `DIALECT"ANS85"` with `SET ... TO ENTRY "s"` of `S` (CALLS-1782) | found (NOCASE) | stops at `CALL P` with HRLHLHPDFC03 | the same letters in the `SET`, or `NOCASE` after the dialect |
| `CHAIN` in other letters, literal or item (CALLS-1855) | found | `ON EXCEPTION` runs; without it the run ends: `there is no program …` | the same letters, or `NOCASE` |
| a description of the input answering the name in other letters (CALLS-1783) | answered | the `CALL` finds no program and the run ends, with `ON EXCEPTION` too, as the description does not tell of the name (CALLS-1358) | the name in the description in the same letters, or `NOCASE` |
| `$SET CASE` behind the start of a program (MDR-641) | stopped: not before a program | accepted (it changes nothing) | nothing |
| `$SET NOCASE` behind the start of a program (MDR-642) | accepted (it changed nothing) | refused: `not supported: the option NOCASE, ...` | move `NOCASE` before the program or outside it, or keep the default |

- Six existing case rows change their result (`CALLS-251`, `1335`, `1337`, `1353`, `1354`, `MDR-095`); existing rows `CALLS-1315`, `1327`, `1336`, `MDR-097` to `099`, `MDR-089` to `091`, `445` to `448` keep their result under the default because folded names or the same letters meet.
- The remedies: `NOCASE` in every file of the run (or in a rule file); quotation marks in `PROGRAM-ID` with the same literal in `END PROGRAM`, which keep the name as written so that the `CALL` must have the same letters; and the same letters in the `CALL` (for a quoted name, and for an unquoted `sub` with `CALL "sub"`). Quotation marks alone do not make `CALL "SUB"` find `sub`. The guide runs each one.
- `three_ways/results.tsv` changes for the Micro Focus programs of the tests, which `ways.rs` runs with the rules of UNIX (level none, so the default now applies). The full test names them (`COBALTITE_RUN_RESULTS=1 cargo test -p cobaltite-cli --test three_ways results_of_run`); each changed program gets a `Changed-results:` line and the batch replaces the table.

## With the CASE names design

The CASE names design ([mf-names-of-programs.md](mf-names-of-programs.md)) is the base of this slice, and its branch rewrites that page and moves rows of `design/cases/calls.tsv` (CALLS-1280 to 1404, 1785 to 1792) and shared guide pages. On the joined tree:

- **The name rules are those of the CASE names design**: a `PROGRAM-ID` without quotation marks is as written; contained programs are found in any letters; UCA082 is only `NOCASE` with `FOLD-CALL-NAME"LOWER"` in `SET ... TO ENTRY` or `ADDRESS OF PROGRAM`; prototypes and `AS` names follow `ProgramNames::defined` of their file. This design adds only the default value.
- **The default of this slice wins over the four FOLD rows of the CASE names design.** In that design CALLS-1335, 1337, 1353 and 1354 are `NOCASE` + `FOLD-CALL-NAME"LOWER"`/`"UPPER"` rows and keep UCA082 (or success for 1337), and the guide example of `FOLD-CALL-NAME"LOWER"` without `CASE` uses CALLS-1335 and 1336. On the joined tree, `call_cases.txt` runs Micro Focus with the rules of UNIX (platform unix, level none), so the default `CASE` makes these four cases `CASE` + `FOLD-CALL-NAME`: they stop at `CALL P` with HRLHLHPDFC03 (CALLS-1335, 1337, 1353, 1354), with `--- told` texts and marks changed from UCA082 to the HRLHLHPDFC03 message and status 3; CALLS-1336 stays `sub N=1`. The UCA082 text of the CASE names design stays for the rows which write `NOCASE` themselves.
- **The CASE names design changes the shared guide pages; both changes stay.** Compatibility README 173 and 174 (zh/ja 153 and 154), `docs/using/json.md` lines 239 and 334 (zh/ja 233 and 328), `oo-micro-focus.md` line 1060 (zh/ja 1059), `program-names.md` and `design/mf-names-of-programs.md` line 10 and its NOCASE sentence get the CASE names design's rewrite first, and the corrections listed under The guide are made on top of that text; no sentence of either design is dropped. `design/mf-names-of-programs.md` line 10 loses "still `NOCASE`" and links this page; "A source with `NOCASE`, the default" becomes "A source with `NOCASE`" (it is the default on Windows and up to level 15 alone).

## The guide

The guide pages in English, Chinese and Japanese carry the conclusion, a table of what changes, the remedies and the tests below. In the same commit as the code:

- `docs/using/program-names.md` (and `zh`, `ja`): the sentence at the top which lists the affected sources gains "on UNIX from level 16, or with `MF` alone"; a section "The default on UNIX" with the table of `Programs which change` (including `WHENEVER ... DO CALL`, prototypes and `AS` names, `MAPNAME`/`TRUNCCALLNAME`, `active`/`finalize` of an `entryCallback`), the remedies, the sentence that `run` takes the names of the generated code and cites KB 3791 with no page, and how to set the platform (`platform = "unix"` in a rule file; `cobaltite.toml` or `--rules`; the default is turned on by the platform); examples run by `guide_program_names.rs`: `--rules unix.toml` with the default `CASE`, `platform = "windows"` with `NOCASE`, the levels 12, 15, 16, 17, 18, 24 and `MF` alone with `platform = "unix"`, Windows and no platform at those levels, a rule file with its own `run.program-names`, a rule file without it, `$SET NOCASE` before the program, `--directives NOCASE`, `NOCASE` in `cobaltite.toml` and in `cobol.dir`, a rule file with `any-case`, `--directives CASE`, `$SET CASE` inside the program accepted, and each remedy: `NOCASE` in all files of two files, quotation marks in `PROGRAM-ID` with the same letters in the `CALL`, the same letters in the `CALL`; a row for other dialects and ISO 1985 (`--dialect GC`, `--dialect IBM`, `--dialect ISO:1985`, `--dialect ACU --rules unix.toml`, each with `platform = "unix"`); the two remedy programs and the two-file run. `small_letters_with_case_hrcdrhcdir1r_hrlhlhclanu005` runs them.
- `docs/using/program-names.md` section on `check`, `lint` and the graph: check, lint's call rules, the data flow and the graph follow the default `CASE`; `find`, `export`, the search of the language server and the rules `SCP003`, `SCP004` still take names in any letters; an example with `--rules unix.toml` under `arguments_with_case_hrcdrhcdir1r_hrlhlhclanu005` and `graph_with_case_hrcdrhcdir1r_hrlhlhclanu005` (GRF-143, 144).
- `docs/using/directives.md` lines 57 and 720 (and `zh`, `ja` lines 59 and 722): "Not yet within a program: `CASE`, ..." says that `CASE` and `NOCASE` which change nothing are accepted, so `$SET CASE` inside a program is accepted where `CASE` is the default (UNIX from level 16), while `$SET NOCASE` inside is refused there; the table row for the late option gives that remedy.
- `docs/using/json.md` lines 239 and 334 (and `zh`, `ja` lines 233 and 328): `run.program.letters` is only for `NOCASE` with `FOLD-CALL-NAME"LOWER"`; state that a name in the description of the input (`[[calls]]`) follows the letters of the program's rules, so a name in other letters no longer answers under the default; `docs/using/input/README.md` `calls` section (line 64) likewise.
- `docs/execution/semantic-rules.md` row `run.program-names` (line 204) and line 220 (and `zh`, `ja` lines 146 and 162): assumed only where the platform is not told and the page does not give the value (levels 16 and more and `MF` alone without a platform); up to level 15 the page gives `NOCASE` on every platform and not assumed; Windows 16 and 17 are assumed (no platform named); from 18 on Windows the page gives `NOCASE` and on UNIX `CASE`. The run no longer names it as assumed under the new default.
- `docs/using/rule-files.md` "Where a value is from" (lines 100 to 109): `cobaltite rules` shows the rule files only, not the defaults which `Settings::new` adds to a run, so it keeps `any-case` for `run.program-names` (D-A).
- `docs/using/copybooks.md` lines 175 to 186, `docs/using/directives.md` lines 1156 to 1162, `docs/using/status.md` line 74, and `docs/using/input/README.md` line 1591 ("Set the platform"): say that `platform = "unix"` also makes `CASE` the default for program names from level 16 and with `MF` alone, not only pointers, `RETURN-CODE` and line ends.
- `docs/dialects/compatibility/README.md` rows 173 and 174 (and `zh`, `ja` lines 153 and 154): default `NOCASE` on Windows and up to level 15, `CASE` on UNIX from level 16 and `MF` alone; what still takes any letters; `CASE` inside a program accepted where it is the default; combine with the CASE names design (below).
- `docs/dialects/compatibility/oo-micro-focus.md` line 1060 (and `zh`, `ja` line 1059): the `active`/`finalize` sentence and the default, combined with the CASE names design.
- `docs/evidence/micro-focus.md` section `mf-case-default`: a line for levels 13 and 15 (no page of `CASE`; the release notes searched, none changes the default; `NOCASE` stays); level 14 `rhcdir1r` of REUZE Developer 6.0d in `reference/`; the default rule and the contradictions as above; the community answer KB 3791 (`community/why-does-int-give-a-163-errror-and-gnt-does-not-3272.html`) with what it says of phase Generate and `.int`, marked as a community answer and no page; its search record in `docs/evidence/README.md` (address, the post date 2013-02-15, product and version, what it printed or told, and that it is a community answer); `docs/unspecified-inventory.tsv` row `URR031` replaced by this exact reason: `run.program-names: NOCASE on Windows and up to level 15 (cyadir, rhcdir1r of REUZE Developer 6.0d); CASE on UNIX from level 16 (Enterprise Developer 2.1 page names no platform; ours on UNIX, HRCDRHCDIR1R) and from level 18 the page gives NOCASE on Windows and CASE on UNIX (Enterprise Developer 2.2 Update 2 / Visual COBOL 2.3 Update 2); with MF alone as the last saved level 24; levels 13 and 15: no page of CASE, release notes searched, no change`; the `assumed` sentence of `MF-run.toml`.
- `crates/cobaltite-rules/rules/MF-run.toml` comment at lines 131 to 138: the default is now set by `Settings::new` on UNIX from level 16 and `MF` alone; `cobaltite rules` keeps showing the file value.
- `design/mf-names-of-programs.md` (on the joined tree, its line 10 and its NOCASE sentence): "Not here: which level and platform has `CASE` as its default" links this page; "A source with `NOCASE`, the default" becomes "A source with `NOCASE`" because it is the default on Windows and up to level 15 alone. `design/cases/rules-as-data.tsv` RAD-073: the assumed warning is not given where the default equals the page (page `NOCASE` or page `CASE` on UNIX); it stays where the page names no platform or the platform is not told.

## Known limits

- Windows (all levels, and levels 16 and 17 where the page names no platform) and a run without a platform stay as they are: `NOCASE`, with `run.program-names` told as assumed where the page does not settle it (levels 16 and more and `MF` alone without a platform; 16 and 17 on Windows); up to level 15 it is not assumed (the page gives `NOCASE`). A platform in the project file and on the command line comes with its own design, and levels 16 and 17 on Windows are a point of the policy there.
- Levels 13 and 15 stay `NOCASE`; no page of `CASE` gives their default (the release notes of Studio Enterprise Edition 6.0 and Visual COBOL 2010 R4 were searched, none changes it).
- `find`, `export`, the search of the language server and the rules `SCP003` and `SCP004` of `lint` still take names in any letters under the default (GRF-145); the diagnostics of the language server are those of check, but its search is not.
- `run` takes the names of generated code; the phase Generate and `.int` are told by KB 3791 alone, with no page.
- The Options dump and `three_ways/results.tsv` are regenerated on the joined tree (after the file-name and names-in-items slices and the `CASE` names design); the hashes of the rows of this slice are not copied from another tree.
- The names with `CASE` are those of [mf-names-of-programs.md](mf-names-of-programs.md): `PROGRAM-ID` without quotation marks is as written; UCA082 is only `NOCASE` with `FOLD-CALL-NAME"LOWER"` in `SET ... TO ENTRY` or `ADDRESS OF PROGRAM`.
