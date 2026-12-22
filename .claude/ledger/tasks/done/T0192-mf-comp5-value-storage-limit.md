---
id: T0192
title: MF COMP-5/COMP-X VALUE limited by storage, not picture (feedback item 3)
owner: runtime-engineer
priority: high (user feedback 2026-12-22)
size: S
estimate_h: 0.5
actual_min: 11
progress: 100
started: 2026-12-22 12:45
finished: 2026-12-22 14:46
state: merged
worktree: ../koopa-rs-t0192-comp5-value
branch: t0192-comp5-value
depends: [T0191]
claims: [crates/cobaltite-ir/src/lower.rs, crates/cobaltite-rules/rules/MF-run.toml, docs/semantic-rules.md, docs/compatibility.md]
evidence: tasks/T0191-feedback-mf-comp5-hex-value.md (Result, Notes): HRLHLHCLANU014F002, HRLHLHCLANU943, HRLHLHPDF40R, x8Z6XLzodKj7q_Fs5M9XZQ, uisckb.htm/uiadis.htm, HRCDRHCDIR73
commits: [0770082ad]
updated: 2026-12-22
---
## Brief
Implement T0191's proposal: under MF, a VALUE on COMP-5/COMP-X is accepted if it fits the allocated bytes (signedness respected), stored as a number in native byte order; still refused beyond storage, negative on unsigned, lost non-zero decimals. COMP/BINARY/DISPLAY keep the picture limit. Start at crates/cobaltite-ir/src/lower.rs:1407. The 5 tests proposed in T0191 Result (page IDs in names). Docs en/zh/ja: semantic-rules.md, compatibility.md, MF-run.toml comment, evidence.md from T0191 Notes draft. Box is down: write code and tests, do not commit untested; report "ready for EC2" with the exact test commands; the PM resumes you when the box is up.
## Time
- 2026-12-22 12:45 → 12:51 runtime-engineer (6 min)
- 2026-12-22 14:16 → 14:18 runtime-engineer (2 min)
- 2026-12-22 14:43 → 14:46 runtime-engineer (3 min)
## Log
- 2026-12-22 12:45 runtime-engineer: started; read T0191 Result, worktree at bb3aa4898
- 2026-12-22 12:48 runtime-engineer: lower.rs initial_value, Kind::Number: new branch for Repr::Wrapped (MF COMP-5/COMP-X only; comp-5 = "wraps" is set only in MF-run.toml): refuse negative without S, dropped non-zero decimals, value outside the signed/unsigned byte range; else store with put(.., checked=false). Other reprs unchanged (picture limit). Also closes a hole: PIC X(2) COMP-5 VALUE 70000 used to pass the digit check (5 digits) and wrap silently; now refused.
- 2026-12-22 12:49 runtime-engineer: 5 tests in crates/cobaltite-interp/tests/micro_focus.rs after hexadecimal_numeric_literals (names as T0191 proposed). Paths outside claims touched (no running/review task claims them, checked): micro_focus.rs, docs/evidence.md, docs/zh|ja/* (the en files' translations).
- 2026-12-22 12:50 runtime-engineer: docs en/zh/ja: semantic-rules.md (comp-5 bullet), compatibility.md (paragraph after hex literals; no version-table cell changes: no row covers VALUE on COMP-5), evidence.md (section with anchor mf-comp5-value-storage, from T0191 Notes), MF-run.toml comment. No todo.md entry existed.
- 2026-12-22 12:51 runtime-engineer: not built (box down, not approved). progress 70% = code+tests+docs written, EC2 test run and commit remain. state blocked: waiting for EC2.
- 2026-12-22 14:16 reviewer (pre-build, read-only, 14:12-14:16): no confirmed bug. lower.rs:1413-1438 types check (Decimal{value:i128,scale:i32}, Number.scale i32, rescaled->BigInt, BigInt::ZERO with num-bigint 0.4.8 in Cargo.lock, Repr imported); Wrapped only from MF comp-5="wraps"; put(checked=false) on Wrapped writes negative as two's complement (S9(4) -32768 -> 00 80 ok); DISPLAY width digits_shown+1 (moves.rs:411) gives 35561/65535. Tests placed before a doc comment, no #[test] stolen. Docs en/zh/ja consistent, CJK spacing ok; no version-table row covers VALUE on COMP-5. Nit: none blocking. Verdict: ready for EC2 as written.
- 2026-12-22 14:18 runtime-engineer: PM addition from T0193 Notes: lower.rs initial_value Kind::Dbcs arm now gives T0193's exact text (G"..."/N"...", HRLHLHDBCS01S015, HRCDRHCDIR4J). New test `dbcs_value_quoted_literal_message_hrlhlhdbcs01s015` at the end of crates/cobaltite-interp/tests/micro_focus_dbcs.rs (full text for PIC N VALUE "日本"; PIC G VALUE 'ab' names HRLHLHDBCS01S015). T0193's own test `dbcs_value_quoted_literal_is_alphanumeric_refused` is in T0193's worktree (not edited here); its expectation "HRLHLHDBCS0X" is still a substring of the new text, so it passes either way. micro_focus_dbcs.rs is also changed by T0193 (other place): expect a trivial merge. Not built. progress 70%.
- 2026-12-22 14:45 runtime-engineer: EC2 (i-0cab28ba985ef241e): interp micro_focus 131 passed/0 failed (3 ignored), micro_focus_dbcs 19/0, programs 68/0, rules manual_pages 2/2; cargo check --locked --workspace --tests 0 warnings; the 6 new tests listed and run. Committed 0770082ad. target/tmp removed, ec2.md line removed, box left up for the round. progress 100% (code, tests, docs, green run, commit).
## Result
Commit 0770082ad on t0192-comp5-value (13 files).
- lower.rs initial_value: MF COMP-5/COMP-X (Repr::Wrapped) VALUE limited by the bytes (HRLHLHCLANU943, HRLHLHPDF40R); refused beyond bytes, negative without S, dropped non-zero decimals; COMP/BINARY/COMP-3/DISPLAY unchanged. DBCS VALUE refusal with T0193 text (HRLHLHDBCS01S015, HRCDRHCDIR4J).
- Tests: 5 in micro_focus.rs (mf_comp5_*, mf_compx_value_above_picture_uisckb, mf_comp_value_above_picture_still_refused_hrlhlhpdf40r), 1 in micro_focus_dbcs.rs (dbcs_value_quoted_literal_message_hrlhlhdbcs01s015). EC2: micro_focus 131/0, micro_focus_dbcs 19/0, programs 68/0, manual_pages 2/2, workspace check 0 warnings.
- Docs en/zh/ja: semantic-rules.md, compatibility.md (no version-table cell change), evidence.md (#mf-comp5-value-storage); MF-run.toml comment.
- Open: T0193 also edits micro_focus_dbcs.rs (other place); its test still passes with the new text (HRLHLHDBCS0X substring). Not run: full suite, Java/native (they use the IR bytes; batch run covers them).
## Notes for others

- PM 13:00: blocked on EC2 approval (box down); code/tests/docs written uncommitted; resume author when box is up.

- 2026-12-22 15:32 pm: merged in batch 199 (main 16a7154cb, pushed).
