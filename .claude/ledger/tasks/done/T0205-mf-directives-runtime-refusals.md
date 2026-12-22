---
id: T0205
title: MF directives batch 2 - refuse at run time instead of up front
owner: runtime-engineer
priority: high
size: M
estimate_h: 2
actual_min: 46
progress: 100
started: 2026-12-22 15:33
state: merged
worktree: ../koopa-rs-t0205-mf-runtime-refusals
branch: t0205-mf-runtime-refusals
depends: [T0204]
claims: [crates/cobaltite-rules/src/options.rs and the runtime files named in the evidence]
evidence: tasks/T0198-audit-mf-directives-1.md (B3), tasks/T0199-audit-mf-directives-2.md
commits: [21cf89e90 (t0205-mf-runtime-refusals), 4cba88222 (t0204-mf-directives-b1)]
updated: 2026-12-22
---
## Brief
NOCHECKDIV (refuse only division by zero, VC 12.0 Z6vC1BSsRIsd7rmAXRBZ4A), COMP no value (overflow at run time, 1Z), NOPARAMCOUNTCHECK (fewer arguments / main with Linkage, 51), SWITCH-TYPE"2" (6V), NOKEYCHECK (defer OPEN 39 to keyed I/O, 3Z), COMP"PACKED" unsigned only, NOPRESERVECASE XML upper-case (C9); then T0199 V* items SYMBSTART"0", RWHARDPAGE, STICKY-LINKAGE"2", DIRECTIVES-IN-COMMENTS, SPZERO, DBSPACE"MIXED" (after T0193). Split if larger than M. Starts after its dependency merges (same file options.rs).
## Time
- 2026-12-22 15:33 → 16:03 runtime-engineer (30 min)
- 2026-12-22 16:13 → 16:18 runtime-engineer (5 min)
- 2026-12-22 16:50 → 17:01 runtime-engineer (11 min)
## Log
- 2026-12-22 15:33 runtime-engineer: started; box down, code/tests/docs only, uncommitted. First the T0204 Java test text fix.
- 2026-12-22 15:36 runtime-engineer: T0204 fix (uncommitted, both worktrees): cobaltite-java tests/programs.rs:555 now expects the texts.rs:265 wording ("reference modification whose length can be 0 at run time (SSRANGE(ZLEN) of IBM, SSRANGE\"3\" of Micro Focus)"); grep of crates/ and apps/ found no other test with the old text.
- 2026-12-22 15:37 runtime-engineer: size: the brief lists 13 directives + 3 review notes, which is L/XL (B3 alone was 3-4 h in T0198). Doing CHECKDIV family, COMP"PACKED", SYMBSTART"0", NOPARAMCOUNTCHECK, NOPRESERVECASE and the 3 notes here; the rest is proposed for a split (see Result).
- 2026-12-22 15:44 runtime-engineer: CHECKDIV/"ANSI"/"ISO2002"/NOCHECKDIV -> new run.division-by-zero = "undefined" (rules run.rs, MF-run.toml default now "undefined", evidence manual); Fault::UndefinedDivision + runtime::UNDEFINED_DIVISION; interp `arithmetic` and native `cbl_computed` refuse it unchecked; Java emits `else throw` after the zero tests (and in the catch for function/power paths). Tests: interp micro_focus `division_by_zero_is_undefined_z6vc1bssrisd7rmaxrbz4a`, size_errors updated, probes PROBE14 -> Fails; java micro_focus same name; rules options `micro_focus_run_time_refusals_t0205`, mf_directives 1U row. COMP"PACKED": rule storage.comp = "packed", semantics build.rs -> COMP-3 if signed, refuses unsigned/group; interp `comp_packed_hrcdrhcdir1z`, 1Z row. progress 30 (2 of ~6 items in scope).
- 2026-12-22 15:58 runtime-engineer: SYMBSTART"0" (Settings::symbol_start, ir environment.rs `p - start`; interp `symbolic_characters_from_zero_hrcdrhcdir6w`); NOPARAMCOUNTCHECK (Settings::checks_parameter_count, ir Program::checks_parameter_count/has_linkage, ir calls.rs check_parameter_count/check_main_program; interp refuses at CALL and before the run; Java and LLVM refuse such programs at translation; tests interp `parameter_count_check_hrcdrhcdir51`, java `parameter_count_check_off_hrcdrhcdir51`, cli compile `parameter_count_check_off_is_not_supported`); NOPRESERVECASE (Settings::preserves_case, $SET anywhere; ir markup.rs upper-cases XML GENERATE data names, refuses JSON GENERATE; semantics refuses PROPERTY; interp `names_upper_case_without_preservecase_hrcdrhcdirc9`); LITVAL-SIZE in a program refused with HRCDRHCDIR47; cli compile program division-undefined-mf.cbl (native = run). mf_directives counts now [71,33,173]. progress 65 (code+tests of in-scope items; docs left).
- 2026-12-22 16:03 runtime-engineer: docs en/zh/ja: compatibility.md (partly-refused table, NO-form list, directive counts 173/33/71, new paragraph "Undefined cases refused when they happen", XML of MF line, CURRENCY-SIGN lower-case note from the T0204 review, SYMBSTART in the level list), evidence.md (COMP"PACKED" line). Version tables: no cell covers these directives, unchanged. todo.md: no entry for these items. Nothing built (box down, not approved), nothing committed. State blocked = waiting for an approved EC2 round. progress 75 (in-scope code, tests, docs written; EC2 run, fixes, commit left; rest of the brief proposed as a split).
- 2026-12-22 16:12 reviewer: pre-build review (16:05-16:12, 7 min) of the uncommitted diff and t0204 programs.rs:555: OK to build, no confirmed bugs. Doubts: the NOPARAMCOUNTCHECK main-program check also refuses mains whose LINKAGE is filled (COMMAND-LINE-LINKAGE, description parm, CICS EIB); docs/java.md does not mention the else-throw; MF zero divides in NIST are left to the batch run.
- 2026-12-22 16:18 runtime-engineer: review fixes (uncommitted). (1) MF default is PARAMCOUNTCHECK (HRCDRHCDIR51; DIALECT"RM" sets it; no dialect list in options.rs sets NOPARAMCOUNTCHECK). ir check_main_program now refuses only where USING parameters get no storage: interp counts parameters filled after main_parameters (COMMAND-LINE-LINKAGE, description parm/parameters), CICS programs exempt, LINKAGE without USING allowed; has_linkage removed; LLVM main check removed (keeps refusing NOPARAMCOUNTCHECK + parameters at compile, CICS included); Java refuses only with parameters. Tests: interp parameter_count_check_hrcdrhcdir51 (+without USING, COMMAND-LINE-LINKAGE, parm, no description, MF CICS), java parameter_count_check_off_hrcdrhcdir51 (+LINKAGE without USING accepted), cli compile.rs texts. Docs compatibility.md en/zh/ja bullets narrowed. (2) docs/java.md (+zh/ja) division by zero: MF undefined -> else throws the refusal (refuse_otherwise), catch rethrows all but Functions.NoPower.
- 2026-12-22 17:01 runtime-engineer: EC2: check --workspace --tests 0 warnings; rules lib+mf_directives+manual_pages+probe+rm_cobol ok; runtime/ir/semantics/native/llvm lib ok; interp micro_focus first 2 failed (directives_of_older_compilers still expected SYMBSTART"0" refused -> now "C", SYMBSTART"2" refused; comp_packed line past column 72 -> split), then 135/135 (3 ignored); probes 2, options 32, programs 68, gnucobol 74, currency_signs 6; java micro_focus 50, programs 25, gnucobol 35, files_and_calls 19; cli compile 9 (no Skipped). t0204: java programs 25 ok. Committed 21cf89e90 (t0205), 4cba88222 (t0204). target/tmp deleted.
## Result
Committed 21cf89e90 on t0205-mf-runtime-refusals (on 1516a3fa2) and 4cba88222 on t0204-mf-directives-b1; tested on EC2 17:01 (log line).

Done (code + tests + docs, en/zh/ja):
- T0204 fix: cobaltite-java tests/programs.rs:555 expectation = texts.rs:265 wording, in both worktrees (t0204 worktree: only that file modified). No other test has the old text.
- CHECKDIV / "ANSI" (default) / "ISO2002" / NOCHECKDIV: run.division-by-zero = "undefined" (new value; MF-run.toml default, evidence manual). Division by zero without ON SIZE ERROR refused when it happens: interp `arithmetic`, native `cbl_computed` (runtime `Fault::UndefinedDivision`, `statements::undefined_division`), Java `else throw` with the same text (`cobaltite_runtime::UNDEFINED_DIVISION`). Other size errors unchanged (ignored).
- COMP"PACKED": storage.comp = "packed"; semantics: signed COMP -> COMP-3, unsigned COMP / group USAGE COMP refused.
- SYMBSTART"0": Settings::symbol_start, ir environment.rs.
- NOPARAMCOUNTCHECK: Settings::checks_parameter_count; ir Program::checks_parameter_count, has_linkage; ir calls.rs check_parameter_count (interp at CALL), check_main_program (interp before the run, LLVM at compile); Java and LLVM refuse programs with parameters (Java also LINKAGE) under it.
- NOPRESERVECASE: Settings::preserves_case ($SET anywhere -> ANYWHERE list); ir markup.rs upper-cases XML GENERATE data names (NAME OF kept), refuses JSON GENERATE; semantics refuses PROPERTY.
- Notes: LITVAL-SIZE in a program refused with HRCDRHCDIR47; compat CURRENCY-SIGN lower-case line (en/zh/ja).

Tests to run on EC2 (worktree t0205-mf-runtime-refusals; all --locked --no-fail-fast):
- cargo check --locked --workspace --tests (0 new warnings)
- -p cobaltite-rules --lib (options: micro_focus_run_time_refusals_t0205, micro_focus_directives_of_the_audits_t0204, micro_focus) ; --test mf_directives --test manual_pages --test probe --test rm_cobol
- -p cobaltite-runtime --lib ; -p cobaltite-ir --lib ; -p cobaltite-semantics --lib ; -p cobaltite-native --lib ; -p cobaltite-llvm --lib
- -p cobaltite-interp --test micro_focus --test micro_focus_probes --test options --test programs --test gnucobol --test currency_signs
- -p cobaltite-java --test micro_focus --test programs --test gnucobol --test files_and_calls (needs KOOPA_JAVA/javac as ec2.sh sets)
- -p cobaltite-cli --test compile (compiled_programs_do_what_run_does incl. new division-undefined-mf.cbl, parameter_count_check_off_is_not_supported)
- review fixes add cases to interp parameter_count_check_hrcdrhcdir51 and java parameter_count_check_off_hrcdrhcdir51 (both already in the lists above)
- T0204 worktree: -p cobaltite-java --test programs options
- Risk for the batch: MF default division by zero changes from "targets kept" to refusal; NIST/golden programs run with MF that divide by zero without ON SIZE ERROR would now be refused (none found by grep in crates/apps tests).

Not done (proposed split, new task): COMP without value (overflow at run time, 1Z), NOKEYCHECK (3Z), SWITCH-TYPE"2" (6V), STICKY-LINKAGE"2" (6S), RWHARDPAGE (5T), DIRECTIVES-IN-COMMENTS (2S), SPZERO (64), DBSPACE"MIXED" (2J, after T0193); estimate 3-4 h. Generic gap "late Initial/first-line directives that change nothing pass" (options.rs ~1302) not done: needs the list of "$SET: 最初の行/Initial" directives from the 277 pages (23 found by a first scan with that value, many pages need a better parse); estimate 1 h.
## Notes for others
- PM: T0204 worktree has the uncommitted one-line fix in crates/cobaltite-java/tests/programs.rs:555 (needs a commit after the EC2 check).
- PM: T0205 is larger than M; split proposed in Result (rest of the brief + generic late-Initial gap).

- PM: also CHECKDIV"ANSI"/"ISO2002"/plain CHECKDIV: division by zero result undefined (VC 12.0 Z6vC1BSsRIsd7rmAXRBZ4A) -> refuse at run time, same mechanism as NOCHECKDIV (from T0204 Open).

## Notes for others (pm 15:11)
- From T0204 review (tasks/T0204-mf-directives-batch-options.md): add page to LITVAL-SIZE "not before a program" refusal; late "Initial" directives that change nothing still pass (general gap, options.rs ~1293).
- From T0204 delta review: compatibility.md (en/zh/ja) CURRENCY-SIGN refusal line should mention lower-case non-symbol letters (only evidence.md does).

- 2026-12-22 15:40 pm: dispatched (code only, box down; tests in the next approved round).

- 2026-12-22 16:05 pm: split accepted: rest -> T0216 (COMP no value, NOKEYCHECK, SWITCH-TYPE"2", STICKY-LINKAGE"2") and T0217 (RWHARDPAGE, DIRECTIVES-IN-COMMENTS, SPZERO, DBSPACE"MIXED", late no-op Initial directives). Division-by-zero refusal is manual-based (VC 12.0 Z6vC1BSsRIsd7rmAXRBZ4A). Pre-build review dispatched. blocked: EC2.
- From T0211 (tasks/T0211-mf-size-error-refuse-undefined.md, Needs): T0211 changed options.rs TRUNC arms and HOSTARITHMETIC/NOHOSTARITHMETIC arms plus one rewritten test; a late $SET HOSTARITHMETIC is now refused. Merge keeps both sides.

- 2026-12-22 16:22 pm: review fixes done (PARAMCOUNTCHECK default confirmed HRCDRHCDIR51; main check narrowed). blocked: EC2.

- 2026-12-22 16:50 pm: box up (approved); EC2 tests + commit, target 17:40.

- 2026-12-22 17:01 pm: verified (T0204 4cba88222, T0205 21cf89e90), tests green; two test fixes only (SYMBSTART expectation, line split) -> ready-to-merge.

- 2026-12-22 17:50 pm: merged in batch 200 (main 6b0d4db83, pushed).
