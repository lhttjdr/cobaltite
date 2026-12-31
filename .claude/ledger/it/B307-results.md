# B307: results of the integration cases

Final tree 3a81107dc4 (batch307), worktree `/home/demo/Workspaces/koopa-rs-b307des`, detached, 2026-12-31. All programs of the cases ran on it: `it307/go.sh` on i-00c948de407cf26f3, log `it/logs/B307-it/final-3a81107dc4.log`.

**The full test pm-20261231-192338 is not green** (`pm_green=no`): 459060ba2, six failed tests. After it the product code changed in Java only (`Cobol.java`, `calls.rs`, `procedures.rs`, `sharing.rs`), so its results for run, compiled programs, golden, NIST compiled, Oracle and MQ hold for the tip. What was red, and where it is green now:

| Red in the full test | Cause | Green in |
| --- | --- | --- |
| `cobaltite-java --test random`: `quotients`, `data` | Java showed a cut binary item with decimals with its digits in the wrong place (324ff981c) | `reds-on-the-tip.log` (tip): 10 of 10; `b307-rerun1.log` (324ff981c) |
| `three_ways`: 26 programs, 25 of GnuCOBOL with the same cause, 1 of IBM where `java` panicked | the same; an item of a record in the header (1f0955656, 3a81107dc) | `b307-rerun2.log` (5410057e6: whole, 32 passed, 59,564 programs, 0 unlisted) and `b307-rerun3.log` (3a81107dc: the two changed case files, 1,078 programs, 0 differ); whole once more on 3a81107dc: 31 passed, 59,568 programs (`whole-3a81107dc4.log`) |
| `coverage_of_java_is_that_of_run`: that IBM program | the same panic | `reds-on-the-tip.log` (tip): that program and CALLS-1906 to 1908; whole in `b307-rerun2.log` (5410057e6) |
| `cobaltite-runtime --lib`: `free_after_a_moment` | not looked at here; passed twice since | `reds-on-the-tip.log` (tip), `b307-rerun1.log` |
| `two_runs_sequences`: 2 sequences of three Java runs | not looked at here; passed since | `b307-rerun1.log` (324ff981c): 3 of 3 |

`b307-rerun2.log` (three_ways whole, results of run, coverage of Java: green) and `b307-rerun3.log` (Java crate whole: green) ended after the first writing of this page; both gave a wrong package for `design_cases`, which `b307-rerun5.log` has.

**One more red, on 3a81107dc itself:** `call_cases table_and_cases` (`whole-3a81107dc4.log`), as the programs of CALLS-1907 were in the wrong file. Corrected in e7c51a709: 16 of 16 (`b307-rerun5.log`, `guide-e7c51a7099.log`). Behind it 29a360b0d changes only `three_ways/results.tsv` and the ledger; with that new list no test ran here.

## Cases

| Case | Result |
| --- | --- |
| 303 to 331, 340 to 342 | 302 ways, 302 equal; GnuCOBOL beside cobc 3.2 on the same machine |
| 311 | own and after equal (defect 1 corrected); a name of a file is refused, not yet, with its words, also with the phrase |
| 332 | 10 of 10 equal, debugging lines counted with the clause alone |
| 333 | equal: the finding goes and comes back with the clause |
| 334 | green in the full test: each guide test which the case names (`m1/raw`), `guide_program_names` 11, `guide_directives` 31, `guide_chains` 1. The guide changed after it: `b307-final-precheck.log` (tip, text and rules) and `b307-rerun5.log` (e7c51a709: lint, check_for, graph, graph_cases, call_cases, table_cases, arithmetic, data and file cases, design_cases; all green), and `guide-e7c51a7099.log`: `docs_contents`, `manual_pages`, `guide_program_names` 11, `guide_directives` 31, `guide_chains` 1, `debugging_lines` 17, `cics_cases` 5, `dli_cases` 10, the 29 guide tests of `file_cases` and that of cobaltite-rules |
| 335 | `docs_contents` 3, `manual_pages` 3, `design_cases` 5 green in the full test, text and rules again on the tip (`b307-final-precheck.log`, `PRECHECK_EXIT=0`, without tests). By reading on the tip, en, zh and ja: `calls.md` has the refusal of CHAIN, `program-names.md` says "not yet" of it, `json.md` has `check.calls.parameter`, `unspecified-behaviour.md` the five new points. The other pages of the case were checked by the docs review of the delivery (65f29cdc0), not again here |
| 336 | `join_check=ok` and `unspecified` (2, 23, 26) in the full test. On the tip: one arm in `selection.rs` with both files, no doubled row in nine tables, `OWP-083` is that of T1253. No test function of a branch is lost but `moves_to_comp_5_with_trunc_acu_refused_...`, which T1254 takes away; what is missing of `t1256-usage` is of tasks outside this delivery |
| 337 | 34 of the listed programs changed against 306, all expected: 27 refused to 0 (25 generated programs of GnuCOBOL with COMP-5, `debugging_lines` of IBM, `mdr-502`), 6 of 0 to 0 (GnuCOBOL, floating point, cut binary items, NUM-731), `mdr-487` with other words. No MF or IBM program has another output |
| 338 | full test: golden 510 + 459 + 2, 0 differ; NIST in Java 384, 387, 386 the same and 0 different, compiled 392, 403, 403, as in 306; Oracle 64 + 32, PL/SQL 146, MQ 19 + 8. NIST in Java again after the last changes of Java, on e7c51a709: 384, 387, 386 the same, 0 different (`nist-java-e7c51a7099.log`). `three_ways`: see above |
| 339 | `check`, CPU seconds, 306 against the tip on the same machine: 45,505 lines 16.6 to 16.7 against 16.6; 1,000 methods 5.6 to 5.7 against 5.7. No difference (`time.log`) |

## Expected otherwise

- 337: the words of refusals of HITACHI, FUJITSU and the like were expected to change with the new rules. They do not. No defect: the list has them as in 306.
- ODBC did not run, as the plan says: no file of SQL through ODBC changed in the delivery.
