# Review of T1177 (design, code and tests in one), 2026-12-30: RETURN

Read: eff216890, a4f168ee4, 74364d98c, 5433c5690 (branch t1177-harness, all merged in batch301 with 4f7916f5a). Reading only, no pool.

## Points to correct

1. (`valid`, `claim`) **`java stops` hides a real difference in three cases.** `three_ways/selection.rs:295` excuses all that begins with `java status`,
   so also `java status+out+files`; `design/three-ways.md` gives as the reason that the own test of the case knows it. For `directive_cases.txt` it does not:
   `directive_cases.rs:246-251` looks only at `M.class`, status 3 and the words of `--- not yet` (`not_yet/mod.rs:63`), never at the output.
   Program: mdr-257 (also mdr-450, mdr-566). If Java shows `9` instead of `1`, `P` before it stops, both tests are green.
   `table_cases.rs:211-216` (the output is a beginning of `--- out`) and the library cases (`--- java out`) do compare.
   To do: `directive_cases` compares the output before the stop as `table_cases` does; the files are said in the page to be compared by nobody, or are compared.
2. (`claim`, P4) **TABLE-310 and TABLE-328 (RM): `data:M/N` without a length, though the manual has it.** `graph_items/mod.rs` allows that only "where the manual
   leaves the length to the implementor". `S9(4) COMP` of RM/COBOL has 5 bytes: a digit in each byte and one for the sign (User's Guide 12, pp. 461-462,
   `rules/RM.toml:25-27`). To do: `data:M/N=5`. For ISO:1985 (TABLE-309, 324) it is right without one.
3. (`claim`, P5) **Six cases lost their lengths after the first run and kept `graph yes`**: TABLE-221 (X), 223 (G, G.E), 455, 472, 473, 492 (L.E).
   `control-first-proposals-table.log` has `Some(None) for Is(1)` or `Is(5)` for each. The same commit writes in `design/README.md`: "Where the graph has another
   length or lacks a node, the mark becomes `no` or `wrong` and the items stay". TABLE-480 has the same difference and was marked so. The self-check says "each by a page
   or row and not by the graph", but its evidence is the comment in `graph_items/mod.rs` which the task wrote itself.
   As they stand nothing is compared: a graph with length 99 would pass.
   To do: decide it in `design/README.md` for a description which is refused. Either the length stays and the mark is `no`, or it is `=?`, as
   `docs/ai/graph-export/README.md` ("where it cannot be told, neither is written, and `unknown` has `layout`") allows; then also say why 480 is another case.
   TABLE-483 is right with `=?`: the same page says that nothing is written where the storage rules of the version are not known.
4. (`claim`) **`graph read` of TABLE-217 to 220 is not justified.** Its reason is that the graph tells nothing of the row. It has `data:M/X` with `unknown: layout`
   (tried with target/debug of 12:41), as for TABLE-221, which is refused for the same reason and has items. To do: the items of point 3 for these four; then the word `read` has no
   case and goes.
5. (`told`) **TABLE-480 is `graph wrong` in `table_cases.txt`, and `no` with state `ok` in `tables-sort.tsv`.** The head of `table_cases.rs` says "`wrong`: a known defect,
   `defect` in the table"; PGA-052, 098 and 134 have `defect`. No test compares the graph column of this table with the marks, so nothing told it.

## The points P1 to P6

- P1 holds: a case with `yes` which differs stays red (`what_a_case_tells_is_no_finding`, `selection.rs:483`).
- P2 holds for the conditions: `status stops` only if `run` is silent too, `java stops` only for Java. Its result is not right for three cases, see point 1.
- P3 holds: `rows_and_programs` refuses it in the five files of `TABLES`, `graph_has_items` in `table_cases.txt`; no `graph yes` without items is left in any file (counted).
  The four `graph read` are a way around it, see point 4.
- P4: not for TABLE-310 and 328 (point 2), else yes, see below.
- P5: not for six cases (point 3). PGA-052, 098, 134 and TABLE-480 are right.
- P6 holds: no case lost, none added; of the 900 changed ones only 8 have another change than items, all marks of the graph (PGA-052, 098, 134, TABLE-217 to 220, 480).

## Questions of the brief

- **Lengths from the pictures:** 32 cases chosen at random by kind and read by hand, all right: REDEFINES, OCCURS (DEPENDING ON), COMP, COMP-3, COMP-5, COMP-X, COMP-2, SYNC
  (DAT-088 with 3 slack bytes, TABLE-498 with one), 88, DBCS, pointers. No added case has a level 66, so that kind could not be checked. Then all 896 with a
  calculator of my own, written from the pictures and not from the author's helper: 4036 lengths equal; the rest read one by one and explained by the source (constants as
  lengths, types, NOP64, SYNC, currency string), but for points 2 and 3.
- **`graph no`:** PGA-052, 098 and 134 are justified: `program:S` is missing in the graph.
- **The red test of main:** right and not weaker. The set is still compared exactly; the one name added is the test of PGA-135, whose row has "a file with text before its program".
- **Selection:** `status stops` hides nothing that I found; that every other table compares the words in each way was read for table, data and directive cases only.

## Doubts, no reason for the return

- `precheck.log`, `unit.log` and `suites.log` are of 74364d98c or older, not of the last commit 5433c5690. `b301-j1.log` (13:01, all green, nothing skipped) names neither its commit nor its command.
- 41 cases with `graph unknown` have no items either, and the table says `yes` for them. Not in this task.
- The ledger had T1177 as passed (0cb45b728, `returns.tsv`, state `ready-to-merge`) before this review, and it is merged in batch301.

# Third review, 9e9d19dde (78ff66fb0, 9e9d19dde against e486a8ef9): RETURN, one point

Right now: points 1 to 5; `stops` for run and compiled programs; the 740 empty programs (`programs_of_the_case_tables` refuses an empty source); `=?` and `=unbounded`, which ask
the graph for `unknown` or `unbounded`; the call prototype in `ways.rs`. P1 to P6 hold, but for the point below. The logs are of 9e9d19dde and green.

6. (`valid`, `cause`; missed before) **At least 55 valid cases are still compared with nothing in a selection, and green.** `three_ways/selection.rs`, `of_table`, does not see that they need a
   level or a release, so the program runs without it, `run` refuses it, and it counts as "refused by run too, 0 differ":
   - the fact `unspecified <code>`: 29 of `address_cases.txt`, 14 of `call_cases.txt` (calls-1155 to 1157, …);
   - the part `--- unguaranteed <code>`: 5 of `file_cases.txt` (FILES-666 to 668, …);
   - the part `--- release <release>`: 7 of `directive_cases.txt` (mpt-018-…). 22 more with it run, but at the latest release and not at that of the case.
   Tried with `run` (target/debug of 12:41) and the dialect alone. `design/three-ways.md` says that a case which needs options is only told.
   Cause, the same as that of the empty programs: nobody notices that a case which says `run yes` and does not stop is refused by `run`.
   To do: (a) `needs_more` for `unspecified`, `unguaranteed`, `release` and `platform`; (b) a taken case with `run yes` and without `status stops` which `run` refuses is red, with a unit test, so that the next such word is found at once.
   The self-check needs its line `cause`.

# Fourth review, d9c1e3693 (only its diff against 9e9d19dde): PASS

Point 6 is right: levels, releases, platforms and files beside the source need more, and a case which says that `run` executes it is red where `run` refuses it (unit test at the place). The rules
copied into `ways.rs` are those of `call_cases.rs`, `file_cases.rs` and `table_cases.rs`. suites.log and precheck.log are of d9c1e3693 and green: 5968 programs, 908 refused as their case has it, 0 differ.
tests.log (table, data and directive cases) is of 9e9d19dde; the diff does not touch those tests.
Rest, no reason for a return: the guard does not know the cases of `*_programs.txt` (`of_programs` leaves `runs` false). Tried with `run`: of 533, none with an output is refused, so nothing is hidden today.
