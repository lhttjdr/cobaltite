# B310: results before the full test

Tip e2476ef2b1 (batch310, `/home/demo/Workspaces/koopa-rs-b310`): all members, and batch309 at 1ebe5d60ae. Logs: `it/logs/B310-it/tip/`.

| What | Result | Tree |
| --- | --- | --- |
| Join of the 11 branches, one commit each; names of tests and row ids compared with both sides | the union, nothing lost or twice | 2614fa327b |
| `cargo check --workspace --tests` | 0 warnings | e2476ef2b1 |
| Join check since main | 7364 passed in 327 binaries, 1 failed: `check_for`, a CHAIN of a missing program expected 3 and T1279 gives 255. Corrected in 28437ed873 and green | 45ab20848f with the statuses of 28437ed873 |
| cobaltite-semantics (`forms`, `uses`) and cobaltite-llvm whole; `data_cases`, `call_cases`, `file_cases`, `own_grammar`, `check_for`, `compile`, `graph`, `graph_cases`, `graph_warnings`, `file_names`, `exit_status`, `library_routines`, `conditions`, `source_cases`, `with_data` | green | e2476ef2b1 |
| Cases, `WITH=T1331,T1369` | 482 of 482 | e2476ef2b1 |
| 422 again (T1309 with the speed work of 308) | 7 of 7 | e2476ef2b1 |
| 457, the cases of 308 | 245 of 245 | e2476ef2b1 |
| 458, results of run | 3366 changed, the bound; each has its task | e2476ef2b1 |
| `docs_contents`, `manual_pages`, `design_cases` | green | e2476ef2b1 |
| `precheck.sh --no-tests --batch main`; results of run the same program by program as on the trial tree | exit 0 | e2476ef2b1 |
| Docs check (a0220dd039) joined in 6dfe397609, and MDN-089 (5 programs, run, compiled, Java) | `directive_cases` with the 5, `exit_status`, `guide_copybooks`, `json`, `hitachi_cases`, `design_cases`, `docs_contents`, `manual_pages` green | e438ac095a |

## Under way since 07:26

Tip 6445da55d4 (tree 3fca084778): with 97e809d4dc, a3c8c3daec and batch309 at 02df8d5eb8. On 5556623b67, whose files outside `.claude` are the same: 0 warnings; cobaltite-semantics whole, `semantics`, `check_for`, `graph`, `graph_cases`, `graph_warnings`, `own_grammar`, `lint`, `t1268` and the tests of the lists of `three_ways` green.

| Run | Machine | Log |
| --- | --- | --- |
| `full310.sh`, plan of 3 machines | i-09cfdb7d08800584a is machine 1; 2 more after the gate | `~/.cobaltite/logs/pm-20270101-072449/summary.txt` |
| `beside310.sh` | i-020bc103dc1d38239 | `~/.cobaltite/logs/b310-beside.out`, `.log` |
| `speed310.sh` | i-08d46d7362ed08d64, from 07:27, behind the run of 309 there | `~/.cobaltite/logs/b310-speed.out`, `.log` |

- The first start of `speed310.sh` (07:14) and of `beside310.sh` (07:19) were stopped and count for nothing: they met on i-08d46d7362ed08d64, where 309 measured too. **The measurement of 309 there (task `b309speed`) was disturbed from 07:14 to about 07:25.**

## Reds of 08:06

Full test `pm-20270101-072449`, tree 3fca084778, `pm_green=no`: `three_ways` (machine 3), and six binaries killed after 1500 s (machine 1). Green: all other binaries, Oracle, PL/SQL, settings, SJIS, MQ, golden full (510 + 459 + 2, 0 differ), NIST in Java (384, 387, 386 the same, 0 different) and compiled, coverage of Java, `results_of_run`.

**`three_ways`: 48 lines, 31 programs, all of Micro Focus, all where one way has 255 since T1279 and another 3.**

| Real? | Programs | What | Owner |
| --- | --- | --- | --- |
| **Real, code** | 13: 9 `generated::MF unstring …`, 2 of `dataflow.rs::way_of_an_argument_into_a_program`, 2 of `forbidden.rs::statements_which_could_change_a_constant` | UNSTRING of characters which are no number into a number: `run` says `V cannot get "A", which is not a number`, 3 (`runtime/src/strings.rs:275`, without the constructor of a run-time error), and compiled does as `run`; Java says `error 163`, 255 (`Cobol.java:5364`) | T1279: the design has error 163 as a run-time error, but does not name this place. To decide there: the constructor in `strings.rs`, or 3 in Java; a row in `exit-status.tsv` |
| List only | 17 (and the 17 lines "does not differ any more"): 13 of `names_in_items.rs`, 3 of `name_letters.rs`, 1 of `refused_when_run.rs` | Known differences of `differences.tsv`: Java stops at the CALL with what it does not do yet, 3; `run` goes on to an item beyond its argument, now 255. Both numbers are right by the design; the line needs `status` in its kind | the join |
| List only | 1 of `first_without_parameters.rs`, #ad3d649e | Known cause of its neighbours (`differences.tsv`, 143 to 148): compiled reads each item before it computes, so it ends with 255 for the missing parameter, `run` with 3 at the division | the join |

**Decided (PM, 08:12):** 255 is right for UNSTRING; `run` and compiled follow Java. The fix comes on `b310-exit163`, with a search for other places of the kind.

**Then:** join `b310-exit163`, and `programs/after310.sh <a machine of its own, 32 cores>`: check, runtime and native, exit_status, call, file and strings cases, the Java crate whole, `three_ways` whole. 67 633 programs were in that of 309. Log `~/.cobaltite/logs/b310-after.log`.

**Killed for time**, again on quiet machines: `arithmetic_cases` 25 green in 407 s, `file_cases` 45 green in 681 s; `from_moves`, `into_moves` run on i-020bc103dc1d38239 (`~/.cobaltite/scratch-moved/b310/killed.log`; its `mf_record_locks` names the wrong crate and does not count), `mf_record_locks` and `sql` of the Java crate on i-02bb2d3df670dd040 (`killed2.log`).

**Joined since:** c7467a71b5 (FILES-1529) in 350ae97073. The 18 lines of `differences.tsv`: 07ad625399, tried with their 18 programs in the three ways, green.

**Speed so far:** `check` +0.5 %. `analyze` takes about 2.5 minutes a run, so this part takes about 50 minutes; at 08:11 a rerun of mine was on that machine for half a minute.

## Full test: how it starts

All in `it/logs/B310-it/programs/`. Before: join the tips of `b310-docs` and `batch309`. `full310.sh --try` tells what is missing and starts nothing; it passed on e2476ef2b1, where `b310-docs` had no commit of its own.

1. `full310.sh`: the checks, then `pool-merge.sh`; log `~/.cobaltite/logs/pm-latest/summary.txt`.
2. At the same time `beside310.sh <machine>`, about 30 minutes; log `b310-beside.log`.
3. At the same time `speed310.sh <machine>`, on a machine with nothing else on it; log `b310-speed.log`.

## What `pool-merge.sh` does not run

| Row | Command, in the worktree, by the script | Expected | State |
| --- | --- | --- | --- |
| Cases of 310 | `WITH=T1331,T1369 bash it310/go.sh` (beside310) | 482 of 482 | green on e2476ef2b1; again on the last tip |
| 457, the cases of 308 (428 in B309) | `WITH=T1135,T1125 bash it308/go.sh` (beside310) | 245 of 245 | the same |
| 458, results of run | `bash it310/results.sh`, then `explained.py` and `by_rule.py` (beside310) | 3366, and 1 left, that of T1323 | the same |
| ODBC | `bash tools/odbc-test.sh --no-fail-fast` (beside310); "Skipped" counts as red | 309 had 37 and 99 | not run |
| ArcadeDB | `bash tools/arcadedb-test.sh --no-fail-fast` (beside310) | 309 had 137 | not run |
| `random` of the Java crate | `COBALTITE_SEED=<n> cargo test --locked --no-fail-fast -p cobaltite-java --test random`, n = 3100101, 3100201, 3100301, 3100401, 3100501 (beside310) | green, but for the minus sign of a zero in `data`, which waits for T1371 | not run |
| The seeds of 309 which were red | the same with 3090201 and 3090501: `keyed` green by T1334 (beside310) | green | not run |
| Speed against 308: check, analyze, run, compiled, Java, nine rounds, both builds at paths of one length | speed310 | not more than 5 % slower | not run |
| `two_runs`, `two_runs_sequences` alone on a machine | speed310, behind the speed | 309 had 170 and 3 | not run |
| Windows | GitHub, after the push | 32 as the exit status | after the push |
| 455, 456: guide tests and generated lists | in the full test; `precheck` and the join check had them | green | green on e2476ef2b1 or before the tip of 309 |
| Oracle, MQ, golden full, NIST, `three_ways` whole, coverage of Java | the full test itself | | |

The speed against 307 is that of 309: `check` 5.4 % slower there, for which a correction is on its way.
