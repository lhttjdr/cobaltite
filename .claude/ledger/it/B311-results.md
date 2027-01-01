# B311: joins and results

State at 09:41, 2027-01-01. **Tip 12c03f7067**, branch batch311, worktree `/home/demo/Workspaces/koopa-rs-b311`, from batch310 at 6445da55d4, with its tip d2e968ad4b and main joined. All members are joined; T1390 goes with 312. The workspace with its tests compiles with 0 warnings at 01745dc71c; the text step and the docs tests are green. No full test before the PM says so.

**Join check** (base 6445da55d4) on 218296dd69, ended 09:11: **red, 5 of 311 binaries**, 6550 tests passed. Left to the full test: golden, three_ways, NIST. Two earlier starts gave nothing: the source could not be unpacked, and a wrong base of mine.

| Red | Task | Cause | State |
| --- | --- | --- | --- |
| `call_cases` `chain_values_cases`: calls-2055, 1 of 192 | T1391 with T1276 (309) | the case expects X"00" behind the first description in WORKING-STORAGE; Micro Focus has spaces there (HRCDRHCDIR2L) | corrected by cf1c9a5a29; green with the same correction |
| `file_cases`: CHK-098, 1 of 1981 | T1232 | Java was marked `wrong`, and holds now: T1232 corrected it | corrected by 7417b23b16; runs now |
| `library_routines_java` `examples_of_the_guide_in_java` | T1285 | the test counts the blocks of `library-routines.md`, and T1285 added some | 7e8003c3d1 finds them by their content; joined, green |
| `source_cases`: no case `source_cases` | the tool, by T1306 | `tests-for.py` takes the name of the changed table `source_cases.json` for the id of a case | no fault of the tree: the suite whole is green, 21 tests. The tool needs a task |
| `arithmetic_cases`: no result | none | cut off after 900 s; the tests shown until then were `ok` | green when run alone |

| Member | Commit | Conflicts, and how they were resolved |
| --- | --- | --- |
| tools (tests-for) | b78cf4f75b | none |
| T1391 | ec46780937 | none |
| T1285 | 67a61fee4 | none |
| T1282 | 299d04eff2 (t1272 up to there) | none |
| T1232 | f0f3e8be67 | none |
| T1306 | 324b211dc0 | none |
| T1339 | 3c7149d9fc | other-results.md in three languages: both sides |
| T1228, T1207 | 687db0733b | 11 files, below |
| T1306, tests | 4b57c47f28 | none |
| b311-passed (T1232 with T1228) | baa2f2e199 | none; four rows of T1232 follow on that branch |
| b311-2055 (T1391 with T1276) | cf1c9a5a29 | none |
| T1282, a test | a1ad1d4535, taken as one commit (9a6c172b5d): below it on t1272 lies d28003bc26 of T1272, which is not in | none |
| T1285, guide and tests | 7e8003c3d1 | other-results.md in three languages, one row each: both sides |
| T1402 | 0e0776ebf8 | none; review running |
| T1228, tests | a53230bb3e | a comment of `file_cases.rs`: both words |
| b311-passed, rows of T1232 | 7417b23b16 | none; code pass running |
| delivery 310, tip | d2e968ad4b | data_cases, its table: both blocks; differences.tsv: two lines as 310 has them, the 30 which T1232 took away stay away |

**T1228 against 308, T1135 and T1232:**

- **Row numbers:** T1228 and 308 both had CHK-169, 170 and 171 for other cases. Those of 308 are on main and stay. T1228's are now **CHK-264, 265a to c, 266a and b**, in the table, the programs and the list in `design/checks-of-operations.md`. No branch had these numbers.
- **`interp/src/lib.rs`:** the kept looks of 308 (`look_before`) stay, without the step which forgot marks: T1228 takes `forgetting` and `forget_changed` away.
- **`Cobol.java`:** `initialized` is gone, as T1228 has it. `passedOver`, `take` and `carry`, which it wrote anew, keep the `checkAddress` which T1135 put there.
- **`java/src/undefined.rs`:** the functions of T1232 for what is behind an argument stay; nothing forgets all marks any more.
- **Pages:** a line is taken from the side which changed it; new sections and rows of both sides stay, in en, zh and ja.
- `VERSION` of compiled programs is 60 (310 has 59).

Names of functions, cases and rows were compared with both sides after each join, over every merge base: none lost, none double.

**On 01745dc71c** (`logs/B311-it/join/after-01745dc71c.log`): library_routines_java 6, library_routines 22, library_byte_files 7, directive_cases MDR-655, chain_values_cases, docs_contents, manual_pages, design_cases: green. On ccd2ed59e0 with the correction of calls-2055: short_record_cases, table_and_cases, source_cases 21, arithmetic_cases: green. **One red is left: CHK-098**, a mark of a row, until the rows of T1232 come.

**Changed results:** 15c3348563 is a commit without a change which tells those of T1339 (54 programs, `user_function_cases.rs`) and T1282 (1, `compile.rs`), which their branches did not tell.

**Against the trial join of `B311.md`, "Found while writing" 1:** the places of code are settled in the same way there and here. The review of a4d28f7137 found one thing more: `Cobol.usedBehind` has to skip marks which are only told (`u.passed`); baa2f2e199 does that.

**To come:** the gate of T1402, the pass of `B311.md`. Then a dry run of `beside311.sh` and `speed311.sh`, and the full test with `programs/full311.sh`, which refuses while the tree is not clean or fewer than 4 places are free.

---

## Continued after the provider change, 2027-01-01 10:44 (merge-tester)

State at 10:52, tip 12c03f7067: clean, compiles (per 09:41 note). T1228 FASTINIT correction `4bf6445d69` on `b311-fastinit` (on top of 12c03f7067) submitted 10:38; rules-reviewer has not logged a pass yet (`gates.tsv` T1228 code). I am polling, and will merge it as one commit "Join T1228: FASTINIT ...", then merge `main` (only ledger and `tools/pm` since batch311's base: checked), then precheck `--no-tests --batch main` on i-02c2adf9610d80acd (reserved b311), and update this file.

- T1402: files of `0e0776ebf8` (35) in batch311: code files equal to `0e0776ebf8`; 10 shared files (data_cases.txt, graph.rs, differences.tsv, data-descriptions.tsv, graph-export README en/zh/ja, compatibility README en/zh/ja) differ only by other members' additions (checked HEAD vs 0e0776ebf8). Awaiting its resubmission and pass; nothing to join.
- T1228 correction check before testing: no Cargo.toml/Cargo.lock change; docs other-results.md in en, zh, ja together; rows CHK-267 to 271 in design/cases/checks-of-operations.tsv (highest CHK-271; no row twice against b311); design/checks-of-operations.md updated; no compatibility README change.
- Machines: i-02c2adf9610d80acd reserved b311 (mine); i-0b0ad6ef0ef50a495 reserved b310speed, i-0b67e7eb23d279fbb and i-080b1e9fad9866f98 in use by other tasks (2 places free of 7 at 10:52). Spend to 10:xx: 40.07 USD of 45; after midnight a new day.
- To come: docs writer on the final tree, beside311.sh (needs a free machine, not the speed one), speed311.sh on the quiet i-02c2adf9610d80acd once b310speed ends (12:55; already reserved b311), full311.sh (needs 4 free places by default, or NEED=3). Ask PM: a second 32-core machine for the full test, since only 2 places are free now.

### 10:56 update

- **T1228 FASTINIT correction `4bf6445d69`: RETURNED by rules-reviewer at 10:54** (5 points: first_element_copy needs Area::Own, not LINKAGE/GLOBAL/EXTERNAL; Java all_uses should use as_moved; Java copyMarks clears unknown marks; translation/java docs in 3 languages miss copyMarks; selfcheck lines wrong). **Not joined.** Author must correct and resubmit; I merge when `gates.tsv` has T1228 pass code for the new commit.
- **main merged into batch311**: 35f35d44c1 "Join main, with the PM service and the ledger, into delivery 311" (from 12c03f7067; main at 4acb87fb6e). `git log batch311..main --name-only | grep -v '^.claude/' | grep -v '^tools/pm/'` is empty.
- T1402: no new submit yet (last gate 10:08 return; author running suites on t1402).
- Waiting on: T1228 pass + join, T1402 resubmit + pass, docs writer on final tree, beside311.sh machine, speed311.sh on quiet b311 machine, full311.sh (needs 4 free places by default / NEED=3; 2 free at 10:52). Ask PM for a second 32-core machine for the full test.

### 11:43 update: T1228 joined

- **T1228 joined**: `f785dda7dc` "Join T1228: FASTINIT copies the FILLER items of a table with the marks of undefined bytes" (parents 35f35d44c1 + 3b7fd24343). Code passed 11:34 and unit passed 11:40 on 3b7fd24343. No conflict; no Cargo.toml/Cargo.lock change; docs other-results.md and translation/java.md in en/zh/ja; rows CHK-267..277 once each (highest CHK-277; rows.py shows no TWICE). batch311 tip f785dda7dc, clean.
- **T1402 verified**: of 0e0776ebf8's 35 files, no source code file differs in batch311; the 10 differing are shared tests/docs/design (data_cases.txt, graph.rs, differences.tsv, data-descriptions.tsv, graph-export README and compatibility README in en/zh/ja) differing by other members' additions; T1402's compatibility rows (8.0/9.0/10.0) are present.
- **b311-docs** exists at /home/demo/Workspaces/koopa-rs-b311-docs, branch b311-docs, at f785dda7dc, clean: docs-writer not committed yet. Join it when it reports.
- **Blocked on a machine**: pool has only i-0b0ad6ef0ef50a495 up (reserved b310speed; used now by T1340x and T1379 pool-runs). Nothing free for the joined tree's compile + tests (file_cases, CHK-267..277, interp/java initialize, table_cases, cobaltite-llvm) nor for precheck --no-tests --batch main. Spend 42.335 USD of 45 (Tokyo day, 11:40): a new day is 00:00 JST.
- **Machines needed for the full test (full311.sh)**: 4 free places (NEED=4 default) or 3 machines with NEED=3; plus one machine for beside311.sh beside it, and a quiet machine for speed311.sh (i-0b0ad6ef0ef50a495 after 12:55 or T1409 done, if the PM frees it). At least one 32-core machine now for the joined-tree tests and precheck.

### 11:55 docs check

- **docs check done: `1b8cf9a463`** on `b311-docs` (cut from f785dda7dc), join it. 18 doc files, en/zh/ja together; local-run docs green (design_cases 5, docs_contents 3, manual_pages 3); precheck.py text clean against f785dda7dc. No cargo/precheck on the pool (not run).
- Corrected: graph-export README en/zh/ja new "Format 30: the storage rules of Micro Focus 8.0 to 10.0, and flags 128 of CBL_READ_FILE" (T1402, T1285, new base layer once, outside ids anew); other-results "as the cell above says" wrong reference replaced (T1228 note); DOSVS row for COPY in a comment-entry; translation/java.md says Cobol.forget gone (passedOver before INITIALIZE, marks stay); calls.md line for CHAIN USING of undefined bytes; dialect-versions tests sentence (3.0 not known, 8.0-11.0 known); zh README/units/ai-loop/other-results/program-names 底层, ja README 下層 (基础层 / 基礎の層 gone).
- Open for the PM: CHAIN USING of undefined bytes (it/B311.md found 2, case 466) has the guide line now but no design/cases row beside CALLS-2064 and no cargo test (integration 466 only); ja units.md still has one 基礎の層 (pre-existing, ja-only correction not made).

### 12:08 update: final tree e5440ad9c0

- **b311-docs joined**: `70d03d76d3` "Join b311-docs: docs of delivery 311 checked as one" (1b8cf9a463; 18 files docs en/zh/ja). Docs tests on it: design_cases 5/0, docs_contents 3/0, manual_pages 3/0 (local-run.sh docs, both on 70d03d76d3 and f785dda7dc).
- **precheck --no-tests --batch main**: on f785dda7d: ok (424 s; commit/text/check/clippy/rules/results all ok); on 70d03d76d: ok (279 s, commit/text/check/clippy/rules/results all ok); text step on e5440ad9c0: ok. Compile 0 warnings (check and clippy ok).
- **T1228-touched tests on 70d03d76d (pool i-0c931adf3c7be009b)**: file_cases 46 passed 0 failed ("16 of 2001 cases (COBALTITE_CASES)" for CHK-267..277), interp micro_focus initialize 1/0, java micro_focus initialize_of_tables 2/0, table_cases 8/0 (TABLE-254,255), cobaltite-llvm 2/0; no FAILED/panicked/overflow/signal; exit 0.
- **main merged again** after 310's push: `e5440ad9c0` "Join main, with delivery 310 at 4f8fb538bb and the ledger, into delivery 311" (from 70d03d76d3; clean, no conflict). Main had outside .claude/tools/pm only T1409's `crates/cobaltite-graph/src/data.rs` and `design/reads.md` (4f8fb538bb, the analyze speed fix, already tested in 310's full test; batch311's data.rs change was a comment line at 613, disjoint). batch310 is now an ancestor of batch311; `git diff main...HEAD` outside .claude empty; tree clean, tip e5440ad9c0.
- **Full test and beside now start** (3 machines up, reserved b311: i-0c931adf3c7be009b [machine 1, debug], i-0fa657a12c0e7f160 [machine 2, release mq coverage_java], i-0a5b7418b7cb8a988 [machine 3, three_ways], with POOL_USE so no new machine is started). Spend 42.802 USD of 45 at 12:08.

### 12:06 started

- **Full test started**: `cd /home/demo/Workspaces/koopa-rs-b311 && POOL_USE="i-0c931adf3c7be009b i-0fa657a12c0e7f160 i-0a5b7418b7cb8a988" NEED=3 bash /home/demo/Workspaces/koopa-rs/.claude/ledger/it/logs/B311-it/programs/full311.sh` → tree c104f1a121ce2f94cb917ed711f6dead7dfef58e, tip e5440ad9c0, log `/home/demo/.cobaltite/logs/pm-20270101-120612/summary.txt` (POOL_KEEP=3; POOL_USE so the 3 reserved machines are used and not taken down).
- **beside311.sh started** (background, waits for a place on machine 3 when its three_ways lane ends): `bash /home/demo/Workspaces/koopa-rs/.claude/ledger/it/logs/B311-it/programs/beside311.sh i-0a5b7418b7cb8a988` → log `~/.cobaltite/logs/b311-beside.log`, worktree koopa-rs-b311beside; stdout `/tmp/b311-beside-out.log`.
- Machines: i-0c931adf3c7be009b (machine 1, debug, ends 14:43), i-0fa657a12c0e7f160 (machine 2, release mq coverage_java, ends ~15:00), i-0a5b7418b7cb8a988 (machine 3, three_ways, ends ~15:00). Speed (speed311.sh) to run on i-0c931adf3c7be009b once its full-test lane is done and the machine is quiet (after ~12:45). Spend 42.802 USD of 45 at 12:08.

### 12:37 beside311 green; speed311 started

- **beside311.sh: GREEN** on i-0a5b7418b7cb8a988, worktree koopa-rs-b311beside at batch311 tip e5440ad9c0, log `~/.cobaltite/logs/b311-beside.log`: `beside311: results explained; 14 of 14 steps ended, 0 red, 0 skipped` (exit 0). Steps: cases-311 (460, 370 ways) `GO: all equal`; cases-308 (245 + 370/186) `GO: all equal`; oracle-9-0 exit 0; odbc exit 0; arcadedb exit 0; random 3110101..3110501 and 3100101 all exit 0; tools exit 0; faults-311 `FAULTS: all red` exit 0; results exit 0. `by_rule.py`: `RESULTS: 62 changed: T1282 1, T1339 54, T1228 7, of 310, in the list by now 3379; 0 not explained`.
- **Full test** pm-20270101-120612: gate green (726 passed in 148 binaries, clippy ok); machine 3 ok after 1495 s, machine 1 ok after 1764 s; machine 2 (release mq oracle coverage_java) running.
- **speed311.sh started** on i-0c931adf3c7be009b (quiet after its lane): `bash /home/demo/Workspaces/koopa-rs/.claude/ledger/it/logs/B311-it/programs/speed311.sh i-0c931adf3c7be009b` → `~/.cobaltite/logs/b311-speed.log`, stdout `/tmp/b311-speed-out.log`. Machine 3 (i-0a5b7418b7cb8a988) is free now; PM can down it; machine 2 once its lane ends.

### 12:40 speed note

- First speed311.sh run on i-0c931adf3c7be009b ended at `== counts 1`: "no valgrind on this machine: nothing was measured" (the 2026-12-31 pool image has no valgrind in ~/vg or PATH; 310's machine i-0b0a had it in ~/vg). Installed valgrind 3.22.0-0ubuntu3 with apt on i-0c931adf3c7be009b (/usr/bin/valgrind), and restarted speed311.sh there at 12:39 (same command; `~/.cobaltite/logs/b311-speed.log` and `/tmp/b311-speed-out.log` overwritten by the new run). Spend 44.202 USD at 12:39.
- i-0a5b7418b7cb8a988 is idle since beside311 ended (12:37; its full-test lane ended 12:36) — PM can down it; i-0fa657a12c0e7f160 when its full-test lane ends (~12:44). i-0c931adf3c7be009b runs speed311.sh and must stay quiet.

### 12:47 full test pm-20270101-120612: pm_green=no (two reds)

Tree c104f1a121ce2f94cb917ed711f6dead7dfef58e (tip e5440ad9c0), 3 machines with POOL_USE, 2300 s. Gate green: text ok, check ok 0 warnings, 373 binaries built, 726 passed in 148 binaries, clippy ok, join_check=ok. Machine 2 ok (release, mq, oracle, coverage_java, golden, NIST Java all green; 2007 s). Machine 3 ok lane-wise (coverage_java green) but **three_ways FAILED**; machine 1 debug lane **test not 0** (26 binaries killed after 1500 s under load avg up to ~420, 17 in summary/m1 "did not end", 24 with no_test_result; run_lock::tests::free_after_a_moment FAILED).

1. **three_ways FAILED: 2 programs wrong, REAL (not load), owner T1285.** Both are new test snippets of T1285 (7e8003c3d1 / 67a61fee45): `crates/cobaltite-semantics/tests/calls.rs::arguments_of_library_routines_which_are_executed#26c06c3d` (its new `byte_stream` helper, e.g. `CALL NAME USING H OFF CNT X'80' BUF.`) and `apps/cobaltite-cli/tests/library_byte_files.rs::graph_and_check_of_the_byte_stream_routines#84ede134` (new `call rn using h off cnt x"80" buf`). The programs call CBL_READ_FILE with the routine name in an item; `run` refuses with UCA053 `not supported: CALL "CBL_READ_FILE" which failed, and whose status is used other than in a comparison with 0 (HRCLRHCALL3K)` at 13:36, while Java refuses at 13:1 `not supported: CALL "CBL_READ_FILE", a routine of the Micro Focus library ... executes in Java only for a CALL with its name in a literal. A given program of that name takes its place; the answers of [[calls]] are not for Java`. `messages.tsv` has no line; and it cannot be one because the positions differ (13:36 vs 13:1, known_message refuses another position). T1285 must correct (the two test programs, or the positions/refusals).
2. **Killed binaries on machine 1 (i-0c931adf3c7be009b, m6a.8xlarge)** — to rerun alone on a quiet machine with COBALTITE_GOLDEN=full: file_cases, directive_cases, string_subscripts, source_units, usage_bytes, policy_of_file, program_address, from_moves, data_cases, call_cases, into_moves, two_runs, descriptions, compile, opentp1, arithmetic_cases, table_cases, sql, mf_record_locks, evaluate_when, host_variable_cases, names_in_items, forms, pcw (24); plus `cargo test --locked -p cobaltite-runtime --lib run_lock` (free_after_a_moment failed under load; timing test). Load was avg ~420 on 32 vCPU (all 372 binaries at once; 310's c7a had 264 and 6 killed; m6a also had only 9.3G disk left). Not known yet whether any is a real fault or T1228 slowdown; rerun will tell.
3. **Speed311 invalid so far**: first run (12:38) had no valgrind (`== counts 1`); I installed valgrind 3.22 on i-0c93 and reran at 12:39, but the machine had only 7 GB free (< 8 needed): the second pool-run failed with exit 3 and the log mixed the two runs. i-0c93 still has ~7 GB free; `pool-run.sh --clean i-0c931adf3c7be009b t-b311speed` (and t-b311, finished) frees ~4 GB; or use a fresh machine.
4. **Machines needed**: 2 fresh 32-core machines (or 1 sequential), about 60-75 machine-minutes, ~1.0-1.2 USD beyond the 45: A = rerun 24 binaries in 2-3 batches (~25-30 min) + run_lock alone (<1 min) + after T1285's fix the 2 three_ways programs then three_ways whole (~25 min); B = quiet machine for speed311.sh counts+clock+two_runs (~30-35 min). i-0c93 can be downed now (everything on it is finished; speed invalid there for disk). Spend 44.602 USD at 12:47.
