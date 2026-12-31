---
id: T1207
title: "MQI: only the bytes a CALL names must be known"
short: "MQ：只检查实际用到的字节"
state: blocked
wait_reason: "代码已通过；同一分支的 T1228 代码通过后一起做单元测试"
priority: high
size: S
estimate_h: 3.5
batch: 311
depends: [T1141]
claims: []
progress: 45
updated: 2027-01-01 07:01
parent: T1141
kind: code
phases: [study, design, code, unit]
---

## Brief

Slice B of studies/T1141.md (section 3): MQINQ by its selectors, output-only fields left out. Test with the stub libmqic_r.so (~/.cobaltite/scratch-moved/T1141/stub), first a trial in the pool with feature mq.

## Log

- 2027-01-01 02:16 pm: at work (agent and precheck in the pool seen at 02:01); final design 0b93facde6 of t1273 sent

- 2027-01-01 02:01 pm: goes with T1228 (one engineer, a124c27096026e2df); T1228 slice B follows the decision P16 first
- 2026-12-31 22:15 task-investigator: study written: studies/T1207.md (same mechanism as DL/I, not as CICS; T1141 section 3 checked against the pages, selection fields of MQGET corrected; P4 of the points disagrees with the brief). Read only: no build with the feature mq here.
- 2026-12-31 22:15 pm: decisions: output-only fields stay out (P4 of T1207-points.md: input field); selection fields only with their match option; PutApplName is output; 3.5 h, one task.
- 2026-12-31 23:12 feasibility-checker: study passed, see "Checked" in studies/T1207.md
- 2026-12-31 23:13 pm: study passed; MsgToken and the UNDER_CURSOR options as the checker found; output found by a filler in the marked bytes.
- 2026-12-31 23:38 internal-designer: design in the same branch t1228 (097793083b): design/mqi.md, new table design/cases/mqi.tsv, MQI-001 to 045. Fields which the pages call ignored, beside those of the study: Context, Timeout, WaitInterval, Signal1 and 2, AlternateUserId, DynamicQName of MQPUT1, MsgId and CorrelId with the NEW options, group fields with LOGICAL_ORDER, MQGMO_UNLOCK. Model of fields and filler: 51 results agree with the rows. First step of the code: mq.sh of T1228-fc (programs with marks did not reach the CALL yet).
- 2026-12-31 23:48 internal-designer: after return 1 (495aa13ae4): P13, P14: DataLength and Hobj get the filler, Hconn after a failed MQCONN is not known; MQI-046 to 051. Filler now negative in both byte orders, as Expiry can exceed 999 999 999. Newly stops: a use of Hconn after a failed MQCONN.
- 2027-01-01 00:25 runtime-engineer: code, guide, unit tests, 104 programs and the stand-in client written in a scratch worktree koopa-rs-t1228-mq (mine, detached, goes when both are committed), first run queued. Progress 60.
- 2027-01-01 01:20 runtime-engineer: committed 5c23a3c69d, behind T1228. With the queue manager: 25 of 25 of mq_mode, MQI-044 included.

## Time
- 2026-12-31 23:50 → 2027-01-01 02:53 runtime-engineer: counted at T1228 (after T1228 in the same session)

## Result

- **Done:** a CALL of the MQI asks for the fields and bytes which its page tells the program to fill; what the client wrote is found by a filler and is known. Rows MQI-001 to 051: 104 programs with a stand-in client, run and compiled; unit tests of each field with and without its option.
- **Commit (branch t1228):** 5c23a3c69d.
- **Affected:** programs which stopped at such a CALL go on. A use of Hconn after a failed MQCONN or MQCONNX stops; DataLength and Hobj keep what they had after a failure (they got 0). docs/execution/communication.md, "The bytes which a call uses", and two lines of docs/using/other-results.md (en, zh, ja).
- **Measured (MQI-044):** the C client 9.4.5.1 writes 0 into the excess integers of MQINQ, which p. 689 has unchanged; they are known then. In the row, the design and docs/evidence/cics-mq.md.
- **Not in the design, changed there:** OpenTP1 keeps `bytes()` in a trait of its own, WholeArguments. Where no text of the run has MQCONN (a name read from a file) compiled programs cannot follow Hconn, so run and compiled both leave the item as it was.
- **Found beside it:** the remedy in the message of ir/src/hostfd.rs:436 (`--unspecified UFI039=unguaranteed UFI040=... UFI041=...`) does not work as written: the option takes one value, the others are taken for files. nested.rs:200 has the same words.
