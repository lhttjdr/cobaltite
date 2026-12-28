---
id: T0889
title: Every form of a syntax diagram has a row in the case tables
short: 语法形式全覆盖
state: ready-to-merge
priority: high
owner: docs-writer
worktree: ../koopa-rs-t0889-every-form
branch: t0889-every-form
depends: [T0873]
claims: [design/open-forms, design/README.md, crates/cobaltite-rules/tests/every_form.rs and design_cases.rs, crates/cobaltite-parser/tests/diagrams.rs, common/diagram.rs, diagrams/procobol, tools/dev/precheck.py]
size: M
estimate_h: 3
actual_min: 50
progress: 100
updated: 2026-12-29 03:31
commits: [ea62e4c7d, 123b6d372, 70f62f39b, 247fa695b]
---

## Brief

Cases were missed because the author lists them from memory. The forms are in the repository already: crates/cobaltite-parser/tests/diagrams (specs of the manuals' syntax diagrams).

- A test lists the forms of each statement and clause (each alternative, each optional phrase present and absent, each class of operand) and looks for a row in design/cases which names it. Missing ones stand in a list by area with a count that may only go down.
- Micro Focus and Pro*COBOL first.
- Each row says how it goes in run, compiled, Java, check and graph; `not looked at` is a state which counts as open, never as right.
- When an area has been audited, its forms leave the list; from then on a new form without a row fails.

## Design

- **Key**: `<book>/<diagram>:<shortest text of the part>`, in a column `forms` of a table (with `check` and `graph`), several with `; `.
- **One form**: the shortest text of the diagram; each other alternative; each optional part present (absent is in the shortest text); a repetition; each class of an operand (qualified, subscripted, reference-modified; in SQL host variable, with indicator, group, table). No products of these. Noise words are none. Types, sizes, rules in the text of a page and directives are not in the diagrams and not in the forms.
- **Answered**: rows which name it say for all of run, compiled, Java, check, graph how it goes; `not looked at` and a row without a test answer nothing; a `defect` with a `yes` needs no test.
- **Lists**: design/open-forms/<area>.txt, the keys. The test fails for a form on neither and for an answered one still listed. That a list does not grow is checked by precheck.sh against main (a test cannot see main).
- **Pro*COBOL**: no diagram specs so far. Its forms are the 60 diagrams of appendix E of the guide (12.2 to 26, CONNECT in three versions), transcribed into diagrams/procobol. The statements of SQL and PL/SQL themselves are in the books of Oracle Database: T0898.
- **Size**: 8132 forms.

## Time
- 2026-12-29 01:45 → 2026-12-29 01:54 docs-writer: 9 min (then T0873, return)
- 2026-12-29 02:12 → 2026-12-29 02:22 docs-writer: 11 min
- 2026-12-29 02:29 → 2026-12-29 02:41 docs-writer: 12 min (return of review 1)
- 2026-12-29 02:51 → 2026-12-29 02:53 docs-writer (return of review 2, written without a build)

- 2026-12-29 03:19 → 2026-12-29 03:31 docs-writer: 12 min (merge of batch 291, lists, tests; T0909 written meanwhile)

## Cases

In the unit tests of every_form.rs and precheck_test.py.

## Log
- 2026-12-29 03:31 docs-writer: 70f62f39b merges main (batch 291), 247fa695b has the rest. On i-0df59ad9d056aa3b5: every_form, design_cases, manual_pages, docs_contents 15 passed, precheck_test.py 19 passed, precheck.sh ok (352 s).
- 2026-12-29 02:53 docs-writer: point a and b of review 2 written, not compiled, not committed: every operand name of the three books has classes or a reason in tests/every_form/without-classes.txt, which a test holds (`every_operand_has_classes_or_a_reason`). Left: one run on the pool which writes the lists, tests, commit, precheck.
- Known limits of precheck (review 2): `lost`: if one parent renames a diagram and the other answers a form of it, a row lost in that merge is not found, as the names are compared as they are. `reopened`: in a redrawn diagram an answered form can go back on the list when another one leaves it, as only the number is compared; `lost` covers this for merges only.
- 2026-12-29 docs-writer: 123b6d372 answers review 1; precheck.sh on i-07ff7ea71a070f35c ok (249 s).
- 2026-12-29 docs-writer: ea62e4c7d on top of T0873 (01434891b). Pool i-039d74b59e1fcab2b was full (96 GB) at 02:15; removed the build folder of T0873 there. every_form, design_cases, manual_pages, docs_contents, diagrams: 0 failed; precheck.sh ok (195 s).

## Result

| List | Open | List | Open |
| --- | --- | --- | --- |
| calls | 343 | control-flow | 569 |
| copy-replace | 94 | data-description | 331 |
| files | 786 | jvm-cobol | 1221 |
| move-arithmetic | 457 | objects | 412 |
| openesql | 440 | other-dialects | 455 |
| procobol-statements | 448 | program-structure | 357 |
| reports | 256 | screens | 475 |
| strings-functions | 682 | tables-sort | 267 |
| threads | 108 | xml-json | 431 |

No row names a form yet: every audit fills the column for its area and takes the forms from its list (design/README.md, "Forms").

- The lists were split by the titles of the pages; a form in the wrong list can be moved by hand.
- No audit task has data-description, program-structure, threads, xml-json and jvm-cobol.
- The specs of Pro*COBOL are read for the forms only: the grammar is not checked with them yet. SYSBACKUP in CONNECT (from 21 on) was not looked at in the product.

### Answer to review 2 (247fa695b)

- 1a, 1b: arguments of functions and all pointer operands have classes; every operand name of the three books has classes or a reason in tests/every_form/without-classes.txt, held by `every_operand_has_classes_or_a_reason`. The lists only gained forms (418).
- Batch 291 brought eight case tables which design_cases refuses, as the test is not on main yet: brought into the format (ids with a hyphen, editions, `file::name`, columns check and graph where forms are named). analyze-output, giving, mf-record-locks-between-processes, opentp1-files-between-runs, plsql-binds, returning-item-flow, test-databases, user-rule-files. Tables which come to main before this branch need the same.
- design_cases takes `script.sh::text` as a test, and `n/a` in all ways for a row about no program. New page design/giving.md, as no page linked cases/giving.tsv.

### Answer to review 1 (123b6d372)

- 1: all named diagrams, and wider, as the lists may not grow later: record, pointer and procedure names, data names of clauses, conditions, `:host_variable (qualified)`, `:ret_var`, `select_list`, `select_options`, `parm_list`. design/README.md has the table of classes and what has none, with the reason. 582 keys more, 2 less (`condition` of GET DIAGNOSTICS is a number).
- 2: a row without a test answers nothing, but a `defect` with a `yes`.
- 3: precheck names the rows whose diagram has another drawing or place, under "look at again"; no failure.
- 4a: precheck refuses a form which has its rows in a parent of a merge and is open in the merge and at HEAD. Tried with a real merge which lost a row. 4c: both tests are in the step `rules` of every precheck, as a renamed test breaks a table too.
- 5: the forms of a renamed diagram count as those of its old name. 6: the write command and precheck name forms which vanish without a row. 7: in the README. 8: no count line.
- Not done: T0873 a and b (IDs of Oracle, IBM, … and `…IMG` are not checked to exist).

## Review 1 (RETURN)

T0873 (01434891b): PASS
T0889 (ea62e4c7d): RETURN. Points 1-4 before the merge.

Checked by reading, with an independent Python port of the form extraction, and with mutated tables and one mutated diagram in the pool copy on i-07ff7ea71a070f35c (restored afterwards; the worktrees are unchanged).
Tests: unmutated tree, `every_form` 3/3, `design_cases` 4/4.

T0873
All 19 points are met. The new rows UKC-047, PCR-050, PCR-074, FBR-051, PLS-107 and RAD-044 are right. I read the pages for all but FBR-051, which I checked against its test.
- **`design_cases` on the real tables:** it failed for a wrong Micro Focus page ID, `ok` with only `read`, a missing ` (ignored)`, and a page whose table link is gone. For `no-test` with `yes`, the windows mark and folder tests without a case, I rely on its unit tests. No false alarm on the current tables.
- **May follow:**
  - a. PCBL, PROG, TCPI and Oracle IDs are not checked to exist (`of_micro_focus` in design_cases.rs), so point 17 holds for Micro Focus only.
  - b. In `design/*.md` any ID ending in `IMG` is accepted without looking for its diagram (design_cases.rs:260-262).

T0889, right as it is
- The port gives the same count: 7,134 = mf 6,339 + openesql 364 + procobol 431. Within a diagram, version files are merged by key. No key is counted twice.
- 15 Pro*COBOL diagrams match the 12.2 pictures: select_a, select_b, insert, update, delete, commit, rollb, call, openo, fetcho, execo, describe, getdesc, docall, var. The pictures of 26 have no visible difference from those of 12.2 (CONNECT is text there).
- Speed is fine: under 1 s once built. The messages name the key and the fault.

T0889, before the merge
1. **Forms are lost. Fix this first, because precheck refuses a list that grows later.**
   - a. every_form.rs, `walk` (Name) and `classes`: a name is kept only with its first keyword, and names after `AT` get no classes. So `procobol/select_a` has no `:host_variable (group)` or `(table)`: SELECT INTO a host table or group is on no list. It is the only diagram hit this way.
   - b. OpenESQL `search_conditions`, `constant_expression`, `column_expression` and `value` get no host-variable classes, but Pro*COBOL `condition` and `expr` do. Example: HRDBRHESQL0Ba, 0Ka, 11a.
   - c. mf: classes exist only for `place: procedure` and names starting with `identifier` or `data-name`. Without classes are:
     - `alphanumeric-identifier-1` (GUID-5654E958) and `numeric-identifier-1` (HRLHLHPDF605IMG);
     - `condition-name-1` (SET, GUID-5A2A8882);
     - identifiers of statements with `place: source` (ACCEPT and DISPLAY of RM/COBOL and Microsoft COBOL) and of the screen clauses.

     Add them, or have design/README.md say why not; it now promises "each class of an operand".
2. **A form can leave its list with nothing shown** (every_form.rs, `named`: only `no-test` is excluded). Both of these passed `every_form`:
   - `unsettled`, no test, five times `read`;
   - `defect`, no test, five times `n/a`.

   The README names only `defect` and `refused` as answers. Require a named test, or for `defect` at least one `yes`.
3. **A key can silently come to mean another form.**
   - I changed `{ cursor | :cursor_variable }` to `{ other_thing | :cursor_variable }` in close.ebnf: the test stays green, because the first alternative is only in the bare key and the hint behind the tab is not checked.
   - `X~2` is a position: the same text added earlier in a diagram shifts the later numbers, so rows then name another place (448 keys end in `~n`).
   - Suggestion: precheck names every row whose diagram file changed, to be looked at again.
4. **The lists can be got round by accident at a merge.**
   - a. A branch answers X, and the merge loses its row or `forms` cell. `COBALTITE_WRITE_FORMS`, the documented way to settle a conflict, puts X back on a list. X was open in main too, so `reopened` returns nothing (simulated). Compare with both parents: a form answered in either must be answered in the result.
   - b. The ec2-round skill never mentions precheck, so a batch is not checked for growth at all.
   - c. precheck.sh does not run `every_form` or `design_cases` for a branch that changes only `design/` or `.ebnf` files (its `rules` step lists other tests, and `crates` picks `--test diagrams`). Add both to that step.

T0889, may follow
5. A renamed diagram with open forms is refused by precheck as new (simulated), although nothing was added. The message should say so, or the rename be followed.
6. Forms that vanish with a removed or narrowed diagram leave the lists without a word. `write` should print them.
7. `{| a | b |}` (21 mf files, READ and CALL among them): several at once is not a form, and the README does not say so.
8. Conflicts: line 1 (`open: N`) conflicts whenever two branches change one list by different amounts; by equal amounts it can merge cleanly with a wrong count, which the test catches. Workable with the write command, but it needs a pool machine each time. Dropping the count or a small local script would avoid that.

Needs: PM to decide who puts 4b into the ec2-round skill. Proposed line for cases.md, Tools and tests: "A list that may only get shorter: what if a merge loses the answer, the thing behind a key changes, or the entry leaves with a row that shows nothing?"
Details: this message; the task files are not changed.

## Review 2 (RETURN)

T0889 second review of 123b6d372: **RETURN**, for one remaining gap in point 1. Points 2 to 8 are met. I found nothing that the correction breaks.
I only read: no build, `every_form` not run by me. Run here: `precheck_test.py` 19/19 and a name scan over all diagrams. The lists hold 7714 keys, none twice, as the task file says. `git merge-tree` with main shows no conflict.

**Before the merge**
1. `crates/cobaltite-rules/tests/every_form.rs:151-179` (`classes`): two kinds of data operand still have no classes, and `design/README.md` gives no reason. Once the lists are on main, precheck refuses these forms as growth. I missed both in the first review.
   - a. **`argument-1`** of the intrinsic functions, in 68 Micro Focus diagrams (for example GUID-089C6A29).
     - `FUNCTION f (T(1))`, a qualified and a reference-modified argument are on no list. The test of the diagrams itself writes an identifier there (`diagrams.rs:957`).
     - Add the identifier classes, or have the README say why not.
   - b. **`event-`, `monitor-`, `mutex-`, `semaphore-`, `thread-`, `procedure-pointer-1` and `pointer-1`**: 23 operands in 16 diagrams (SET formats 10 to 17, START, WAIT, CALL, MOVE format 3, pointer dereferencing).
     - Only `pointer-name` and `procedure-pointer-name` match (`:166`).
     - HRLHLHPDFC03 (VC 9.0 ja) says each `event-pointer-1`, `monitor-pointer-1` and `mutex-pointer-1` must be defined as a data item, as it says of `procedure-pointer-name-1`. `diagrams.rs:970,1250` treats `procedure-pointer` and `pointer` like their `-name` forms.
     - Add the same two classes.
   - To do: extend the match, a line each in `forms_of_a_diagram` and the README table, then write the lists. This needs one short pool run. The third look can be limited to that diff.

**The points of review 1**
- 1: met for all I named: `select_a` has `:host_variable (qualified)`, `(group)` and `(table)`; the OpenESQL expressions, other identifiers and condition names have classes. Open: the above.
- 2: met. A row needs a test, or `defect` with a `yes`; both of my cases are in the unit tests.
- 3: met. `notes` names the rows of a changed diagram.
- 4: met. a: `lost` compares each merge with its parents. b: the ec2-round skill has the line. c: both tests are in the step `rules`.
- 5 to 8: met. Renames are followed, vanished forms are named, the README tells of `{| a | b |}`, and the count line is gone.

**May follow**
- `precheck.py:371` (`lost`): if one parent renames a diagram and the other answers a form of it, a row lost in that merge is not found, as the names are compared as they are (simulated).
- `precheck.py:353` (`reopened`): in a redrawn diagram an answered form can go back on the list when another one leaves it, as only the number is compared (simulated). `lost` covers this for merges only.
- `precheck.sh`: if the notes cannot be made, the exit code is right, but the block for the report was already printed with "ok".
- Nothing runs `precheck_test.py`: no script, test or workflow calls it. The step `rules` or CI could.

Needs: the author adds 1a and 1b. For `cases.md`, Tools and tests: "A list of kinds in a match: go through every name which occurs in the data, not only those which the review named."
Details: this message; the task file is not changed. The scan is `/tmp/claude-1000/s/124976812947/scratchpad/names.py`, its result `/tmp/claude-1000/s/124976812947/scratchpad/names.txt`.

## Review 3 (PASS)

T0889 third look at 247fa695b: **PASS**. Read only; nothing is needed before the merge. I ran no test; the task file names 15 passed and precheck ok.
- **1a, 1b: met.** The arguments of functions have the three identifier classes; all pointer operands I named have `qualified` and `subscripted`. The lists only gained forms: 418, now 8132.
- **New test and `without-classes.txt`: right.** Every operand name of the three books needs classes or a reason; a name with both fails too. I found no data item wrongly on that list. Its limit: it looks at names, not places, so `db_name` passes once one place has classes.
- **Eight tables:** compared cell by cell. No row is lost and no expected result or state changed. The rest is format: ids, editions, `file::name`, marks, new columns.
- **GIV, nine rows `no` → `yes`: right.** They are refused when the program is lowered, before the three ways part; the README calls that `yes`. I read two of the three tests behind them.
- **PLB-016: right by the README** (`run` yes, `compiled` read). I did not check the compiled way in the code.

**May follow**
- AOF-021 (`compile -o a` beside `a.ll`) has `graph` = `yes`, but its test runs only `compile`. It should be `n/a`, now allowed for a row about a command. AOF-020 is `yes` only for its `sql` part.
- T0926 works on the same behaviour: if it adds rows to `analyze-output.tsv`, expect a conflict, and its rows need the 12 columns.
- `script.sh::text` accepts the text anywhere in the script, a comment too, so a removed case can go unnoticed.
