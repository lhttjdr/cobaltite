---
id: T0984
title: Micro Focus: VALUE OF FILE-ID with a literal in ASSIGN is ignored, the wrong file is written
short: MF：VALUE OF FILE-ID 被忽略，写错文件
state: merged
priority: high
size: S
estimate_h: 2
owner: runtime-engineer
worktree: ../koopa-rs-t0984-value-of-file-id
branch: t0984-value-of-file-id
depends: [T0979]
claims: [crates/cobaltite-semantics (files), crates/cobaltite-interp, crates/cobaltite-java]
progress: 100
started: 2026-12-29 06:35
batch: 295
---

## Brief

Silent wrong result: VALUE OF FILE-ID of an ordinary file with a literal in ASSIGN is ignored and the file named in ASSIGN is written. HRLHLHPDF40S says that FILE-ID counts (message COBCH1658-E, overrides). Rows TABLE-180, 198, 199 touch it. Run, compiled, Java; guide: who is affected (another file is written).

## Log

- 2026-12-29 08:39 Rebased onto T0980 (snapshot d7a5fd05d), uncommitted in the worktree; patch ~/.cobaltite/patches/batch294/t0984-on-t0980.patch, stash "T0984c". Not compiled.
- 2026-12-29 12:48 PM: closed, in main with cf8868024, e328ef310, 881366b63. Left: note: message 0546 of RM/COBOL where ASSIGN and FILE-ID differ.

## Time

- 2026-12-29 06:35 → 07:10 runtime-engineer (code, cases, docs; beside the runs of T0979)

## Result

- `Program::named_by_file_id` (cobaltite-semantics, assigned.rs) is the one rule for lowering, data flow and graph. Run, compiled and Java share the lowering.
- Micro Focus: FILE-ID over a name in ASSIGN, and DISK alone. RM/COBOL (p. 107): only beside a device alone. GnuCOBOL measured (cobc 3.2, default, mf, ibm, acu, rm): ASSIGN counts, as before.
- Refused: PRINTER alone, an item outside WORKING-STORAGE or not declared, a number.
- Grammar: the data-name can be qualified (TABLE-199).
- Cases FILES-225 and FILES-336 to 353; guide docs/using/file-id.md with a test.
- Nothing is compiled or committed yet: the changes stand in the worktree, on d7a5fd05d (see Log).
- To run: file_cases, table_cases, graph (cobaltite-cli), uses (cobaltite-semantics), design_cases, docs_contents, manual_pages; then golden full, semantics and interp, as Cobol.kg changed; then precheck against the T0980 snapshot.

## Notes for others

## Review 1 (RETURN)

Commits 6392beb6e..cf8868024 in /home/demo/Workspaces/koopa-rs-join-tables-294. I read the diffs and the author's logs and ran nothing. All earlier review points of T1014 and T0980 are answered. T0984 had no Review section. I found no new wrong result without a word in the parts I read; I did not read every Java and test hunk.

**All four commits are RETURN, for small corrections. Do not merge the tip yet: it is red.**

**6ab851ce1 (T0893/T0979): RETURN, one point**
1. TABLE-252 fails, and still does at the tip. `apps/cobaltite-cli/tests/table_cases.txt:6491` expects `… DEPENDING ON (lrpdf9`. `initialize_page` (`crates/cobaltite-ir/src/operands.rs:359` at the tip) says `(ANSI X3.23-1985, VI-91, syntax rule 4, and lrpdf9 of Micro Focus)`, which the guide quotes too.
   - `~/.cobaltite/logs/t1049/j-final.log` has "1 of 413 cases differ". It ran on the tree before the fold (3fa7a003f); neither file has changed since.
   - Correct the expected text in the case.

**8812a33b6 (T1014): RETURN, only for the fold**
2. `docs/unspecified-behaviour.md:467` lists URR059 as `refuse`; the registry also has `unguaranteed`. So `docs_list_the_points_of_the_registry` must fail here and in af483a839. 6ab851ce1 has it right and cf8868024 puts it back (zh and ja are changed there too). TABLE-265 goes back and forth in the same way. Move both hunks out of cf8868024.
3. Minor: TABLE-267 does not name URR060 in `design/cases/tables-sort.tsv`, though its case expects it and the answer to review 2 says it does.

**af483a839 (T0980): RETURN, one point besides 2**
4. `docs/using/sort-files.md` (en, zh, ja) says for MF, IBM, RM and ISO:1985 that an error in a USING or GIVING file performs its USE procedure. All rows for it (TABLE-125, 235 to 237, 240, 369 to 374) are MF, and I found no other test. `sort_performs_use` switches it on for IBM and RM too.
   - Add rows for IBM and ISO:1985, both for the USE procedure and for the stop after it.
   - RM: its files need a rule file, as in FILES-351. The remedy `move 16 to sort-return` does not exist there: `RM-run.toml:41` says there is no SORT-RETURN. The guide has to say so.

**cf8868024 (T0984): RETURN, two points**
5. An undeclared name in FILE-ID: the guide (`docs/using/file-id.md`) and `docs/evidence/README.md` say it is refused. The new `valueOfFileId` branch in `crates/cobaltite-semantics/src/build.rs` (`collect_rm_implicit`) makes it a PIC X(256) item for RM and for MF with DIALECT"RM". No test covers this. Add a row for each and name the exception, or drop the branch.
6. Refusals without a test at their place:
   - FILES-349: the row in `files.tsv` promises "NOWHERE in VALUE OF FILE-ID is not a data item", but the case expects "NOWHERE is not defined". No test reaches the `None` arm at `crates/cobaltite-ir/src/files.rs:706`. Try an index-name or a condition-name; if nothing reaches it, make it an internal error. Correct the row.
   - "is not alphanumeric", which the guide names, has no FILE-ID case, for example with a PIC 9 item.

**Doubt, for you to decide**
7. HRLHLHPDF40S says the compiler reports COBCH1658 (1658-E) when FILE-ID overrides ASSIGN. Cobaltite now opens another file "without a message", as the guide itself says. A remark from `check` and `run` would tell the user.

**Tests**
- In that log `file_cases` passed 11 of 11. `programs::sorting` and FILES-343 (`design_cases`) failed; both files were changed afterwards, but I saw no rerun.
- `cobaltite-semantics`, `cobaltite-ir` and `three_ways` were still waiting for a machine. I found no golden full run for this tree, and `Cobol.kg` changed.
- The task files name no counts for these four commits.

**Proposed line for cases.md:** "After commits are folded or split, each commit alone passes the tests of docs and tables: no hunk goes back in one commit and returns in a later one."

## Review 2 (RETURN)

e328ef310 (on cf8868024), by reading only: nothing compiled or run by me, and the commit names no test counts.

**Verdicts: T0893/T0979 PASS, T1014 PASS, T0980 PASS, T0984 RETURN (one point, small).**

**T0984, confirmed from the page: valid RM code is now refused, and FILES-356 pins it against the page it cites.**
- Place: `crates/cobaltite-semantics/src/build.rs`, `collect_rm_implicit`. The commit removed the `"valueOfFileId"` branch.
- Page: RM/COBOL Language Reference 12, p. 107, on data-name-2 of VALUE OF: "If data-name-2 is specified, is not qualified, and is not defined in the Data Division, the compiler assumes a Working-Storage Section data description entry … `01 data-name-2 PIC X(256)`". Error 0180 ("not defined") can then only be for a qualified name (my inference). The comment above `add_rm_implicit_items` still cites p. 107 for this.
- Program (RM): `select f assign to disc`, `fd f value of file-id nowhere.`, no declaration, `move "v.dat" to nowhere open output f`. By p. 107 it is valid; now it stops with "NOWHERE is not defined".
- FILES-357 (`DIALECT"RM"`) has the same fault. GUID-DE0AF376 (Visual COBOL 8.0, 11.0) says the data-name in ASSIGN or FILE-ID is defined implicitly. HRLHLHPDF40S ("must be defined") is the general page.
- Correction: put the branch back. Turn FILES-356 and 357 into programs that set the name and then find `v.dat`; 357 also expects the remark NAM002. Correct the commit's claim, and `docs/evidence/README.md:1688` ("Such a name is refused") for RM and `DIALECT"RM"`.
- Partly my fault: my point 5 offered "or drop the branch" without this sentence of p. 107 (missed before).

**The seven points**
- 1 (TABLE-252), 3 (TABLE-267), 4 (SORT-RETURN in the guide, TABLE-450 to 453), 6 (FILES-349, 354, 355) and 7 (warning): answered.
- 2: the tip is right; 8812a33b6 and af483a839 stay red as single commits.
- 5: answered as asked, but wrong, see above.

**New rules:** `check.files.file-id`, `check.sort.place` and `check.sort.repeated` are in `ids.rs` and in json.md in en, zh and ja. I saw nothing wrong that holds up.

**Notes, not holding up**
- `crates/cobaltite-semantics/src/assigned.rs:319ff`: the warning compares raw text, so `"a.dat"` against `'a.dat'`, or `W` against `w`, warns although the name is the same. The guide says the same name gives none.
- Plain MF, undeclared name: GUID-DE0AF376 excepts FILE-ID even without `DIALECT"RM"`, against HRLHLHPDF40S. It is refused and the conflict is recorded, but it is not a registered point.
- RM/COBOL itself warns where FILE-ID and ASSIGN differ (message 0546); `check_file_ids` skips RM. Possible follow-up.
- No row has RM without SORT-RETURN, or IBM `move 16 to sort-return` in a USE procedure.

**To see green before the merge:** `file_cases`, `table_cases`, `three_ways`, `design_cases`, `uses`, the docs tests, and golden full (`Cobol.kg` differs from main).
