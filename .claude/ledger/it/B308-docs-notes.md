# Delivery 308: notes for the docs check

From the integration designer; correct on the joined tree, en/zh/ja.

- functions.md lacks three refusals of T1144: a LINKAGE argument, SIGN in the result, NOBOUND with NOBOUNDOPT.
- Only when T1125 and T1135 are both in: checks-of-operations.md:336 and :338 are untrue then.

Beside the full test: `two_runs` and `two_runs_sequences` alone on a machine; NIST in Java after the last Java change; ODBC only with T1125; T0702 is untried on Windows.

- Guide of files (Micro Focus): a WRITE of a record shorter than the area writes the bytes behind it, also undefined ones, and no message tells it yet (T1273, study under way; decided 2026-12-31: does not hold 308, the bytes are those of today). T1217 gives it more reach. Say "not yet" in the guide where T1217 describes WRITE.
- functions.md: owner is the docs-writer of the 308 docs check.
- design/calls.md:271 and row CALLS-1925 (T1140): IBM CANCEL is no defect. After a dynamic CALL (DYNAM, name in an item) the address is NULL as the page wants; after a static CALL CANCEL does nothing (LR 6.4 p. 327), so the address stays. RECURSIVE, THREAD and methods remain the defect. Trials: studies/T1321.md lines 34 to 45.
- docs/execution/semantic-rules.md, row `run.program-names`: CHAIN is missing (case 347 shows the line for it), en, zh, ja.
- docs/evidence/README.md: three sections of branch evid-1231 (9bd1a08e29) to be taken in.
