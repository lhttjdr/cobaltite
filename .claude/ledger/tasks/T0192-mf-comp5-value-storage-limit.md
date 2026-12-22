---
id: T0192
title: MF COMP-5/COMP-X VALUE limited by storage, not picture (feedback item 3)
owner: runtime-engineer
priority: high (user feedback 2026-12-22)
size: S
estimate_h: 0.5
actual_min: 6
progress: 70
started: 2026-12-22 12:45
state: blocked
worktree: ../koopa-rs-t0192-comp5-value
branch: t0192-comp5-value
depends: [T0191]
claims: [crates/cobaltite-ir/src/lower.rs, crates/cobaltite-rules/rules/MF-run.toml, docs/semantic-rules.md, docs/compatibility.md]
evidence: tasks/T0191-feedback-mf-comp5-hex-value.md (Result, Notes): HRLHLHCLANU014F002, HRLHLHCLANU943, HRLHLHPDF40R, x8Z6XLzodKj7q_Fs5M9XZQ, uisckb.htm/uiadis.htm, HRCDRHCDIR73
commits: []
updated: 2026-12-22 12:51
---
## Brief
Implement T0191's proposal: under MF, a VALUE on COMP-5/COMP-X is accepted if it fits the allocated bytes (signedness respected), stored as a number in native byte order; still refused beyond storage, negative on unsigned, lost non-zero decimals. COMP/BINARY/DISPLAY keep the picture limit. Start at crates/cobaltite-ir/src/lower.rs:1407. The 5 tests proposed in T0191 Result (page IDs in names). Docs en/zh/ja: semantic-rules.md, compatibility.md, MF-run.toml comment, evidence.md from T0191 Notes draft. Box is down: write code and tests, do not commit untested; report "ready for EC2" with the exact test commands; the PM resumes you when the box is up.
## Time
- 2026-12-22 12:45 → 12:51 runtime-engineer (6 min)
## Log
- 2026-12-22 12:45 runtime-engineer: started; read T0191 Result, worktree at bb3aa4898
- 2026-12-22 12:48 runtime-engineer: lower.rs initial_value, Kind::Number: new branch for Repr::Wrapped (MF COMP-5/COMP-X only; comp-5 = "wraps" is set only in MF-run.toml): refuse negative without S, dropped non-zero decimals, value outside the signed/unsigned byte range; else store with put(.., checked=false). Other reprs unchanged (picture limit). Also closes a hole: PIC X(2) COMP-5 VALUE 70000 used to pass the digit check (5 digits) and wrap silently; now refused.
- 2026-12-22 12:49 runtime-engineer: 5 tests in crates/cobaltite-interp/tests/micro_focus.rs after hexadecimal_numeric_literals (names as T0191 proposed). Paths outside claims touched (no running/review task claims them, checked): micro_focus.rs, docs/evidence.md, docs/zh|ja/* (the en files' translations).
- 2026-12-22 12:50 runtime-engineer: docs en/zh/ja: semantic-rules.md (comp-5 bullet), compatibility.md (paragraph after hex literals; no version-table cell changes: no row covers VALUE on COMP-5), evidence.md (section with anchor mf-comp5-value-storage, from T0191 Notes), MF-run.toml comment. No todo.md entry existed.
- 2026-12-22 12:51 runtime-engineer: not built (box down, not approved). progress 70% = code+tests+docs written, EC2 test run and commit remain. state blocked: waiting for EC2.
## Result
Not committed yet (untested). Uncommitted changes in the worktree, 12 files (+174/-1).

Ready for EC2 (`ec2.sh t0192-comp5-value '<cmd>'`):
1. `cargo test --locked --no-fail-fast -p cobaltite-interp --test micro_focus 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"`
2. `cargo test --locked --no-fail-fast -p cobaltite-interp --test programs 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"` (programs.rs:219 picture refusal unchanged)
3. `cargo test --locked --no-fail-fast -p cobaltite-rules --test manual_pages 2>&1 | grep -E "test result|FAILED|panicked|error:"`
4. `cargo check --locked --workspace --tests 2>&1 | grep -E "^(warning|error)" | sort | uniq -c`

Points to watch in the run: `num_bigint::BigInt::ZERO` (needs num-bigint >= 0.4.4; runtime already uses it); DISPLAY of PIC 9(4) COMP-5 = 35561 relies on MF display width digits+1 (moves.rs:411).
## Notes for others

- PM 13:00: blocked on EC2 approval (box down); code/tests/docs written uncommitted; resume author when box is up.
