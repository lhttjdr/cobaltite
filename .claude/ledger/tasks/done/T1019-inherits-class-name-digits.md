---
id: T1019
title: analyze: a class name with digits is cut in INHERITS FROM, uses of inherited data are lost
short: analyze：带数字的类名被截断
state: merged
priority: high
size: S
estimate_h: 2
actual_min: 12
owner: runtime-engineer
worktree: ../koopa-rs-join-graph-294
branch: join-graph-294
depends: [T0981]
claims: [crates/cobaltite-graph (inherited.rs)]
progress: 100
batch: 294
---

## Brief

words_of in inherited.rs splits a class name with digits: DFL504 INHERITS FROM DFL512 WITH DATA is read as DFL from DFL, with a wrong warning and lost uses in analyze. Names with digits, hyphens, underscores, lower case, AS literal, names from the REPOSITORY (CLASS X AS "y"). Also: where WITH DATA is not resolved, its uses are told in unknown and not only in a warning; OB::Prop without brackets is taken as an invocation of the property method if the page says so. Look for other places that cut names out of text by hand.

## Cases

Written before the code. Names, by `check`, `analyze` and `run` (HRLHLHOOXT02, 11.3.2.1): a class and one which gets its data by name.

| Case | Input | Expected |
| --- | --- | --- |
| N1 | DFL512, DFL504 | data found: no diagnostic, `run` shows its value |
| N2 | A1B2, A1C2 | the same |
| N3 | Acc-1, Acc-2 | the same |
| N4 | Acc_1, Acc_2 | the same |
| N5 | acc-1b in one place, ACC-1B in the others | the same |
| N6 | 9Acc, 9Bcc | the same |
| N7 | CLASS-CONTROL has Acc-10 before Acc-1 | the file of Acc-1 is taken |
| N8 | names with a word of the heading: Data-1, With-1, Extend-1 | the same as N1 |
| N9 | the parent is called Restricted and has DATA IS PRIVATE | refused: the data is private |
| N10 | EXTEND DFL512 WITH DATA (HRLHLHOOXT03) | the data is found |
| N11 | CLASS-ID. DFL504 AS "x" INHERITS FROM DFL512 WITH DATA | `check`: the data is found |
| N12 | DFL512 only in the REPOSITORY (CLASS DFL512 AS "y"), not in CLASS-CONTROL | refused as now, with the whole names: "DFL512 is not a class in the CLASS-CONTROL paragraph of DFL504" |
| N13 | DFL512 in no source | told, with the whole names |

Graph (design/cases/dataflow.tsv):

| Row | Case | Expected |
| --- | --- | --- |
| DFL-504 | now INHERITS FROM DFL512, not from Parent | as before |
| DFL-514 | WITH DATA of a class which is not found: a statement with a name that may be in its data, and one with an item of its own | the first has `inherited-data` in `unknown`, the second nothing |
| DFL-515 | the same class, only own names used | no `unknown` |
| DFL-516 | `SELF::Pr1` with a GET PROPERTY method in the file which writes N (HRLHLHPDFX06, GUID-DC9A6B61) | the read of N after it gets both writes |
| DFL-517 | `SELF::N` of an item, no property method | no invocation: only the own write |
| DFL-518 | PROPERTY-ID with GETTER (GUID-DC9A6B61) | the statements of accessors are not in the graph: the `Program` of the property has `accessor` in `unknown` |
| DFL-519 | `OB::Pq`, a name which the file does not have | it may be a property method, which can invoke a method here: both writes |
| DFL-520 | JSON_TABLE with the column COL1 (SQL Language Reference 12.1, p. 7-154) | `READS` of TAB1 and TAB1.DOC, none of a column COL1 |
| DFL-521 | a program named DFL521-RECURSIVE, which calls a program outside the file (HRLHLHPDFX02) | no `next-call` |
| DFL-522 | the same with the phrase RECURSIVE | `next-call` |
| DFL-523 | `MOVE 3 TO T(1)::E(2)` between a write and a read of N (MINrWe_o30Xc_kMAiR6GUg, VC 10.0) | no invocation: only the own write of N reaches the read |
| DFL-524 | `SELF::N` read and written (GUID-AD6B1202) | `USES` of N, read and write; `defect` in T1019, `ok` since T1026 |
| DFL-525 | `MOVE 3 TO T(1)::E(2)` (MINrWe_o30Xc_kMAiR6GUg) | only E is written, not T; `defect` in T1019, `ok` since T1026 |

## Log

- Facts with the binary of main of 00:53, before the code: N1 to N6 give the wrong "is in the same source" in `check`, and `run` refuses them ("WITH DATA of DFL with DFL"), so valid programs are refused. Names without digits run (Par/Chi, Data-Par, P-INHERITS). The statements of GETTER are not in the graph.
- Written before the code: DFL-514 to 522 and the tests of N1 to N13, of EIBCALEN2 and of the class in the message of INVOKED. Written after it: DFL-523 (subscripts after `::`, a fault of the T0981 code found on reading it), 524 and 525 (`defect`), and the test of the example in docs/using. The lines DFL-520 to 525 were put into the table above after the review.
- DFL-518: the id of the method was corrected to `DFL518/CLASS-OBJECT/SHOW()` after a look at the output of the old binary; the expectation is the same.
- Old binary: `SAV3 INHERITS FROM ACC2 WITH DATA` with ACC1 first in CLASS-CONTROL displays 1 (data of ACC1) in `run` and in the compiled program, without a message; with letters in place of the digits it displays 2. JSON_TABLE with the column COL1 gives `READS` of TAB1.COL1, with COLA none.
- New code: only the syntax was checked (rustfmt). Not compiled, no test run.
- 2026-12-29 12:48 PM: closed, in main with 3cf6d69bf.

## Time

- 2026-12-29 07:29 → 2026-12-29 07:41 runtime-engineer

## Result

Waits for a machine; after T1010 and T0981, on whose tree it lies. In the worktree T1010 and T0981 are staged together, T1019 is unstaged. Patches in /tmp/claude-1000/s/124976812947/scratchpad/t1019: t1010-staged.patch, t0981.patch, t1019.patch, in this order on ccad0fab3.

- inherited.rs: CLASS-ID and CLASS-CONTROL are read by their nodes, names whole.
- Other places which cut names: invoked.rs (class in a message), calls.rs `mentions` (EIBCALEN2 was taken for EIBCALEN), graph sql.rs (columns of JSON_TABLE), graph again.rs (RECURSIVE in the name of a program).
- Graph: `inherited-data`, `accessor`; `OB::Prop` and `Prop OF OB` as invocation; `A(1)::B(2)` of data is none.

To run:

- `cargo test --locked --no-fail-fast -p cobaltite-semantics -p cobaltite-graph`
- `cargo test --locked --no-fail-fast -p cobaltite-interp --test objects`
- `cargo test --locked --no-fail-fast -p cobaltite-cli --test graph --test graph_cases --test with_data --test analyze_sources --test flow_trace --test check_for`
- `cargo test --locked --no-fail-fast -p cobaltite-rules --test design_cases --test manual_pages --test docs_contents`
- `cargo check --locked --workspace --tests`, then `tools/dev/precheck.sh` on the committed branch.

Affected: programs with WITH DATA and a digit in the names of the classes. `run` and `compile` could take the data of another class without a message; now that of the class named. Refused ones run. docs/using/with-data.md (en, zh, ja), with a tested example.

Joined (2026-12-29): commit 3cf6d69bf in `join-graph-294` (tip 563a19c93).

- alone: 25 binaries, 537 passed, 0 failed (semantics, graph, rules, interp objects, CLI graph_cases, graph, check_for; `cargo check` clean).
- Tip of the 11 commits: precheck passed with its tests; the listed CLI, compile, three_ways CLASS-ID, interp, ir and java tests green.

## Notes for others

- Defects seen, not fixed, rows `defect`: an item named by `SELF::N` has no `USES`, read or write (DFL-524); `MOVE 3 TO T(1)::E(2)` gives a write of T too (DFL-525).
- `check` says "PROPERTY-VALUE is not defined" in a GETTER (GUID-DC9A6B61), a valid program. No row.
- `java` says "N is not defined" for a class with WITH DATA whose class `run` finds.
- The statements of GETTER and SETTER are only told (`accessor`), not in the flow.

## Review 1 (RETURN)

By reading, together with T1026: points 2 to 4 of the last review in tasks/T1026-*.md.
