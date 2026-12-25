---
id: T0216
title: MF run-time directives B2: COMP without value (overflow), NOKEYCHECK, SWITCH-TYPE"2", STICKY-LINKAGE"2"
owner: runtime-engineer
priority: 1
size: M
estimate_h: 1.2
actual_min: 55
progress: 100
state: merged
worktree: ../koopa-rs-t0216-mf-directives-runtime-b2
branch: t0216-mf-directives-runtime-b2
depends: [T0205, T0211]
claims: [crates/cobaltite-rules/src/options.rs, runtime files named in the evidence]
evidence: [tasks/T0198-audit-mf-directives-1.md and tasks/T0199-audit-mf-directives-2.md (rows and pages), tasks/T0205-mf-directives-runtime-refusals.md Result]
commits: [c6537a6b8]
updated: 2026-12-22
---

## Brief
Split from T0205 (its Result lists what is left). Implement each directive per its audit row and page in T0198/T0199: accept and execute what the page defines, refuse at run time or compile time what it leaves undefined, with reason + page. Tests name pages; docs en/zh/ja, compatibility counts and tables. Serial with T0206 and the other options.rs tasks.

## Time
- 2026-12-22 17:45 → 18:16 runtime-engineer (31 min; the session ran longer in wall time across a context compaction, only this is counted)
- 2026-12-22 18:25 → 18:38 runtime-engineer (13 min, review changes)
- 2026-12-22 19:25 → 19:36 runtime-engineer (11 min, merge T0211, EC2 tests, commit)

## Log
- 2026-12-22 17:50 read pages HRCDRHCDIR1Z (COMP), HRCDRHCDIR3Z (KEYCHECK), HRCDRHCDIR6V (SWITCH-TYPE), HRCDRHCDIR6S (STICKY-LINKAGE) in reference/micro-focus/visual-cobol-11.0-ja; extra: SE 4.0 SP2 mgfile.htm (KEYCHECK OFF still needs keys to be a subset), HRLHLHPDF60J.
- 2026-12-22 17:55 options.rs: Settings keeps_all_links, iso_switches, checks_keys, comp_overflow_undefined; Effects KeepAllLinks, IsoSwitches, KeyCheck, CompOverflow; arms COMP/NOCOMP, KEYCHECK/NOKEYCHECK, SWITCH-TYPE"1"/"2", STICKY-LINKAGE"2"; KEYCHECK and SWITCH-TYPE in ANYWHERE. TRUNC/HOSTARITHMETIC arms untouched (T0211).
- 2026-12-22 18:00 ir: Program.iso_switches, Program.comp_overflow_undefined, Keyed.checks_keys, Based.kept; STICKY-LINKAGE"2" makes every linkage parameter Based and keeps its address when the call passes none.
- 2026-12-22 18:05 runtime: KeyedShape.unchecked_keys (serde default, no VERSION bump), KeyedFile::without_key_check/refused_open (OPEN whose keys differ is refused, 3Z), moves comp_overflows/comp_overflows_by_move/comp_overflow_text (1Z).
- 2026-12-22 18:08 interp: COMP refusal in put and MOVE; SWITCH-TYPE"2" tracks setter depth and refuses a read after the setter ended before the reader was called (6V); refused NOKEYCHECK OPEN; tell_addresses keeps kept links. native cbl_open refusal. LLVM and Java refuse COMP, NOKEYCHECK (Java) and SET switch with iso switches in multi-program runs; both keep STICKY"2" links.
- 2026-12-22 18:12 tests: interp tests/mf_run_time_directives.rs (4 tests), micro_focus.rs sticky_linkage, options.rs micro_focus_run_time_directives_t0216, mf_directives rows (counts 67/33/177), runtime keyed 2 tests, java run_time_directives_t0216, cli compile comp_and_iso_switches_are_not_supported + fixtures sticky-linkage-2-mf, nokeycheck-mf.
- 2026-12-22 18:14 docs: compatibility.md en/zh/ja (counts, Partly table, new paragraph T0216), evidence.md en/zh/ja section.
- 2026-12-22 18:16 nothing built (box down, not approved); not committed per brief. Progress 80% = code, tests and docs written; build, test, fix and commit remain (est. 0.5 h on EC2).
- 2026-12-22 18:40 reviewer: pre-build review, changes requested: interp files.rs NOKEYCHECK hook does not compile (self.home(id) borrow live while the argument reads self.current.program); COMP overflow not refused on other stores (ACCEPT FROM DATE, CALL RETURNING, UNSTRING into binary); COMP scope doubt (OC 4.1 cyadir "treating COMP items as COMP-X", prwrit "arithmetic on USAGE COMP") missing from evidence.md; counts 67/33/177 match.
- 2026-12-22 18:28 review fix 1: interp files.rs NOKEYCHECK hook takes the name from a copied `programs` slice before `self.home(id)` (E0502).
- 2026-12-22 18:31 review fix 2: COMP without a value is now also refused for ACCEPT FROM DATE/TIME/escape key, ACCEPT of a line (runtime statements::accepted_overflows), put_converted (environment, command line), argument count (outside.rs), CALL RETURNING and RETURN-CODE from the system area (lib.rs), UNSTRING into a binary item (strings.rs), INITIALIZE REPLACING with a number (ir strings.rs routes it through MOVE when COMP applies). New helpers: Machine::comp_fits/comp_fits_typed, runtime statements::converted_overflows/accepted_overflows. Left as is, with the reason in evidence.md: EXEC SQL host variables and screen ACCEPT (stores of the run-time system, not compiler code). Test comp_without_value_other_stores_hrcdrhcdir1z (DATE, UNSTRING, INITIALIZE, CALL RETURNING, BINARY/COMP-4 refused, COMP-5 not affected; HRLHLHPDF40Q, HRLHLHCLANU943).
- 2026-12-22 18:34 review fix 3: evidence.md en/zh/ja explain why cyadir/HRCDRHCDIR1Z "treating COMP items as COMP-X" for "some statements" does not define the result, why MOVE and other stores are refused beyond prwrit's "arithmetic on USAGE COMP", and why COMP-4/BINARY count (HRLHLHPDF40Q: equivalent to COMPUTATIONAL). compatibility.md en/zh/ja bullets updated.
- 2026-12-22 18:37 extra: STICKY"2" with a kept BY CONTENT link. interp: Machine.kept_copies; tell_addresses refuses the call without the parameter when the kept link is to a copy (pointers.rs kept_copy text, 6S); copies are tracked for programs with kept links; cleared on CANCEL/initial. ir Program::keeps_all_links/passes_copies; LLVM and Java (KEPT_COPY) refuse STICKY"2" programs in a run which passes copies. Tests: interp sticky_linkage_2_hrcdrhcdir6s BY CONTENT case, java run_time_directives_t0216, cli comp_and_iso_switches_are_not_supported 3rd case. Still not built.

- 2026-12-22 19:30 merged t0211-mf-size-error (2ea5f5b5e, fast-forward) under my stash; only conflict interp lib.rs (store/put_result): COMP hook now in put_result before check_result. T0211 test comp_directive_overflow_hrcdrhcdir1z rewritten (option accepted, ADD with ON SIZE ERROR refused at run time, no output). semantic-rules.md en/zh/ja COMP sentence updated.
- 2026-12-22 19:33 EC2 cargo check --locked --workspace --tests: 0 warnings. Tests: rules lib micro_focus 19, mf_directives+manual_pages 2+2, runtime lib 117, ir lib 0 (no unit tests), interp micro_focus 149 (4 ignored), micro_focus_probes 2, options 32, programs 68, size_errors 6, java micro_focus 53, native lib 0, llvm lib 2, cli compile 10: all ok. mf_run_time_directives failed 3: two_keys SELECT line past column 72 (split), COMP"PACKED" assertion with an unsigned COMP item in the data (T0205 refuses it; own data), UNSTRING into a binary item already refused at lowering ("has to have USAGE DISPLAY") so hook and test case removed; CALL RETURNING needs matching descriptions, so no overflow can reach it: test case and doc claim removed, hook kept. ACCEPT of a line into binary is refused at lowering for MF (accept = "characters"): accepted_overflows removed.
- 2026-12-22 19:36 rerun: check 0 warnings, mf_run_time_directives 5/5, micro_focus 149, runtime lib 117, manual_pages 2. Committed c6537a6b8. target/tmp deleted.
- 2026-12-22 19:50 reviewer: delta review of c6537a6b8 PASS. put_result COMP hook before check_result right (ON SIZE ERROR and NOT ON SIZE ERROR alone refused for Binary/WholeBinary; COMP-5/COMP-X are Repr::Wrapped, untouched, so T0211's keep rule holds); rewritten comp_directive_overflow_hrcdrhcdir1z still pins 'no described result -> refused, nothing executed'; UNSTRING (ir strings.rs:579) and ACCEPT line (ir functions.rs:1191, MF accept=characters) refused at lowering, confirmed; CALL RETURNING hook kept (interp lib.rs:1022/1031), safe. Non-blocking: SORT/MERGE USING of a NOKEYCHECK file with differing keys is not silent, it ends the run via sort_file_done with 'failed opening .. 39' (interp sorting.rs:126/107), a misleading message; follow-up: call refused_open in sort_open. Test gap: no case for NOT ON SIZE ERROR alone or COMP-X under COMP. Docs en/zh/ja and trailer OK.
## Result
Committed c6537a6b8 on t0216-mf-directives-runtime-b2 (contains t0211 2ea5f5b5e). Executes: STICKY-LINKAGE"2" (6S example), SWITCH-TYPE"1"/"2" sharing (6V), KEYCHECK/NOKEYCHECK with matching keys (3Z), NOCOMP. Refuses at run time: a store that overflows a binary item under COMP, by arithmetic, MOVE, ACCEPT FROM DATE and values from outside, INITIALIZE REPLACING (1Z); a call without a parameter whose STICKY"2" link is to a copy BY CONTENT (6S); a switch read after its setter ended before the reader was called (6V), an OPEN under NOKEYCHECK whose keys differ (3Z: only keyed I/O on such a key is defined). Still refused: COMP"UNPACKED", SWITCH-TYPE"3".
Tests to run on EC2 (all --locked --no-fail-fast): cargo check --workspace --tests; -p cobaltite-rules --lib micro_focus --test mf_directives --test manual_pages; -p cobaltite-runtime --lib keyed; -p cobaltite-ir --lib; -p cobaltite-interp --test mf_run_time_directives --test micro_focus --test micro_focus_probes --test options --test programs; -p cobaltite-java --test micro_focus; -p cobaltite-native --lib; -p cobaltite-llvm --lib; -p cobaltite-cli --test compile.
Open: Java/LLVM refuse every program with COMP, not only those with binary items; SORT USING of a NOKEYCHECK file not hooked; pre-existing: STICKY-LINKAGE"1" ENTRY unlinks PD USING too.

## Notes for others

- 2026-12-22 17:45 pm: dispatched (code only, box down).
- 2026-12-22 18:16 runtime-engineer: merge with T0211 (15ef9e369): drop or replace T0211's interp test comp_directive_overflow_hrcdrhcdir1z (COMP is no longer refused at option level), and move my COMP hook from interp `put` into T0211's `put_result`. Both append to evidence.md and edit interp tests/micro_focus.rs. Files touched beyond options.rs: runtime keyed/connection/moves/lib, interp lib/described/files/pointers/cics, ir lib/lower/files/rules/pointers, llvm emit, native lib, java lib/statements/calls, tests and docs listed in Log.

- 2026-12-22 18:17 pm: written. Overlaps T0211 (COMP overflow hook, test comp_directive_overflow_hrcdrhcdir1z): in the test round merge the committed t0211 branch into t0216 first, move the hook into put_result. Pre-build review dispatched.

- 2026-12-22 18:25 pm: pre-review changes requested (E0502, COMP stores not all hooked, evidence for refusal scope). Sent back.
- 2026-12-22 18:39 pm: review fixes written, uncommitted; blocked on the EC2 test round.
- 2026-12-22 19:39 pm: c6537a6b8 verified (contains t0211); delta review PASS; ready-to-merge. Follow-up T0224.
- 2026-12-22 19:51 pm: blocked: contains T0211, which turned batch 201 red. Re-merge T0211's fix, then retest.
- 2026-12-22 20:26 pm: T0211 fix 0820ec879 to be merged into merge-201 with this tip; the full run covers T0216.
- 2026-12-22 20:33 pm: merged in batch 201, main ba4843f4d pushed.
