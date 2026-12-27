---
id: T0839
title: WITH DATA - check and analyze parse only the sources that can have the class, once for all threads (200 classes - 5 s without, 30 to 133 s with)
state: merged
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.6
actual_min: 65
progress: 100
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0817-check-refusals
branch: t0817-check-refusals
depends: [T0828]
claims: [with_data.rs, class_sources.rs]
commits: [47da77bfb]
---

## Brief

Measured in T0828 (200 classes, 56,000 lines, --jobs 8, loaded box): check 4.9 s without WITH DATA, 29.9 s with 1 class, 133 s with 199; analyze 7.2 s, 33.5 s, 47.5 s, memory 0.3 to 4.2 GB. The first class WITH DATA has every source with a class parsed, each worker of analyze for itself, and files WITH DATA are parsed again on the main thread. Sketch in T0828, Notes for others. Aim: at most 1.5 times the time without WITH DATA for 19 classes, memory near it. Results byte for byte the same.

## Time

- 2026-12-27 14:09 → 14:15 runtime-engineer (6 min)
- 2026-12-27 14:15 → 14:59 runtime-engineer (44 min, on EC2, about 10 of them waiting for a quiet box)
- 2026-12-27 15:03 → 15:06 runtime-engineer (3 min)
- 2026-12-27 15:08 → 15:08 runtime-engineer (1 min)
- 2026-12-27 16:11 → 16:22 runtime-engineer (11 min, on EC2)

## Log

- 2026-12-27 14:09 pm: created.
- 2026-12-27 14:15 runtime-engineer: written, nothing compiled; needs EC2. Patch C:/Users/lhttjdr/.cobaltite/patches/T0839.patch on cf6d1123d; also uncommitted in the worktree. Progress 60: code, tests and docs; tests and the measurement are left.
- Decision, other than the title says: the sources are not parsed once for all threads, as a tree cannot leave its thread (Rc). What the bytes say of the classes is shared in check; analyze takes it from the project. Each thread then parses only the sources which can have the class, mostly one and those above it.
- Wider than the claims: core (class_headings.rs), api (now depends on core), project (class_sources.rs), backend (convert.rs), cli (main.rs, index_cache.rs).
- 2026-12-27 14:46 runtime-engineer: findings of the review corrected, tested, compared; the measurement waits for a quiet box until 15:20.
- 2026-12-27 14:59 runtime-engineer: measured, the aim is met. Left: the second review, then the commit. Patch C:/Users/lhttjdr/.cobaltite/patches/T0839.patch on cf6d1123d.
- 2026-12-27 15:06 runtime-engineer: second review corrected, nothing compiled; needs EC2. Branch moved forward to main 2e8aa757f; T0839.patch is on that. Progress 85: tests to run again.
- 2026-12-27 15:08 runtime-engineer: after the third look (PASS): a tab after something other than a blank in the first 6 characters gives None (test in unclear_files_of_classes), the byte order mark is skipped (test in a_source_in_japanese_is_clear), the free-format line is named in the comment as not covered. Not compiled; waits for the box, then the runs under Result and the commit.
- 2026-12-27 16:22 runtime-engineer: tested and compared on 2e8aa757f, committed as 47da77bfb.

- 2026-12-27 17:37 pm: merged with batch 288, main 279f4e789.

## Result

Committed: 47da77bfb on main 2e8aa757f, the version of the third look.

This version on EC2: cargo check --locked --workspace --tests 0 warnings; class_headings 6 of 6, semantics with_data (1 of 22 sources parsed), libraries 47 of 47 test programs, cli 16 of 16, rules manual_pages and docs_contents. Compared with 2e8aa757f, 200 classes with 19 WITH DATA and comments in Japanese (UTF-8), --jobs 1 and 8: check and all 200 unit files the same byte for byte; manifest the same with 1 and 8 jobs. Not measured again (load 46): the times below are of the version before the second review, without Japanese. Not run: golden, NIST, full suite.

- Filter: the text of CLASS-CONTROL gives the file of each class (HRLHLHOOXT04). Where the text can be read in two ways (COPY, REPLACE, directives, column 7, after column 72, names which are not ASCII) the source is parsed as before.
- check: a file WITH DATA is done on its own thread, not a second time on the main thread.
- analyze: the key and `inputs` in the manifest of a unit WITH DATA have only the sources which were parsed for it, and the hash CLASS-SOURCES now has the names of the classes too. So a change inside an unrelated class no longer has these units analysed again. Graph lines and diagnostics should be the same; the manifest is not, on purpose.
- Weaker than before in the editors: a class file which was not parsed so far, and gets the class by a change nobody reports, is not seen until a change is reported.

Corrections of the review:

- 1: with_data.rs. `used_by` finds the sources a unit depends on from the sources alone, before anything is copied: those which can have each class by their bytes, and so on for the class found. What the worker did before does not matter, and the unit itself is left out. Tests: `sources_of_a_class_in_any_order_11_3_2_1` (backend: Alpha/Cara/Zed and Gold/Savings/Account/Root/Zeta, each unit alone against 16 orders of one worker: lines, warnings, inputs), `an_opened_circle_15_2_1` (cli: incremental against full, --jobs 1 and 3, keys and inputs).
- 2: class_headings.rs. `None` for a directive, COPY or EXEC between CLASS-ID and CLASS-CONTROL, a second CLASS-CONTROL, no END CLASS, any spaces in END CLASS, and a line which is a comment in one format only and has CLASS-ID, CLASS-CONTROL, COPY, INCLUDE or `$`. Test: `unclear_files_of_classes`.
- 3: class_sources.rs: the job file is stamped before it is read, and again after. No test: the moment in between cannot be reached by a test.

Tests of the version before the second review (EC2): cargo check --locked --workspace --tests 0 warnings; core, api, project, backend, graph, lsp, semantics 46 of 46 test programs; cli with_data 13, graph, analyze_sources, project, semantics, check_for, json, lint*, two_runs, unspecified and unit tests 16 of 16; manual_pages, docs_contents. Not run: golden, NIST, full suite.

Compared with cf6d1123d, 200 classes with 19 WITH DATA, --jobs 1 and 8: output of check and all 200 unit files of analyze (153 MB) are the same byte for byte; the manifest is the same with 1 and 8 jobs. check has no diagnostics in that project, so there it only shows that none is new; the texts are held by the tests of with_data.

Measured, 200 classes of 280 lines (56,000 lines), --jobs 8, release, load 13 at the start; this version twice (the two rounds differ by at most 0.05 s), cf6d1123d once:

| classes WITH DATA | check before | check now | analyze before | analyze now | memory of analyze before | now |
| --- | --- | --- | --- | --- | --- | --- |
| 0 | 2.8 s | 2.7 s | 3.8 s | 3.9 s | 0.27 GB | 0.27 GB |
| 1 | 16.5 s | 2.8 s | 17.6 s | 3.9 s | 0.77 GB | 0.28 GB |
| 19 | 21.3 s | 2.9 s | 21.9 s | 4.0 s | 4.25 GB | 0.35 GB |
| 199 | 69.5 s | 3.1 s | 26.2 s | 4.3 s | 4.20 GB | 0.35 GB |

19 classes take 1.05 times as long as none; the aim was 1.5. All of them get data of one class here; where each has a class of its own, more is parsed (not measured).

Corrections of the second review (class_headings.rs):

- Columns are the bytes of the file, so no encoding has to be known. A comment is dropped whatever its text has; Japanese in comments, in other literals and after the headings does not make a source unclear.
- Digits or spaces in columns 1 to 6 and an asterisk in 7: a comment, also with COPY or CLASS-ID in it. This drops the case `000100* CLASS-ID` which the first review had as unclear.
- Letters or a mark which is not ASCII there, or a slash in 7: a comment too, but with CLASS-ID, CLASS-CONTROL, COPY, INCLUDE or `$` in it the source is parsed, as it can be code in free format.
- A character across columns 6 and 7 in the headings: parsed. Column 72 is counted in bytes.
- Rare cases, parsed each: `++INCLUDE` anywhere, BASIS, a CR without LF, END CLASS with the name of another class.
- Tests: `marks_in_japanese` (Shift_JIS half and full width, UTF-8), `a_source_in_japanese_is_clear`, `rare_ways_to_another_class`; `only_the_source_of_the_class_is_parsed_hrlhlhooxt04` in crates/cobaltite-semantics/tests/with_data.rs counts the parses: 1 of 22 sources in Japanese, in both encodings.

### Review

2026-12-27 cobol-reviewer, T0839.patch on cf6d1123d, by reading only, nothing compiled: **RETURNED**, for 1 and 2.

1. The sources of a unit WITH DATA depend on the order in which a worker takes the units, and an incremental run can keep what a full one would not. In with_data.rs `source_of`, `uses.insert(i)` also takes each source which is `busy`, whether it has the class or not, and class_sources.rs then leaves out each used source which this worker never parsed as a class (`files.get(path)`).
   - Too few: class a (A.cbl) and class b (Z.cbl) get data of each other, C.cbl gets data of b. One worker takes A, then C: Z was parsed while A was busy, so A is not in `files`, and C has only Z.cbl in its inputs. Then WITH DATA is taken out of A. The headings stay the same, so CLASS-SOURCES does too, and the key of C as well: C keeps "gets data back from a class which gets its data", a full run resolves it. Also with other names if A and C come to one thread and Z to another.
   - Too many: Gold gets data of Savings, Savings of Account, Account of Root, Zeta of Account too. Taken after Gold, Zeta has Savings.cbl in its inputs, as that was busy while Account was done. Alone, in an incremental run, it does not. So keys and manifest differ from those of a full run (`an_incremental_graph_is_the_full_one` asks for equal keys), and with --jobs.
   - To correct: of the busy ones take only those which have the class, and record a used source also if it was not parsed as a class here (read it, or keep what was read for it), other than the unit itself. Tests: both cases, each unit alone against all at once.
2. `file_in` (class_headings.rs) does not look at what is between CLASS-ID and CLASS-CONTROL. `$IF OLD DEFINED` / `CLASS-CONTROL.` / `Account IS CLASS "old"` / `$ELSE` / `CLASS-CONTROL.` / `Account IS CLASS "new"` / `$END` gives only "old", so the source is passed over for "new". The same with a COPY there whose copybook has a CLASS-CONTROL or a REPLACE. A directive or COPY there has to give `None`.

Smaller ways to pass a source over, the same remedy (`None` where it is not certain):
- `END CLASS` is found only with one space. `END  CLASS Account.` and then `COPY SECOND.`: the copybook is not seen. No END CLASS found should be unclear.
- `is_comment` takes a line for a comment by either format. Fixed: `*` in column 1 is in the sequence area (NOMFCOMMENT is the default), so a line of code with such a mark is dropped. Free: a line with `*` or `/` as its 7th character, as `COPY a/first.`. It matters where the dropped line has CLASS-ID or COPY. Such a line that has one of these and is a comment in one format only should be unclear.

How far 2 and the smaller ones reach: the source is still parsed if the file is named like the class, or if its CLASS-ID is the name by which the other class calls it. So it is passed over only where both differ.

Right, by reading:
- Case, national literals and names or literals not in ASCII, quotes doubled, continuation, column 7 and text after column 72 inside the paragraph, REPLACE in the source, COPY before the first class, in the paragraph and after END CLASS, two classes in a source, a program with a class after it, UTF-16, a file which cannot be read: parsed, or the right file.
- A class which gets the name later, a second class of the same name, one added or removed: the headings of all sources are in CLASS-SOURCES, so all units WITH DATA are done again. Where the text is unclear the source is always parsed, so it is among the inputs with its copybooks.
- A source with PROGRAM-ID and no CLASS-ID of its own whose copybook has the class is not found; that is older.
- check: each thread has its own trees and the same sources, so the texts do not depend on the thread.

Open from the review of cf6d1123d: the stamps in `ClassFile::read` are still taken after the reading.

2026-12-27 15:03 cobol-reviewer, second review, T0839.patch on cf6d1123d, by reading only, nothing compiled: **RETURNED**, for one line in the quick look (1). The three points of the first review are closed.

1. class_headings.rs: columns are counted in characters of the text decoded as UTF-8, but Micro Focus counts bytes (data.rs, with_tab_stops). With a mark in Japanese in columns 1 to 6, the asterisk in column 7 is not at `nth(6)`, so a comment is taken for code. In Shift_JIS the half-width mark C3 BD C4, three spaces and `*` decodes to five characters before the `*` (checked with a decoder); in UTF-8 the same with two kanji (6 bytes) and `*`.
   - Fails: `<mark>*    Account IS CLASS "old"` and then `Account IS CLASS "acct"` in CLASS-CONTROL gives only "old", so the source is passed over for "acct". It is then found only if the file is named acct or its CLASS-ID is the name which the other class uses. The width for column 72 is too small in the same way.
   - To correct: in `is_unclear`, a line which is not ASCII gives `None` (after `*>` is cut, and comments in both formats are gone, so little is parsed more). Test with these bytes in Shift_JIS and in UTF-8.

Smaller, rare, the same remedy; correct them in the same edit or say in the comment that they are not covered:
- `++INCLUDE` in a comment line (`      *++INCLUDE CLASSES`) is done under PANVALET"2" (copy_include.rs, library_include), but the line is dropped as a comment of both formats. After END CLASS, or before the first class, a class in it is not seen. A comment with `++INCLUDE` should give `None`.
- BASIS (with its directive) brings a whole source: with INSERT lines that have a class themselves, the classes of the basis are not seen. A line beginning with BASIS should give `None`.
- A lone CR ends a line where USR001 is `unguaranteed`; here it does not, so what follows `*>` or a comment up to the next LF is lost. A CR without LF should give `None`.
- The copybook with END CLASS A and CLASS-ID B, of which only END CLASS B is in the source: the first END CLASS is taken for that of A. It should have the name of the class.

Right, by reading:
- Inputs: `used_by` goes by the headings and the trees alone, before anything is copied; what is busy or was parsed before does not matter, and circles come out the same from each of their members. Both cases of the first review are tested, each unit alone against 16 orders, and --jobs 1 against 3.
- Stamps: the job file before the reading and all files after it; a file replaced in between is read again. The same moment for a copybook is not covered, as its path is not known before.
- Quick look: COPY, REPLACE, directives and EXEC before, in and after CLASS-CONTROL; SOURCEFORMAT set in the source (both formats are always looked at); continuation; D lines; tabs; doubled quotes; N"..." and names in quotes; CLASS-ID ... AS "x" (the file is that of CLASS-CONTROL, as in `file_of`); two classes in a source; UTF-16: parsed, or the right file.
- Docs en, zh, ja say the same; Cargo.lock is with Cargo.toml.

2026-12-27 15:08 cobol-reviewer, third look, T0839.patch on 2e8aa757f, only class_headings.rs and its tests, by reading only; the new tests have not run yet: **PASS**, if they are green.

- The question: the preprocessing counts a column of Micro Focus as a byte of the file in its own encoding, for UTF-8 its 1 to 4 bytes (Dialect::counts_bytes; columns_for in parser/src/tokens.rs; column_rule and byte_encoding in cobol/src/util.rs; not the target encoding, not characters). `columns_of` counts the same way, so columns 7 and 72 agree in Shift_JIS, EUC and UTF-8.
- Two differences, both looked at:
  - Byte order mark of UTF-8: the preprocessing takes it off, the quick look counts 3 columns for it, in the first line only. Then a comment there is taken for code, or the line is unclear: None or more to look at, never a class passed over.
  - Tabs: with SOURCETABSTOP 8, the default, no character after a tab can be in column 7. With a smaller one it can: with 6, `00<tab>*    Account IS CLASS "old"` is a comment, and here code. Rare, does not block; to close it, a tab in the first 6 characters after something other than a blank gives None in `is_unclear` (lines which only begin with tabs stay clear).
- `000100* CLASS-ID` as a comment: right for fixed and variable format. In free format a line such as `   100* X. COPY SECOND.` would be dropped; by the order of the coordinator.
- The points of the second review (marks, ++INCLUDE in a comment, BASIS, a lone CR, the name after END CLASS) are closed, each with a test. The second byte of Shift_JIS (40 to 7E, 80 to FC) is no asterisk, slash, quote, period or space, as the comment says; U+3000 between words gives None.

## Notes for others
- 2026-12-27 14:09 pm, from the review of cf6d1123d: class_sources.rs takes the stamps after everything was read; take those of the job files before the reading, so that a file replaced in between is seen.
