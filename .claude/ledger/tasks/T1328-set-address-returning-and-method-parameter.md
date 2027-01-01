---
id: T1328
title: SET ADDRESS OF an item whose storage is a RETURNING item or a parameter of a method
short: "IBM 方法：用到传值参数的地址时改写了别的数据"
state: merge-queue
updated: 2027-01-01 13:38
priority: high
size: M
estimate_h: 1.5
actual_min: 210
owner: runtime-engineer
worktree: koopa-rs-t1328
branch: t1328
depends: [T1140]
claims: []
progress: 100
batch: -
sprint: 2027-01-01
---

## Brief

CALLS-1922, 1923, 1927 (design/calls.md): valid by the pages (LR 6.4 pp. 261, 443; HRLHLHDPF602, HRLHLHPDFC03), refused as not supported yet since T1140.

Also, from the design review of T1135 (2026-12-31), a valid Micro Focus program which ends wrongly on main: a method USING B where B REDEFINES A and A gets an address by SET ADDRESS OF: `IF B = 7` before the SET ends `run` with "A is used, but it has no address" (B takes A's pointer). Trials: scratchpad t1135-review/three; points P18-P20 in selfcheck/T1135-points.md.

Then Java for methods (cut out of T1135): the matrix STICKY-LINKAGE (none, "1", "2"; by value, by reference) x address asked or set x set at each INVOKE or the first only; with STICKY-LINKAGE "1"/"2" and L set at the first INVOKE only, run keeps the link, Java stops at the second.

## Log

- 2027-01-01 13:19 runtime-engineer: return 2 (rules-reviewer) answered: MUT=4 relabelled is_not_looked_at; missing switches for the Area::Based filter and is_method/is_micro_focus_objects guard written (mut-extra.py, pending a machine); design/calls.md:317 and T1328-code.tsv:9 say argument and parameter order differ; precheck text log saved; cause line added; commit 3684a43f51 (design only); code gate submitted again.
- 2027-01-01 01:47 pm: paused: design of slice 1 half done in koopa-rs-t1328; goes on when the new board (T1297) shows the live tasks (first priority of the user)

- 2026-12-31 22:49 task-investigator: studies/T1328.md written. S1 (IBM, wrong data, 0.8 h) can be done alone now; S2 methods by the rules of programs, S3 Java, S4 RETURNING, together 7.8 h. Trials: ~/.cobaltite/scratch-moved/T1328/.
- 2027-01-01 00:10 feasibility-checker: PASS for S1 (base batch308, with the IBM half of one_storage.rs) and S2 (after T1135 too, else Java gives classes which do not compile). studies/T1328.md section 9; selfcheck/T1328-points.md P1-P15; trial ~/.cobaltite/scratch-moved/T1328fc.
- 2027-01-01 06:40 internal-designer: design of S1 8e14659f8a in t1328, on batch310. design/calls.md "The address of a parameter of an IBM method", rows CALLS-2100 to 2118. Sweep of 528 programs with the rule built in the pool: selfcheck/T1328-logs/sweep.tsv. The code step also takes selfcheck/T1328-guide.md, and calls-1923-ibm, 1927-ibm, 1927-b-ibm out of address_cases.txt.
- 2027-01-01 07:23 runtime-engineer: code of S1 begun, paused for T1228. In koopa-rs-t1328, not committed, type-checks, not yet run: the three parts of the design (ir lower.rs, objects.rs, one_storage.rs; interp objects.rs) and the remedy in the message (P16; also cli refusals.rs). Next: the cases of CALLS-2100 to 2118 into address_cases.txt with P17 and P18, rows, guide, the sweep against ~/.cobaltite/scratch-moved/T1328sw/sweep.tsv.
- 2027-01-01 07:50 runtime-engineer: the programs of CALLS-2100 to 2120 and the remedy in programs are in address_cases.txt and calls.tsv; address_cases green in the pool. Not committed. Next: guide with its test, design (the words, P17, P18), sweep, Changed-results, precheck.
- 2027-01-01 13:15 runtime-engineer: return 1 (rules-reviewer) answered, no code change: P8 claim corrected (design/calls.md:317, title of calls-2108, selfcheck P8: reversal not reached under IBM big-endian), guide en/zh/ja:810 now "the storage of the method", T1328-code.tsv controls labelled MUT 1..10 with conditions and red rows (controls-labels.tsv), rule-against-rows claim qualified; commit 5472b5d935; precheck.py text e438ac095a ok; code gate submitted again. Logs stay those of e4155e931a (code unchanged); tests/precheck at 5472b5d935 to rerun when a pool machine is back.
- 2027-01-01 11:18 runtime-engineer: self-check logs of e4155e931a saved (precheck.log and tests.log: precheck of e4155e931 against e438ac095 ok 472 s, rules 46/46, address_beside_parameters 11, call_cases 24, check_for 47, json 33, interp micro_focus 245, objects 115, pointers 18, programs 100; controls.log 10 switches each red), gate proof whole, code submitted.
- 2027-01-01 09:26 runtime-engineer: committed e4155e931a in t1328 (guide with its test, design, rows, Changed-results with 12 names found by comparing the result lists of base and branch). Precheck ok on the same tree (8ecfc9e9da, before the lines on results), suites green, sweep of 528 programs the same (T1328-logs/sweep-of-the-code.tsv). The controls run in the pool from koopa-rs-t1328-base (scratch tree with a switch for each rule, to be removed): ~/.cobaltite/scratch-moved/T1328-code/controls.log. Next: controls.log, precheck on e4155e931a, submit.
- 2027-01-01 13:22 test-reviewer: unit test passed with conditions for the delivery. Read the code diff of e4155e931a (identical to 3684a43f51; only design/calls.md:317, guide en/zh/ja:810/822 and the title of calls-2108 in address_cases.txt changed after), design/calls.md and rows CALLS-2100..2120, 1923, 1927, 1931, address_cases.txt rows, the guide test p262 in address_beside_parameters.rs, docs en/zh/ja, tests-e4155e931a.log (= precheck-e4155e931a.log), precheck-text-3684a43f5.log, controls.log/controls-labels.tsv, sweep-of-the-code.tsv, mut-extra.py. Counts read: rules 46/46, address_beside_parameters 11/11, call_cases 24/24 (address_cases whole), check_for 47/47, json 33/33, micro_focus 245 (5 ignored pre-existing), objects 115/115, pointers 18/18, programs 100/100, ir lib 29, cli lib 8, interp lib 2; precheck e4155e931a ok 472 s; results_of_run 64678 programs, 12 changed all told; sweep 528 programs same in run/check/compiled/java; no Skipped/error/overflow/signal; controls 0..10 red rows match labels. Conditions for the delivery: MUT=11 (Area::Based filter, witness calls-2118-asked) and MUT=12 (guard of keep_values_of_method; mut-extra.py drops only is_micro_focus_objects, not is_method, so its label must say Micro Focus methods only, or drop both) to run when a machine returns; the tests-for.py suites not in the log (java programs/micro_focus/gnucobol/keyed_and_sorted/objects/looks, interp pcw/gnucobol/cics_options/micro_focus_prototypes/micro_focus_probes, cli with_data/table_cases, guide tests of other-results and three_ways) go to the delivery full test on the merged tree. No wait for a machine: code identical to the tested commit.

## Time

- 2026-12-31 22:26 → 22:49 task-investigator, loop 0 study
- 2026-12-31 22:49 → 2027-01-01 00:10 feasibility-checker, loop 0 study (about 65 min of it waiting for a machine)
- 2027-01-01 06:43 → 06:48 runtime-engineer, loop 2 code
- 2027-01-01 07:23 → 07:28 runtime-engineer, loop 2 code
- 2027-01-01 07:51 → 08:55 runtime-engineer, loop 2 code (more than half of it waiting for machines)
- 2027-01-01 06:21 → 2027-01-01 06:40 internal-designer, loop 1 design (goes on from a colleague's unfinished page)
- 2027-01-01 11:15 → 11:18 runtime-engineer, loop 2 code (self-check and submit)
- 2027-01-01 13:07 → 13:15 runtime-engineer, loop 2 code (return 1: docs, titles, controls labels; submit again)
- 2027-01-01 13:18 → 13:19 runtime-engineer, loop 2 code (return 2: controls labels, missing switches, wording; submit again)

## Result

S1 of T1328 (IBM, run) at e4155e931a in t1328: the value of a parameter BY VALUE of a method goes into a copy of its own at each INVOKE; ADDRESS OF the parameter is that of the copy; the refusal of an item whose storage a parameter has names the remedy. Rows CALLS-2100 to 2120, 1180, 1923, 1927, 1931; guide calls.md and other-results.md in en, zh, ja with tests; 12 programs told in the commit message under Changed-results. Precheck of e4155e931 against e438ac095 ok (472 s), controls 10 switches each red (selfcheck/T1328-logs/controls.log), sweep of 528 programs the same as designed (selfcheck/T1328-logs/sweep-of-the-code.tsv). Affected: IBM methods with ADDRESS OF a parameter or of an item with its storage (calls.md, "The address of a parameter of an IBM method", table of who is affected); Micro Focus unchanged (264 programs of the sweep).

## Notes for others
- 2026-12-31 22:17 pm: also S2 of studies/T1321.md: IBM method with SET ADDRESS OF a BY VALUE parameter writes over another item, status 0 (wrong data, first).
- 2026-12-31 22:49 pm: D1 yes (UCA078 in methods too), D2 yes (STICKY-LINKAGE for methods as for programs), D3 refuse by default until searched. S1 (IBM, 0.8 h) first and alone; S2 after T1140; S3 after T1135; S4 later. T1325 closes with T1135.
- 2027-01-01 00:11 pm: this task is S1 now (IBM, run; 1.5 h with rows and guide), on delivery 308; S2 is T1383, S3 and S4 are T1384.
- 2027-01-01 13:38 pm: unit passed (conditions for the delivery: MUT=11 Area::Based filter and MUT=12 guard to run when a machine returns, mut-extra.py; suites listed by tests-for.py absent from the log go to the delivery full test). No of machine today: ready for 312.
