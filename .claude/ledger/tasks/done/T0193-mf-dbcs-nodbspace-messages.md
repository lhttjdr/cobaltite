---
id: T0193
title: MF DBCS - NODBSPACE padding executes, clearer refusals (feedback item 2)
owner: runtime-engineer
priority: high (user feedback 2026-12-22)
size: S
estimate_h: 0.5
actual_min: 17
progress: 100
state: merged
worktree: ../koopa-rs-t0193-mf-dbcs
branch: t0193-mf-dbcs
depends: [T0190]
claims: [DBCS checks in semantics/IR (not crates/cobaltite-ir/src/lower.rs initial_value, owned by T0192)]
evidence: tasks/T0190-feedback-mf-dbcs-strictness.md (Result, Notes): HRLHLHDBCS0X, HRLHLHDBCS01S015, HRLHLHDBCS16, 40QTXoFe5w1Rp8oV1~mJeQ, coCjRdkXPXzYULBDaoBD8g, HRCDRHCDIR2J, HRLHLHDBCS0ZU902, HRLHLHDBCS01U777, HRCDRHCDIR4J
commits: [fe99333a7]
updated: 2026-12-22
---
## Brief
Implement T0190's conclusions: (1) PIC N VALUE quoted literal stays refused; message says a quoted literal is alphanumeric and to use G"..."/N"...". (2) MOVE DBCS → longer alphanumeric: with NODBSPACE execute, pad with x"20"; with DBSPACE refuse, message names the three conflicting pages; odd pad refused. (3) DBCS compared with alphanumeric stays refused (message cites page). Tests per T0190 Result, page IDs in names. Docs en/zh/ja (semantic-rules, compatibility, evidence from T0190 Notes draft). Box down: write code/tests/docs, do not build or commit; report "ready for EC2" with commands.
## Time
- 2026-12-22 14:48 → 14:54 reviewer (6 min)
- 2026-12-22 14:43 → 14:48 runtime-engineer (5 min)
- 2026-12-22 14:17 → 14:23 runtime-engineer (6 min)
- 2026-12-22 12:54 → 13:00 runtime-engineer (6 min)
## Log
- 2026-12-22 12:55 runtime-engineer: started; finding refusal sites
- 2026-12-22 12:58 runtime-engineer: code: statements.rs check_micro_focus_dbcs_move (NODBSPACE pads x20; odd, EBCDIC, DBSPACE refused naming pages), national.rs compare message; 4 tests in micro_focus_dbcs.rs; VALUE message lives in lower.rs initial_value (T0192), not edited, see Notes; progress 55 (code+tests done, docs left)
- 2026-12-22 13:00 runtime-engineer: docs en/zh/ja: compatibility.md (MOVE, VALUE, comparison bullets of MF DBCS), evidence.md new section #mf-dbcs-strictness from T0190 Notes; semantic-rules.md has no DBCS MOVE rules, not changed. Not built (box down, not approved); no commit. Odd pad under NODBSPACE refused per PM brief (T0190 proposed executing any parity; refusing is the conservative reading, no page on half a DBCS space). progress 85 (code, tests, docs done; EC2 run + commit left). state blocked: waiting for EC2
- 2026-12-22 14:16 reviewer (pre-build, read-only): no confirmed bug; NODBSPACE detection dbcs_space()==[0x20,0x20] matches national.rs:86, runtime Kind::Text pads charset::local(b' ') (moves.rs:131), Java refuses DBCS items (java lib.rs:229). Doubts: (a) statements.rs:655 last arm also catches a source with reference modification/variable length (size(from)=None) yet says the receiver "length is not fixed" - wrong wording; (b) EBCDIC case in dbcs_move_to_longer_alphanumeric_nodbspace_pads_sbcs may hit an earlier refusal without the text CHARSET"EBCDIC" (author flagged); (c) VALUE message item (1) not done (in T0192 lower.rs), test only checks HRLHLHDBCS0X; (d) pre-existing: compatibility.md:4989 "DBCS items, PIC G | only for IBM" contradicts the MF DBCS section, not this change. Verdict: ready for EC2.
- 2026-12-22 14:23 runtime-engineer: review fixes (write-only): (a) statements.rs split the no-fixed-length arm into sending/receiving messages, tests MOVE N(1:1) TO X6 and MOVE N TO X6(1:5); (b) DBCS items are refused with CHARSET"EBCDIC" in lower.rs kind_of, so my EBCDIC arm was dead: removed, test now asserts 'DBCS items with CHARSET"EBCDIC"'; (d) compatibility.md DBCS PIC G row (en/zh/ja) now says MF DBCS runs; T0195-B: options.rs Settings.dbcs_check (DBCHECK default, take_dbcs), national.rs invalid DBCS literal: DBCHECK error 1048 / NODBCHECK refusal, both citing HRCDRHCDIR2H; tests dbcs_literal_check + micro_focus_dbcs_levels assertion; docs bullet en/zh/ja. options.rs is outside my claims (T0196 edits other lines of it, HOSTARITHMETIC ~3372; mine: struct field ~65, new() ~764, take_dbcs ~1301, comment ~3270, test ~4178). compatibility.md also claimed by T0192 (other section). progress 85 (EC2 + commit left)
- 2026-12-22 14:48 runtime-engineer: EC2 (CARGO_INCREMENTAL=0): cobaltite-rules --lib 37/37 (incl. micro_focus_dbcs_levels), manual_pages 2/2, mf_directives 2/2, cobaltite-interp micro_focus_dbcs 23/23, micro_focus 126 passed 3 ignored; cargo check --workspace --tests: 0 warnings. Commit fe99333a7 on t0193-mf-dbcs. target/tmp deleted; ec2.md line removed (box left up per PM). progress 100 (all brief items except VALUE message, handed to T0192); state review
- 2026-12-22 14:53 reviewer (fe99333a7, read-only): no confirmed bug. statements.rs:636-663 sender/receiver no-fixed-length arms correct (tests N(1:1), X6(1:5)); EBCDIC arm removal OK (kind_of refuses first, test asserts it); options.rs:1301 take_dbcs DBCHECK/NODBCHECK, plain DBCHECK is Effect::None via MF_DEFAULTS (2613, 3329), NODBCHECK via 3273; national.rs:111-118 DBCHECK error 1048 / NODBCHECK refusal, both cite HRCDRHCDIR2H; dbcs_literal_check covers default, NODBCHECK, last-wins both ways, valid literal. Docs en/zh/ja match, CJK spacing OK, anchors exist. Doubts (minor): (a) compat VALUE bullet cites HRLHLHDBCS01S015 but the VALUE message lacks it until T0192 takes the lower.rs line; (b) refused() uses any(), so the NODBCHECK DBCHECK case would also pass if DBCHECK raised a directive refusal (it does not). Verdict: approve for batch.
## Result
Committed fe99333a7 (branch t0193-mf-dbcs), green on EC2: rules lib 37/37, manual_pages 2/2, mf_directives 2/2, interp micro_focus_dbcs 23/23, micro_focus 126/126 (3 ignored), check 0 warnings. The VALUE message (item 1) is left to T0192 (see Notes).
Uncommitted in worktree koopa-rs-t0193-mf-dbcs (branch t0193-mf-dbcs), not built:
- crates/cobaltite-ir/src/statements.rs check_micro_focus_dbcs_move: DBCS item -> longer fixed alphanumeric: NODBSPACE (dbcs space x"2020") and even pad -> runs, runtime move_to pads x"20" (native uses the same cbl_move_to); odd pad -> refused "half a DBCS space"; NODBSPACE with CHARSET"EBCDIC" -> refused; DBSPACE -> refused naming HRLHLHDBCS16, 40QTXoFe5w1Rp8oV1~mJeQ, coCjRdkXPXzYULBDaoBD8g and NODBSPACE.
- crates/cobaltite-ir/src/national.rs check_micro_focus_dbcs: comparison message adds G"..."/N"..." and that a quoted literal is alphanumeric (HRLHLHDBCS01S015).
- crates/cobaltite-interp/tests/micro_focus_dbcs.rs: new dbcs_value_quoted_literal_is_alphanumeric_refused, dbcs_move_to_longer_alphanumeric_nodbspace_pads_sbcs, dbcs_move_to_longer_alphanumeric_dbspace_refused, dbcs_compare_with_alphanumeric_refused; refusals() expectation for MOVE N TO X6 changed to HRLHLHDBCS16.
- docs/{,zh/,ja/}compatibility.md MF DBCS bullets; docs/{,zh/,ja/}evidence.md section mf-dbcs-strictness.
Not done: clearer VALUE message (lives in lower.rs initial_value, T0192's); see Notes.
Review fixes 14:17: sender/receiver no-fixed-length messages split; EBCDIC arm removed (DBCS items already refused under EBCDIC); PIC G row fixed; NODBCHECK (T0195-B) in options.rs + national.rs with test dbcs_literal_check. Least sure until run: ref-mod tests assume a reference-modified DBCS item keeps Kind::Dbcs.
EC2: ec2.sh t0193-mf-dbcs 'cargo test --locked --no-fail-fast -p cobaltite-rules --lib micro_focus_dbcs_levels 2>&1 | grep -E "test result|FAILED|panicked|error:"; cargo test --locked --no-fail-fast -p cobaltite-interp --test micro_focus_dbcs 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"; cargo test --locked -p cobaltite-rules --test manual_pages 2>&1 | grep -E "test result|FAILED|panicked|error:"; cargo check --locked --workspace --tests 2>&1 | grep -E "^(warning|error)" | sort | uniq -c'
## Notes for others
- To T0192 / PM (2026-12-22 13:00): the VALUE refusal text for item 1 is in crates/cobaltite-ir/src/lower.rs initial_value (Kind::Dbcs(Some(space), _) arm, `_ => return error(&clause, "an item of class DBCS needs ...")`), which T0192 owns. After T0192 merges, replace that string with: `"an item of class DBCS needs a DBCS literal (G\"...\" or N\"...\") or SPACE as its VALUE (HRLHLHDBCS0X, HRLHLHDBCS01U777): a quoted literal is alphanumeric even with DBCS characters (HRLHLHDBCS01S015), and quoted NCHAR literals need the directive NCHAR, which excludes DBCS (HRCDRHCDIR4J)"` and add `HRLHLHDBCS01S015` to the expectation in micro_focus_dbcs.rs dbcs_value_quoted_literal_is_alphanumeric_refused. Either T0193 continues after T0192, or T0192 takes this one line.

- PM 14:00: T0193 lower.rs VALUE message (Notes for others) goes to T0192 author when resumed.

- PM: add on resume: T0195 candidate B, NODBCHECK: invalid DBCS literal characters are a refusal citing HRCDRHCDIR2H, not a syntax error (national.rs:112).

- PM: options.rs edits outside claims accepted (lines ~65, 764, 1301, 3270, 4178; T0196 ~3372, T0204 MF part also edit options.rs: merge resolves, union). Ready for EC2.

- 2026-12-22 15:32 pm: merged in batch 199 (main 16a7154cb, pushed).
