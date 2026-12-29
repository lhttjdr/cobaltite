---
id: T1107
title: MF: data of a class inherited WITH DATA is not found (picx.cbl, STORAGEREQUIREMENTS)
short: INHERITS WITH DATA 找不到数据
state: merged
priority: high
size: S
estimate_h: 2
owner: grammar-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1107
branch: t1107-class-data
depends: []
claims: []
progress: 100
batch: 296
---

## Brief

The class library source of PCW 1.1: intrnsic.cbl declares STORAGEREQUIREMENTS, picx.cbl inherits from it WITH DATA, yet run says 'STORAGEREQUIREMENTS is not defined' (test class_library_refusals_pcw, line 79 of its expectations). Pages of INHERITS WITH DATA first; then resolve the inherited data (run, compiled, Java, graph) or register what is open. Then the expectations of pcw.

## Log

- 2026-12-29 11:59 Put aside for batch 294 (three_ways). Code, tests, docs and design rows are written and staged in the worktree, not committed, not compiled, not run. Left: the row of `docs/{,zh/,ja/}dialects/compatibility/README.md` on object-oriented COBOL, commit, this file, NUM-362 (grammar: a bitwise operator after `subscript` in `plainSubscript` and `qualifiedSubscript`).
- 2026-12-29 12:15 The README rows are done: all of T1107 is staged in the worktree. NUM-362 is written on top, not staged, for a commit of its own: Cobol.kg, parser test, arithmetic_cases, design, docs. Nothing compiled or run by cargo; the grammar was read with the built program (`--grammars`): the subscripts are one expression, at MF:OC-4.1 and LEVEL-9 still names. Put aside for batch 294 (f8c6d4dc7).
- 2026-12-29 13:07 Both committed on t1107-class-data, base main ee25a9b97: 763e7121b (T1107), 01121666d (NUM-362). `nest.rs` of Java added: an EXTERNAL item which a contained program or a method uses got the item number of the wrong program (CALLS-745; owner by the count of externals, as `Lowerer::owner`). Parser test of NUM-362 parses with the dialect, as the command line does; a parse without any dialect takes the operators and refuses data items named B-OR in a subscript.
- 2026-12-29 13:09 Guide line for CALLS-745 in java-calls.md (en, zh, ja): e4bf82909. Java of main's built program: 33 without a message where run shows 38 (both items PIC 9); with PIC 9(3) it ends with `(1:3) is not within 1 characters`. Docs only, no test run.

- 2026-12-29 14:02 Review points corrected: 43fef2fa8 (on a merge of main 45afa2fad, c8f9ae719).
  - 1: the code moves into the class object only where it uses SELF, SUPER or data of that, or the class has LOCAL-STORAGE; all other classes stay as they were. The unit uses the SD and LINAGE of the class. CD, REPORT and SCREEN are for their own unit: such a class stays, and SELF or class data there is refused with the reason.
  - 2: decided by pages, no registered point: a name in both is that of the class, as before the branch (2.2.3 of lrclan SE 2.0, HRLHLHCLANU007; 11.4 of opclap). Search record in docs/evidence/README.md#mf-class-initialization-names; the web was not searched.
  - 3 table of the graph export; 4 MFC-024 tested, with COMMUNICATION SECTION; 5 EXTERNAL item of a class in a method and the initialization (MFC-028); 6 parser lines for GC (measured), ISO:2002, IBM, ISO:1985. `run` has no bitwise operators for GnuCOBOL ("not supported: N B-OR 1"), so no case runs there.
  - 7: VERSION (45) in meta.rs is raised at the join; 46, 47 and 48 are taken by T1003, T1075 and T1105.

- 2026-12-29 14:14 Second return, one point: written, uncommitted in the worktree on 43fef2fa8, not compiled, not run (no machine, as told). LOCAL-STORAGE moves and is refused to methods only in format 2 of 17.4 (class body); in format 1 (CLASS-OBJECT) it stays with the class, for all methods. MFC-019 corrected, MFC-029 new, MFC-024 without a page for format 1. Main's built program shows 6, 7, 8 for the format 1 program, as the new test expects. Patch: ~/.cobaltite/patches/batch295/t1107-format1-local-storage.patch; its test commands: t1107-format1-tests.sh beside it. Waits for batch 296.

- 2026-12-29 16:02 Main 71a5ff7b3 merged in the worktree, not committed, **not compiled, not run**. Patch against main, with the correction of the second return: `~/.cobaltite/patches/batch296/t1107-on-main-71a5ff7b3.patch` (applies, gives the same tree); test commands beside it, `t1107-tests.sh`.
  - 16 conflicts, all lists, tables, docs and one Java function: both sides kept; for NUM-362 the case of this branch, as the operator runs now.
  - Main has MFC-012 to 023 for other cases: the rows of this task are MFC-031 to 047 (old number + 18; MFC-012 is main's). 024 to 030 stay free, as T1033 plans MFC-030. Numbers named above are the old ones.
  - VERSION is 47 (main 46); if another task of the batch raises it too, one raise above main is enough for the batch.
  - `git stash` stack: the correction is 4bd7cd18, not `stash@{0}`.

- 2026-12-29 19:01 Defect of the joined tree, not of this task: SELF, SELFCLASS, NIL and a class had the size of an address (8 with P64, the default of platform = "unix" since join296/15), an object reference has 4 (HRLHLHPDF40Q), so a method got a null object. `Lowerer::reference_size`; MDR-583. Patch on refs/join296/40, not committed: `~/.cobaltite/patches/batch296/objects-reference-size-on-join296-40.patch`.

## Evidence

- Object-Oriented Programming 11.4, 11.4.1, 11.4.2 (opclap): the PROCEDURE DIVISION of a class initializes its class object. 18.3.1 (opfwin): STORAGEREQUIREMENTS. 17.4, 17.5 (lrooxt). Class library source of Personal COBOL 1.1 (picx.cbl, picx32.cbl, intrnsic.cbl).

## Tests

- check of the workspace and clippy: no warnings. java objects 101; interp markup 68, objects 114, pcw 4; cli arithmetic_cases 5, call_cases 1, compile 56, with_data 21, analyze_sources 14, graph_cases 8; parser diagrams 14, dialects 199; rules design_cases 4, docs_contents 3, manual_pages 3; libs of lint, llvm, native, runtime, semantics: all passed.
- Golden full, all of semantics and interp: passed with this grammar on base 569d9b11d, but for the tests which batch 294 corrected; not run again on main.
- precheck: commit, text, check, clippy, rules ok; tests "FAILED" only as the machine had 6 GB free for five --lib runs, which passed on another machine (13:07).
- Not run: the whole three_ways, NIST.

- Corrections: one run of what tests-for.py names on 45afa2fad (golden full, semantics, interp, parser, java, cli, three_ways by name): 3722 passed, 4 failed. Three came from a GnuCOBOL case which was taken out again, one from two case names which `format` does not have; the four pass in the run after it. precheck of 43fef2fa8: ok in all steps. Not run: the whole three_ways, NIST.

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).

## Time

- 2026-12-29 11:41 → 13:07 grammar-engineer (with the waits, batch 294 and the reading for T1118 between)

- 2026-12-29 13:15 → 2026-12-29 14:02 grammar-engineer (corrections, with the waits; T1118 beside it)
- 2026-12-29 14:12 → 2026-12-29 14:14 grammar-engineer (second return)
- 2026-12-29 15:58 → 2026-12-29 16:02 grammar-engineer (merge of main)
- 2026-12-29 18:44 → 2026-12-29 19:01 grammar-engineer (object references with P64, batch 296)

## Result

picx.cbl and picx32.cbl of the class library find STORAGEREQUIREMENTS: the initialization of a class uses the data of its class object, in run, compiled programs, Java and graph. NUM-362: `E(I B-OR 1)` has one subscript.

commits: 763e7121b, 01121666d, e4bf82909, 43fef2fa8

## Notes for others

## Review 1 (RETURN)

T1107 (763e7121b): **RETURN, points 1 to 4.** NUM-362 (01121666d): **PASS**, point 6 is no hold-up.
Read only; I built nothing. "Old binary" is the main checkout's build of 00:53, which lacks both commits. C M R G U are the marks of priority.md. M is 0 because I saw no other task that met the same cause; I did not count returns.tsv.

**Hold up**

1. **Programs that run today will be refused, and the guide says they stay "the same".** `move_initialization` (crates/cobaltite-semantics/src/class_body.rs) makes the code a unit inside CLASS-OBJECT. Some statements take only what their own unit declares.
   - **SORT with the SD in the class:** crates/cobaltite-ir/src/sorting.rs:18 → `definition` → `elsewhere` (nested.rs:260).
     - `sort sf ascending key sr using f giving g` in the class's PROCEDURE DIVISION runs in the old binary (`aaa`).
     - The same statement in a class method, where the code now stands, gives "not supported: SF, which belongs to another program".
   - **LINAGE-COUNTER of a file of the class:** files.rs:181 wants GLOBAL or the own unit. Today it runs; in a class method it gives "there is no LINAGE for this LINAGE-COUNTER".
   - 17.4 of lrooxt lets this PROCEDURE DIVISION use the File Section.
   - False row: docs/using/class-initialization.md, "the data of the class object is not named | the same | the same" (zh and ja too).
   - To do: let the unit use the class's SD and LINAGE, or leave such a class unmoved, as with REPORT SECTION. Test both.
   - **C 6, M 0, R 3, G 0, U 6**

2. **The same name in WORKING-STORAGE of the class and in the class object: the result changes without a word from run or check, and the pages cited do not settle it** (MFC-018, oo-micro-focus.md).
   - Example: `MOVE 7 TO V`, with V in both. The class method then shows 1 in the old binary, and 7 by the new rule.
   - 17.4 says only that WORKING-STORAGE can be used "from the Procedure Division of this class", and class data "from class methods". 17.5 says "Class data may be referenced only in class methods". (I read both in Mainframe Express 2.5 SP1 and 3.0.) 11.4.2 supports using class data there, but says nothing on which of two equal names goes first.
   - docs/evidence/ has no record of a search. The guide does tell the change.
   - To do: search, then register a point that is refused by default where the name is in both, or cite a page that decides it.
   - **C 8, M 0, R 3, G 0, U 6**

3. **Graph ids move, and indexer users are not told where they look.**
   - Statements of `ACCOUNT` are now in `ACCOUNT/CLASS-OBJECT/INITIALIZATION`. The class guide says so, and docs/ai/graph-export/README.md names the new id.
   - The table "A graph written by an older version" there (about line 936) has no row for it. It lists such moves, for example VALUETYPE-ID.
   - FORMAT may stay 23: lib.rs:33 raises it only for a new shape or value, and the unit key has the hash of the executable. The table's heading "format 23" does not fit a change within 23, so say "format 23 of an earlier version".
   - **C 4, M 0, R 3, G 0, U 8**

4. **A refusal without a test: MFC-024** (`no-test`, "not looked at"). SELF or class data in a class with a REPORT or SCREEN SECTION is refused by design.
   - For REPORT the old binary says "Z is not defined", though Z is declared. The new code leaves such a class unmoved, so I expect the same text, which misleads. It should say "not yet" and why.
   - To do: one test for each of the two sections, with the message.
   - **C 4, M 0, R 2, G 0, U 6**

**No hold-up**

5. **CALLS-745, the Java correction:**
   - The guide now has it: e4bf82909, made after the two commits, adds the row in en, zh and ja. The row is right: Java from the old binary ends with `(1:3) is not within 1 characters`.
   - Still missing is the class half. nest.rs also corrects an EXTERNAL item of the *class* used by a method. There the old `cobaltite java` panics (sharing.rs:94, index out of bounds). The table row names only contained programs, and I found no test with an EXTERNAL item of a class. Add one for a method and one for the initialization, which is now such a unit too.
   - **C 8, M 0, R 3, G 0, U 6**

6. **The grammar change reaches other dialects without a case.** Cobol.kg `bitwiseOperator` and `bitwiseNegation` also hold for GnuCOBOL, Hitachi, Fujitsu, ACUCOBOL (not B-XOR for the last two), ISO from 2002 on, and a parse without a dialect.
   - The commit, the docs and the parser test speak only of Micro Focus.
   - For GnuCOBOL it is right: cobc 3.2 shows `c` for `e(n b-or 1)` with -std=default, ibm and mf, and refuses B-OR as a data name.
   - With the new grammar, IBM and ISO:1985 still take B-OR as a name (tried with `--grammars`).
   - To do: a GnuCOBOL case (measured), and a parser line for one dialect that has the operators and one that does not.
   - **C 2, M 0, R 2, G 0, U 2**

7. **meta.rs VERSION (45) is unchanged.**
   - Programs compiled before still go with the new runtime: without the new unit, `initialize` falls back to `load`.
   - The other way round is not caught. A program compiled now against an older runtime that also says 45 runs the initialization without its object.
   - Raise it when joined. 46, 47 and 48 are already taken by T1003, T1075 and T1105.
   - **C 8, M 0, R 1, G 2, U 6**

**Checked and right:** the class's LOCAL-STORAGE is seen only by its initialization (17.4). SELF, inherited WITH DATA and the separate copy of a subclass are tested in run, compiled and Java. The six places in the native runtime that start an initialization now share one function. Files, relative files, indexes, switches and EXTERNAL items of the class work from a class method in the old binary's `run`, so I expect no loss there.

**Not checked:** the new messages and results themselves, as I had no build of this branch.

**Proposed line for cases.md:** "Code moved into another unit (a class body, a contained program): which statements take only what their own unit declares (SD, LINAGE-COUNTER, CD, REPORT, SCREEN)? Run each before and after."

Programs: /tmp/claude-1000/s/124976812947/scratchpad/t1107/p/ (sort_pd.cbl, sort_me.cbl, lin_pd.cbl, lin_me.cbl, same.cbl, rep.cbl, ext_me.cbl; each with main.cbl), and op.cbl, nm.cbl, nm2.cbl, c745.cbl one folder up.

## Review 2 (RETURN)

**T1107, 43fef2fa8: RETURN, one point.** By reading and with main's older binary; no build. Review points 1 to 6 are answered; 7 (VERSION) stays for the join.
1. **The new refusal of LOCAL-STORAGE stops valid code in a class with a `CLASS-OBJECT` paragraph.** Missed before: I had called this rule right. C 6, M 0, R 2, G 0, U 6.
   - 17.4 has two formats. **Format 1** (`CLASS-OBJECT`): "Data items declared in the Data Division may be referenced from instance methods and class methods", and they stay "in their last used state". Only **format 2** (class body, OOCTRL(-N)) says "only from the statements in the procedure division of this class". Read in lrooxt of Object COBOL 4.1, Net Express 3.0 and 4.0, Server Express 2.0, and HRLHLHOOXT04 (ED 2.1 en).
   - `crates/cobaltite-semantics/src/class_body.rs`, `move_initialization`, moves the section in both formats, so class and instance methods lose it. Main runs a format 1 class whose PROCEDURE DIVISION does `MOVE 7 TO Own` and whose method reads it (shows 7). MFC-019 and its test (`crates/cobaltite-interp/tests/objects.rs`, `OWN is not defined`) are format 1 and expect the wrong result.
   - **Correction:** format 1 keeps the section in the class, and LOCAL-STORAGE alone moves nothing; only format 2 (`is_of_class_body`) moves and refuses. One row and test for each format, with an instance method too. The same sentence is wrong in `docs/using/class-initialization.md:17,20,22`, `oo-micro-focus.md:40` and the graph README (each en, zh, ja), and in the `LOCAL-STORAGE` case of `analyze_sources.rs`.
**In order:** when the code moves otherwise (SELF, SUPER, a name of the class object); SD, MERGE and LINAGE-COUNTER; the name in both: "Scope of Names" with "nested inside" (11.4) supports that of the class, and it is what main does. Apart from point 1, the guide says the same in the three languages in the rows I compared.
**Note:** the text for REPORT and SCREEN, "only the class itself can use that section (17.4)", is also format 2 only. In format 1 it is our limit: drop the page there. C 4, M 0, R 1, G 0, U 6.
**Proposed line for cases.md:** "A page with several formats: which format does the quoted rule stand under, and which one does the test program have?"
