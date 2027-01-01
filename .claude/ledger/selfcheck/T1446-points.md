# T1446 — points (PM, 2027-01-02; tool task; from design/tests-for.md and cases TSF-001..TSF-055)

P1 tests-for.py reads design/interfaces.tsv per T1447's contract (no second table of surfaces); the T1447 row edits it needs are listed (three_ways concrete selections for java.*/ir.model/ir.place.size; test:cli:reads on ir.model/ir.lower.recursion; tables + selection on messages.uca; tables on messages.three_ways/not_lowered; new messages.cli row; `tables` in the selector grammar) — T1447-2 applies them.
P2 The new `tables` selector and the mapped cross-front checks: the 313 lessons are mapped — *.kg/parser -> parser tests + diagrams pinned + three_ways selection for affected dialects; undefined.rs, Java runtime, lowering, messages/UCA -> three_ways selection (run/compiled/Java) + messages.tsv/not_yet.tsv/differences.tsv consistency (a row with no difference or a difference with no row fails); docs/using en -> zh/ja block parity tests.
P3 precheck.sh wiring: tables in rules step, mapped checks in tests step; golden/whole three_ways/oracle skipped and named in the output (nothing silent); cost table states what each task runs and where (pool vs devbox per rules).
P4 The task-work skill change: Public surface checklist + Result block — text designed here; applied with T1448's skill edits without conflict (one agreed text).
P5 Backward-compatible: `tests-for.py --check` stays green with the current tests-for.tsv; tests_for_test.py cases added (8 -> more) and all pass; precheck_test.py stays green; docs tests 11/11.
P6 Selfcheck: model 55/55 and matrix 73 rows pass; today.log 21 valid paths; tests-for.tsv test column filled in T1446-2 (rows are no-test until then, stated).
P7 No behaviour change outside tools/dev and the skill text; no product code change.
