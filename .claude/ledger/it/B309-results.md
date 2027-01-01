# B309: results before the full test

<!-- full -->
## Result for the review

**Tip 0a5fa4d6bd** (batch309, with main f23bb0941e, which has 308; main brought the ledger alone). It is 02df8d5eb8 with the new list of run results, a file which only `results_of_run` reads. No test is red on it. Each red on a tree before it is named below with the commit which corrected it. The full test itself was `pm_green=no`; what made it so is corrected or was run beside it.

| Tree | What changed since the one above | What ran on it |
| --- | --- | --- |
| 4a837c29aa, tree d4d4ac57ce | | the full test, below |
| 80143dfc48 | 9ccbcf715c: compiled programs (llvm, native), CHK cases | three_ways whole, compile, NIST compiled, call_cases, file_cases, llvm, native |
| 1ebe5d60ae | b6f2691c66: one case row; 5bba4c42af: uses.rs; a word in a row | check of the workspace, 61 binaries with 2084 tests, two_runs alone |
| a3c8c3daec | a line of `three_ways.rs` for CR LF | its 2 tests |
| 02df8d5eb8 | main (ledger); 97e809d4dc: uses.rs, lib.rs of cobaltite-semantics | 46 binaries with 841 tests, 0 failed (`touched-02df8d5eb8.log`): cobaltite-semantics whole with `forms` 14 and `uses` 54, own_grammar, reads, graph, graph_cases, lint, check_for, the crates lint and graph; ids of coverage and graph (31221 of 57413 programs); precheck, see below; the cases of 309, **271 of 271 ways equal**, and the Oracle programs with the database, compiled and in Java, 12 of 12 tests (`cases-and-oracle-02df8d5eb8.log`) |
| 0a5fa4d6bd | `three_ways/results.tsv`, made by the precheck on 02df8d5eb8 (sha256 19f38223…) | text step of the precheck |

**Not run again after 9ccbcf715c** (compiled programs): PL/SQL alone, MQ, golden, NIST in Java, coverage of Java, ODBC, ArcadeDB. None of them runs compiled COBOL but MQ. ODBC and ArcadeDB ran on 5b6f5456da.

**Precheck** `--no-tests --batch` against main: green to its end, exit code 0 (`precheck-02df8d5eb8.log`): commit, text, check, clippy, rules, results. Every changed result is told, those of the CHK cases too.

## Full test pm-20270101-034203

Tree d4d4ac57ce (4a837c29aa, with 11a1bf9f16). Ended 04:21: `pm_green=no`, for `own_grammar`, for machine 4, which got no Spot machine (its lane ran beside it on i-0c481a7f32b22decf, log `~/.cobaltite/logs/b309-lane4`), and for the 4 CHK results which no commit told.

| Lane | Result |
| --- | --- |
| Gate | green, 715 tests |
| debug 1/2 (machine 1) | 119 of 119 binaries and the doctests ended, none killed. **1 red: `own_grammar`**, T1268: marks of a user's grammar have no effect (41bffc8aba) |
| debug 2/2 (beside it) | 250 of 250 binaries started, 4288 tests passed, 0 failed, **8 killed after 900 s at a load of 610**: `into_moves`, `from_moves`, `call_cases`, `file_cases`, `mf_record_locks`, `usage_bytes`, `descriptions`, `sql` of the Java crate. Run again there on the same tree, two at a time, without that limit: **all 8 green** |
| three_ways whole (machine 3) | green, 67633 programs, 34 tests |
| Oracle, PL/SQL, settings, SJIS | green on both machines |
| Golden full | green, 510 + 459 + 2 files, 0 differ |
| NIST | Java 386, 387, 384 the same, 0 different; compiled green |
| MQ | green, 20 + 8 |
| Coverage of Java (machine 2) | green |

- **Alone or two at a time** (log `b309-lane4/rerun`): `forms` 90 s alone, so it is no fault of its own (816 s on machine 1 came from the load); `into_moves` 291 s, `from_moves` 321 s, `descriptions` 280 s, `file_cases` 249 s, `call_cases` 195 s, `sql` 120 s, `usage_bytes` 75 s, `mf_record_locks` 73 s.
- **So on tree d4d4ac57ce every binary has a result, and `own_grammar` is the only red.**
- **Joined behind the full test:** 9ccbcf715c (80143dfc48), 0 warnings. Its message has the `Changed-results` line for CHK-139, 140, 143a, 143b; with it all 286 changed results are told.
- **Joined since:** b6f2691c66 (CHK-169) and 5bba4c42af (T1268, the marks of a user's grammar), then one word in DFL-1119. Tip 1ebe5d60ae.
- **On 80143dfc48** (`touched-80143dfc48.log`): three_ways whole 34 green, NIST compiled 403, 392, 403 programs as before, compile 70, call_cases 17, llvm and native green. file_cases 1 red, the row of CHK-169, corrected by b6f2691c66. Behind this tree only the analysis of uses, one case row, a design row and tests changed.
- **On the tip 1ebe5d60ae** (`touched-1ebe5d60ae.log`): check of the workspace without an error; 61 binaries, all green: cobaltite-semantics whole (`forms`, `uses`), own_grammar, reads, graph, lint, file_cases, call_cases, from_moves, into_moves, usage_bytes, descriptions, sql, mf_record_locks, the crates lint, graph, llvm, native, and the docs tests.
- **`two_runs` (170) and `two_runs_sequences` (3), alone on a machine:** green (`speed-1ebe5d60ae.log`).

### Speed: 307 (526ab1dd0a) against 1ebe5d60ae, paths of one length, 9 rounds, alone, load 1.2 to 2.0

| What | 307 | 309 | Difference |
| --- | --- | --- | --- |
| **`check` of 45,505 lines** | 16.168 | 17.045 | +5.4 %, **before the correction**, see below |
| Loop with moves: `run`, compiled, Java | 3.341, 3.163, 2.554 | 3.384, 3.163, 2.576 | +1.3 %, 0.0 %, +0.8 % |
| Loop on new memory: `run`, compiled, Java | 2.629, 3.214, 2.660 | 2.242, 3.159, 2.632 | -14.7 %, -1.7 %, -1.1 % |

Instructions for 100,000 rounds, compiled: 1,678.2 and 1,677.2 million; on new memory 2,326.2 and 2,325.1 million. 308 had +0.2 % for `check`, so a member of 309 brings the rest.

**It was no layout: T1268 made `check` execute 5.0 % more instructions** (callgrind, a cut of 9,000 lines of the same source, `check-instructions.log`):

| Tree | Million instructions | Against the one before |
| --- | --- | --- |
| 307 (526ab1dd0a) | 27,195 | |
| 308 (b6f2691c66) | 27,371 | +0.6 % |
| with T1178 (a7a6a3fab5) | 27,600 | +0.8 % |
| with T1156, T1276, T1318 (88bceb1b8a) | 27,598 | 0.0 % |
| with T1316 (fe42fcdb49) | 27,616 | +0.1 % |
| with T1277, t1156-chk (0a86b7730b) | 27,616 | 0.0 % |
| **with T1268 (1433704a5f)** | **29,001** | **+5.0 %** |
| 1ebe5d60ae | 29,011 | 0.0 % |

- 1ebe5d60ae against 308: +6.0 %; against 307: +6.7 %.
- **The function is `place` in `crates/cobaltite-semantics/src/uses.rs`**: 1,342 million, where the old `decided` took 161. That is 1,181 of the 1,384 million of the step. `access` calls it for each name.
- By reading, it works out everything before `by_place` asks for it: the rules, words and phrase as new `String`s, the facts as a `BTreeSet`, `measures`, and the keywords of the statement. `by_place` itself takes only 85 million.
- **Corrected by 97e809d4dc** (review passed), measured on 02df8d5eb8 (`check-instructions-02df8d5eb8.log`): **27,623 million, +0.9 % against 308 and +1.6 % against 307**. The share of T1268 is 0.02 % now.
- **The judgement rests on these counts, as other processes do not change them: within the bound of 5 %.**
- Rounds of nine beside it, 307, 308 and the tip in turn (`check-speed-02df8d5eb8.log`, 07:19 to 07:27): **disturbed** by a speed test of 310 on the same machine until about 07:25, so the medians (16.27, 16.32, 16.51 s) do not count. Only rounds 8 and 9 began after that: 16.15 and 16.29, 16.28 and 16.19, 16.47 and 16.43 s. That fits the counts, but two rounds prove nothing alone.
- `check` tells the same for that source with 308 and with the tip.

## Before the full test
<!-- /full -->

Tip cff06291ed (batch309, `/home/demo/Workspaces/koopa-rs-b309`), 2027-01-01 03:10. Logs: `it/logs/B309-it/tip/`, each named by the commit it ran on.

Behind 68ceb17f0b no product code changed: docs and design (89e3fa0ec4), the Java option in `t1268.rs` (f0d4be5df6), three cases of CALLS-1855 (5b6f5456da), files of `hostbehind` (cff06291ed).

| What | Result | Tree |
| --- | --- | --- |
| Join check since 88bceb1b8a | 5720 passed in 293 binaries, no test failed. It ended red for the note below | 131bec4a39 |
| Join check since 131bec4a39 | 5153 passed in 272 binaries, 1 failed: `every_jvm_is_started_without_a_performance_file`, for `t1268.rs`. Corrected in f0d4be5df6 and green, `t1268` 49 of 49 | 68ceb17f0b |
| `file_cases` whole, with CHK-139, 140, 143a, 143b, 145 | 43 of 43 | 68ceb17f0b |
| `docs_contents`, `manual_pages`, `design_cases` | 3, 3, 5 green | 5b6f5456da |
| `guide_program_names`, `contained_calls`, `rules`, `hitachi_cases` | green | 89e3fa0ec4 |
| `name_letters`, `source_cases` | green | 5b6f5456da |
| Cases of 309, four groups | 271 of 271 ways equal | 68ceb17f0b, 5b6f5456da |
| COV-016, full | green: 31215 of 57403 programs compared | 68ceb17f0b |
| 408, Oracle | `hostbehind-mf`, `-ibm`, `hostjust49` with the database and in Java: green with all 159 programs (12 tests). The first run was red: the answers and the note of `run` were missing beside `hostbehind`; the bytes were right | the files of cff06291ed |
| 428, cases of 308 (`WITH=T1125`) | 236 of 238 ways equal; 370, 371, 372 equal. The two are 368 r and c: `run.program-names` is not assumed any more, as row 428 says (T1150) | 5b6f5456da |
| 429, results of run | 286 programs: T1156 192, T1150 82, T1276 4, and 8 which no log explains: CHK-139, 140, 143a, 143b and the 4 of T1268. The ninth, CHK-145, is 1 gone and 1 new, as t1156-chk changed its text. No tenth | 68ceb17f0b |
| ODBC | 37 and 99 green | 5b6f5456da |
| ArcadeDB (format 29) | 137 green | 5b6f5456da |
| `random` of the Java crate, new seeds | seeds 3090301 and 3090401 green; **red: 3090101 `data` (F3090106), 3090201 and 3090501 `keyed` (F3090208, F3090502)**, all GnuCOBOL | 5b6f5456da |

- **The red ones of `random` are not new**: 308 (e7adb9f6de) gives the same three with the same output. `keyed` 3090201 and 3090501 are green on t1334 (9f0bdd860d), so T1334 corrects them in 310. `data` 3090101, the minus sign of a zero, is red there too and waits for T1371. Logs: `random-seeds-on-308-…`, `random-seeds-on-t1334-…`. The full test takes seed 1 alone.
- **The join checks also say "no test ran of cobaltite-cli oracle"**: `tests-for.py` names a test of `oracle.rs`, which is empty without the feature. With the feature the test is green.

## What `pool-merge.sh` does not run

| Row | State |
| --- | --- |
| ODBC, ArcadeDB, 428, `random` with new seeds, `it309/go.sh` | done, above |
| Speed against 307 (526ab1dd0a), nine rounds, alone on a machine | **not run**: on the machine of b308 when it is free. `programs/speed309.sh <machine>`; log `~/.cobaltite/logs/b309-speed.log` |
| `two_runs`, `two_runs_sequences` alone on a machine | **not run**; the same script does it after the speed. Under load they are in the full test |
| Windows | after the push |
| Desktop texts | not needed by B309.md |

## What only the full test has

`three_ways` whole, golden full (T1268 changes `Cobol.kg`), NIST in the three ways, coverage of Java, MQ, PL/SQL and the other Oracle suites, and the whole workspace on one tree. `results_of_run` is in it too; its list goes into `three_ways/results.tsv` afterwards.

Start: `programs/full309.sh <the speed commit of 308>`. It refuses unless batch309 has the tip of batch308 with that commit, has what main has outside of `.claude`, and is clean; then it runs the precheck and starts `pool-merge.sh`. Pushed is 308 first, then 309.
