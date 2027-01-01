# B313: integration results

State at 2026-01-02 06:22. **Merge tip 0daa0b1718** (tree ca5de947eb3cb74e911bf122a55f6e4d239af6ab): `merge-20270102-r3` at 1b666c7470 with main 4121313a0b merged (49+ commits; ledger, design, PM DESIGN, skills, tools-dev only, no product code). The conflict in `tools/pm/DESIGN.md` was resolved keeping both sides: main's 7.9 The code screen, 9.13 The screens in the binary and 9.14 The code screen; T1429's 2.7 Roles and the agents of `.claude/agents`, 7.10 Members, roles and agents, 9.12 The menu folds and 9.15 Role badges beside member names; the alert kinds row and the screens menu sentence merged; references updated in DESIGN.md and branch comments (`members.rs`, `api/people.rs`, `server/tests/http.rs`, `web/src/api/people.ts`, `web/e2e/write.spec.ts`, `web/src/test/roles.test.tsx`).

The previous full merge test of the product tree is **pm-20270102-051511**: tree ed5197fa, pm_green=yes, 2502 s (gate 740 passed/153 binaries; debug 429 binaries 8372 passed 0 failed; three_ways 34 passed 0 failed 1 ignored; golden full 510/510 and 459/459; NIST Java GC 403/387 same/16 refused, IBM 392/384/8, ISO1985 403/386/17; NIST compiled GC 403, ISO1985 403, IBM 392; Oracle 64 + 146/23/0/9/32 passed; MQ 27+8 passed; coverage_java 1 passed; 13 formerly killed binaries completed). Main's merge changed no product code or tests.

Logs: `.claude/ledger/selfcheck/B313-logs/` — docs-tests.log, vitest.log, web-build.log, playwright.log, pm-tools-cargo.log, precheck.log, cases313.log, beside313.log, speed313.log (counts: no valgrind), speed313-java-clock.log (Java PLAIN and ALTER clock), full-test-b313-2-summary.txt; planted faults of 510 as code reversions: faults510-1.log to faults510-7.log and faults510-restored.log (faults313.log is the superseded wrapper run).

## Cases 486 to 515

`it313/ways.py` on the merged tree: **70 of 70 ways equal** (`cases313.log`). Dialects and ways as the page: r run, c compiled, J Java, K check --json --for run,compile,java, k check, L lint.

| No. | Ways run | Observed | Expected | Verdict |
| --- | --- | --- | --- | --- |
| 486 | r | `A 000000007`/`Z 000000055 W 000000042`, `A 000000008`/`Z ...`; records `ABCD.`, `EFGH.`; o.dat 8 bytes `ABCDEFGH` | same (CALLS-2105, FILES-1400b) | equal |
| 487 | r c J | CTL-402 six lines; o.dat 12 bytes `1 P12 P13 P1`, no header, status 0 | same | equal |
| 488a | r c | `7 1 P1` ... `7 1 P2`, `END`, `8 4 P1`, `8 4 P2` | same (CTL-404 with V) | equal |
| 488b | r | `in 000000007`, `A 000000042`, `Z 000000055 W 000000042`; `in 000000008`, `A 000000008`, `Z ...` | same (CALLS-2100) | equal |
| 489 | r c J | `1 P1`, `2 P1`, `2 P3`, `1 P2`; o.dat 16 bytes `1 P12 P12 P31 P2` | same | equal |
| 490 | r c J | `A P1`, `A P2`, `B P1`, `B P2`; o.dat 16 bytes `A P1A P2B P1B P2` | same (CTL-412) | equal |
| 491 | r | `in 000000007`, `TS A 000000042`, Z/W line, `V 000000007`; `in 000000008`, `TV A 000000009`, Z/W line, `V 000000007`; `ABCD`, `EFGH`; o.dat `ABCDEFGH` | TS 42, TV 8→9 at second INVOKE, V 7, Z 55 W 42, F 8 bytes (CALLS-2116) | equal |
| 492 | existing suites | full test B313-2 green: address/call/contained/thread/pcw suites as written | every row as written | green (P-FT) |
| 493 | existing suites | full test B313-2 green: control_cases, structure/user_function/micro_focus/gnucobol/alter_cics/check_for | every row as written | green (P-FT) |
| 494 | r c J K k L | exit 1, both messages (ALTER RECURSIVE, constant "4"), no file; K two diagnostics each refused_by run,compile,java; k silent; L exit 0 after style-rule suppressions | same | equal |
| 495 | r c J K k L | exit 1, ALTER method message then D suffixed message; K both diagnostics each refused_by all three; k silent; L exit 0; remedies show `P2` and `000000007` | same | equal |
| 496a | r c J K (default and UCA078=unguaranteed) | refused before run with suffixed A message; UCA078 does not accept it; K refused_by all three | same | equal |
| 496b | r c J K (default) | refused at description of A with UCA078 message; K refused_by all three | same | equal |
| 496b-uac | r c J K (UCA078=unguaranteed) | status 0, warning UCA078, `WXYZ` (run/compiled); Java header refusal `not supported in Java: S has an item after USING beside one with the same storage`; K Java alone | same (CALLS-1258/1159/935) | equal |
| 496c | r c J K | refused `not supported: B beside A, which has the same storage, after USING of a method, which is only executed for programs` by all | same (CALLS-2112) | equal |
| 496d | r c J K (default, UDT047=unguaranteed, UDT047=measured) | refused at every level at the constant in RECORD CONTAINS with UDT047, no file | same (FILES-1425) | equal |
| 497 | full test guide test | `file_cases.rs::a_constant_in_the_record_clause_as_the_guide_tells_hrlhlhclanu014f005` green in B313-2 (59 programs MF/IBM/ISO/GC) | message of the page each | green (P-FT) |
| 498 | full test guide tests | address_beside_parameters tests of the guide p.262/264/443 green in B313-2 | A 7, Z 55 W 42; D remedy 7 | green (P-FT) |
| 499 | full test guide tests | micro_focus/gnucobol/check_for guide tests of control-flow.md green in B313-2 | block 5 refusals, block 6 P2 | green (P-FT) |
| 500 | docs tests + precheck text | docs_contents 3/3, manual_pages 3/3, design_cases 5/5; precheck text ok | green | green |
| 501 | docs tests | docs tests green; README Java ALTER row and execution/translation pages updated; README "Compiling programs" ALTER row still omits the IBM refusal (finding 4) | same or docs check says why | open for B313-4 docscheck |
| 502 | full test | file_cases rows FILES-1400..1570, mf_plain_write.rs, checks, USE FOR DEBUGGING, semantics_and_ir green in B313-2 | every row | green (P-FT) |
| 503 | precheck + full test | precheck --no-tests main on 0daa0b1718: ok (commit 0 s, text 52 s, check 24 s 0 warnings, clippy 28 s, rules 31 s, results 238 s 50 changed all told); full test B313-2 green; generators/tables no lost rows | 0 warnings, all green | green (precheck.log) |
| 504 | results.sh + by_rule.py | `run results: 67885 programs, 65601 of them in the list, 50 changed, 1 vary by the list` in 131 s; `RESULTS: 50 changed; T1317 2, T1351 0; 0 not explained`; precheck results ok | T1317 2, T1328 12, T1351 0, 0 unexplained | green (beside313.log) |
| 505 | three_ways full test | 34 passed 0 failed 1 ignored (B313-2) | ok | green (P-FT) |
| 506 | golden/NIST full test | golden koopa 1/1, koopa_free 1/1, cobol85 510/510, cobol85_pp 459/459; NIST Java/compiled counts as pinned; only allowed skips | same as 311 | green (P-FT) |
| 507 | lanes | Oracle 64 + 146/23/0/9/32 passed; MQ 27+8 passed; CICS/DLI in workspace green (B313-2); beside: ODBC 37+99 passed (no "Skipped: the tests through ODBC" line), ArcadeDB 140 passed, random seeds 3130101..3130501 and 3110101 10 passed each, tools/*_test.py exit 0 — but `tools/dev/pool_run_test.py` reports `OK (skipped=1)` (beside313.log:630): one test skipped ("no file system of its own can be mounted here", tools/dev/pool_run_test.py:177), two_runs 171 passed + two_runs_sequences 3 passed; Windows after push (B313-5) | all green, nothing skipped | green on pool, one script test skipped (no mountable file system on the pool machine); Windows after push |
| 508 | graph tests + go | graph.rs green in B313-2; G/I/k/L behaviour checked by 494/495/496/515 and full test | 136 passed 2 ignored; graph format 30 | green (P-FT) |
| 509 | speed313.sh + time313 | instruction counts NOT measured: no valgrind on the pool image; clock on quiet machine 9 rounds: Java PLAIN 311 0.819 s vs 313 0.817 s (-0.2 %), Java ALTER 311 0.860 s vs 313 0.904 s (+5.1 %, measured again) then 0.877 s (+2.0 %); ALTER output differs as T1351 changes ALTER per call (expected); other rows need the counts first | counts within 2 %, clock within 5 % | clock green; counts blocked (machine lacks valgrind) |
| 510 | faults313.py (code reversions) | sound/restored run 0 (70/70 equal; paired suite cases green); faults 1-6 red in their paired cases; fault 7: literal removal of the restore is green, dropping its `at < leaving` guard makes CTL-444 red (row 510's CTL-420 was renumbered CTL-444 at the T1350 join) | all red for their reason | 6 as row; 7 wording/renumber noted; restored green (faults510-1..7.log, faults510-restored.log) |
| 511 | devbox tools/pm | Vitest 133/133 (11 files), web build ok, Playwright 30/30 (sidebar/write), tools/pm cargo test 357 passed 0 failed (28 binaries) | T1416 rows; counts ≥ 95/29 | green (vitest.log, web-build.log, playwright.log, pm-tools-cargo.log) |
| 512 | r c J | at MF:VC-9.0: `ABCD.`/`EFGH.`, o.dat `ABCDEFGH`; CTL-402 six lines | same as MF | equal |
| 513 | docs tests + precheck text | design_cases 5/5, text ok; generators unchanged by merge (no new rows); row ids compared on merge | green | green |
| 514 | docs tests | design_cases 5/0, docs_contents 3/0, manual_pages 3/0; precheck text clean | green | green |
| 515a | r K | run exit 1 with length refusal, BAD uses and suffixed D message; K: length refusal told with refused_by all three, D suffixed use only in withheld (run/compile/java withheld ≥ 1) | same | equal |
| 515b | r K | run exit 1 with NOPE undefined and D message; K: NOPE told, D use withheld | same | equal |

Missing "becomes" rows in the merged tree: CTL-434 to CTL-438, calls-2121 to calls-2123, FILES-1400a-9, and the new test for 515 are not rows of the suites (B313.md listed them as future rows); the integration cases exercise the combined behaviour in `it313/cases313.py`, and the component rows exist in `file_cases.txt`, `control_cases.txt`, `address_cases.txt`.

## Planted faults (510)

`faults313.py` applies the seven code reversals of row 510 to the merged tree one at a time, runs the paired integration cases (`it313/go.sh`) and paired suite cases (`cargo test ...`), writes the source back, and runs the sound set on the restored tree. Raw logs: `faults510-1.log` to `faults510-7.log` and `faults510-restored.log`. On the restored tree every command is green: `go.sh` 70/70 ways equal, control_cases CTL-404 and CTL-420, call_cases calls-2103/2104/2115/1923-mf/1927-mf, file_cases FILES-1090, alter_cics (2 tests) and address_beside_parameters (11 tests) all exit 0 (`faults510-restored.log`).

| Fault | Code reversal | Paired cases | Observed | Row 510 pair |
| --- | --- | --- | --- | --- |
| 1 | `parameters` out of `Machine::enter`, keeping `Vec::new()` (`cobaltite-interp/src/objects.rs`) | go.sh 488b, 486 | 486 r red (`A 000000042` for both INVOKEs); 488b r red (exit 3, `A is used, but it has no address`) | 488b and 486: met |
| 2 | drop `keep_values_of_method` (`cobaltite-ir/src/lower.rs`) | go.sh 486 | 486 r red (`Z 000000007` / `Z 000000008` instead of `Z 000000055`) | 486: met |
| 3 | `altered: None` in the Frame of `enter_method` (`objects.rs`) | go.sh 488a; control_cases CTL-404 | 488a r red (`7 2 P1` ... `7 1 P1` instead of `7 2 P3` ... `7 1 P2`); CTL-404 red (run gives `2 P1`, `1 P1`) | 488a and CTL-404: met |
| 4 | `is_not_looked_at` and `redefining_parameter` use `is_method` again (`one_storage.rs`) | call_cases address_cases: calls-2103, calls-2104, calls-2115; controls calls-1923-mf, calls-1927-mf; address_beside_parameters | calls-2103 (run exit 3, `A is used, but it has no address`), calls-2104 (run shows `null` / `two` and `B 000000007`) and calls-2115 (run exit 3, `D is used, but its address is not that of any storage, or of storage which is gone`) red; calls-1923-mf and calls-1927-mf stay green; address_beside_parameters 11 passed 0 failed (p264 check test ok) | CALLS-2103, CALLS-2104, CALLS-2115; MF controls keep refusal; no existing test red: met |
| 5 | `without_storage` in `apps/cobaltite-cli/src/refusals.rs` back to `ends_with` | go.sh 515; address_beside_parameters | 515a K and 515b K red (suffixed refusal told with `refused_by` run/compile/java instead of withheld); address_beside_parameters 11 passed 0 failed, `check_for_tells_the_refusals_and_check_and_lint_do_not_p264 ... ok` | new case 515; no existing test red: met |
| 6 | drop the constant branch of `integer_in_clause` (`operands.rs`) | go.sh 487, 494; file_cases FILES-1090 | 487 r/c/J red (`the RECORD clause of F needs an integer or a constant-name ..., and kk is none`); 494 r/c/J/K red (record clause refusal `kk is none` instead of the constant's value, ALTER refusal still told); FILES-1090 r/c/J red (`varying-l is none`) | 487, 494 and FILES-1090: met |
| 7 | drop the restore in `unwind` (`cobaltite-interp/src/cics.rs`) | alter_cics (CTL-444); control_cases CTL-420 | literal wording (restore block removed): alter_cics 2 passed 0 failed, CTL-420 passed, no test red. Dropping the guard `at < leaving` of the restore (restore unconditional, T1351 round 2 reverted): alter_cics red — `the_level_which_stays_keeps_its_alter_cics_ts_5_3` shows `2 P3` instead of `2 P2`, `alter_in_create_and_abend_cics_ts_5_3` panics `it was called` (cics.rs:528); CTL-420 (T1350 index case) still passes | row 510's CTL-420 is CTL-444 after the T1350 join (2fe7d56bca); CTL-444 catches the `at < leaving` guard, not the presence of the restore |

## Speed (509)

`speed313.sh i-0076f39c21de2cd75` built batch311 and tip 0daa0b1718 and ran `count313.py`: **not measured**, because valgrind is absent on the 2026-12-31 pool image (`no valgrind on this machine: nothing was measured`, exit 1). The clock part then ran nine rounds on a quiet machine (load < 2) for the Java rows (`speed313-java-clock.log`): PLAIN 311 0.819 s -> 313 0.817 s (-0.2 %); ALTER 311 0.860 s -> 313 0.904 s (+5.1 %, measured again) -> 0.877 s (+2.0 %); both within the 5 % bound. The ALTER output differs between 311 and 313 because T1351 gives each call its own ALTER (expected); the script compares only exit codes for that row. The other rows (check/analyze of big.cbl, PLAIN run/compiled, METHOD run, ALTER run/compiled, RECORD run/compiled) have no count and were not clocked.

## Suites beside the full test

`beside313.sh i-0076f39c21de2cd75` on the merged tree, tip 0daa0b1718 tree ca5de947eb (log `beside313.log`): 13 of 13 steps, 0 red; 0 skipped as beside313.sh counts it (only the ODBC `Skipped:` line), while one test of `tools/dev/pool_run_test.py` is skipped: `OK (skipped=1)` (beside313.log:630), "no file system of its own can be mounted here" (tools/dev/pool_run_test.py:177; the pool machine has no mountable file system); results explained. Steps: cases-313 70/70 equal; results 50 changed all told; ODBC 37+99 passed; ArcadeDB 140 passed; random Java 3130101, 3130201, 3130301, 3130401, 3130501 and 3110101 10 passed each; tools/dev/*_test.py exit 0; two_runs 171 passed and two_runs_sequences 3 passed. The faults-313 step in `beside313.log` ran the superseded wrapper program; the planted faults by code reversion are in `faults510-1..7.log` and `faults510-restored.log` (faults313.py now does those reversions).

## Open points

1. **501 docs gap (finding 4)**: `docs/dialects/compatibility/README.md` "Compiling programs" ALTER row (and zh/ja) still does not say that compile refuses IBM ALTER in a RECURSIVE program or a method; the Java table ALTER row and the execution table row are updated, as are `docs/translation/{java,native}.md`. This belongs to docscheck B313-4.
2. **509 instruction counts**: the pool image (2026-12-31) has no valgrind. The clock rows within reach (Java PLAIN and ALTER) are green; counts and the other rows stay unmeasured until valgrind is in the pool image.
3. **"becomes" rows**: CTL-434 to CTL-438, calls-2121 to calls-2123, FILES-1400a-9 and the new test for 515 are not rows in the test suites of the merged tree; the combined behaviour is pinned by `it313/cases313.py` and the component rows by the existing suites.
4. **Windows** for 507 runs on GitHub after the push (B313-5).
5. B313-2's full test (pm-20270102-051511) remains the full test evidence for the product tree; after merging main only ledger, design, tools/pm/DESIGN.md and skills changed, and docs tests plus precheck --no-tests main were rerun green on 0daa0b1718.
6. **510 fault 7 wording and renumber**: row 510 says "in T1351 drop the restore in unwind" and pairs it with CTL-420; on the merged tree CTL-420 is T1350's index case and T1351's CICS case is CTL-444 (renumbered at the T1350 join, 2fe7d56bca). Removing the restore block alone turns no test red; dropping its guard `at < leaving` (restoring unconditionally, the T1351 round 2 condition) turns CTL-444 red. Row 510's wording and number need correcting in the page.
