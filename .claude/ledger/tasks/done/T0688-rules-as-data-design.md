---
id: T0688
title: Rules as data - design and inventory
state: merged
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.5
actual_min: 7
started: 2026-12-26 17:15
progress: 100
updated: 2026-12-26 17:22
finished: 2026-12-26 17:22
depends: []
---

## Brief

Inventory and design, no code. crates/cobaltite-rules/src/options.rs has about 8000 lines and about 70 constants of data (MF_DIALECTS, MF_DIALECT_CHANGES, MF_LEVELS, the *_CAME_WITH_* and *_GONE_WITH_* values, ACU_SETS, RM_SETS, MF_PAGE_DEFAULTS), while the other rules are TOML files; and about 40 places outside cobaltite-rules ask which dialect it is. Decide the data format, what stays code, the steps and their order.

Raised by the user on 2026-12-26: flaws of the design are fixed early, before more is built on them. No behaviour changes: every message, value and refusal stays the same, proved by the existing tests and by a comparison of the tables before and after.

The user, 2026-12-26: the rule files are designed as flexibly as possible for dialect, version, minor version, update, patch and so on.

## Time

- 2026-12-26 17:15 → 2026-12-26 17:22 runtime-engineer (7 min)

## Log

- 2026-12-26 17:15 pm: created on the user's request.
- 2026-12-26 17:15 runtime-engineer: started; reads branch batch281 (100506891).
- 2026-12-26 17:22 runtime-engineer: two additions of the coordinator taken in: releases, patches and other axes as flexible data; names designed anew without aliases.
- 2026-12-26 17:22 runtime-engineer: design written, progress 100 (all points of the brief answered). Counts are from scripts over the sources; nothing was compiled, the start time is not measured.

## Notes for others

- For the PM: T0689, T0690 and T0691 need new briefs, and steps 2, 13, 14 and 15 of the Result new tasks. T0669 names `MF:SX5.1`, which is no version today; step 1 can add it as a release if its tables are held.

- 2026-12-26 17:23 pm: design read and accepted; shown to the user, who decides on the new Micro Focus names (section 9). No step starts before.

- 2026-12-26 17:27 pm: the user agreed to the design and to the new Micro Focus names. COBOL Server gets no line of its own for now.

## Result

Read at main 100506891. Design only: nothing compiled, no tracked file outside the ledger changed. Hours are agent hours with build and tests, without review and waiting.

### 1. Conclusions
1. Three kinds of data, one loader: **releases** (what exists, its parent), **rules** (as today) and **directives** (new). Each fact is stated at the release where it begins and is inherited from there on. This replaces the bit masks, `*_CAME_WITH_*`, `*_GONE_WITH_*`, `product_before`, `DialectBook` and the patches in `Rules::with_syntax`.
2. About 86 % of the directives of Micro Focus (351 of 407 match arms) are plain data. The other 56 compute or check something and stay Rust, named from the data.
3. The brief says about 40 questions outside the rules. I count about 92 lines outside cobaltite-rules and cobaltite-grammars, in five crates; about 20 of them only choose the text of a message.
4. Today's names are good enough for IBM, ISO and Fujitsu, not for Micro Focus: `MF:12` is Net Express 5.1, `MF:12.0` is Visual COBOL 12.0. New names in section 5.
5. `MF:SX5.1`, named in T0669 and in the requirement, is no version today: neither MICRO_FOCUS_PRODUCTS nor DIALECTS has it.
6. 16 steps, 11.3 h. A design for today's data alone would be about 7.5 h.

### 2. Inventory of options.rs (7975 lines, 2639 of them tests)
| Group | Lines | What becomes of it |
| --- | --- | --- |
| Data: levels, came/gone (465-616); ANYWHERE, INITIAL (3466-3501); lists of DIALECT and their changes (3502-4021); sets of ACU, RM, NORM, MS, RM_WORD_STORAGE (4106-4156); lists without effect, managed, defaults (4222-4286) | about 880 | data |
| Conditions on versions: 618-903, 3863-3930, 4022-4105 | about 440 | `since`, `only`; text beside the value |
| `micro_focus()` 4307-5269: 407 arms | 963 | below |
| IBM and CICS options (2422-2731), GnuCOBOL (3412-3465) | 364 | same format, last step |
| OpenESQL (2732-3411) | 680 | stays code (a small language of its own); module of its own |
| Settings, Effect, `apply`, `take`, `take_dbcs`, `does_same`, reading of directives (1-464, 904-2421 without data) | about 1980 | stays code |

76 constants outside the tests, 53 of them texts. The arms of `micro_focus()`: fixed effect 137, sets rules 67, refused with a fixed text 59, no effect 57, registered point 28, only outside the source 3 (= 351); checks a number or list 22, by version 16, by an earlier directive 7, other 11 (= 56).

Second sources of truth found:
- `DIALECT_WORDS`, `mf_dialect_words`, `ans85_dialect_words` (cobaltite-grammars dialects.rs 414-458) repeat parts of the lists of options.rs; T0639 is a defect of this copy.
- `MF_LEVELS` there (866) repeats what the order of MICRO_FOCUS_PRODUCTS says; `DIALECTS.versions` (763) repeats its names.
- The sizes of COMP and COMP-5 are in MF.toml and again in `binary_sizes`/`intlevel`.
- `STORAGE_CHECKED` (lib.rs) is a fact about releases kept in code.

### 3. Questions for the dialect outside the rules
| Place | Decides | Rule today |
| --- | --- | --- |
| ir markup.rs, 21 lines (191-1053) | XML/JSON of MF, IBM or GnuCOBOL; GnuCOBOL is asked as `is_exact()` | none: `run.markup` (also part of T0376) |
| ir national.rs 75-108, 234, 280, 451-536, 669; environment.rs 156; lower.rs 2340 | DBCS and NCHAR items, by level too | none: `run.dbcs-items`, with `since` |
| ir calls.rs 584, conventions.rs 178, 211, entries.rs 19 | ENTRY, call conventions, returned item | `names.call-conventions` in part; else `run.entry` |
| ir conditions.rs 198, lower.rs 685, 690, calls.rs 891 | omitted-argument condition | none: `run.omitted-arguments` |
| ir operands.rs 72, 427, 450, 552, 578; semantics build.rs 1831 | comma in subscripts, joined literals (160), Z"" and H"" | none: `types.*` |
| ir operands.rs 857 | IBM ARITH(EXTEND) with floating point | none: `run.floating-expressions` |
| ir functions.rs 327, 340, 433, 921, 922, 977 | intrinsic functions by version; currency; LENGTH at 3.2 | `names.intrinsics`; OF_MF and `ibm_has` are data in code |
| ir files.rs 296, 435, 511, 618; lower.rs 735; runtime files.rs 3740, configuration.rs 427 | mapping of file names and configuration, by product | none: `run.files.mapping`, `run.files.configuration` |
| ir files.rs 1017, cics.rs 769, communication.rs 127 | UNLOCK, options of CICS, communication module | the last: `run.communication`, needs `since` |
| ir lower.rs 1310, 2013, registers.rs 32 | RM: EXTERNAL without VALUE, index bytes, WHEN-COMPILED | the last: `names.registers` |
| ir conditions.rs 252, 330, 615, 1198; calls.rs 781; lower.rs 1737; national.rs 83, 108; strings.rs 518 | which page a refusal cites | none needed: `Rules::family()`, allowed for texts |
| semantics build.rs 269, 514, 1011, 1485, 1696; constant_expressions.rs 265, 444, 470 | pictures, currency, types of SQL, constants | `types.micro-focus` in part; ACU is an exception |
| semantics resolve.rs 376-682, storage.rs 248 | `::` and dereferencing since a level; text on digits | none: with `since` |
| semantics line_endings.rs 65, 78; cobol program_area.rs 318-348, 722-767 | ends of lines, DBCS across columns | none: `source.*` |
| parser basis.rs 345, copy_include.rs 697 | BASIS before 5.0 | directive data with `since` |

Right as they are:
- cobaltite-grammars: its `Dialect` is what gives a dialect meaning, and the marks of the `.kg` files are data. Only the tables repeated there go.
- `is_micro_focus_objects()`, `has_gnucobol_pointers()`, `is_ibm()` of interp and java, `gnucobol_omitted` of llvm: they ask a resolved rule.
- cli, project, backend: they turn what the user typed into a dialect. They take the names from the release files.

### 4. Format
Files in `crates/cobaltite-rules`: `releases/<vendor>.toml`, `rules/*.toml` (as now), `directives/<vendor>.toml`, `directives/MF-dialects.toml`. A build.rs of about 30 lines only lists the files (and `words/mf` of the grammars), so a new file needs no Rust.

**Releases.** A release names its parent; there is no comparing of numbers in code.
```toml
format = 1
vendor = "MF"
latest = "VC-12.0"                    # what MF alone means
parts  = ["U", "SP", "WP", "HF"]      # kinds of parts; any number of them in a name
[line.VC]
title = "Visual COBOL"
[line.ED]
title = "Enterprise Developer"
releases-of = "VC"                    # same releases until a page shows a difference
[release."SX-4.0-SP2"]
parent = "SX-4.0-SP1"
level  = 12
words  = "SX4.0SP2"
[release."VC-2.3-U2"]
parent = "VC-2.3-U1"
level  = 18
checked = { storage = "HRCDRHCDIR61, HRLHLHCLANU935, ...", directives = "HRCDRHCDIR0W" }
[release."LEVEL-18"]                  # a level alone: a release of its own, which may differ
parent = "VC-2.3-U2"
```
- Lines run in parallel as branches: OC-4.1 is the parent of NE-3.0 and of SX-2.0. VC-2.1 follows LEVEL-15.
- Levels 1-9 and 13-15, which have no product here, are releases too, so "13 to 15 have what 12 and 16 both have" becomes statements at LEVEL-13.
- An unlisted patch (`VC-2.3-U2-HF07`) takes the nearest listed release below it, with a warning. An unlisted version or update is an error, as now.

**Statements.** Any record or key of rules and directives can carry:
| Key | Holds for |
| --- | --- |
| (none) | from the first release on |
| `since."VC-2.3-U1"` | that release and all which descend from it, until a later `since` |
| `since."level 12"` | the first release of level 12 or above on each line |
| `since."SX"` | a whole line |
| `only."VC-2.2"` | that release and its patches |
| `on.unix`, `on."64"`, `on.jvm`, `on.ja`, `on.ED` | one value of another axis; may be nested with `since` |
| `gone = "text"`, `absent = "text"` | why it is refused after, before |

That is all: no and/or/not, no arithmetic. "And" is nesting; "or" is two statements.

**Axes.** Order: release, line (VC/ED), edition (ja/en), system (windows; unix with linux, aix, hpux, solaris), bits, target (native, jvm, dotnet). Then, in time: the user's rule files, then the directives in the order given; DIALECT is one of them, and its list is resolved by the axes first, then applied at its place, as today.
- A test resolves every key for every release and axis value: two axes which give different values for a key with no nested statement for both are an error, so the order is never relied on silently.
- An axis the user did not tell stays unknown: a key which depends on it is refused with how to set it, as `Platform::HOW_TO_SET` today.

**Directives.**
```toml
[ARITHMETIC]
page = "HRCDRHCDIR1A"
set  = "initial"                       # any | initial | first-line | before-program | never
since."VC-2.2"    = { set = "never" }
since."VC-2.2-U2" = { set = "initial" }
since."VC-5.0"    = { set = "first-line" }
[[ARITHMETIC.form]]
value = ["MF", "ISO2002", "ANSI"]
rules = { "run.arithmetic" = "40-digits", "run.max-digits" = 38 }
[[ARITHMETIC.form]]
value  = "ROCKET"
absent = "which came with Visual COBOL and Enterprise Developer 11.0, ..."
since."VC-11.0" = { rules = { "run.arithmetic" = "40-digits", "run.max-digits" = 38 } }
```
A form has exactly one outcome: `rules`, `setting` (a field of Settings: `{ trace = true }`), `sets` (a list of directives: ACU, RM, NORM, MS), `nothing = true`, `refused = "text"`, `point = "UDI014"` with its text, `outside-only = "text"`, or `code = "currency-sign"` (a Rust function by name).

**DIALECT.** The base list and the differences are kept as they are now, so no list is typed again:
```toml
[ANS85]
page = "HRCDRHCDIRB0"
of   = "VC-6.0"                        # the release whose page gives this list
sets = '''NOADV ALIGN"8 OPT" ALPHASTART"1" ...'''
[[ANS85.differs]]
at     = "VC-5.0"                      # against the list of `from`: any release, default the parent
from   = "VC-6.0"
add    = 'NOEXTINDEX NOOLDSTRSUB'
```
The releases before 2.1, whose lists are other ones, have whole lists of their own (`since."SX-2.0" = { sets = ... }`). A `[[differs]]` can name several dialects (the shared OLD_MAINFRAME). Item order is kept: an added item takes the place of a removed one of the same name, else it comes last.

**What stays Rust:** the 56 computing arms, `take`, exclusions between directives (NCHAR/DBCS), `does_same`, OpenESQL, reading of text. A directive with an effect that no rule or setting has needs Rust for the effect, never for its versions.

**Other parts**
- GnuCOBOL: `GC+MF.toml` and the like stay rule files; `-std` is no release. Micro Focus directives do not reach them, as the family follows `syntax`.
- Unspecified points: a form only names the code. Class, search and values stay in `unspecified/`. Two tests of tests/unspecified.rs scan Rust for literal codes and must also read the data; 115 lines of docs/unspecified-inventory.tsv cite options.rs and need new places.
- User files: same format, `extends = ["MF"]`; they may add `[release."VC-2.3-U2-HF01"]`, statements and directives. They win over built-in ones; the evidence shown is the user's file.
- `cobaltite rules --why <key>`: value, file, release, page, and whether the release asked for was checked or only inherits. `checked` replaces STORAGE_CHECKED; without it: "no difference known, not checked". Only storage refuses for this, as today.
- Wrong files: unknown keys, releases, pages without form, overlapping forms, unknown codes and settings are errors with file and line. Built-in files are checked by a test, not at build time (that would need the parser twice).
- Cost at start: embedded, parsed once at first use, only the vendor in use; resolved once per release and axes. The rule and registry files are 328 KB now; I expect about 250 KB more. Not measured: step 4 measures it, and if it exceeds 5 ms in release, build.rs writes a compact form.
- Docs: the lists of names in options.md ("Directives of each level") and option-effects.md (note 27) can be generated between markers, as the diagram overview. Prose stays by hand. tests/mf_directives.rs stays by hand: it is the independent check against the manual.

### Worked examples (data only)
1. Hotfix: `[release."VC-2.3-U2-HF01"]` with `parent = "VC-2.3-U2"`, `level = 18`. If a readme shows a difference: `only."VC-2.3-U2-HF01" = { ... }` at that directive, or `since` if 3.0 has it too.
2. New DIALECT: `[NEWDIALECT]` in MF-dialects.toml with `page`, `sets` and `since."VC-12.0"`; before it, `absent`.
3. Comes with an update, goes later: `[EXAMPLE]`, `absent = "which came with ..."`, `since."VC-2.3-U1" = { page = "..." }`, `since."VC-5.0" = { gone = "which went with ..." }`.

### 5. Names
Form: `vendor:line-version-part-part`. The line is left out where a vendor has one. System, bits, target and edition are settings of their own, not parts of the name: one release runs on many.

| Today | New | Why |
| --- | --- | --- |
| `MF:2.3U2`, `MF:12.0` | `MF:VC-2.3-U2`, `MF:VC-12.0` (or `ED-`) | says the product; room for `-HF01` |
| `MF:12`, `MF:18` | `MF:LEVEL-12`, `MF:LEVEL-18` | `MF:12` (Net Express 5.1) and `MF:12.0` (Visual COBOL) are different products |
| `MF:3.2` / `MF:3.0` / `MF:3` | `MF:COBOL-3.2` / `MF:VC-3.0` / `MF:LEVEL-3` | today one digit apart: 1994, Visual COBOL, a level |
| `MF:NE5.1`, `MF:SX4.0SP2`, `MF:OC4.1` | `MF:NE-5.1`, `MF:SX-4.0-SP2`, `MF:OC-4.1` | same form |
| `IBM:6.4`, `ISO:2002`, `FUJITSU:12`, `MF` | the same | one line, clear already; a PTF would be `IBM:6.4-UI12345` |
| `oracle:19`, `oracle:26` | the same | one line |

| Where today's MF names occur | Count |
| --- | --- |
| crates: src / tests | 644 in 17 files / 2962 in 188 files |
| apps: src / tests | 32 in 6 / 61 in 12 |
| docs, three languages | 732 in 51 |
| marks of the grammars | 657 marks with a version, only 6 of them name a Micro Focus product |
| users | `--dialect`, `dialect` and `syntax` in cobaltite.toml, lists of the desktop application |
| indexer | `dialect` of `Program` in the graph export; whether it carries the version was not traced. Any key made of settings changes once: one full index run |

- A change in one go: 0.7 h, by script, then golden full. Marks keep `MF>=19`, which always means a level there.
- An old name is an error which lists the valid ones; no alias, and the message does not translate it.
- The cost is less the hours than the conflicts: over 250 files, so it goes in alone, between two batches.

### 6. Steps
Proof for every step: `dump_options` (step 0) writes, for every release and level, MF alone, IBM and GnuCOBOL, each directive with its NO form and each value in the code or the pages, at each place ($SET first, late, outside), alone and after P64, IBMCOMP, ACU, RM, NCHAR, INTLEVEL"4" and each DIALECT: the resulting Settings and messages, and the expanded lists. The old and the new dump must be equal byte for byte (`cmp`); their hashes go into the task log, the dump is not committed. The existing tests run too.

| Step | Task | What | h |
| --- | --- | --- | --- |
| 0 | T0689 | dump tool; guard test with today's places as a list which may only shrink | 0.4 |
| 1 | T0689 | releases as data, loader, build.rs; MICRO_FOCUS_PRODUCTS, MF_LEVELS and DIALECTS.versions go | 1.0 |
| 2 | new | names (section 5), alone between batches; the dump differs only in names | 0.7 |
| 3 | T0689 | `since`, `only`, `on`, `checked`, origin of each value; `with_syntax` and STORAGE_CHECKED into data | 1.2 |
| 4 | T0689 | DIALECT lists and the sets of ACU, RM, NORM, MS; start time measured | 0.6 |
| 5 | T0690 | directives: which release has them, place in $SET, texts of came/gone | 0.9 |
| 6 | T0690 | forms: no effect, refused, points, managed, defaults | 0.7 |
| 7 | T0690 | forms: rules and settings; the 56 by `code` | 1.0 |
| 8 | T0690 | options.rs split: reading, settings, mf, ibm, gnucobol, openesql | 0.3 |
| 9 | T0691 | `Rules::family()` for texts | 0.4 |
| 10 | T0691 | `run.markup` | 0.6 |
| 11 | T0691 | DBCS, calls, literals, pictures, constants, source | 0.8 |
| 12 | T0691 | by release: functions, file mapping, configuration, `::`, BASIS; guard list empty but for texts | 0.8 |
| 13 | new | user overlays, `rules --why`, unlisted patches | 0.8 |
| 14 | new | lists in the docs generated | 0.5 |
| 15 | new | IBM and GnuCOBOL options, Pro*COBOL releases in the same format (medium) | 0.6 |

One deliberate exception to "no change": at step 3 a size in a user's rule file which equals the built-in one is no longer cut at levels up to 17. This is what T0669 point 1 asks; do it there with its test, or keep the comparison until then.

| Open task | When |
| --- | --- |
| T0668 | now, before step 0 (0.15 h); its check is a line of data later |
| T0396, T0692 (research) | now, in parallel; code of T0692 after step 7 |
| T0441, T0487 to T0490 | their claims do not include options.rs: any time but during step 2 |
| T0669 | point 1 after step 3; points 2 to 4 now |
| T0639 | after step 4: delete DIALECT_WORDS and read the lists; it changes behaviour, so not part of a step |
| T0667 | any time; if it changes a directive, after step 7 |
| T0598, T0599, T0682 | after step 7 |

options.rs is closed to others only during steps 3 to 8, 4.7 h.

### 7. Guard test
`no_new_questions_for_the_dialect` reads the Rust sources without tests and comments, outside cobaltite-rules and cobaltite-grammars, for: `split(':')` or `split_once(':')` on `syntax`, `strip_prefix("MF:`, `is_micro_focus`, `is_gnucobol(rules)`, `mf_level`, `level_of_micro_focus`, `micro_focus_level`, `micro_focus_product_before`. The allowed places are a list of file and count. More than listed fails, fewer fails too (shorten the list). In cobaltite-rules it fails for a new constant with `CAME_WITH` or `GONE_WITH` in its name.

### 8. Costs, smaller alternatives, risks
| Costly part | Smaller alternative |
| --- | --- |
| Axes edition, target and line: no data differs by them today, and each needs a setting of the user | the loader takes them, the setting comes with the first difference (planned so) |
| User files may change directives: texts are `&'static str` now, so they are kept for the whole run | users only change rules and releases: saves about 0.4 h of step 13 |
| Conflict test over all axes | only over the axes a key uses (planned so) |
| New names | keep today's: saves 0.7 h, keeps `MF:12` / `MF:12.0` |

Risks:
- Match arms overlap and the first wins; some defaults are shadowed. The loader refuses overlaps, so each needs a look at steps 6 and 7. The dump shows a wrong choice.
- The dump covers pairs of directives, not all sequences.
- `MF` alone has no level today and becomes VC-12.0. I found no place where this gives another result, but texts may; the dump covers it.
- Whether Enterprise Developer and Visual COBOL differ at a release is known for few pages (the words of ED 3.0); `on.ED` holds those.

Not to do: a language of conditions; overlays for the grammars by users; OpenESQL as data; a committed dump; generating the tests from the data; aliases for old names.

### 9. For the user to decide
1. New Micro Focus names at step 2 (my advice: yes, now, before more tests carry them).
2. Whether COBOL Server, a run-time product, gets a line `CS`. Until then its user names the compiler, `MF:VC-2.3-U2`.
