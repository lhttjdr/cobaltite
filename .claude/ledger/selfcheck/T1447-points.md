# T1447 — points (PM, 2027-01-02; tool task; from DESIGN-less design/interfaces + the user's 最优先)

P1 design/interfaces.md: index of areas and every shared surface with what it is, its contract (equivalence or rule), its consumers (dialects x fronts run/compiled/Java/native/analysis, other areas), and the tests/tables that pin the consumer side — each row cites files/lines that exist at HEAD.
P2 The coverage the 313 reds proved missing is in the list: grammars/Cobol.kg -> parser, semantics, diagrams pinned counts, source-units cases; ir/undefined.rs Place{size}, lower.rs by_storage/is_recursive, objects.rs keep_values -> interp, LLVM, Java areas.rs/Cobol.java, three_ways; messages/UCA codes -> messages.tsv, not_yet.tsv, differences.tsv, not-lowered.tsv; rules tables -> design/cases rows; docs en/zh/ja block parity.
P3 design/interfaces.tsv is machine-readable with fixed columns (surface, paths, contract, consumers, required, evidence); tests-for.py can read it (the selector grammar is defined); tests-for.py --check passes today with it.
P4 design/README.md item 8: a task design names the interfaces it touches and their consumers; reviews check the consumer-side tests exist; the it-design reads it.
P5 Known gaps are stated (entries 4/7 notes prose not machine-read, keep_values absent, three_ways cannot select by dialect, pool-only pins) — no silent omissions; gaps that block the mapping are a follow-up, not hidden.
P6 Selfcheck: 59 rows, matrix cells, mutation controls (6) caught, tests_for_test 8/8, ways_test 10/10, precheck_test 44/44, docs 11/11.
P7 T1447-2 code slice adds the reading + --check to tools/dev/tests-for.py and its tests; no behaviour change elsewhere.
