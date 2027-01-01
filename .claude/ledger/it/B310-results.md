# B310: results of the integration test

For test-reviewer ae18bacd9523516b8. Logs: `it/logs/B310-it/tip/`, named by the commit they ran on, and `~/.cobaltite/logs/pm-20270101-072449`. **Two rows were still under way at the submit: `analyze` by the clock, and `two_runs` alone.**

## Result

**The two rows the review of 09:55 lacked — resolved 2027-01-01 11:52, tip 4f8fb538bb.**
- **`two_runs`, `two_runs_sequences` alone:** green on the second speed run (i-0b0ad6ef0ef50a495, 10:10–10:54, `~/.cobaltite/logs/b310-speed.log` lines `== speed 0`, `test result: ok. 170 passed`, `test result: ok. 3 passed`, `== two_runs 0`).
- **`analyze` by the clock: was +2422 % (308 21.703 s, 310 547.368 s; three rounds 500–644 s).** Cause, bisected by building commits at 10:58–11:13 (`/home/demo/tmp/try-an-*.out`): 0a86b7730b 21.78 s; 1433704a5f (Join T1268, in delivery 309) > 90 s; all later slow. `forms_unknown` (crates/cobaltite-graph/src/data.rs) scanned all `p.references` for each statement. Fixed by 4f8fb538bb (branch b310-analyze, T1409): references grouped once under their nearest `statement` wrapper. Measured by its author on the pool, debug build, quiet machine, median of 3 alternating rounds: unfixed 310 621 s → fixed **22.254 s**; 308 (0a86b7730b) 21.845 s → **+1.9 % against 308** (within the bound of 5 %). Graph content (units, graph.ndjson, links.jsonl, shared.jsonl, schema.sql, 93,948,355 bytes) byte-identical before/after/308. Tests: cobaltite-graph 44/0, cli graph 135/0 (2 ignored), graph_cases 67/0 (1 ignored), reads 11/0, t1268 49/0; check 0 warnings. Reviewed by a rules-reviewer 11:51 (quick review, PASS by reading, no gate step).
- **Tip now 4f8fb538bb** = d2e968ad4b + that one commit (crates/cobaltite-graph/src/data.rs, design/reads.md). No other file changed; no program's behaviour changes.

**Review 2027-01-01 09:55 test-reviewer: RETURN (join) — must wait.** Read the plan, this page, the raw logs (`it/logs/B310-it/tip/`, `~/.cobaltite/logs/pm-20270101-072449`, `b310-{after,beside,explained,speed}.log` and their .out) and the speed machine i-08d46d7362ed08d64. Everything else read green: full test gate 722 in 147, debug 7507 passed/0 failed beside six killed by load (five green in the rerun; into_moves messages corrected by 4b2cd3e09b, green on fe7b2adfc4); three_ways whole on aa3c12f3c7 68209 programs with 1 wrong = the Java EXS-080 IBM program of 18ae8686fc (1850 passed/1 failed in 50 binaries); golden 510+459+2 files; NIST Java 384/387/386 same and compiled 403/392/403; Oracle 64+146, settings 14, SJIS 9, PL/SQL 9+32, MQ 20+8, coverage of Java green, oldest Rust ok, only allowed skips (skipped.bad empty); cases 482/482 (WITH=T1331,T1369) and of 308 245/245 with 370 216 runs 0 wrong, 371 14/14, 372 equal; ODBC 37+99, ArcadeDB 137, random 7 seeds 10/10; results 3366 changed, 1 left = guide_replace IBM of T1323; precheck on fe7b2adfc4 exit 0; speed on aa3c12f3c7 at paths of one length check +1.7 %, PLAIN -0.4/-1.3/-0.9 %, NEWMEM -1.2/-4.1/+3.2 %, all within 5 %. Open and blocking: `analyze` has no result — on i-08d46d7362ed08d64 two of the eight runs had finished by 00:46:12 UTC (16.5 and 15.7 min a run), six remain (about 1 h 34 min) and the machine ends 01:08:35 UTC (10:08:35 JST), nothing printed; `two_runs`/`two_runs_sequences` alone is queued behind it and never starts (309: 170 and 3). Both need a machine that can finish them before the push. Smaller: `docs-join-mdn-089.log` is red in `design_cases` (MDN-089 row without its edition, corrected before e438ac095a; green on 6445da55d4 and fe7b2adfc4) and should be named as the first try; the page does not tell the review of c7467a71b5; the 3379 changed on aa3c12f3c7 against the 3366 of 6445da55d4 are the UNSTRING results told by ef1febf3bd. Windows after the push, as planned.

**Tip d2e968ad4b** (batch310, with main at aac62680f9, which has 309 and the PM service). It is fe7b2adfc4 with the new list of run results, a file which only `results_of_run` reads. Each red on a tree before it is named below with what became of it.

| Tree | What changed since the one above | What ran on it |
| --- | --- | --- |
| 6445da55d4, tree 3fca084778 | all members, docs check, batch309 at 02df8d5eb8 | the full test; the cases, ODBC, ArcadeDB, `random`, results of run (`beside-6445da55d4.log`); the six killed binaries again (`killed-1.log`, `killed-2.log`) |
| 350ae97073 | c7467a71b5: `KeyedFile.java`, FILES-1529; reviewed by add8288 (PASS, no gate step; 20 programs) | with the next |
| 07ad625399 | 18 lines of `three_ways/differences.tsv` | their 18 programs in the three ways: each differs as its line says (`three-ways-list-18.log`) |
| aa3c12f3c7 | ef1febf3bd: `strings.rs`, `statements.rs`, `end_of_run.rs`, a line of `Cobol.java`, EXS-079 and 080 | `after-aa3c12f3c7.log`: check without warnings; runtime and native; exit, call, file and strings cases; the Java crate whole; `three_ways` whole, 68209 programs. 1850 passed, 1 failed: `three_ways`, 1 program, below. Results of run on this tree: 3379 changed against the 3366 of 6445da55d4; the 13 more are the UNSTRING programs told by ef1febf3bd |
| 18ae8686fc | 1 line of `differences.tsv` | with fe7b2adfc4 |
| 5e8d925012 | 4b2cd3e09b: `types.rs`, DAT-979: the words of a refusal | with fe7b2adfc4 |
| fe7b2adfc4 | main: `tools/pm` (no member of the workspace), skills, `.gitignore`, the list of 309 | `last-fe7b2adfc4.log`: check without warnings, cobaltite-semantics whole, `check_for`, `semantics`, `data_cases`, `arithmetic_cases`, `into_moves`, `from_moves`: green. `precheck.sh --no-tests --batch main`: ok to its end, every changed result is told. `three-ways-into-fe7b2adfc4.log`: DAT-979a and b and the program of the last line, green. In `last-…` the first try of these is red, as the name DAT-979 has no program without its letter |
| d2e968ad4b | `three_ways/results.tsv`, made by the precheck on fe7b2adfc4 (sha256 6c0ea355…) | text step of the precheck |

**Not run again behind the full test:** Oracle, PL/SQL, MQ, golden, NIST, coverage of Java, ODBC, ArcadeDB. The code which changed is one method of the Java class for files with keys, the exit status of one error of UNSTRING and ACCEPT, and the words of a refusal. NIST in Java and coverage of Java are the ones which `KeyedFile.java` could touch: it is one override which `javac` needs, and a program which did not need it is the same as before.

## Full test pm-20270101-072449

Tree 3fca084778, 07:26 to 08:06, 3 machines. `pm_green=no`, for `three_ways` and for six binaries killed after 1500 s.

| Lane | Result |
| --- | --- |
| Gate | green, 722 tests in 147 binaries, clippy |
| debug (machine 1) | 371 binaries of 372, the last is `three_ways` on machine 3; with the doctests 7507 passed, 0 failed; **6 killed for time** |
| `three_ways` whole (machine 3) | **red**, below. `results_of_run` green |
| Oracle, PL/SQL, settings, SJIS | green on both machines |
| MQ | green, 20 + 8 |
| Golden full | green, 510 + 459 + 2 files, 0 differ |
| NIST | Java 384, 387, 386 the same, 0 different; compiled 392, 403, 403, green |
| Coverage of Java | green |

### Reds, and what became of them

**`three_ways`: 48 lines, 31 programs, all of Micro Focus, all where one way has 255 since T1279 and another 3.**

| Real? | Programs | What | Owner |
| --- | --- | --- | --- |
| **Real, code** | 13: 9 `generated::MF unstring …`, 2 of `dataflow.rs::way_of_an_argument_into_a_program`, 2 of `forbidden.rs::statements_which_could_change_a_constant` | UNSTRING of characters which are no number into a number: `run` says `V cannot get "A", which is not a number`, 3 (`runtime/src/strings.rs:275`, without the constructor of a run-time error), and compiled does as `run`; Java says `error 163`, 255 (`Cobol.java:5364`) | T1279: the design has error 163 as a run-time error, but does not name this place. To decide there: the constructor in `strings.rs`, or 3 in Java; a row in `exit-status.tsv` |
| List only | 17 (and the 17 lines "does not differ any more"): 13 of `names_in_items.rs`, 3 of `name_letters.rs`, 1 of `refused_when_run.rs` | Known differences of `differences.tsv`: Java stops at the CALL with what it does not do yet, 3; `run` goes on to an item beyond its argument, now 255. Both numbers are right by the design; the line needs `status` in its kind | the join |
| List only | 1 of `first_without_parameters.rs`, #ad3d649e | Known cause of its neighbours (`differences.tsv`, 143 to 148): compiled reads each item before it computes, so it ends with 255 for the missing parameter, `run` with 3 at the division | the join |

- **UNSTRING:** 255 is right (PM, 08:12), `run` and compiled follow Java: ef1febf3bd, passed its review (128 programs in the three ways).
- **The 18 of the list:** 07ad625399.
- **The one left on aa3c12f3c7:** `exit_status.rs::a_typed_line_which_is_no_number_emrunt_163`, the program of EXS-080 taken as one of IBM: ACCEPT of `Som` into a number. `run` has the characters in the item, Java ends the program. It was so before, and Java notes it when it translates ("other characters end the program"); the new test only brought a program which shows it. Listed in 18ae8686fc.

**`into_moves`**, killed in the full test, is red for a cause of its own when it has the time (`into-moves-6445da55d4.log`):

| Real? | What | Owner |
| --- | --- | --- |
| **Real, messages alone** | `into_is_the_written_move`, 42 pairs of a pointer and an item which is none, Micro Focus, with HOSTFD too: refused either way. The written MOVE also tells `R0 is numeric, so it cannot be moved to T0, which is a pointer` (or the other way round); `READ … INTO` does not | T1309: `is_no_address_beside_one` is asked in `moved` (`semantics/src/types.rs:824`), which MOVE and FROM go through, and not for INTO, which calls `move_item` (`types.rs:1022`) |

- **Its fix:** 4b2cd3e09b, joined in 5e8d925012; `into_moves` and `from_moves` green on fe7b2adfc4. It passed its review (1044 programs, no exit status changed).

**The other five killed ones are green** with less load beside them: `arithmetic_cases` 25 (407 s), `file_cases` 45 (681 s), `from_moves` 5 (672 s), `mf_record_locks` 48 (183 s), `sql` of the Java crate (229 s).

## What `pool-merge.sh` does not run

| Row | Command, in the worktree, by the script | Expected | State |
| --- | --- | --- | --- |
| Cases of 310 | `WITH=T1331,T1369 bash it310/go.sh` (beside310) | 482 of 482 | **482 of 482**, 6445da55d4 |
| 457, the cases of 308 (428 in B309) | `WITH=T1135,T1125 bash it308/go.sh` (beside310) | 245 of 245 | **245 of 245**, 6445da55d4 |
| 458, results of run | `bash it310/results.sh`, then `explained.py` and `by_rule.py` (beside310) | 3366, and 1 left, that of T1323 | **3366, 1 left: that of T1323**, 6445da55d4 |
| ODBC | `bash tools/odbc-test.sh --no-fail-fast` (beside310); "Skipped" counts as red | 309 had 37 and 99 | **37 and 99 green, none skipped**, 6445da55d4 |
| ArcadeDB | `bash tools/arcadedb-test.sh --no-fail-fast` (beside310) | 309 had 137 | **137 green**, 6445da55d4 |
| `random` of the Java crate | `COBALTITE_SEED=<n> cargo test --locked --no-fail-fast -p cobaltite-java --test random`, n = 3100101, 3100201, 3100301, 3100401, 3100501 (beside310) | green, but for the minus sign of a zero in `data`, which waits for T1371 | **10 of 10 for each of the five**, 6445da55d4 |
| The seeds of 309 which were red | the same with 3090201 and 3090501: `keyed` green by T1334 (beside310) | green | **10 of 10 for both**, 6445da55d4 |
| Speed against 308: check, analyze, run, compiled, Java, nine rounds, both builds at paths of one length | speed310 | not more than 5 % slower | **`check`, `run`, compiled and Java within 5 %, the most +3.2 %**; `analyze` still under way, below |
| `two_runs`, `two_runs_sequences` alone on a machine | speed310, behind the speed | 309 had 170 and 3 | **not run yet alone**: it comes behind `analyze`, `b310-speed.log`. In the full test both were green, beside other tests |
| Windows | GitHub, after the push | 32 as the exit status | after the push |
| 455, 456: guide tests and generated lists | in the full test; `precheck` and the join check had them | green | green in the full test, 6445da55d4; the precheck on the tip comes again |
| Oracle, MQ, golden full, NIST, `three_ways` whole, coverage of Java | the full test itself | green in the full test, above; `three_ways` again on the last code |

- **Speed**, 308 (f23bb0941e) against aa3c12f3c7, by the clock, nine rounds, from 08:59 on with nothing beside it (`speed-aa3c12f3c7.log`): `check` +1.7 %; PLAIN run -0.4 %, compiled -1.3 %, Java -0.9 %; NEWMEM run -1.2 %, compiled -4.1 %, Java +3.2 %. All within 5 %. Behind aa3c12f3c7 only the words of a refusal changed.
- **`analyze`:** not measured yet at the submit. The clock is at it since 09:14 in three rounds (about 2.5 minutes a run). No result: B310.md, "Suites", asks for it because of T1331 and T1306, and T1306 is not in this delivery. It goes here when it is there.
- **Counts of instructions:** left out (PM, 09:31), as the clock decides. The machine had no valgrind; it was unpacked there, and the run was ended after one row: `check` of a source of 2,500 blocks of statements, 308 against fe7b2adfc4, +1.02 % (`counts-fe7b2adfc4.log`).
- Two measurements before count for nothing: that of 07:14 met 309 on the machine, and that of 07:27 had runs of `b310-keepsrecord`, `b310-exit163` and `b310-into` beside it.
- **`beside310.sh`:** the first start at 07:19 was stopped too. The numbers above are of the second.

## Before the full test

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
| Docs check (a0220dd039) joined in 6dfe397609, and MDN-089 (5 programs, run, compiled, Java) | `directive_cases` with the 5, `exit_status`, `guide_copybooks`, `json`, `hitachi_cases`, `design_cases`, `docs_contents`, `manual_pages` green — green on 6445da55d4 and fe7b2adfc4 (at e438ac095a `design_cases` was red: the MDN-089 row lacked its edition, corrected before it) | 6445da55d4, fe7b2adfc4 |
