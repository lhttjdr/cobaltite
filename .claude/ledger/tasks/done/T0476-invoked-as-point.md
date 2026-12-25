---
id: T0476
title: "MF: INVOKED AS in a call prototype as a registered unspecified point (default refuse, unguaranteed warns)"
owner: grammar-engineer
priority: medium
size: M
estimate_h: 2
actual_min: 41
progress: 100
state: merged
updated: 2026-12-25 10:13
worktree: ../koopa-rs-t0476-invoked-as-point
branch: t0476-invoked-as-point
depends: T0450
commits: 1e4660e28 6f9c65535 94265f990
claims: crates/cobaltite-rules/unspecified/*.toml, crates/cobaltite-parser (INVOKED handling), crates/cobaltite-parser/tests/issues.rs, docs/{,zh/,ja/}unspecified-behaviour.md, docs/unspecified-inventory.tsv, docs/todo.md (INVOKED AS item), Unspecified.java
---

## Brief

Evidence: tasks/T0450-mf-invoked-as.md Result and docs/evidence/README.md "INVOKED AS in a call prototype (T0450)" (on this branch). No MF manual defines INVOKED AS in a call prototype: INVOKED is only in method interface definitions nested in an external class (HRLHLHOOXT08); format 2 PROCEDURE DIVISION header has none (HRLHLHDPF602, HRLHLHPDF604IMG); 3.2 marks INVOKED as Early Release; EARLY-RELEASE is already refused.
Do:
- Register a new unspecified point (next free code in the right group; registry at crates/cobaltite-rules/unspecified/). Default refuse; unguaranteed accepts with a warning naming HRLHLHOOXT08; measured refuses (no source: GnuCOBOL has no INVOKED).
- Test INVOKED in a PROGRAM-ID ... IS EXTERNAL prototype at its place: default refusal and a non-default level (code, name, prefix spelling), message naming HRLHLHOOXT08 and HRLHLHPDF604IMG, nothing run before the refusal.
- Report a method-interface verb-signature with no <SELF>/<OBJECT>/<THIS>, or with two (HRLHLHOOXT08), with a test.
- Update defined_statements in crates/cobaltite-parser/tests/issues.rs as needed.
- Recount the registry in unspecified-behaviour.md en/zh/ja and the inventory; regenerate Unspecified.java on EC2 (COBALTITE_WRITE_UNSPECIFIED=1).
- Remove the INVOKED AS item from docs/todo.md.
- Java: refuses before running or behaves like run (cross-check).
Box: write code now. The box auto-stops about 09:18. Use EC2 only while box.sh status says running, never start it; otherwise report "code done, waiting for box". Grammar change: also COBALTITE_GOLDEN=full golden when the box is next up.
Done: committed on the branch (not detached), 0 new warnings, tests citing page IDs, docs en/zh/ja, report in handoffs format.

## Time

- 2026-12-25 08:42 → 09:00 grammar-engineer (18 min)
- 2026-12-25 09:39 → 09:50 grammar-engineer (11 min)
- 2026-12-25 09:58 → 10:08 grammar-engineer (10 min)
- 2026-12-25 10:11 → 10:13 (2 min) grammar-engineer

## Log

- 2026-12-25 08:30 pm: created from T0450; dispatched.
- 2026-12-25 08:45 grammar-engineer: merged origin/main (232 points) into the branch (4eb167a6c). Design: the grammar keeps parsing INVOKED (kello parses); the point is decided where the program is analysed (cobaltite-semantics, new invoked.rs: refusal into Program.refused, so check reports it and run/java lowering fails before anything runs; accepted with .noted(), whose warning check and run print). Prototypes are never run (lowering says "not a program"), so lowering now gives what was refused in such a unit before that. Code UCA017 (UCA003-016 are inventory proposals for other refusals). Extra claims (no running task holds them): crates/cobaltite-semantics/src/{invoked.rs,lib.rs,ids.rs}, crates/cobaltite-semantics/tests/invoked.rs, crates/cobaltite-ir/src/lower.rs (a unit which is not a program), crates/cobaltite-interp/tests/micro_focus.rs, crates/cobaltite-java/tests/micro_focus.rs, docs/{,zh/,ja/}using/json.md (new id check.objects.invoked), docs/{,zh/,ja/}ai/corpus.md, docs/{,zh/,ja/}evidence/README.md (T0450 conclusion line).
- 2026-12-25 09:00 grammar-engineer: code and docs written, NOT committed and NOT built (box stopped; never started by me). Left uncommitted on purpose so no untested tip gets batched (no-red rule); ec2.sh uploads the working copy. Progress 70% (basis: code + tests + docs written; remaining: EC2 run, fixes, check warnings, commit). Remaining estimate about 1 h of EC2 time and fixes.
  - Files: crates/cobaltite-semantics/src/invoked.rs (new: UCA017 at a callPrototypeDefinition's INVOKED, refusal into Program.refused or .noted() warning; verb-signature check of INVOKED in a methodDefinition, Sure issue check.objects.invoked), lib.rs (mod + call after xml_syntax), ids.rs (OBJECTS_INVOKED); crates/cobaltite-ir/src/lower.rs (a unit which is not a program: Program.refused errors first, then "not a program"); calls.toml UCA017 (unguaranteed value as-method-interface, why names HRLHLHOOXT08); Unspecified.java 3 rows written by hand from refusal_text/notice_text (EC2 test verifies); Cobol.kg comment only; issues.rs doc comment only.
  - Tests: semantics tests/invoked.rs (invoked_in_a_call_prototype_is_uca017_hrlhlhooxt08_hrlhlhpdf604img: default, code/name/prefix/all unguaranteed, measured, INVOKE/without AS; verb_signatures_of_a_method_interface_hrlhlhooxt08: 0/2/1, FUNCTION, case) + unit test objects_in_a_verb_signature_hrlhlhooxt08; interp micro_focus.rs invoked_in_a_call_prototype_is_refused_before_running_uca017_hrlhlhooxt08_hrlhlhpdf604img; java micro_focus.rs invoked_in_a_call_prototype_is_refused_as_by_run_uca017_hrlhlhooxt08.
  - Docs: unspecified-behaviour en/zh/ja (233, UCA 3, row, bullet), json.md en/zh/ja (id row), todo.md (INVOKED AS removed), inventory row UCA017, corpus.md en/zh/ja, evidence README en/zh/ja (decision line). No compatibility row exists for call prototypes or INVOKED; no diagram spec or list changed (no overview regeneration).

## Result

Update 6f9c65535 (merge of batch 252, registry 234, review fixes: check gives point refusals as certain errors of kind unspecified) and 94265f990 (UDI008 check test, option-effects/json docs). Golden full ran green at 1e4660e28; no grammar change since.

Commit 1e4660e28 on t0476-invoked-as-point (on merge 4eb167a6c of origin/main at 232 points; registry now 233). Green on EC2, 0 warnings (cargo check --locked --workspace --tests).
- UCA017 as designed (Log 08:45, 09:00). Java: cobaltite-java translate_noting returns the points lowering accepted per file; cobaltite java prints them and the analysis's (take_reached per file) with run's lines; this also fixes the UDT042 warning, which java did not give. cobaltite-rules moved from dev-deps to deps of cobaltite-java (Cargo.lock unchanged, --locked passed). Cross-check test java_warns_as_run_does_uca017_hrlhlhooxt08_udt042_hrlhlhpdf60a (apps/cobaltite-cli/tests/unspecified.rs): same warning lines from run and java at unguaranteed, none and both refused by default.
- Tests: semantics + interp all binaries ok, 0 failed; rules unspecified/manual_pages/docs_contents ok; java micro_focus 66/66, unspecified 2/2 (Unspecified.java rows as hand-written match); parser issues 69/69, micro_focus 22/22; cli json 20/20, unspecified 6/6; COBALTITE_GOLDEN=full golden 3/3 (cobol85 510/510, cobol85_pp 459/459, 0 differ); NIST sample 5/5.
- After batch 252 (UNC020): merge origin/main, recount 234, regenerate Unspecified.java.
- Open (follow-up, not this task): check still accepts INVOKED in an ordinary program, an IS PROTOTYPE prototype and a method of a non-external class.

## Notes for others
- 2026-12-25 09:01 pm: claims extension confirmed. Blocked on box (user approval pending). When the box is up: (1) Java must print the UCA017 warning at unguaranteed as run does (checklist: Java = run incl. warnings), with a cross-check test; (2) merge after T0431 lands: registry becomes 234 (UNC020 + UCA017). check accepting INVOKED in ordinary programs/IS PROTOTYPE/non-external class methods -> note for a follow-up task, not now.
- 2026-12-25 09:39 pm: box up; resumed for EC2 tests + Java warning fix.
- 2026-12-25 09:50 grammar-engineer: Java warning fix + cross-check test; first check failed (cobaltite_rules not a normal dep of cobaltite-java), fixed; all related tests, golden full and NIST sample green; committed 1e4660e28; EC2 line removed.
- 2026-12-25 09:51 pm: 1e4660e28 verified; review dispatched (with T0450).
- 2026-12-25 09:57 pm: review must-fix: check reports UCA017 as uncertain (not kind unspecified error); wrong why text in calls.toml. Sent back with doubts.
- 2026-12-25 10:08 grammar-engineer: review fixes + merge of origin/main (batch 252) in 6f9c65535. Registry 234. check: point refusals from the analysis are certain errors, JSON kind unspecified (code, level), exit 1, text "place: text" (semantics lib.rs, cli semantic.rs refused_point, main.rs); test check_refuses_invoked_in_a_call_prototype_uca017_hrlhlhooxt08_hrlhlhpdf604img (default, measured, unguaranteed). UCA017 value as-written, why reworded; Unspecified.java row updated (java unspecified green). java: warnings file by file, analysis then lowering, also on failure (translate_noting -> (Result, accepted)); test java_warns_file_by_file_as_run_does_uca017_udt042_hrlhlhpdf60a. Verb-signatures only in methods of external classes (rest T0477). Note: every analysis refusal naming a point code (e.g. UDI007/UDI008 directive refusals) now counts as a certain error in check, not uncertain. EC2: check 0 warnings; semantics+interp 62 binaries ok, 0 failed; rules unspecified/manual_pages/docs_contents ok; java micro_focus 67/67, unspecified 2/2; parser issues 69/69; cli json 20, unspecified 8, line_endings 15, calls 5, project 1 all ok. Golden not rerun after the merge (no grammar change since the full run at 1e4660e28).
- 2026-12-25 10:09 pm: 6f9c65535 (merge main, 234 points, fixes) sent to re-review.
- 2026-12-25 10:11 pm: re-review must-fix: UDI008 check behaviour changed without test, option-effects.md says uncertain; sent back.
- 2026-12-25 10:13 grammar-engineer: re-review fix in 94265f990: CLI test check_refuses_checkrefmod_of_2_3_udi008_guid_874f9c72 (MF:2.3 $SET CHECKREFMOD, text+JSON, default and measured: error kind unspecified, exit 1); option-effects.md en/zh/ja exception for refusals of registered points; json.md en/zh/ja names check. EC2: check --workspace --tests 0 warnings; cli unspecified 20/20, json 9/9; rules docs_contents 3/3, manual_pages 3/3. Optional negative test (method of a non-external class not checked) left to T0477. State review.
- 2026-12-25 10:14 pm: 94265f990 checked by PM (only the asked test + option-effects/json.md en/zh/ja lines); ready-to-merge (T0450 merges through t0476-invoked-as-point).
- 2026-12-25 10:24 pm: merged in batch 253 (main 723de19b3).
