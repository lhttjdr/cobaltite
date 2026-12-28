---
id: T0709
title: Micro Focus - OUTDD: DISPLAY, EXHIBIT and TRACE to the external file
short: DISPLAY 写外部文件
state: running
priority: high
owner: runtime-engineer
size: L
estimate_h: 3.0
actual_min: 30
progress: 90
depends: [T0708]
---

## Brief

Row f of the table in section 4 of tasks/T0692-mf-entcobol-four-directives.md (work, tests, page IDs; evidence in sections 1 to 3). 

## Cases

design/cases/mf-outdd.tsv (OUT01 to OUT21) in the branch t0708-indd-outdd, with the page or article and the test of each; design/mf-outdd.md has the decisions.

Points no page settles: the layout of a record of R (UDI030, refused by default, `unguaranteed`: 120 of 121), and a line which no DISPLAY ended when the run ends (UDI079, new).

## Time

- 2026-12-29 02:50 → 03:01 runtime-engineer: T0709
- 2026-12-29 04:34 → 04:53 runtime-engineer
- round 2: counted in T0708, both tasks together

## Log

- 2026-12-26 17:59 pm: created from the split of T0692.

- 2026-12-29 03:00 runtime-engineer: code (run, compiled, Java), tests, docs in three languages and design written, nothing built yet: no machine is named. The state of T0708 before it is kept apart, for a commit of its own.

- 2026-12-29 04:34 runtime-engineer: merged onto 38f3dc39d in the worktree, uncommitted; first build runs.

- 2026-12-29 04:53 runtime-engineer: committed; precheck against 38f3dc39d on i-0cd464944c086fd77: all steps ok but one Java test, see Result.

## Result

Commit **8ee1327a4** in t0708-indd-outdd, on 38f3dc39d (T0708).

- `DISPLAY` without `UPON`, upon `SYSOUT` or its mnemonic writes the external file of OUTDD: extended, shared by the run unit, long text goes on in the next line, `WITH NO ADVANCING` too. Run, compiled and Java.
- Refused: records of `R` (UDI030, unguaranteed `text-first`), and at the end of the run a line which no DISPLAY ended (new UDI079, unguaranteed `written`). So a plain DISPLAY of the dialects from 2.2 Update 2 on stays refused by default, as they set `R`.
- Lines (`L`) need `platform` in the rules, as WRITE does. `EXHIBIT`, and `READY TRACE` with `TRACE`, stay refused as without OUTDD.
- Cases OUT-01 to OUT-22, page design/mf-outdd.md; guide, option-effects.md and compatibility table in three languages; 447 points, inventory 707 rows.
- GUID-1A961A27 (JVM COBOL) is in manual_pages_exempt.tsv as `source:`: only the old text of UDI030 named it.

Precheck of 8ee1327a4 against 38f3dc39d: commit, text, check, clippy, rules ok; **tests FAILED: 1** of 148 java, `accept_with_indd_hrcdrhcdir3o`, which found the empty mark `one.cobaltite-reads` left by run. That fits the cause of T0875 (82d520c9d, not in this branch). The java micro_focus suite passed 3 of 3 runs after it (142 each) on the same commit. Not proved with 82d520c9d merged. The rest: rules checks 40, cli 31, interp 34, ir 4, llvm 2, runtime 210, 0 failed. cli `compile` 37 passed on the tree before the last edits of a guide test, the exempt list and a design page.

## Result of round 2

c57a8c924 and 5ffa3efb9 in t0708-indd-outdd; points, tests and Affected: see the same section of T0708-mf-indd.md.

## Review 1 (RETURN)

Review of 1fe893d96..8ee1327a4, by reading only; nothing was built or run, and the test counts are the author's.
**T0708: RETURN (points 1-3). T0709: RETURN (points 2-5). 38f3dc39d (T0710 a-e): PASS.**

**Confirmed from the code or the pages**
1. **ACCEPT into a pointer is now executed** (T0708): `crates/cobaltite-ir/src/functions.rs:1311`, `_ if matches!(from, Input::File(_)) => {}`, skips `check_move`, which refuses `Kind::Pointer` (`statements.rs:2588`). `$SET INDD"in"`, `01 P USAGE POINTER.`, `ACCEPT P` puts characters of the record into the address. Expected: refused before anything runs, as without INDD. The test comment says "What the statement refuses without INDD, it refuses with it", but IND-18 has no pointer row. `OBJECT REFERENCE` takes the same arm: decide it and add a row.
2. **RM: Java differs from run, and a refusal is bypassed** (both tasks). `cobaltite-java/src/statements.rs:1733` (`close_on_exit`) closes every own file at EXIT PROGRAM, so also the shared INDD/OUTDD file. run leaves EXTERNAL files open (`interp/src/files.rs:858`, unless `cancel_closes_externals`).
   - Program: P and S with `$SET RM INDD"in"`; P does ACCEPT, CALL 'S' (ACCEPT, EXIT PROGRAM), ACCEPT. Java opens the file again and reads record 1; run reads record 3. With OUTDD, a `NO ADVANCING` text in S meets UDI079 at EXIT PROGRAM.
   - `cobaltite-ir/src/statements.rs:2359` refuses RM with EXTERNAL files, but counts only `self.program.files`, not those by directive. Expected: the same refusal in all three ways, with a row and a test.
3. **Evidence against the result was removed.** cyadir of Object COBOL 4.1, SYSIN: maximum 80 for SYSIN and 132 for SYSOUT, "Larger records are truncated to these maximums"; its INDD and OUTDD pages say their defaults are those of SYSIN. The diff deletes that sentence from `option-effects.md` (old line 968).
   - IND-23 then says "no page tells what becomes of it" and refuses a line which is too long. `design/mf-outdd.md` rules out cutting without naming this page. "SYSOUT without truncation" (fix 1109429, ED 4.0) stands in the evidence as not opened.
   - Expected: cite the page in design, evidence and docs, and decide by release. For OUTDD, wrapping rests on articles 11694 and 20479 (Server Express 4.0 SP1); before that the only page says cut. For INDD, cut or say why not.
4. **SHARE-OUTDD is taken without a word although OUTDD now runs** (T0709). `directives/MF.toml:4385` has `nothing = true`, and `option-effects.md:649` (zh and ja too) still lists it under what "only counts for what is refused in any case". HRCDRHCDIR82: with it several threads can write the file, without it a file lock error. Expected: correct the docs, add a row, and carry it out or tell that it has no effect. Doubt: the page says threads; whether two runs count is not told. Two runs stop with 9/065 here.
5. **Abnormal end with text waiting has no row and no test** (T0709). `DISPLAY 'two' WITH NO ADVANCING`, then a run-time error: at the default the text is dropped and only the first error is told (`native/src/lib.rs:398`, `interp/src/lib.rs:365`, Java `closeAllAfterError`). `design/mf-outdd.md` step 4 says so, the guide does not. Expected: tell the lost text, and a row at the default and at `unguaranteed`, in all three ways.

**Smaller, same round**
- `mf_outdd.rs:369` says "INDD and OUTDD with one name are two files", but the test uses `in` and `out`. Test one name for both (I expect 9/065), or correct the comment.
- UDI026 (SYSIN) still gives as its reason that no manual tells when the files are opened and closed, and `option-effects.md:701` says "`SYSIN`, as for `INDD`". Both are out of date; may be a follow-up.
- Java is only `read`, not run, for IND-06, 11, 13-16, 23 and OUT-10 to 13, 15. Point 2 shows that this is not enough for shared files.

**In order:** UDI030, 078 and 079 are tested at their place at the default, `measured` and `unguaranteed`, in run and Java. Compiled: 078 and 079 at all three, 030 at the default and `unguaranteed`. Size 0 is refused; bit items stay refused. HRCDRHCDIR3O, 4Z, HRLHLHPDF80D and the OUTDD articles say what is cited, but for point 3. No program that runs on main was found to change through INDD or OUTDD, as main refuses those statements. The guide (en, zh, ja) agrees, and its examples are tested.
**Not read:** HRLHLHPDF801 beyond its syntax rules, BKFHFHSHAFS012, BKFHFHNAMEU002, `options_dump/hashes.tsv`, the ja and zh `unspecified-behaviour.md`, graph and lint output for these statements, and the cause of the failed Java test (T0875).
