---
id: T1160
title: Program pointers: Java ends for a pointer to a separate program when the caller contains one of that name; SET P TO ENTRY of a library routine gives an address without a word
short: 程序指针：Java 找错同名程序、库例程地址不报
state: ready-to-merge
priority: high
size: S
estimate_h: 1.5
owner: runtime-engineer
worktree: ../koopa-rs-t1160-library-address
branch: t1160-library-address
depends: [T1108]
claims: []
progress: 100
actual_min: 98
commits: ce2758876 c019f5a49
batch: 302
---

## Brief

Two existing defects found by the design of T1108 (its task file, Notes): (1) Java 'P is not among the programs'; (2) SET P TO ENTRY "MQCONN" gives an error-procedure address without a word.

## Log
- 2026-12-30 15:57 items of the 24 cases for the graph, on batch 302: 7ba2d5595. rows_and_programs and the whole table program_address_cases green in the pool, docs tests 11 of 11.
- 2026-12-30 13:33 code, rows PGA-138 to 163, guide in three languages: ce2758876. Self-check selfcheck/T1160-code.tsv, logs selfcheck/T1160-logs.
- 2026-12-30 13:33 The message has no "not supported" in front: with it `cobaltite test` ends the whole suite (exit 42), today only that test case is in error.

## Time
- 2026-12-30 13:41 → 2026-12-30 14:34 runtime-engineer, return 1, 53 min
- 2026-12-30 12:48 → 2026-12-30 13:33 runtime-engineer, 45 min

## Result
HAND-OVER 2, c019f5a49 (on ce2758876), a reply to each point of selfcheck/T1160-review-2.md:
1. Words "a routine of the run-time system, which no pointer can call in Cobaltite", for ADDRESS OF PROGRAM too (PGA-034). Refused names: PGA-164 MQSUB, 165 CBLDCADT, 166 MFU_GET_FILE. The study is corrected.
2. The guide has a table by family: what a CALL of the name needs and where it runs; its example is SQLPRC, which runs in all three ways. Tried: PGA-161, 167, 168, 169, the MQI with a queue manager (tools/mq-test.sh). Found on the way: [[calls]] does not help for MFU_..., and in a Pro*COBOL program the routine of SQLLIB is executed itself (PGA-170); the guide says both.
3. PGA-160: Java is `no`, its words tested.
4. The line "A source is affected only if" has the case, en, zh, ja.
5. json.md says --for run or compile, for both IDs, tested with java alone; the guide says that compile warns also where [[calls]] answers.
6. "A CALL of this address ends the run".
7. PGA-162 in all three ways, literal and item. Java had the name without quotation marks for IBM: corrected.
8. The guide and json.md give the ID for --json alone; compile and java tell the text.
precheck.log is red for one test of main (three_ways, PGA-135), which batch 301 corrects.
HAND-OVER ce2758876: for Micro Focus the CALL of a pointer set TO ENTRY of a routine of the run-time system names the routine (run, compiled, Java); a literal is told before the run, ID run.program.routine-address. Precheck ok, 0 of 48319 programs changed.

## Notes for others
- Red in this branch, and by reading in main (not run there): three_ways::no_other_program_of_the_tests_has_text_before_it, for the program of PGA-135 in program_address.rs (from 825c41fcb).
- ADDRESS OF PROGRAM "MQCONN" ends the run and has no warning before it; TO ENTRY has one now.

## Decision of the PM, 2026-12-30 12:45
Part 1 (Java, namesake) is done by T1108 (PGA-119). Part 2, D1: (c): the message at the CALL is corrected and a warning comes before the run; valid programs do not stop.
