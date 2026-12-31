# B308: results of the integration test

Tip b6f2691c66 (`batch308`): behind e7adb9f6de two commits for the speed and the row CHK-169; 11a1bf9f16 (`run`, in `cobaltite-interp`) and 9ccbcf715c (compiled programs, T1396, in `cobaltite-llvm` and `cobaltite-native`). Machines: pool, 32 cores unless told. Logs: `~/.cobaltite/logs/`. Product code is the same from 6433c349e0 up to e7adb9f6de: between them stand the docs commit e5f8b35476, two lines of `three_ways/differences.tsv` (5fd30de2cf) and the list `three_ways/results.tsv` (e7adb9f6de).

**The full test pm-20270101-000121 is not green** (`pm_green=no`; 6433c349e0, tree 5865333c50). No test of the product failed in it. What was red, and where it is green now:

| Red in the full test | Cause | Green in |
| --- | --- | --- |
| `three_ways`, machine 3 | Two lines of `differences.tsv` for differences which are gone: `undefined-call-returning-none-ibm.cbl#e90ff48a`, `undefined-call-returning-none-using-ibm.cbl#2e61be1c`. T1125 corrected them in Java (UKC-128). All else of the whole run was right: 62,581 programs | lines taken out in 5fd30de2cf; `b308-three-ways-3.log` (tip): both and the changed programs below, 88 programs, 0 differ. The whole was not run again |
| 12 binaries, machine 4, killed after 900 s without a failure: `arithmetic_cases`, `call_cases`, `compile`, `data_cases`, `directive_cases`, `evaluate_when`, `file_cases`, `opentp1`, `policy_of_file`, `program_address` (cli), `pcw` (interp), `sql` (java) | Load (540): they ran beside each other | `b308-reruns-2.log` (tip), one after the other: 23, 16, 70, 58, 8, 14, 42, 124, 33, 26, 5, 559 = 978 passed, 0 failed |

Debug tests in all: 7003 in the full test and these 978 = **7981 passed**, 0 failed but `three_ways` as told (307: 7879).

**Red in the reruns, by the call and not by the product:** `three_ways` and `results_of_run` in `b308-reruns-2.log`. The call had `COBALTITE_GOLDEN=full` and `COBALTITE_THREE_WAYS` together, which the tests refuse (`three_ways.rs:554`, `:670`). Without the first both are green (`b308-three-ways-3.log`).

**A lost log:** the first rerun of the 12 binaries ended with its machine (Spot, 01:23), and its log was overwritten by the next start. Nothing here rests on it.

## Rest of the full test

| Part | Result |
| --- | --- |
| Gate, check, clippy, oldest Rust | green, 0 warnings |
| Golden full | 510 + 459 + 2 files, 0 differ |
| NIST in Java | IBM 384, GC 387, ISO 1985 386 the same, 0 different: as 307 |
| NIST compiled | IBM 392, GC 403, ISO 1985 403: as 307 |
| Oracle | 64 + 32 of `oracle`, 9 settings, 9 Shift_JIS; PL/SQL 146 + 14; 0 failed |
| MQ with a queue manager | 20 + 8 |
| Coverage of Java, whole | green (1,392 s) |
| Results of run, whole | 59,656 programs, every change told by a commit (`b308-results-judged.log`); on the tip 0 changed against the new list (precheck, `b308-reruns-2.log`) |
| Skipped | ODBC (run apart, below), GUI without `node_modules` (7), NIST Java in the debug lane (has a lane of its own) |

## Beside the full test

| Suite | Result | Log |
| --- | --- | --- |
| Integration cases, `WITH=T1125` | 238 of 238 ways equal; 370: 216 of 216 runs; 371: 11 of 11; 372 equal | `b308-it.log` (6433c349e0, 16 cores) |
| `two_runs`, `two_runs_sequences` | 170 + 3 passed. **Not alone as planned:** load 28 of 48 at the start, and until 00:21 a run of random programs beside it (all but the last 2 of 8 minutes) | `b308-two-runs.log` (6433c349e0, 16 cores) |
| ODBC with PostgreSQL | 99 of `sql`, 37 unit tests | `b308-odbc.log` (6433c349e0, 16 cores) |
| Guide and docs | guide tests 287, `cobaltite-rules` 447, 0 failed | `b308-reruns-2.log` (tip) |
| `precheck.sh --no-tests --batch main` | ok: commit, text, check, clippy, rules, results | `b308-reruns-2.log` (tip) |
| Random programs of Java, 60 of each kind, seeds 1 and 3001 | Red in `keyed`, `data`, `control`: the same programs with the same words on main (526ab1dd0a). T1334, T1371, T1381; no fault of 308. With 8 of each kind, as in the full test, green | `b308-tables5.log`, `b308-random-base.log` |

## Case 375: results of run against 307

**11 programs changed, not 6 at most as planned.** All are told and have a cause in one task; none is of the join.

- **9: `keyed_and_sorted.rs::records_longer_than_the_area`** (T0702: a second SELECT with another record length is not opened). The plan counted this test once for each dialect. The list has three texts of it, each with GC, IBM and ISO 1985; that they are the same nine as in the list of 307 is read from the hashes. IBM and ISO 1985: 0 to 0 with 39 in the output; GC: 0 to 3, the run ends.
- **1: `user_function_cases.rs::places_not_yet`** (T1144): refused with other words.
- **1: `looks.rs::looks_at_new_memory`** (T1125): stopped to 0.

`b308-between.log`; the 0 to 0 are those six and no others.

## On the tip, after the two commits for the speed

On 9ccbcf715c unless told; behind it b6f2691c66 changes one row and one case.

| Part | Result | Log |
| --- | --- | --- |
| `three_ways` whole, `COBALTITE_GOLDEN=full`, alone on its machine | 35 passed, 0 failed; 62,581 programs, each of the 2,646 differences has its line; `results_of_run`: 59,659 programs, 0 changed | `b308-final-ways-a.log` |
| `two_runs`, `two_runs_sequences`, `compile`, tables, crates native and llvm, interp, Java | **1 red:** `file_cases::rows_of_checks_have_their_programs`. T1396 marked CHK-169 `java read` and `ok`; Java stops there with other words, which is `wrong` in the program and `yes`, `defect` in the table. Corrected in b6f2691c66, and green there: `file_cases` 42, `design_cases` 5 (`b308-row-a.log`). All else green, 1,866 passed | `b308-final-suites-a.log` |
| NIST compiled, full | IBM 392, GC 403, ISO 1985 403: as 307 | `b308-final-nist-a.log` |
| `precheck.sh --no-tests --batch main` | ok, six steps; on b6f2691c66 its text step | `b308-final-nist-a.log` |
| NIST in Java, full (b6f2691c66) | IBM 384, GC 387, ISO 1985 386 the same, 0 different: as 307 | `b308-nist-java-mq-a.log` |
| MQ with a queue manager (b6f2691c66) | 20 + 8 | `b308-nist-java-mq-a.log` |
| Integration cases, `WITH=T1125` (b6f2691c66) | 238 of 238 ways equal; 370: 216 of 216 runs; 371: 11 of 11; 372 equal | `b308-it-2.log` |
| ODBC with PostgreSQL (b6f2691c66) | 99 of `sql`, 37 unit tests | `b308-odbc-2-a.log` |

`three_ways/results.tsv` does not have the three programs of CHK-169 to 171 yet: no fault for precheck.

## Time (T1125), 307 against 308

**Every row is within the bound of 5 %.** The one which was over it, compiled programs where bytes are not known, is +2.8 % where both versions are built at paths of the same length. The +5.8 % of the table below and the +7.9 % of release builds were measured with builds at paths of different lengths.

**The row which was open, measured by the engineer of T1396:** release builds, AMD EPYC 7R13 (i-0ea782059215011b4) with nothing beside it, nine rounds, CPU seconds (`equal-paths-amd.log`):

| Builds | 307 | 308 at 9ccbcf715c | Difference |
| --- | --- | --- | --- |
| Paths of one length | 3.139 | 3.228 | **+2.8 %** |
| The same, with functions and blocks aligned | 3.110 | 3.124 | +0.4 % |
| Instructions for 100,000 rounds (callgrind) | 1,761.2 million | 1,765.3 million | +0.23 % |
| Before that: release, paths of different lengths (`release-9ccbcf715c.log`) | 2.984 | 3.219 | +7.9 % |

- **What it says:** the program does practically the same work, +0.23 % of instructions. What was measured beyond that goes with where the code comes to lie in the binary. That the length of the paths alone moves it is concluded from these runs, not tried by itself.
- **The table below has the same flaw:** `cmd.txt` builds 307 in `~/t/w307` and 308 in `~/src`. Its other rows were within the bound all the same. A later measurement has to build both at paths of one length.
- **Not used: the same on Intel** (Xeon 8488C, `equal-paths-intel-not-used.log`). The machine was shared (load 14 at the start), and one version needed between 2.3 and 5.4 s. Its counts of instructions are those of AMD: +0.23 %.

**All rows, measured here.** Main before the delivery (526ab1dd0a) against 9ccbcf715c, i-0f5d20661764f06d5 (c6i.8xlarge). Medians of 9 rounds, CPU seconds of the process:

| What | 307 | 308 at 9ccbcf715c | Difference | At 11a1bf9f16 | At e7adb9f6de |
| --- | --- | --- | --- | --- | --- |
| `check` of 45,505 lines (the source of 339) | 17.018 | 17.052 | +0.2 % | +0.4 % | +0.1 % |
| Loop with moves, `run` | 3.354 | 3.436 | +2.5 % | +2.9 % | +6.1 % |
| The same, compiled | 3.213 | 3.236 | +0.7 % | -2.3 % | +0.6 % |
| The same, Java | 2.870 | 2.850 | -0.7 % | +0.5 % | -0.4 % |
| Loop on new memory, `run` | 2.640 | 2.203 | -16.5 % | -14.6 % | +9.1 % |
| The same, compiled | 3.197 | 3.383 | +5.8 %, see above | +12.5 % | +14.5 % |
| The same, Java | 2.983 | 2.981 | -0.1 % | 0.0 % | no result |

- The load was 1.0 to 1.3 after each row. Until 19:04 UTC a run of the author of T1396 was beside it, which is within the row of `check`.
- **The row over the bound once more, 25 rounds:** 3.243 against 3.383, +4.3 %. Not clean: something ran beside it (load 3.2), most in the first seven rounds. Without these seven: 3.208 against 3.380, +5.3 %.
- Differences of 2 to 3 % between two measurements of the same code occur (the compiled loop with known bytes).

Both versions gave the same output in every round.

- **Script:** `it/logs/B308-it/time/time308.py <old folder> <new folder> [rounds]`; each folder has `cobaltite` and `libcobaltite_native.a`. `cmd.txt` beside it builds both versions side by side on a machine and starts it: copy the script to `it308/` in the worktree, then `pool-run.sh <machine> <worktree> "$(cat cmd.txt)"`. Logs: `time-9ccbcf715c.log`, `time-9ccbcf715c-one-row.log`, `time-11a1bf9f16.log`, `time-e7adb9f6de.log`.
- **On the machine nothing stays:** the binaries are in `/tmp/v307` and `/tmp/v308`, the programs in `/tmp/time308-*`, and all are deleted at the end. The texts of the programs are in the script.
- **Order:** the two versions alternate and change places each round; one round before does not count; it begins at a load below 2. The number of rounds of the loop is chosen so that 307 needs about 3 s, and is the same for both.
- **`PLAIN`:** 100 elements in an inner loop: `MOVE A(I) TO B(I)`, a number to DISPLAY and on to COMP-3, a MOVE with reference modification on both sides, `ADD`. All bytes are known.
- **`NEWMEM`:** as `TURN` of `other-results.md`: memory of `CBL_ALLOC_MEM` whose last element never gets a value, so that bytes are not known all the time; four MOVEs and an `ADD`. Not in the plan, added as T1125 works there.
- `compile` and `java` with their defaults (no `--optimize`); Java with `-XX:+UseSerialGC`.



## Join checks

After each merge, green: T0702 (3256 tests), T1217 with T1298 (2903, and 3319 for what had not started), T1140 (4230), T1144 (4261), T1280 (4261). After sticky, T1125 and main: 2913 passed, 74 binaries not started; the full test has them on the same tree.

Join faults, each in a commit of its own or in the merge: a new value `Mapping::AsWritten` in the match of `one_writer` (432f588eb9); version 58 of compiled programs, as `Shape` has other fields (b20a787e88); the programs of FIL003 say what `run` does (4ae8c15add); CALLS-1199 is of the graph alone (3249868d48).

## Not run

- Golden, Oracle and PL/SQL after 6433c349e0 on the tree of 308 itself. The full test of 309, pm-20270101-034203 (4a837c29aa, tree d4d4ac57ce: 308 at 11a1bf9f16, with the speed of `run`, and the tasks of 309), had them green: golden 510 + 459 + 2 files, 0 differ; Oracle 64 + 32, 9 and 9; PL/SQL 146 + 14; also NIST in Java 384, 387, 386 the same, and MQ 20 + 8. It does not have 9ccbcf715c, which changes compiled programs alone. That test as a whole is not green (`pm_green=no`), for machines 1 and 4.
- `two_runs` alone on a machine.
- Windows: after the push, on GitHub. T0702 was never tried there. Precheck names `three_ways.rs:829`, which searches for `\n` in a file of the repository: a checkout with CR LF can fail there.
