---
id: T0193
title: MF DBCS - NODBSPACE padding executes, clearer refusals (feedback item 2)
owner: runtime-engineer
priority: high (user feedback 2026-12-22)
size: S
estimate_h: 0.5
actual_min: 6
progress: 85
state: running
worktree: ../koopa-rs-t0193-mf-dbcs
branch: t0193-mf-dbcs
depends: [T0190]
claims: [DBCS checks in semantics/IR (not crates/cobaltite-ir/src/lower.rs initial_value, owned by T0192)]
evidence: tasks/T0190-feedback-mf-dbcs-strictness.md (Result, Notes): HRLHLHDBCS0X, HRLHLHDBCS01S015, HRLHLHDBCS16, 40QTXoFe5w1Rp8oV1~mJeQ, coCjRdkXPXzYULBDaoBD8g, HRCDRHCDIR2J, HRLHLHDBCS0ZU902, HRLHLHDBCS01U777, HRCDRHCDIR4J
commits: []
updated: 2026-12-22 13:00
---
## Brief
Implement T0190's conclusions: (1) PIC N VALUE quoted literal stays refused; message says a quoted literal is alphanumeric and to use G"..."/N"...". (2) MOVE DBCS → longer alphanumeric: with NODBSPACE execute, pad with x"20"; with DBSPACE refuse, message names the three conflicting pages; odd pad refused. (3) DBCS compared with alphanumeric stays refused (message cites page). Tests per T0190 Result, page IDs in names. Docs en/zh/ja (semantic-rules, compatibility, evidence from T0190 Notes draft). Box down: write code/tests/docs, do not build or commit; report "ready for EC2" with commands.
## Time
- 2026-12-22 14:17 → (open) runtime-engineer
- 2026-12-22 12:54 → 13:00 runtime-engineer (6 min)
## Log
- 2026-12-22 12:55 runtime-engineer: started; finding refusal sites
- 2026-12-22 12:58 runtime-engineer: code: statements.rs check_micro_focus_dbcs_move (NODBSPACE pads x20; odd, EBCDIC, DBSPACE refused naming pages), national.rs compare message; 4 tests in micro_focus_dbcs.rs; VALUE message lives in lower.rs initial_value (T0192), not edited, see Notes; progress 55 (code+tests done, docs left)
- 2026-12-22 13:00 runtime-engineer: docs en/zh/ja: compatibility.md (MOVE, VALUE, comparison bullets of MF DBCS), evidence.md new section #mf-dbcs-strictness from T0190 Notes; semantic-rules.md has no DBCS MOVE rules, not changed. Not built (box down, not approved); no commit. Odd pad under NODBSPACE refused per PM brief (T0190 proposed executing any parity; refusing is the conservative reading, no page on half a DBCS space). progress 85 (code, tests, docs done; EC2 run + commit left). state blocked: waiting for EC2
- 2026-12-22 14:16 reviewer (pre-build, read-only): no confirmed bug; NODBSPACE detection dbcs_space()==[0x20,0x20] matches national.rs:86, runtime Kind::Text pads charset::local(b' ') (moves.rs:131), Java refuses DBCS items (java lib.rs:229). Doubts: (a) statements.rs:655 last arm also catches a source with reference modification/variable length (size(from)=None) yet says the receiver "length is not fixed" - wrong wording; (b) EBCDIC case in dbcs_move_to_longer_alphanumeric_nodbspace_pads_sbcs may hit an earlier refusal without the text CHARSET"EBCDIC" (author flagged); (c) VALUE message item (1) not done (in T0192 lower.rs), test only checks HRLHLHDBCS0X; (d) pre-existing: compatibility.md:4989 "DBCS items, PIC G | only for IBM" contradicts the MF DBCS section, not this change. Verdict: ready for EC2.
## Result
Uncommitted in worktree koopa-rs-t0193-mf-dbcs (branch t0193-mf-dbcs), not built:
- crates/cobaltite-ir/src/statements.rs check_micro_focus_dbcs_move: DBCS item -> longer fixed alphanumeric: NODBSPACE (dbcs space x"2020") and even pad -> runs, runtime move_to pads x"20" (native uses the same cbl_move_to); odd pad -> refused "half a DBCS space"; NODBSPACE with CHARSET"EBCDIC" -> refused; DBSPACE -> refused naming HRLHLHDBCS16, 40QTXoFe5w1Rp8oV1~mJeQ, coCjRdkXPXzYULBDaoBD8g and NODBSPACE.
- crates/cobaltite-ir/src/national.rs check_micro_focus_dbcs: comparison message adds G"..."/N"..." and that a quoted literal is alphanumeric (HRLHLHDBCS01S015).
- crates/cobaltite-interp/tests/micro_focus_dbcs.rs: new dbcs_value_quoted_literal_is_alphanumeric_refused, dbcs_move_to_longer_alphanumeric_nodbspace_pads_sbcs, dbcs_move_to_longer_alphanumeric_dbspace_refused, dbcs_compare_with_alphanumeric_refused; refusals() expectation for MOVE N TO X6 changed to HRLHLHDBCS16.
- docs/{,zh/,ja/}compatibility.md MF DBCS bullets; docs/{,zh/,ja/}evidence.md section mf-dbcs-strictness.
Not done: clearer VALUE message (lives in lower.rs initial_value, T0192's); see Notes.
Uncertain until run: the CHARSET"EBCDIC" refusal case (DBCS lowering under EBCDIC never tested before).
EC2: ec2.sh t0193-mf-dbcs 'cargo test --locked --no-fail-fast -p cobaltite-interp --test micro_focus_dbcs 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"; cargo test --locked -p cobaltite-rules --test manual_pages 2>&1 | grep -E "test result|FAILED|panicked|error:"; cargo check --locked --workspace --tests 2>&1 | grep -E "^(warning|error)" | sort | uniq -c'
## Notes for others
- To T0192 / PM (2026-12-22 13:00): the VALUE refusal text for item 1 is in crates/cobaltite-ir/src/lower.rs initial_value (Kind::Dbcs(Some(space), _) arm, `_ => return error(&clause, "an item of class DBCS needs ...")`), which T0192 owns. After T0192 merges, replace that string with: `"an item of class DBCS needs a DBCS literal (G\"...\" or N\"...\") or SPACE as its VALUE (HRLHLHDBCS0X, HRLHLHDBCS01U777): a quoted literal is alphanumeric even with DBCS characters (HRLHLHDBCS01S015), and quoted NCHAR literals need the directive NCHAR, which excludes DBCS (HRCDRHCDIR4J)"` and add `HRLHLHDBCS01S015` to the expectation in micro_focus_dbcs.rs dbcs_value_quoted_literal_is_alphanumeric_refused. Either T0193 continues after T0192, or T0192 takes this one line.

- PM 14:00: T0193 lower.rs VALUE message (Notes for others) goes to T0192 author when resumed.

- PM: add on resume: T0195 candidate B, NODBCHECK: invalid DBCS literal characters are a refusal citing HRCDRHCDIR2H, not a syntax error (national.rs:112).
