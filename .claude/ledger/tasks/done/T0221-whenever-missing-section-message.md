---
id: T0221
title: Pro*COBOL WHENEVER DO PERFORM of a missing section - message with pages, no deferral option
owner: procobol-engineer
priority: 1
size: S
estimate_h: 0.3
actual_min: 26
progress: 100
state: merged
worktree: ../koopa-rs-t0221-whenever-missing-section
branch: t0221-whenever-missing-section
depends: []
claims: [crates/cobaltite-ir/src/sql.rs, crates/cobaltite-semantics/src/{pro_cobol,flow,lib}.rs, crates/cobaltite-interp/tests/sql/cases.rs, apps/cobaltite-cli/tests/json.rs, docs/{,zh/,ja/}input.md]
evidence: [Pro*COBOL 26 GUID-3BA38460 (GOTO, 19c 8.3.8.9 8-14); tasks/done/T0189-feedback-procobol-mbcs-tab-host-whenever.md section (3); Pro*COBOL 26 GUID-CA276F71, GUID-97E271FE, GUID-0B66770E; 19c 8.3.8.8, 8.3.9.1, 8.3.9.3; VC 12.0 messages ovb1742952362934 COBCH0348; SE 4.0 SP2 classic/emsynt.htm 0348]
commits: [b8b891a59, b14965abb]
updated: 2026-12-22 19:29
---

## Brief
User decision 2026-12-22: no option to defer the refusal (not compiler behaviour). Keep the refusal before the run; make the message say why: DO PERFORM follows the usual PERFORM rules (GUID-CA276F71) and a missing procedure name is COBCH0348, a serious error for which the compiler generates no code; suggest defining the section. Pin with whenever_of_pro_cobol naming GUID-CA276F71 and ovb1742952362934. input.md (en/zh/ja): record the conclusion and that a deferral option was considered and rejected (not what the compiler accepts). Check Java/interp/native share the message.

## Time
- 2026-12-22 17:52 → 17:59 procobol-engineer (7 min)
- 2026-12-22 17:59 → 18:04 procobol-engineer (5 min, check diagnostic added on PM request)
- 2026-12-22 18:09 → 18:12 procobol-engineer (3 min, review fixes)
- 2026-12-22 19:16 → 19:24 procobol-engineer (8 min, EC2 tests and commit)
- 2026-12-22 19:26 → 19:29 procobol-engineer (3 min, delta fix)

## Log
- 2026-12-22 pm: dispatched (code only, box down).

- 2026-12-22 17:53 procobol-engineer: started; refusal found in crates/cobaltite-ir/src/sql.rs (WHENEVER label of another unit, None branch; Pro*COBOL resolve skips such labels, resolve.rs:147). Java (cases.rs included by cobaltite-java/tests/sql.rs) and native lower through the same IR, so they share it.
- 2026-12-22 17:56 procobol-engineer: message via new fn missing_whenever_target (sql.rs end): DO PERFORM cites GUID-CA276F71, GOTO cites GUID-3BA38460 (19c 8.3.8.9 "branches to the specified paragraph or section", checked in pro-cobol-19 pdf; not GUID-97E271FE, which is DO PERFORM 8.3.8.8), both COBCH0348 ovb1742952362934 + "define the section or paragraph X in this program"; prefix "X is not defined" kept so whenever_with_a_name_not_defined still holds.
- 2026-12-22 17:58 procobol-engineer: whenever_of_pro_cobol extended (DO PERFORM, GOTO, GO TO exact texts); docs/{,zh/,ja/}input.md paragraph after "WHENEVER of Pro*COBOL" (conclusion, pages, deferral rejected, shared by backends). Not built (box down, not approved); not committed per brief. progress 80% (code+test+docs done; EC2 test and commit left).

- 2026-12-22 18:02 procobol-engineer: PM: check must report it too. Message fn moved to cobaltite-semantics pro_cobol::missing_whenever_target (pub; IR calls it). pro_cobol::whenevers keeps the hostLabel node (type WheneverTarget; flow.rs destructure updated). New pro_cobol::check_whenever_targets (called in lib.rs after flow) issues check.names.no-procedure (existing check ID; lint codes are only for lint rules, so none), Sure, or Unsure with the copybook note when the program has gaps, at the label, once per program and WHENEVER; same position and text as the IR error, so lowering dedups them (Lowering::fail).
- 2026-12-22 18:04 procobol-engineer: CLI test apps/cobaltite-cli/tests/json.rs check_a_whenever_of_pro_cobol_without_its_paragraph (DO PERFORM col 50, GOTO 44, GO TO 45; with the paragraph and without a statement in scope: none). docs input.md en/zh/ja bullet updated. Not built. progress 80%.

- 2026-12-22 18:08 reviewer: pre-build review (read only, 18:05-18:08): CHANGES REQUESTED. (1) check_whenever_targets walks every execSQLStatement of the program, DATA DIVISION ones too (BEGIN/END DECLARE SECTION, INCLUDE), and the declarations that IR skips (sql.rs:472 is_declaration). So a nested or later unit with a DECLARE SECTION after a WHENEVER whose label it lacks gets a Sure issue, lower.rs:846 promotes it, and a program that ran before is now refused. Restrict the check to the statements IR acts on, and add a test. (2) In json.rs the expected position lacks end_line/end_column (paths.node adds them: 54/48/49), so the test fails. OK: message, GUID-3BA38460 = 8.3.8.9 GOTO (checked in the 26 ja html), flow/CFG output unchanged, docs en/zh/ja.

- 2026-12-22 18:12 procobol-engineer: review fixes: (1) shared predicate cobaltite_semantics::pro_cobol::{DECLARATIONS, is_declaration, whenever_acts_after}; IR sql.rs uses is_declaration instead of its own list; check skips identification/environment/data divisions and statements where no WHENEVER acts (declarations, CONTEXT USE). Test in whenever_of_pro_cobol: nested B with BEGIN/END DECLARE SECTION and DECLARE CURSOR, no ERR-X, runs ("ERR\nDONE\nB\n"). (2) json.rs expects end_line 4, end_column 54/48/49. (3) CHANGE-MESSAGE claim now cites OCDS 4.2 and SE 4.0 SP2 cyadir.htm in docs en/zh/ja and the test comment. Not built.

- 2026-12-22 19:23 procobol-engineer: merged main (4f26cc3be, ff). EC2: check --workspace --tests clean (0 warnings); interp sql whenever_ 3/3; java sql whenever_ 3/3; cli json check_a_whenever_of_pro_cobol 1/1; semantics all 13 binaries ok; lint sql ok; manual_pages 2/2. Committed b8b891a59. progress 100%.
- 2026-12-22 19:40 reviewer: delta review of b8b891a59 (read only): CHANGES. The 3 fixes are in (shared is_declaration/whenever_acts_after, end columns, CHANGE-MESSAGE cited); predicate matches IR (CONTEXT USE, declarations, proc division only; names upper-cased on both sides); page IDs, docs en/zh/ja, trailer OK. But pro_cobol.rs:150-152 also changed refuse_q_quotes (outside scope, not in message/docs, no test): q'...' in a DATA DIVISION EXEC SQL (e.g. DECLARE TABLE ... DEFAULT q'[x]', or inside a DECLARE SECTION) is no longer refused, though its tokens are still split there. Revert that hunk, or justify it with a test and docs.
- 2026-12-22 19:28 procobol-engineer: delta review: reverted the refuse_q_quotes hunk (my sed for check_whenever_targets matched it too); q_quotes_of_pro_cobol now pins q'...' in the data division (DECLARE TABLE, also in a Declare Section). EC2: check clean; semantics 13 binaries ok; interp+java q_quotes 1/1, whenever_ 3/3. Commit b14965abb.
## Result
Files in worktree koopa-rs-t0221-whenever-missing-section: crates/cobaltite-ir/src/sql.rs, crates/cobaltite-semantics/src/{pro_cobol,flow,lib}.rs, crates/cobaltite-interp/tests/sql/cases.rs, apps/cobaltite-cli/tests/json.rs, docs/{,zh/,ja/}input.md. No compatibility.md change (message and check diagnostic only, no support change).
Commits b8b891a59, b14965abb (q-quote revert) on t0221-whenever-missing-section. Tests: check 0 warnings; interp/java whenever_ 3/3 each; cli json 1/1; semantics all ok; lint sql ok; manual_pages 2/2.
Open: none.

## Notes for others

- 2026-12-22 17:59 pm: message part written (GOTO cites GUID-3BA38460). Scope added: cobaltite check reports the missing target (AI loop).
- 2026-12-22 18:05 procobol-engineer: PM, please add to claims: crates/cobaltite-semantics/src/{pro_cobol,flow,lib}.rs and apps/cobaltite-cli/tests/json.rs (checked: none claimed by T0216/T0218/T0219; syntax.rs untouched).

- 2026-12-22 18:05 pm: check diagnostic written (check.names.no-procedure). Claims widened (no overlap). Pre-build review dispatched. blocked: EC2.

- 2026-12-22 18:09 pm: pre-review changes requested (check walks declarations -> false refusal; JSON end columns; CHANGE-MESSAGE claim). Sent back.

- 2026-12-22 18:12 pm: three review fixes written (shared is_declaration, end columns, CHANGE-MESSAGE cited). blocked: EC2; quick delta look at test time.
- 2026-12-22 19:28 pm: b8b891a59 verified; delta review CHANGES (stray refuse_q_quotes hunk); sent back.
- 2026-12-22 19:29 pm: b14965abb verified (refuse_q_quotes identical to main again, new q_quotes test); ready-to-merge.
- 2026-12-22 20:33 pm: merged in batch 201, main ba4843f4d pushed.
