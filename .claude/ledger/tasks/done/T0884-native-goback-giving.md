---
id: T0884
title: Compiled programs - GOBACK GIVING of an item which is not COMP-5; GIVING T(I) with an I the callee changes
short: 编译版 GOBACK GIVING
state: merged
priority: high
owner: grammar-engineer
worktree: /home/demo/Workspaces/koopa-rs-t0884-given-back
branch: join-calls-294
depends: [T0866]
commits: [5d8af501e]
claims: []
size: M
estimate_h: 2
actual_min: 150
progress: 100
updated: 2026-12-29 12:48
---

## Brief

Defects 2 and 6 of T0869 (`tasks/T0869-audit-calls.md`, "## Defects": program, output, expected result and page of each).

- Defect 6 is in run and compiled programs; Java is right. T0868 has only the exit status.
- Done for a defect: its rows of design/cases/calls.tsv are `ok` and its programs in apps/cobaltite-cli/tests/call_cases.txt run (`wrong` becomes `yes`), with the neighbour cases added; docs in three languages where they say something of it.
- One commit for each defect.

## Cases

design/cases/calls.tsv; new rows there.

## Time

- 2026-12-29 02:49 → 03:02 grammar-engineer
- 2026-12-29 03:10 → 05:13, 06:14 → 07:08 grammar-engineer (up to 05:08 half counted in T0868: an estimate)
- 2026-12-29 07:15 → 07:22 grammar-engineer (review 1)
- 2026-12-29 07:22 → 07:33 grammar-engineer (GIV-079, IBM)
- 2026-12-29 08:29 → 10:20 grammar-engineer (the joined tree of nine tasks, together; here a share of it)

## Log

- 2026-12-29 02:52: worktree on the tip of batch291 (7d853ed41). Written, not built, not committed:
  - A of "Review 2" of T0866: `%only(MF GC) hexadecimal` at the three places, H"07" in the GC lists of the three tests.
  - Defect 2 and B: a compiled program moves what came back by the description of what was given (`moves_area_from` in emit.rs), so characters, edited items, parts and pointers do what run does; `refuse_characters_given` is gone. Program `compile/giving-moved-mf.cbl`, test `characters_given_back_to_return_code_need_a_number_hrlhlhpdf804`, rows GIV036 to GIV038, GIV049 to GIV051, execution.md in three languages.
  - The rows 089, 170, 171, 176 of calls.tsv are only in the branch of T0885: their `defect` becomes `ok` once that branch is merged.
- Defect 6: the Micro Focus pages in English tell when a subscript is evaluated for MOVE, READ INTO, RETURN INTO, SET, STRING, UNSTRING, INSPECT and PERFORM, none for GIVING of CALL. The Japanese pages (2.1 to 11.0, Server Express 2.2) say the same and nothing for CALL. ISO has a general rule: "Unless otherwise specified, item identification is done for an identifier as the first step in the evaluation of that identifier and the identifiers within a statement are evaluated in left to right order as the first operation of the execution of that statement" (FCD 2001, 14.7.3; CD 2009 and FCD 2010, 14.6.4), which gives `1 7 3`, as Java. Micro Focus does not repeat it. ANSI X3.23-1985 has it too (4.3.8, Uniqueness of Reference): "Unless otherwise specified by the rules for a statement, any subscripting and reference modification are evaluated only once as the first operation of the execution of that statement." So a standard does settle it, `1 7 3`, and run and compiled programs are wrong; the brief says `unsettled` because no page was known. Asked the PM: correct run and compiled programs instead of a registered point? It comes after T0868, as both add a point to the same registry files.
- 2026-12-29 03:02: decision of the PM: run and compiled programs are corrected to `1 7 3`, no registered point. Written, not built, not committed (waits for a machine):
  - `cobaltite_ir::finds_returning_first`: before the program runs for Micro Focus and IBM (Enterprise COBOL 6.4 LR p. 67 has the rule in its own words), when it has come back for GnuCOBOL (cobc 3.2.0 measured: `1 2 7`), so GC stays as it is. The length of a group with OCCURS DEPENDING ON is found as before.
  - run, compiled programs, and Java too, which was right for an argument but by reading would take the new I of a GLOBAL or EXTERNAL item. A program which only the description of the input has: run follows the rule now, compiled programs did by reading.
  - Tests: giving-subscript-mf, returning-subscript-ibm, returning-subscript-gc, described-returning-subscript-mf (compile), `subscript_of_the_item_after_returning_ansi_1985_iv_18` (Java); rows GIV052 to GIV058; execution.md in en, zh, ja; evidence `subscript-of-returning`.
  - Reference modification after RETURNING is refused on main ("a part of T cannot be after RETURNING"), though no page read forbids it: row GIV058, not changed.
  - By reading: with GC a described program in a compiled program takes the element before, run afterwards. Not changed.
  - Trees for the three commits in order A, B with defect 2, defect 6: ['A=3f1a4c7b91a940c65d7120d429131d11923e0b7a', 'B=cfafb8ddc6a9ef3ab3eadd92d6ad9b0d5fb72af0', 'C=c162133d982e6e869404d6daa3b4cafbdebbfce6'].
- 2026-12-29 03:11: machine i-0cd464944c086fd77; base is 0f9732ca3 (batch 291). A alone in the worktree, tests and golden full run. B and defect 6 are kept in refs/wip/t0884.
- 2026-12-29 03:33: A committed as e1bbde574 (parser, grammars, kg, semantics, interp without failures; golden full 510/510 and 459/459, 0 differ). B with defect 2 committed as 1c040884c (cli compile 35/35, llvm lib, manual_pages, docs_contents, dialect_questions). Defect 6 in the worktree, tests follow after the precheck of T0868. Then the merge of T0868, which has T0889 and the new form of the table.
- 2026-12-29 05:12: defect 6 committed as 7fcaddab1. The merge of batch292 (bb4408590) is resolved and staged in the worktree, **not committed, not built, not tested**. New in it: docs/using/returning.md (en, zh, ja) with the two changed results, and tests which run its examples (compile.rs, java micro_focus.rs). Waits for a machine until about 06:15, on the word of the coordinator. Then: workspace check, ir, interp, llvm, rules, semantics, java, cli compile, call_cases, json, unit_test, check_for, parser dialects; commit; precheck.
- 2026-12-29 06:14: merge lifted from bb4408590 to main (which has batch 292); GIV-071 new (subscript out of range before the CALL). Tests of the merged tree run on i-02ce7c4a7bf3fb690.
- 2026-12-29 07:08: merge committed as 6b97c66f2 on bdf588081 (main with batch 292). First run of the merged tree: 3581 passed, 2 failed, both from the new programs: flow_trace (the known gap of the graph for GLOBAL and EXTERNAL items, by a new way; one line in known.tsv for that program) and the message of a wrong subscript in Java (that of its array). Corrected, the four suites with the change run again: 0 failed.
- 2026-12-29 07:49: review 2 written (points 1 to 7), patches t0884-review1.patch and t0936-on-t0884.patch renewed under their names; not compiled, not tested, not committed. New rows GIV-092, 093 (RETURNING in the header, item of the LINKAGE SECTION), GIV-094 (described program, part).
- 2026-12-29 07:22: review 1 written on 6b97c66f2, **not committed, not compiled, not tested** (no machine). Patch: ~/.cobaltite/patches/batch294/t0884-review1.patch (applies on 6b97c66f2); the worktree has the same. Checked without a build: syntax by rustfmt, tables by script, the new programs with main's binary of 00:53, which differs from the expected output only where a subscript decides.
  - 1 and 2: `holds_returning_subscripts` keeps only the numbers of the subscripts before the CALL (`held` in interp, `place_held` in llvm, `held_place` in Java). Address, `cut` and `slides` are found after it, as on main. No page about the address found in the pages of the evidence entry; it says so now.
  - On point 1: cut.cbl gave T(2) already with 6b97c66f2, by reading: for Micro Focus `returning_phrase` drops `cut` (the maximum length, HRLHLHPDF620S007), so the condition did not apply. Main's Java gave T(3) for a GLOBAL or EXTERNAL subscript (executed).
  - 3: SUBG and SUBX are in giving-subscript-global-mf.cbl, without arguments; known.tsv names it. 4: CALLS-161 cites ANSI. 5: GIV-072, cobc 3.2.0 compiles H"07" after all three; `run` refuses every operand there, test new. 6: COMP-1 in GIV-050, USAGE INDEX GIV-073. 7: comment, both kinds alike.
  - New rows GIV-072 to GIV-079; GIV-079 is unsettled (IBM, the program changes the number of occurrences too).
  - To run when a machine is up: workspace check, ir, interp, llvm, java, rules, parser dialects, cli compile, call_cases, flow_trace; then commit and precheck. flow_trace can show new gaps for the new programs.

- 2026-12-29 07:40: GIV-079 settled by a page, **no registered point**. IBM assigns the item "using the rules for the MOVE statement" (Enterprise COBOL 6.4 LR p. 323), and MOVE evaluates length, subscripts and reference modification of a receiving field "immediately before the data is moved" (p. 401; SET p. 442). p. 67 holds only "unless otherwise specified by the rules for a statement". So the IBM half of the decision of 03:02 (`1 7 3`) was wrong: IBM is `1 2 7` again, as on main. Micro Focus stays `1 7 3` (HRLHLHPDF804 has no MOVE rule for identifier-8).
  - Changed: `holds_returning_subscripts` only for the system area; the IBM programs, rows GIV-055, 077 to 079, returning.md, execution.md (en, zh, ja), design, evidence `subscript-of-returning` (with the Programming Guides, no example with a subscript).
  - New, GIV-091: compiled programs found the item before a CALL which only the description answers, wrong for IBM and GC. `cbl_described_given` gives the value afterwards; runtime VERSION 37.
  - Patch ~/.cobaltite/patches/batch294/t0884-review1.patch (on 6b97c66f2). Not compiled, not tested, not committed. The worktree has T0936 on top.

- 2026-12-29 09:06 Joined (01). worktree koopa-rs-join-calls-294, patches in ~/.cobaltite/patches/batch294/join-calls/joined/; not compiled.
- 2026-12-29 12:48 PM: closed, in main with 5d8af501e.

## Result

- H"nn" after GIVING also in the dialects of GnuCOBOL.
- Compiled: RETURN-CODE after a CALL without GIVING is a MOVE by the description of what was given back, as in run and Java. CALLS-371, 374 to 377 and 355 to 357 are yes / ok, so execution.md needs no exception but the object reference in Java.
- Defect 6: MF evaluates the subscripts of the item after RETURNING / GIVING before the CALL (ANSI X3.23-1985 IV-18), `1 7 3`; IBM (LR 6.4 pp. 323, 401) and GC (measured) afterwards.
- Changes results: docs/using/returning.md (en, zh, ja), examples tested in run, compiled and Java.
- Golden full ran for the grammar change (e1bbde574) only, not again after the merge; NIST and the full suite are left to the batch.

Affected (docs/using/returning.md, en, zh, ja, who, old and new, what to do):
- MF, run and compiled: `RETURNING/GIVING T(I)` where the called program changes I: the element named before the CALL, earlier the one after the change. In Java the same for a GLOBAL or EXTERNAL I; for an argument it was right before. With I out of range before the CALL and set right by the program the run now ends at the CALL.
- IBM and GC, compiled, a CALL which only the description of the input answers and which sets the subscript: the element of after the CALL, as run; earlier the one before.
- Not affected: IBM otherwise, as on main.
- Not affected, as on main: an item of the LINKAGE SECTION whose address the called program sets. With 6b97c66f2 alone such a program stops or gives to the old storage: do not merge it without the correction of review 1.
- MF, compiled only: RETURN-CODE after a CALL without GIVING from an item which is not COMP-5 or has decimals: the number, earlier the raw bytes; characters or an address which are no number: error 163.

Open:
- The graph lacks what a called program writes to a GLOBAL or EXTERNAL item which the CALL has as a subscript after GIVING (known gap `global-across-call`; one line in known.tsv for giving-subscript-mf, which also hides a lost write of an argument there).
- Reference modification after RETURNING is refused: T0936.
- Java `lock_mode_and_sharing_..._ufi025` failed once under load, then passed 4 times; cause not looked for.
- For cases.md: "A rule from a sentence that only later editions have: a row at the last release without it."

The hand-back of this report was refused by the tool (one report for each run, an earlier one was delivered), so it stands here.

precheck of 6b97c66f2 against bdf588081: ok (624 s)
  commit ok, text ok, check ok, clippy ok, rules ok, tests ok
  rules 40, cli compile 40, interp lib 2, ir lib 4, java 177, llvm lib 2, parser dialects 196 passed; 0 failed, 0 ignored

In the joined tree (branch join-calls-294, commit 5d8af501e): Joined on 6392beb6e. Golden full green. Six lines of three_ways/differences.tsv name the known other position (Java: the CALL, run: the GOBACK GIVING).

## Changed by the review of T0869

Defect 6 (calls-161) has no page: `unsettled`, run is not changed to match Java; search and register the point for the three ways. 090, 172, 177 are in doubt (review B).

## From the review of T0866

Also a part of an item, a pointer and ADDRESS OF given back to a CALL without GIVING: compiled programs refuse them until this task, see point 1 of "Review 1" in the T0866 file.

## Also here

From T0882 (case table of calls): calls-355 to calls-357, compiled programs give a wrong RETURN-CODE from numbers with decimals or with two descriptions.

## Notes for others

- pm 2026-12-29: from T0882: CALLS-371 and 374 to 376 are wrong compiled: set them to yes / ok when they pass, fill in CALLS-377 compiled. If not, docs/dialects/compatibility/execution.md:88 (three languages) must say so.

## Review 1 (RETURN)

T0884 review 1: **RETURN** (2 must-fix, 5 minor). I read e1bbde574, 1c040884c, 7fcaddab1 and 6b97c66f2. "Old" results come from runs with `target/debug/cobaltite` of main (00:53, before the change). "New" results are by reading. My programs are in /tmp/claude-1000/s/124976812947/scratchpad/t0884r. Paths below are relative to /home/demo/Workspaces/koopa-rs-t0884-given-back.

Must fix

1. **crates/cobaltite-ir/src/calls.rs:217 (`to.cut.is_none()`): the subscript of a group that ends in OCCURS DEPENDING ON is still taken after the CALL.**
   - `cut` can stand together with subscripts: lower.rs `slides()` gives it for MF without ODOSLIDE.
   - Input `cut.cbl`, MF: `05 T OCCURS 3. 10 N PIC 9. 10 C PIC X OCCURS 1 TO 3 DEPENDING ON K.`, `CALL "S" USING I GIVING T(I)`, I = 2. S sets I to 3 and gives back `PIC X(4)` "7abc".
   - Old `run` shows `--------7abc 3` (T(3)). The new code takes the same path: lib.rs:1218 and emit.rs:3884 leave `gives_to` as None.
   - Java, translated by the old binary and executed, shows `----7abc---- 3` (T(2)). So the ways differ, against GIV-052, docs/using/returning.md and execution.md:92 ("`run`, compiled programs and Java do the same").
   - Java only gets T(2) because it copies the argument back later. By reading, a GLOBAL or EXTERNAL I would go wrong there too, as `held_place` is skipped by the same condition.
   - Fix: find the start before the CALL and only the length afterwards. `place_returning` already does this with `cut: None`. Add a row and a test in all three ways.

2. **crates/cobaltite-interp/src/lib.rs:1218 and crates/cobaltite-llvm/src/emit.rs:3884: the address of a LINKAGE item is now fixed before the CALL too. The cited pages do not say that, and programs that run on main stop.**
   - ANSI IV-18 and Enterprise COBOL 6.4 LR p. 67 (I read both) speak only of "subscripting and reference modification". The evidence entry `subscript-of-returning` has nothing on ADDRESS OF.
   - Input `adr.cbl`, MF: L is a level 01 of LINKAGE without an address, `CALL "S" USING ADDRESS OF L P GIVING L`. S does `SET A TO B` and `GOBACK GIVING 7`.
   - Old `run`: `+0000000001 +0000000007`, right. `adribm.cbl` (IBM, RETURNING in the header) also gives 7.
   - New: `self.range(to)` / `self.place(to)` runs first, so the run ends at the CALL with "L is used, but it has no address".
   - If L had another address before (`adr2.cbl`), the value now goes silently to the old storage. The same happens with a GLOBAL L whose address a contained program sets (`g.cbl`, 7 on main).
   - No row, no test, not in the guide, not under "Affected". Java refuses these programs.
   - Fix: either hold only the subscripts, as Java's `held_place` does, or search for a page about the address and then add rows, tests and the guide text (en, zh, ja).

Minor

3. **apps/cobaltite-cli/tests/flow/known.tsv:13.** The gap is real: the CALL has I only as a subscript, so the recorder names it `below:` and not `global:`. The line is limited to one program, and design/flow-trace.md:68 says what it hides. But that program also has seven CALLs with `USING I`, whose lost write would be hidden. Move the SUBG and SUBX calls into a program without arguments and name that one in the line.
4. **design/cases/calls.tsv:162 (CALLS-161)** is `ok` with HRLHLHPDF804, which says nothing on when the subscript counts (the evidence entry says so itself). Cite ANSI X3.23-1985 IV-18, as GIV-052 does.
5. **H"nn" for GC (e1bbde574) has no case row.** GIV-039 is MF only. GC does not execute `GOBACK GIVING` or `STOP RUN GIVING` at all ("not supported: GOBACK GIVING 7"), so this is only a change of the grammar and strict mode. The row and the Result should say that.
6. **COMP-1 and USAGE INDEX given back to a CALL without GIVING have no row.** GIV-018 has COMP-1 only as the status of the run. Old `run` gives `+000000012` for COMP-1 12.9. The compiled code looks right by reading; add both to giving-moved-mf.cbl.
7. **calls.rs:212-215, the comment** says the length of a group with OCCURS DEPENDING ON is found afterwards. That holds for `cut` only. With `slides` (IBM) the length is now found before the CALL. Say so, or treat both alike.

Checked, nothing wrong

- **`moves_area_from`:** it chooses by `@sak`, which is 0 without GIVING and is set at every leave, so recursion and two descriptions in one program are right. The size is that of the area, which the lowering enforces. It uses the same runtime MOVE as `run`. COMP without a value is refused for compiled programs as before.
- **RTNCODE-SIZE:** different sizes are still refused. CALLS-355 to 357, 371 and 374 to 377 fit the code. I found no case of this task with RTNCODE-TYPE.
- **Subscript out of range before the CALL:** ending there follows from the page (GIV-071). Program not found with ON EXCEPTION: nothing is found or changed. Contained and recursive programs: right by reading.
- **Other dialects:** RM passes the item as an argument, so it is not touched. GC stays as measured.
- **Merge:** no line or test of either side is lost. The only `fn` names gone are the two that were replaced on purpose. The GIV rows of the branch are there in the new form.
- **returning.md:** en, zh and ja say the same, and the examples are tested in `run`, compiled and Java. It lacks only what findings 1 and 2 need.

Outside this task, for the PM

- Old main crashes with a stack overflow on `run --dialect IBM odo2.cbl`: in a table element, `C OCCURS 1 TO 3 DEPENDING ON N`, with N in the same element. I did not try it on this branch.
- Doubt: an ACUCOBOL-GT manual has `H"0A"` in a VALUE clause, so strict mode for ACU may wrongly report H"nn" after GIVING. Not looked into.

Lines for .claude/skills/task-work/cases.md

- When an item is found (before or after a statement): try each thing its place depends on by itself, that is subscript, address of a LINKAGE item, OCCURS DEPENDING ON, reference modification. The page may name only some of them.
- A condition that leaves out one kind of item (`cut`, `slides`, `part`): a row with that kind and the property the rule is about, together.

### Decision (PM, 2026-12-29)

IBM takes subscript, place and length after the CALL (LR 6.4 p. 323 with p. 401); GIV-079 is settled and not registered. This replaces the decision of 03:02 for IBM.

## Review 2 (RETURN)

**T0884: RETURN, one small must-fix (docs, row, test; the code is right). T0936: PASS by reading, minor points only.**
By reading the two patches on 6b97c66f2; nothing compiled. Runs marked (run) used the old main binary, on paths the patch leaves unchanged. Before merge both still need: compile, related tests, precheck, one commit per task.

**(1) My 7 points:** all corrected: OCCURS DEPENDING ON (GIV-074), address of a LINKAGE item (GIV-075 to 077), known.tsv, CALLS-161, H"nn" in GC (GIV-072), COMP-1 and INDEX, the comment. Leftovers: must-fix 1 and minor 2.

**(2) IBM after the CALL: I agree; GIV-079 need not be registered.**
- LR 6.4 p. 323: identifier-5 is assigned by the rules of SET or MOVE. P. 401: length, subscripts and reference modification of a receiving field are evaluated immediately before the data is moved. P. 67 (once, as the first step) holds only "unless otherwise specified", which these two pages do.
- Micro Focus stays "before the CALL" (ANSI IV-18). Its MOVE page HRLHLHPDFA02 has IBM's sentence, but CALL (HRLHLHPDF804) applies MOVE only to RETURN-CODE without GIVING, and SET only to GIVING ADDRESS OF. For GIVING INTO it says only that identifier-8 contains the return value.

**(3) GIV-091: right.** Run and compiled hold the MF subscripts before the described values are set, and find the item afterwards for IBM and GC. A description without `returning` is refused earlier.

**(4) T0936: right.** MF allows it (HRLHLHCLANU045F005; HRLHLHPDF804 has no exception), IBM refuses it (p. 323). GC "as measured" is the author's measurement; I did not repeat it. The same rule is in run, compiled and Java. "Affected: none" is right, as all such programs were refused before.

**T0884 must-fix**
1. `docs/using/returning.md` ("Not affected: an item of the LINKAGE SECTION whose address the called program sets"), `docs/dialects/compatibility/execution.md` (both en, zh, ja) and `design/giving.md` ("Nothing else of the item counts before the CALL") say without limit that MF gives the value where the item is after the CALL. This is false when the called program has RETURNING in its **header**: the item's storage is then taken at the CALL (HRLHLHDPF602, `place_returning`).
   - (run) L without an address, set by the called program: ends "L is used, but it has no address".
   - (run) L at W1 before, moved to W2 by the called program: `+0000000007 +0000000002`, so W1 gets the value.
   - To do: limit the sentences to programs without RETURNING in the header, say what holds for the others, add a row and a test for both cases.

**T0884 minor**
2. GIV-073 (USAGE INDEX, "as by a MOVE", ok): the MF MOVE page forbids an index data item as operand. I asked for this row in review 1, but its reason does not hold. Cite HRLHLHPDF804 (system area taken as COMP-5) if that is the basis, else mark it as unsettled.
3. GIV-075 to 079 and 091 have `no` for Java without saying that Java refuses, and why. Put it in the rows or in Known limits of `design/giving.md`.
4. `docs/evidence/README.md`, `subscript-of-returning`: add that the MF MOVE page has the sentence, and why it does not decide.

**T0936 minor**
5. GIV-084 and GIV-088: `no` for Java without a reason; `returning-part-size-mf` has no Java test.
6. No row or test for a part when the CALL is answered by the input description (the code looks right).
7. `INVOKE ... RETURNING` of a part is still refused, although the Personal COBOL class library uses it. The docs do not say "not yet"; it needs a task.
8. Doubt, not a defect: no Java test of a part in redefined storage, or of an item also passed in USING.

**Proposed line for cases.md**
- An item after RETURNING has two forms in Micro Focus: value from the system area, and storage shared through RETURNING in the called program's header. Try each statement of the docs and each row on both.

## Review 2 (2026-12-29 08:05)

Pass by reading: GIV-092 and 093, the guide in three languages, execution.md and design/giving.md. Text: Review 1 of T1025. To do still: compile, tests, precheck.
