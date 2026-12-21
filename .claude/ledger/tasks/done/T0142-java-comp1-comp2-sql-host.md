---
id: T0142
title: Java runtime: COMP-1/COMP-2 SQL host variables (method 4 FLOAT included)
owner: java-engineer
priority: 3
size: M
estimate_h: 0.5
actual_min: 16
progress: 100
started: 2026-12-22 02:46
finished: 2026-12-22 02:58
state: merged
worktree: ../koopa-rs-t0142-java-comp-float-sql
branch: t0142-java-comp-float-sql
depends: [T0124]
claims: [crates/cobaltite-java runtime SQL host-variable conversion]
evidence: [Pro*COBOL 10.2 Table 11-2 (11-12), 11-14; T0124 de13bb66e NOT_YET oracle_method_4_float]
commits: [aaa7b0618, a0165931f, 9e20af3bc]
updated: 2026-12-22 03:11
---
## Brief

The Java runtime cannot read COMP-1/COMP-2 SQL host variables; T0124 listed oracle_method_4_float in NOT_YET. Implement them as the Rust side does (hex under IBM, binary under MF), remove the NOT_YET entry, cross-check byte for byte.

## Time
- 2026-12-22 02:46 → 02:58 java-engineer (12 min)
- 2026-12-22 03:08 → 03:11 java-engineer (4 min)

## Log
- 2026-12-22 02:46 java-engineer: started; worktree at de13bb66e
- 2026-12-22 02:52 java-engineer: Rust side read: hex = Machine::evaluate (IBM limited rules → Float, 18 digits = HexFloat.decimal()); binary = display_as(Readable) = Floating::display (= Cobol.show). Java refuses floats outside these two rule combos (rules.rs), so no other case. Implemented in CobolSql.java (Memory.hexadecimal, binaryFloating); NOT_YET entry removed; new shared test comp_1_and_comp_2_host_variables (0.1 in COMP-1/COMP-2, IBM and MF); docs input.md + compatibility.md Java EXEC SQL row en/zh/ja. progress 80 (code+test+docs, tests pending)
- 2026-12-22 02:58 java-engineer: EC2: check --workspace --tests 0 warnings; interp sql 116/116, java sql 117/117 (comp_1_and_comp_2_host_variables and oracle_method_4_float pass in both); manual_pages 2/2. Commit aaa7b0618. progress 100

- 2026-12-22 03:06 reviewer: aaa7b0618 approved. Java hostValue/hexadecimal mirror cobaltite-description/src/sql.rs:2378-2386 and 2430-2436 (hex = evaluate, 18 digits; binary little-endian = Floating::display via Cobol.show, 8/16 digits). Test values check out (X'4019999A' -> 0.10000002384185791, X'401999999999999A' -> 0.100000000000000006; MF COMP-2 0.09999999999999999 from Floating::put nearest_to_zero). NOT_YET removal justified. Nits: Java non-finite binary-float refusal untested (Rust Wrong::Fault, Java text Wrong, same text); test comment says COMP-1 gets 18 digits "as a MOVE to fixed point gets them" but MOVE takes 9 from COMP-1; zh/ja input.md new line says "Method 4" where the docs say 方式 4; notYet now unused.

- 2026-12-22 03:11 java-engineer: review nits: merged T0124 tip a55cba901 (a0165931f, no conflict); infinity refusal tested in comp_1_and_comp_2_host_variables (Rust and Java both "this is not a valid number"); test comment fixed (MOVE takes 9 digits from COMP-1); notYet removed (no callers; header only states the convention, which CobolDatabase still follows); zh/ja input.md kept "Method 4": input.md uses it 9 times and never 方式 4 (only compatibility.md has 方式 4). EC2: check 0 warnings, interp sql 116/116, java sql 117/117. Commit 9e20af3bc

## Result

- Commits aaa7b0618, merge a0165931f (T0124 tip a55cba901), 9e20af3bc (review nits) on t0142-java-comp-float-sql.
- CobolSql.java: hexadecimal COMP-1/COMP-2 host variables are read as HexFloat.fromCompN(..).decimal() (18 digits, as Machine::evaluate under IBM rules); binary ones are sent as Cobol.show gives them (Floating::display); non-finite binary → "this is not a valid number" (Fault::NotNumeric).
- oracle_method_4_float removed from NOT_YET; new test comp_1_and_comp_2_host_variables in crates/cobaltite-interp/tests/sql/cases.rs (IBM: 0.10000002384185791 / 0.100000000000000006; MF: 0.1 / 0.09999999999999999).
- Tests: cargo check --workspace --tests 0 warnings; interp --test sql 116 passed; java --test sql 117 passed; rules manual_pages 2 passed.
- Docs: docs/{,zh/,ja/}input.md (Method 4 note), docs/{,zh/,ja/}compatibility.md Java EXEC SQL row.
- Open: none. notYet removed. zh/ja input.md keep "Method 4" (the file's own term, 9 uses; 方式 4 only in compatibility.md).

## Notes for others

- 2026-12-22 04:35 pm: note: T0124 final tip is a55cba901 (on top of de13bb66e); merge both into the batch together.

- 2026-12-22 06:10 pm: merged in batch 191 (main 9dee63d7e).
