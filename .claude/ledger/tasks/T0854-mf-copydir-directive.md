---
id: T0854
title: Micro Focus - COPYDIR (new in 11.0)
short: COPYDIR
state: ready-to-merge
worktree: ../koopa-rs-t0854-copydir-level78
branch: t0854-copydir-level78
priority: high
owner: grammar-engineer
size: S
estimate_h: 0.5
actual_min: 103
progress: 100
depends: [T0690, T0850, T0853]
commits: [206f2a48a, 687b9d3ca, 86aa80782, 78e76fee5, 0e7e128d8, 413d0da06, cd3ff8a21]
---

## Brief

COPYDIR is a valid directive from 11.0 on and is not supported. Find its page, carry it out in the search for copybooks, or refuse it where a page leaves it open.

## Cases

Pages: nge = nge1742953117033 (COPYDIR, 11.0 and 12.0), mtq = mtq1742953117195 (COPYPATH, 11.0), cso = HHBUCHCOMP0D / ppe1742952220123 of 13.0 (Copybook search order, does not name COPYDIR). S = folder of the source, P = copybook paths (-I), D = COPYDIR, L = COPYPATH or COBCPY.

| # | Input | Expected | Page |
| --- | --- | --- | --- |
| 1 | `COPYDIR"d1"`, book only in d1 | d1 | nge |
| 2 | book in D and in COPYPATH; in D and in COBCPY (COPYPATH is `$COBCPY` by default) | D | nge, mtq |
| 3 | `COPYDIR"d1" COPYDIR"d2"`: in both, in d2 alone | d1; d2 | nge "accumulative" |
| 4 | a book in L alone, with D given | L still searched | nge "in addition" |
| 5 | book in D and in S; in D and in P | refused, both named: no page places D against S and P; same file by both readings: taken | cso, nge: searched |
| 6 | NOCOPYDIR alone; after a list; then COPYDIR again | list empty; only the new one | nge "NOCOPYDIR, which means the COPYDIR list is empty" |
| 7 | relative and absolute; with a space in quotes; `()` in place of quotes | relative as COPYPATH, of the current folder | nge, HRCDRHCDIR0X |
| 8 | no value, `""`, `()`, blank | refused | nge, syntax |
| 9 | a list (`a;b`, `a:b`) | refused: one directory each, with the remedy; a drive `C:\x` stays whole | nge "a single directory" |
| 10 | `$X` in it | refused: no page tells | nge silent; mtq forbids it for COPYPATH |
| 11 | `$SET COPYDIR` before COPY; between two COPY; after | for the COPY after it | nge "$SET: Any" |
| 12 | command line, `cobol.dir`, project | same | - |
| 13 | `COPY X OF LIB`, X under D and under D/LIB | refused where D has X or LIB/X: no page tells whether LIB is a folder under D | searched |
| 14 | `COPY "sub/x.cpy"` | D not searched | cso |
| 15 | COPYSEARCH"RM", "RM-EXPANDED" | RM: current folder; a book only in D refused; RM-EXPANDED: as L, place refused where files differ | GUID-FBE3DF53 |
| 16 | `EXEC SQL INCLUDE` of OpenESQL; of Pro*COBOL | as COPY; D not searched | HRDBRHESQL0J |
| 17 | a folder that is not there | passed over, as for COPYPATH | - |
| 18 | extensions (COPYEXT), letter case | as in the other folders | HRCDRHCDIR27 |
| 19 | 10.0, 2.1: both forms | reported; not searched | nge absent there |
| 20 | index cache: a file added in D changes the key, also `X.cbl` and also with `$SET COPYDIR` | new key | - |
| 21 | graph record of the folders searched | D among them | - |
| 22 | GnuCOBOL, IBM | not a directive there | - |
| 23 | run, compiled, Java | does not apply past the preprocessing, which all three share; one run test | - |
| 24 | options dump | new rows, old ones unchanged | - |

## Time

- 2026-12-29 00:41 → 2026-12-29 02:20 runtime-engineer (one session for T0865 and T0854, 99 min together, 50 counted here)
- 2026-12-29 02:37 → 2026-12-29 02:43 and 03:10 → 2026-12-29 04:01 runtime-engineer (return, one session for T0854, T0865 and T0875; 28 counted here)

## Log

- 2026-12-27 pm: created from the open points of T0850.
- 2026-12-29 02:20 runtime-engineer: committed 206f2a48a; main merged (8c95da32f); precheck.sh f00c13e53: every step ok at 6c8323a8c without the tests; the tests of the changed crates at 8c95da32f (one line of the inventory less): 713 passed, 0 failed, 7 ignored. Golden full 3 of 3, parser and semantics all passed, before the merge of main.
- 2026-12-29 02:43 runtime-engineer: return: points 2 to 6 written, not built, not committed: place of COPYDIR by index and not by folder; the key counts programs only in the folders of COPYDIR (recorded in copybooks.rs `readings_with_copy_dirs`); docs and CDR-010 corrected, CDR-026 to CDR-031 new; compiled program tests/compile/copydir-mf. Lines of UCB001, 002, 006 to 008 and UDI002 in the inventory were off and are corrected. Next: main merged in, tests, one commit, precheck.
- 2026-12-29 04:01 runtime-engineer: return answered. Batch 291 merged in (687b9d3ca; one conflict in options/dump.rs, one hash changed). Points 2 to 6 in 78e76fee5, 86aa80782 is the OFR table. Case tables in the form of design_cases, design pages `design/mf-copydir.md` and `design/mf-level-78.md`. The design_cases test of T0859 says that the pages nge1742953117033, mtq1742953117195 and chq1747658133654 are in no edition: `PAGE` of its `tools/dev/editions.py` does not take names with `_1` behind the ID (`nge1742953117033_1.html`), which are in reference/SHA256SUMS. To be corrected there.
- 2026-12-29: 413d0da06 merges batch 292 (25e07bca6); cd3ff8a21 has points (a) to (c) of review 2.

## Result

- `COPYDIR"folder"` from 11.0 on: a list, searched before COPYPATH or COBCPY; NOCOPYDIR empties it; `$SET` anywhere, for the COPY after it. `Dialect::copy_later`, `Later.copy_dirs`, `readings_with_copy_dirs`.
- Refused where no page tells and two files differ (UCB012 to UCB014 of the inventory): against the folder of the program and the copybook paths, the library, COPYSEARCH"RM"; `$` in the folder (UCB015). Search record: `docs/evidence/micro-focus.md#mf-copydir`.
- The key of the index cache lists all files of a folder which only a `$SET` names. `find copybooks` and `export` without expanding apply the `$SET` lines before each COPY.
- Cases: `design/cases/mf-copydir.tsv` (25). Preprocessing is shared, so the cases are tested with run only.

Precheck (its one failure is design_cases: 263 lines, all for procobol-statements.tsv, which is the same in batch292):

```
precheck of cd3ff8a21 against 25e07bca6: FAILED: rules (438 s)
  commit ok, text ok, check ok, clippy ok, rules FAILED, tests ok
  cargo test -p cobaltite-rules --test dialect_questions --test docs_contents --test manual_pages --test unspecified --test old_names --test design_cases --test every_form: 39 passed, 1 failed, 0 ignored (7 binaries)
  cargo test -p cobaltite-backend --lib: 3 passed, 0 failed, 0 ignored (1 binaries)
  cargo test -p cobaltite-cli --lib --test compile --test copybooks --test graph --test guide_copybooks --test guide_directives: 148 passed, 0 failed, 2 ignored (6 binaries)
  cargo test -p cobaltite-cobol --lib: 13 passed, 0 failed, 0 ignored (1 binaries)
  cargo test -p cobaltite-grammars --lib: 9 passed, 0 failed, 0 ignored (1 binaries)
  cargo test -p cobaltite-interp --test micro_focus: 201 passed, 0 failed, 5 ignored (1 binaries)
  cargo test -p cobaltite-ir --lib: 4 passed, 0 failed, 0 ignored (1 binaries)
  cargo test -p cobaltite-java --lib --test micro_focus: 145 passed, 0 failed, 0 ignored (2 binaries)
  cargo test -p cobaltite-rules --lib --test mf_directives: 145 passed, 0 failed, 0 ignored (2 binaries)
  cargo test -p cobaltite-semantics --lib: 35 passed, 0 failed, 0 ignored (1 binaries)
```

## Notes for others

- The Java test `close_puts_changes_beside_a_file_into_it_…` failed in 2 of 4 full runs of `cobaltite-java --test micro_focus` on this branch on a loaded machine: Rust left `there.cobaltite-writes`, Java did not. It passed 6 of 6 when run alone, and on main 1 full run and 6 alone. The branch changes nothing in cobaltite-runtime or in the Java runtime but the registry, so a race in the marks (T0844) is likely, not proved.
- A directive without a value is taken with `()` too (the reader drops it), as `LEVEL78-PREC()`; no test of the reader pins that but the one of this task.

## Review 1 (RETURN)

T0865 **RETURN** (1 point), T0854 **RETURN** (2 points). All three are small. First review, tip 6c8323a8c, main diffs 7fb148669 and 206f2a48a. I tried about 70 small programs on i-062e733718aeab4a7 with `run`, `find copybooks` and `analyze`, plus one `java` translation. I did not repeat the precheck or run the test suites.

Before the merge

**1. T0865: with LEVEL78-PREC, NOT beside an operator that occurs twice is computed, not refused.**
- Place: `crates/cobaltite-semantics/src/constant_expressions.rs:199` (`is_untold`). It refuses only if two different operators occur, so NOT beside a repeated `+` or `-` passes.
- Program: `$SET LEVEL78-PREC`, `78 K VALUE 20 + NOT 3 + 2.`, `DISPLAY K` shows 18 (MF and MF:VC-11.0). If NOT covers `3 + 2`, it is 14. `20 - NOT 3 - 2` also runs (22).
- This contradicts the UDT059 text and the guide ("NOT beside another operator is refused"). `1 + NOT 3 * 2` is refused for the same doubt.
- Fix: refuse NOT when another operator follows its operand, with a test.
- `6 AND NOT 3 AND 5` has the same doubt (4, or 6 if NOT covers `3 AND 5`). Refuse it, or give the page that puts NOT first.

**2. T0854: the refusal UCB012 is skipped if one folder is both a copybook path and in COBCPY or COPYPATH.**
- Place: `crates/cobaltite-cobol/src/copybooks.rs:377`. `(0..end).find(...)` finds the copybook path instead of the later folder, so the reading "path before COPYDIR" is never tried.
- Program: BOOK.cpy differs in c1 and d1, and the source has `COPY BOOK`:
  - `run --preprocess --dialect MF --directives 'COPYDIR"d1"' -I $PWD/c1`: refused, correct.
  - The same with `--cobcpy $PWD/c1`, or with `COPYPATH"$PWD/c1"`: runs silently with d1.
- It needs both paths spelled alike: with relative `c1` it is still refused.
- Fix: take the place of the later folders from how the list is built, not by comparing folders. Add a test with the folder in both roles.

**3. T0854: docs and case table say the opposite of code and test for `COPY X OF LIB`.**
- The docs table says X directly in the COPYDIR folder is "Taken, as for COBCPY": `docs/dialects/compatibility/sources.md:330`, zh `:212`, ja `:212`. So does `design/cases/mf-copydir.tsv` CDR-010 (state `ok`).
- `COPY ONE OF L` with only d1/ONE.cpy is refused ("d1/ONE.cpy by one reading and none by the other"). The test asserts that refusal (`apps/cobaltite-cli/tests/copybooks.rs:568`).
- The refusal fits the rule. Correct the three docs and CDR-010, and row 13 of the task file.

May follow

4. **T0854, index keys:** `apps/cobaltite-cli/src/index_cache.rs:233` lists programs in every folder once COPYDIR is used, not only in the COPYDIR folders. Adding an unrelated `src/zed.cbl` marks `main.cbl` as changed; without COPYDIR it does not. Results stay right, but the indexer redoes every unit that looks up a copybook with COPYDIR.
5. **T0854, coverage:** the table says compiled `yes` and Java `yes`, but every test uses `run`. Java translated the right copybook in my trial. Compiled is not checked: the native library was not built there.
6. **T0854, SQL INCLUDE:** the UCB012 refusal works for OpenESQL `EXEC SQL INCLUDE` (tried), but no test holds it.
7. **T0865, grammar:** `('ABC')`, `(TRUE)` and `(ZERO)` now match the new `'(' value ')'` alternative by its text. Using one is refused with only "not supported: K". No wrong value found; no case row.
8. **Both:** `design/` has the case tables but no area page. The branch has no area page at all yet, so this is for the design archive tasks.

Checked, nothing wrong

- **T0865 values:** the default is left to right, and the PREC order matches chq1747658133654 and 3vJulV6IiNNG6rwOOvyK~w. I found no program that ran before and now gives another value.
- **T0865 `$SET` and grammar:** `$SET` in a copybook works. `(6 AND 3) + 1` is read, also 18 parentheses deep.
- **UDT059:** refused before anything runs in a reference modification, subscript, PICTURE, OCCURS DEPENDING, PERFORM TIMES, IF and LENGTH OF. Tests cover the default, `measured` and `unguaranteed`.
- **T0854 search:** COPYDIR comes before COPYPATH and COBCPY. `$SET` works before the program, between COPY statements (author's test) and inside a copybook.
- **T0854 folder names:** blanks (author's test) and `COPYDIR("a;b")` or `("a:b")`, the remedy in the message, work.
- **T0854 keys:** the key changes when the named folder is created, a copybook in it changes, a link gets another target, or a rival file appears beside the source.
- **UCB012 to UCB015:** the pages say what the evidence claims, and the search is sufficient. They are inventory rows, not registry points, as UCB006 to UCB011 are, so no policy level applies to them.
- **Versions and docs:** both directives are refused before 11.0 by tests. Compatibility pages, zh/ja and commit trailers are in order, except point 3.

**Proposed line for `cases.md`, Rules/directives:** "One folder or file given in two roles (copybook path and COBCPY or COPYPATH), spelled alike and differently."

Needs: author fixes 1 to 3 with tests; the second look can be limited to those places.
Details: trial scripts and outputs in /tmp/claude-1000/s/124976812947/scratchpad/review-t0865/ (`try.sh`, `two.sh`, `three.sh`, `out.txt`, `out2.txt`, `out3.txt`). Nothing in the worktree was changed; I removed only my own folder on the machine.

## Review 2 (PASS)

T0854 **PASS**, T0865 **PASS**, both at 0e7e128d8. I read only, no builds. The author's `t0854/pre4.log` in the scratchpad has the precheck of 0e7e128d8: all steps ok, 727 passed, 0 failed, 7 ignored. The task files lack this block; please have it added.
**Points 1 to 6:** all met, each with a row and a test at its place: 1 LVP-017; 2 CDR-026 (five spellings; the place comes from how the list is built, `copybooks.rs:344-363`); 3 CDR-010, 011, 027 and the docs in three languages; 4 CDR-029; 5 CDR-030 (compiled) and 031 (Java); 6 CDR-028. The log does not show whether the compile test ran or skipped for lack of clang.
**`6 AND NOT 3 AND 5`:** no page settles it, so the refusal is right. 3vJulV6IiNNG6rwOOvyK~w ranks B-NOT, not NOT. The picture GUID-B76959B4 draws `[operator [NOT] operand]…`, which shows where NOT stands, not how far it reaches under BODMAS.
**Programs which ran before:** none hit. The main checkout's binary refuses LEVEL78-PREC itself, with `MF` and `MF:VC-11.0`. Without the directive the values stay 18, 22 and 4 (tested).
**Message:** only partly says what to write. "Put parentheses around the part which comes first" (`constant_expressions.rs:434`) suggests `20 + (NOT 3) + 2`, but the MF grammar has no NOT first in parentheses (`Cobol.kg:3457`, RM only), nor has the picture. The main binary gives "Incomplete parse" for it, and the branch does not change that part. `(6 AND NOT 3) AND 5` works, and the guide says so.
**Docs:** the guide, option and folder tables and UDT059 say the same in en, zh and ja, and match the program.
**Copybook from another folder without a word:** none found. Without COPYDIR the order of folders is unchanged; with it, differing files are refused and both are named.
**May follow:** (a) the UDT059 message names the form for NOT, `(a AND NOT b) AND c`, with a test and the quotes in the three guides. I would do this first, as the remedy misleads. (b) `docs/evidence/micro-focus.md#mf-level78-prec` and `searched` of UDT059 (`data.toml:183`) name the picture and why it does not settle NOT. (c) LVP-017 holds two results (refused with the directive, 18 and 4 without); split it, with HRLHLHPDF40R for the second.
**Proposed line for `cases.md`, Common:** "A remedy in a message: write it in the most literal way for each refused form, and run it."
