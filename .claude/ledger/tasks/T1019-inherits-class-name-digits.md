---
id: T1019
title: analyze: a class name with digits is cut in INHERITS FROM, uses of inherited data are lost
short: analyze：带数字的类名被截断
state: running
priority: high
size: S
estimate_h: 2
owner: runtime-engineer
worktree: ../koopa-rs-t0981-graph-object-data
branch: t0981-graph-object-data
depends: [T0981]
claims: [crates/cobaltite-graph (inherited.rs)]
progress: 0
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

## Log

- Facts with the binary of main of 00:53, before the code: N1 to N6 give the wrong "is in the same source" in `check`, and `run` refuses them ("WITH DATA of DFL with DFL"), so valid programs are refused. Names without digits run (Par/Chi, Data-Par, P-INHERITS). The statements of GETTER are not in the graph.

## Time

- 2026-12-29 07:29 → (open) runtime-engineer

## Result

## Notes for others
