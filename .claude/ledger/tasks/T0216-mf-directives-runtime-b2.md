---
id: T0216
title: MF run-time directives B2: COMP without value (overflow), NOKEYCHECK, SWITCH-TYPE"2", STICKY-LINKAGE"2"
owner: runtime-engineer
priority: 1
size: M
estimate_h: 1.2
actual_min: 44
progress: 80
state: blocked
worktree: ../koopa-rs-t0216-mf-directives-runtime-b2
branch: t0216-mf-directives-runtime-b2
depends: [T0205, T0211]
claims: [crates/cobaltite-rules/src/options.rs, runtime files named in the evidence]
evidence: [tasks/T0198-audit-mf-directives-1.md and tasks/T0199-audit-mf-directives-2.md (rows and pages), tasks/T0205-mf-directives-runtime-refusals.md Result]
commits: []
updated: 2026-12-22
---

## Brief
Split from T0205 (its Result lists what is left). Implement each directive per its audit row and page in T0198/T0199: accept and execute what the page defines, refuse at run time or compile time what it leaves undefined, with reason + page. Tests name pages; docs en/zh/ja, compatibility counts and tables. Serial with T0206 and the other options.rs tasks.

## Time
- 2026-12-22 17:45 → 18:16 runtime-engineer (31 min; the session ran longer in wall time across a context compaction, only this is counted)
- 2026-12-22 18:25 → 18:38 runtime-engineer (13 min, review changes)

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

## Result
Written, not built, not committed (brief: box down). Executes: STICKY-LINKAGE"2" (6S example), SWITCH-TYPE"1"/"2" sharing (6V), KEYCHECK/NOKEYCHECK with matching keys (3Z), NOCOMP. Refuses at run time: a store that overflows a binary item under COMP, by arithmetic, MOVE, ACCEPT, UNSTRING, INITIALIZE REPLACING, CALL RETURNING (1Z); a call without a parameter whose STICKY"2" link is to a copy BY CONTENT (6S); a switch read after its setter ended before the reader was called (6V), an OPEN under NOKEYCHECK whose keys differ (3Z: only keyed I/O on such a key is defined). Still refused: COMP"UNPACKED", SWITCH-TYPE"3".
Tests to run on EC2 (all --locked --no-fail-fast): cargo check --workspace --tests; -p cobaltite-rules --lib micro_focus --test mf_directives --test manual_pages; -p cobaltite-runtime --lib keyed; -p cobaltite-ir --lib; -p cobaltite-interp --test mf_run_time_directives --test micro_focus --test micro_focus_probes --test options --test programs; -p cobaltite-java --test micro_focus; -p cobaltite-native --lib; -p cobaltite-llvm --lib; -p cobaltite-cli --test compile.
Open: Java/LLVM refuse every program with COMP, not only those with binary items; SORT USING of a NOKEYCHECK file not hooked; pre-existing: STICKY-LINKAGE"1" ENTRY unlinks PD USING too.

## Notes for others

- 2026-12-22 17:45 pm: dispatched (code only, box down).
- 2026-12-22 18:16 runtime-engineer: merge with T0211 (15ef9e369): drop or replace T0211's interp test comp_directive_overflow_hrcdrhcdir1z (COMP is no longer refused at option level), and move my COMP hook from interp `put` into T0211's `put_result`. Both append to evidence.md and edit interp tests/micro_focus.rs. Files touched beyond options.rs: runtime keyed/connection/moves/lib, interp lib/described/files/pointers/cics, ir lib/lower/files/rules/pointers, llvm emit, native lib, java lib/statements/calls, tests and docs listed in Log.

- 2026-12-22 18:17 pm: written. Overlaps T0211 (COMP overflow hook, test comp_directive_overflow_hrcdrhcdir1z): in the test round merge the committed t0211 branch into t0216 first, move the hook into put_result. Pre-build review dispatched.

- 2026-12-22 18:25 pm: pre-review changes requested (E0502, COMP stores not all hooked, evidence for refusal scope). Sent back.
- 2026-12-22 18:39 pm: review fixes written, uncommitted; blocked on the EC2 test round.
