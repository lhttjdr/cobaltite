# Delivery 309: notes for the docs check

Members (closed 2027-01-01 01:07): T1178, T1156, T1276, T1318, T1268, T1150+T1286, T1277, T1316; T1279 if it passes before the full test. Everything else goes to 310.

- T1156: design/shared-storage.md:339 cites 3021-3-605-60 pp. 412 and 424; the reference to the standard is on p. 413 only. docs/evidence/README.md#subscripts-of-set: add the Hitachi books searched with the chain 3021-3-602-50 p. 117, 3021-3-605-60 p. 455, X3.23-1985 VI-128 (design-reviewer's text in gates.tsv).
- T1125: docs/using/calls.md (en, zh, ja) on E(5 / J): compiled GnuCOBOL ADD leaves it to the runtime (CHK-057); needs a run (COMPUTE, signed and binary receivers, IBM) before the sentence is narrowed.
- T1207 (when it is in a batch): cargo test -p cobaltite-cli --features mq --test mq_mode belongs to the full test.

## Joins of 309

- T1318 (t1318, 4ce95ca0f6): the new ends of file_cases.txt, design/cases/files.tsv and docs/evidence/README.md one behind the other, not with merge-file --union (it mixes the cases); then apply selfcheck/T1318-logs/after-t1298.patch (second cut for LPT1). Closes T1210.
- T1323 and T1331 (on T1178) both add rows at the end of copy-replace.tsv.
- T1265 slice 1 and T1278 rest on t1150-2 (T1150, T1286): join that first.
- branches evid-1231 (in b308-docs already) and evid-0101 (dede6cf3b6): two evidence sections to be taken in.
- T1318 after after-t1298.patch: repeat FILES-1219, 1232, 1233, 1460, 1462, 1488, 1489, the guide's test and dev_stdout_is_a_device_however_it_is_redirected.
- T1276 (t1276, 8e1f093c7): SHS-188 extfirst/extcomp6 stay not yet (T1370).
- T1277 (t1277, d459b2115b): the full Oracle run must show hostjust49 in run, compiled and Java; format_corpus a_small_corpus and the parser diagrams were left to the batch.

- Before the full test: join t1156-chk (five CHK cases, their rows, checks-of-operations.md, one row of other-results.md), and T1268's correction of COV-016.
