# B313: integration results

State at 2026-01-02 06:22. **Merge tip 0daa0b1718** (tree ca5de947eb3cb74e911bf122a55f6e4d239af6ab): `merge-20270102-r3` at 1b666c7470 with main 4121313a0b merged (49+ commits; ledger, design, PM DESIGN, skills, tools-dev only, no product code). The conflict in `tools/pm/DESIGN.md` was resolved keeping both sides: main's 7.9 The code screen, 9.13 The screens in the binary and 9.14 The code screen; T1429's 2.7 Roles and the agents of `.claude/agents`, 7.10 Members, roles and agents, 9.12 The menu folds and 9.15 Role badges beside member names; the alert kinds row and the screens menu sentence merged; references updated in DESIGN.md and branch comments (`members.rs`, `api/people.rs`, `server/tests/http.rs`, `web/src/api/people.ts`, `web/e2e/write.spec.ts`, `web/src/test/roles.test.tsx`).

The previous full merge test of the product tree is **pm-20270102-051511**: tree ed5197fa, pm_green=yes, 2502 s (gate 740 passed/153 binaries; debug 429 binaries 8372 passed 0 failed; three_ways 34 passed 0 failed 1 ignored; golden full 510/510 and 459/459; NIST Java GC 403/387 same/16 refused, IBM 392/384/8, ISO1985 403/386/17; NIST compiled GC 403, ISO1985 403, IBM 392; Oracle 64 + 146/23/0/9/32 passed; MQ 27+8 passed; coverage_java 1 passed; 13 formerly killed binaries completed). Main's merge changed no product code or tests.

Logs: `.claude/ledger/selfcheck/B313-logs/` — docs-tests.log, vitest.log, web-build.log, playwright.log, pm-tools-cargo.log, precheck.log, cases313.log, faults313.log, beside313.log, speed313.log (counts: no valgrind), speed313-java-clock.log (Java PLAIN and ALTER clock), full-test-b313-2-summary.txt.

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
| 507 | lanes | Oracle 64 + 146/23/0/9/32 passed; MQ 27+8 passed; CICS/DLI in workspace green (B313-2); beside: ODBC 37+99 passed (0 skipped), ArcadeDB 140 passed, random seeds 3130101..3130501 and 3110101 10 passed each, tools/*_test.py exit 0, two_runs 171 passed + two_runs_sequences 3 passed; Windows after push (B313-5) | all green, nothing skipped | green on pool; Windows after push |
| 508 | graph tests + go | graph.rs green in B313-2; G/I/k/L behaviour checked by 494/495/496/515 and full test | 136 passed 2 ignored; graph format 30 | green (P-FT) |
| 509 | speed313.sh + time313 | instruction counts NOT measured: no valgrind on the pool image (perf blocked, paranoid 4); clock on quiet machine 9 rounds: Java PLAIN 311 0.819 s vs 313 0.817 s (-0.2 %), Java ALTER 311 0.860 s vs 313 0.904 s (+5.1 %, measured again) then 0.877 s (+2.0 %); ALTER output differs as T1351 changes ALTER per call (expected); other rows need the counts first | counts within 2 %, clock within 5 % | clock green; counts blocked (machine lacks valgrind) |
| 510 | faults313.py | sound run 0 (70/70 equal); all 7 planted faults red: (1) 486+488b, (2) 486, (3) 488a, (4) 495-remedy-d, (5) 515a K, (6) 487+494, (7) 488a | all red for their reason | all red (faults313.log) |
| 511 | devbox tools/pm | Vitest 133/133 (11 files), web build ok, Playwright 30/30 (sidebar/write), tools/pm cargo test 357 passed 0 failed (28 binaries) | T1416 rows; counts ≥ 95/29 | green (vitest.log, web-build.log, playwright.log, pm-tools-cargo.log) |
| 512 | r c J | at MF:VC-9.0: `ABCD.`/`EFGH.`, o.dat `ABCDEFGH`; CTL-402 six lines | same as MF | equal |
| 513 | docs tests + precheck text | design_cases 5/5, text ok; generators unchanged by merge (no new rows); row ids compared on merge | green | green |
| 514 | docs tests | design_cases 5/0, docs_contents 3/0, manual_pages 3/0; precheck text clean | green | green |
| 515a | r K | run exit 1 with length refusal, BAD uses and suffixed D message; K: length refusal told with refused_by all three, D suffixed use only in withheld (run/compile/java withheld ≥ 1) | same | equal |
| 515b | r K | run exit 1 with NOPE undefined and D message; K: NOPE told, D use withheld | same | equal |

Missing "becomes" rows in the merged tree: CTL-434 to CTL-438, calls-2121 to calls-2123, FILES-1400a-9, and the new test for 515 are not rows of the suites (B313.md listed them as future rows); the integration cases exercise the combined behaviour in `it313/cases313.py`, and the component rows exist in `file_cases.txt`, `control_cases.txt`, `address_cases.txt`.

## Speed (509)

`speed313.sh i-0076f39c21de2cd75` built batch311 and tip 0daa0b1718 and ran `count313.py`: **not measured**, because valgrind is absent on the 2026-12-31 pool image (`no valgrind on this machine: nothing was measured`, exit 1; `perf` blocked by `perf_event_paranoid=4`). The clock part then ran nine rounds on a quiet machine (load < 2) for the Java rows (`speed313-java-clock.log`): PLAIN 311 0.819 s -> 313 0.817 s (-0.2 %); ALTER 311 0.860 s -> 313 0.904 s (+5.1 %, measured again) -> 0.877 s (+2.0 %); both within the 5 % bound. The ALTER output differs between 311 and 313 because T1351 gives each call its own ALTER (expected); the script compares only exit codes for that row. The other rows (check/analyze of big.cbl, PLAIN run/compiled, METHOD run, ALTER run/compiled, RECORD run/compiled) have no count and were not clocked.

## Suites beside the full test

`beside313.sh i-0076f39c21de2cd75` on the merged tree, tip 0daa0b1718 tree ca5de947eb (log `beside313.log`): 13 of 13 steps, 0 red, 0 skipped; results explained. Steps: cases-313 70/70 equal; faults-313 sound 0 and 7/7 red (log `faults313.log`); results 50 changed all told; ODBC 37+99 passed; ArcadeDB 140 passed; random Java 3130101, 3130201, 3130301, 3130401, 3130501 and 3110101 10 passed each; tools/dev/*_test.py exit 0; two_runs 171 passed and two_runs_sequences 3 passed. The first run of beside313 had only faults-313 red with its old wrapper for fault 5 (now fixed and rerun in the final log).

## Open points

1. **501 docs gap (finding 4)**: `docs/dialects/compatibility/README.md` "Compiling programs" ALTER row (and zh/ja) still does not say that compile refuses IBM ALTER in a RECURSIVE program or a method; the Java table ALTER row and the execution table row are updated, as are `docs/translation/{java,native}.md`. This belongs to docscheck B313-4.
2. **509 instruction counts**: the pool image (2026-12-31) has no valgrind; `perf` is blocked (`perf_event_paranoid=4`). The clock rows within reach (Java PLAIN and ALTER) are green; counts and the other rows stay unmeasured until valgrind is in the pool image.
3. **"becomes" rows**: CTL-434 to CTL-438, calls-2121 to calls-2123, FILES-1400a-9 and the new test for 515 are not rows in the test suites of the merged tree; the combined behaviour is pinned by `it313/cases313.py` and the component rows by the existing suites.
4. **Windows** for 507 runs on GitHub after the push (B313-5).
5. B313-2's full test (pm-20270102-051511) remains the full test evidence for the product tree; after merging main only ledger, design, tools/pm/DESIGN.md and skills changed, and docs tests plus precheck --no-tests main were rerun green on 0daa0b1718.
