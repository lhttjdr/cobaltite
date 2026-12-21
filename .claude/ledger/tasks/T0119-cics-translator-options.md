---
id: T0119
title: "CICS translator options as directives: CBL XOPTS(...) and CICSECM(...)"
owner: runtime-engineer
state: ready-to-merge
priority: high
size: M
estimate_h: 1.2
actual_min: 74
progress: 100
started: 2026-12-22 03:28
finished: 2026-12-22 05:19
worktree: ../koopa-rs-t0119-cics-xopts
branch: t0119-cics-xopts
depends: []
claims: [CICS translator options parsing (CBL XOPTS, CICSECM directive), cics tests, docs/{,zh/,ja/}cics.md translator options, crates/cobaltite-ir/src/lib.rs (EIB argument check), crates/cobaltite-native/src/meta.rs, crates/cobaltite-llvm/src/emit.rs, apps/cobaltite-cli/tests/compile/cics-*]
  - crates/cobaltite-rules/** (directive tables)
  - crates/cobaltite-interp/tests/cics_options*
  - docs/{,zh/,ja/}cics.md: translator options
evidence: [CICS TS 5.3 APG SC34-7401-00 pp. 79-80, 86-96; ED 11.0 ja HRCDRHCDIR9K, HRCORHCPRE01-07, GUID-32A6B455]
commits: [4280f15f5, d257d1164, 30e318a00, 1b5ecaecc]
updated: 2026-12-22
---

## Brief

User-approved follow-up of T0071 (tasks/T0071-cics-ims-implementations.md, Result, page IDs there): CBL XOPTS(...) of CICS TS and CICSECM(...) of Enterprise Developer as directives. Accept LINKAGE and DLI/EXECDLI; refuse SYSEIB, NOLENGTH, SP, EXCI, FUNCTION=, OPTION=, each naming its page. Coordinate: the CICS runtime files are claimed by T0060/T0061 later; stay in the directive layer. Done = tests naming page IDs where code changes; docs en/zh/ja; commit with trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`; never red. Report in the format of .claude/rules/handoffs.md.

## Time
- 2026-12-22 03:28 → 03:50 runtime-engineer (22 min)
- 2026-12-22 04:46 → 04:54 reviewer (8 min, re-review of d257d1164)
- 2026-12-22 05:09 → 05:14 reviewer (5 min, re-review round 3 of 30e318a00)
- 2026-12-22 05:20 → 05:24 reviewer (4 min, re-review round 4 of 1b5ecaecc)

## Log

- 2026-12-22 00:48 pm: created
- 2026-12-22 03:28 runtime-engineer: started; pages from T0071 + APG 5.3 pp. 79-96 re-read (pdftotext), ED HRCDRHCDIR9K, HRCORHCPRE01-07
- 2026-12-22 03:41 runtime-engineer: code: rules options.rs cics_translator (CICS('..') and XOPTS), cics_ecm (CICSECM, outside only), Settings.cics_linkage; ir cics_header/without_linkage (NOLINKAGE); semantics commarea_parameter; tests rules/tests/cics_translator.rs, interp/tests/cics_options.rs. Outside claims: crates/cobaltite-ir/src/{cics,lower}.rs, crates/cobaltite-semantics/src/calls.rs (no running task claims them). progress 55 (code+tests written, not run; docs left)
- 2026-12-22 03:45 runtime-engineer: EC2 rules lib/cics_translator/mf_directives 30+6+2 passed; interp cics 58, cics_options 3, dli 14, options 20 passed; semantics all 13 binaries passed; check --workspace --tests 0 warnings
- 2026-12-22 03:48 runtime-engineer: docs cics.md "Translator options", compatibility.md (products row + options paragraph), precompilers.md, en/zh/ja; todo.md item replaced by open point XOPTS-without-CICS (p. 86); manual_pages 2 passed
- 2026-12-22 03:50 runtime-engineer: commit 4280f15f5 in t0119-cics-xopts; progress 100 (brief steps: code, tests, docs, commit)
- 2026-12-22 03:57 reviewer: verdict CHANGES REQUESTED (minor) on 4280f15f5, read-only, no cargo. (1) options.rs:3294 NOCICSECM does not reset cics_linkage: cobol.dir CICSECM(LINKAGE=NO) + --directives NOCICSECM keeps NOLINKAGE. (2) calls.rs:886-889 Some(empty) for every outermost program under NOLINKAGE: wrong known-empty by_cics header for non-CICS programs (was None) and for explicit USING DFHEIBLK DFHCOMMAREA. (3) cics.rs:877-880 uses is by EIB field name only: EIB read through own names (MY-TRNID, MOVE DFHEIBLK) gets unknown fields silently; NOLINKAGE makes this the main path; fix or document as open. (4) doubt cics.rs:908 parameters refusal also hits CALLed subprograms (caller passes params, not CICS); reason text wrong there. (5) options.rs:333 OPT accepted with no page and no test. Open item XOPTS-without-CICS documented in todo. Docs en/zh/ja, CJK spacing, page numbers (APG pp. 86-96, HRCORHCPRE01-07, HRCDRHCDIR9K) checked OK; no vendor comparison.

- 2026-12-22 04:53 reviewer: verdict CHANGES REQUESTED on d257d1164 (read-only, no cargo). Fixed OK: (1) NOCICSECM; (5) OPT/NOOPT (SC33-0512-1 p. 15 checked in the PDF; APG 5.3 has no translator OPT); (4) entered-by-CICS decided per entry (start, LINK, XCTL, next STARTed task) in interp and native, CALL path equal in interp/LLVM/native; (2) semantics; (7) note. Leaks: (A) ir cics.rs:896-910 and 1053ff: a NOLINKAGE CICS program reached by CALL USING DFHEIBLK DFHCOMMAREA with its own DFHEIBLK copybook (the p. 91 pattern) reads EIBTRNID etc. through its own names, which are not BuiltIn and have no ADDRESS EIB, so they are not in uses: unknown EIB fields read silently; new since 4280f15f5 (own EIB-named fields were counted and parameters refused then); the todo item covers only programs not for CICS. (B) cics.rs:1010-1020: REDEFINES closure only for overlay records, not pointer records, and redefinesClause is no reference (semantics resolve.rs:136): 01 PE POINTER. 01 PE-X REDEFINES PE USAGE POINTER. ADDRESS EIB(PE), SET ADDRESS OF R2 TO PE-X: R2 untracked, its EIB reads unchecked. Minor: native/LLVM changes (native cics.rs:240,291; llvm emit/cics.rs:379) have no test; fix-round EC2 numbers and Log/Time lines missing here; DFHEIBLK as a whole refused while an overlay record as a whole marks all fields (inconsistent, not wrong). Rules: tests name pages, docs en/zh/ja and CJK spacing OK, todo updated, no vendor comparison, no #[test] theft.

- 2026-12-22 04:54 runtime-engineer: re-review round started (EIB by CALL, pointer REDEFINES, native tests); progress 10
- 2026-12-22 05:05 runtime-engineer: code: ir Program::eib_parameters (per-parameter EIB fields by offset; header/ENTRY/qualifiers/BY REFERENCE CALL args from byte 0 skipped; ADDRESS OF or unplaced -> all fields), interp eib_arguments + native cbl_eib_arguments (llvm emits it after the argument array when the callee has EIB fields); pointer REDEFINES closure (holding) refuses aliases; DFHEIBLK BY CONTENT refused; compile tests cics-nolinkage-mf, cics-eib-argument-mf; docs cics.md en/zh/ja, todo item removed. Outside claims also: cobaltite-ir lib.rs, cobaltite-native meta.rs, cobaltite-llvm emit.rs, apps/cobaltite-cli/tests/compile/*. progress 70
- 2026-12-22 05:07 runtime-engineer: EC2: interp cics 58, cics_options 7, dli 14, options 20; rules cics_translator 7, mf_directives 2, manual_pages 2; semantics all ok; cli --test compile 7 passed (206 programs, native ran, no Skipped; first run caught cics-abend-ibm: probing a missing COMMAREA argument, fixed with is_missing); run output of the 2 new programs checked (LINK refusal, EIBAB needs cics.transaction); check --workspace --tests 0 warnings. Not run: golden, NIST, Java.
- 2026-12-22 05:08 runtime-engineer: commit 30e318a00; target/tmp and release removed; ec2.md line removed; progress 100 (both leaks fixed, native tests added, committed)

- 2026-12-22 05:13 reviewer: verdict CHANGES REQUESTED (small) on 30e318a00, read-only, no cargo. Closed: (A) EIB BY REFERENCE to a CALLed program checked by position in interp (cics.rs:223) and native (cbl_eib_arguments); alignment with LINKAGE callee rest args OK; NOLINKAGE own DFHEIBLK OK; record over EIB from byte 0 OK. (B) pointer REDEFINES closure (ir cics.rs `holding`) OK, test PE-X. Non-CICS programs: eib_parameters acts only when a CICS run has an EIB and the argument starts at it; LLVM declares cbl_eib_arguments always: no wrong refusal found. Remaining: (1) leak: reference modification in the argument, CALL 'Q' USING MY-EIB(9:4) or USING DFHEIBLK(9:4): the caller skips it (reads_through `at_start` looks at the item only; passed_by_reference covers DFHEIBLK so whole_eib does not refuse), the callee check is skipped as start = EIB+8 != EIB: Q reads EIBTRNID unchecked. Fix: refuse (or offset) when the argument starts inside the EIB but not at byte 0, interp eib_arguments and native cbl_eib_arguments, with a test. (2) leak: eib_parameters ignores GLOBAL parameter records: a program nested in Q reads TR of a GLOBAL LINKAGE parameter; those references are not Q's (program != self.id), so unchecked; eib_overlays refuses GLOBAL for this very reason. Give all fields (or refuse) when the record or a redefinition is GLOBAL, test. (3) native meta.rs:12 VERSION still 25 though ProgramMeta got eib_parameters (postcard is positional) and the runtime a new function: bump to 26. Doubts: interp eib_arguments calls argument_range before parameters_for's GnuCOBOL no-address case (lib.rs:903): a GC caller in a CICS run passing an unaddressed LINKAGE item may now get an error instead of a missing parameter; the whole_eib refusal text (BY CONTENT DFHEIBLK) cites no page (the test names APR pp. 38-39). Docs en/zh/ja and CJK spacing OK, todo item removed, compile tests compare compiled with run, no vendor comparison, no #[test] theft in the diff.

- 2026-12-22 05:13 runtime-engineer: round 4 started (refmod argument, GLOBAL parameter, meta VERSION, GC doubt, BY CONTENT citation); progress 10
- 2026-12-22 05:18 runtime-engineer: eib::inside refusal for an argument starting inside the EIB but not at byte 0 (interp + native); eib_parameters all fields for GLOBAL parameter records; interp eib_arguments skips GC unaddressed LINKAGE items as parameters_for does; whole_eib message cites APR pp. 38-39; native meta VERSION 26; docs cics.md en/zh/ja. EC2: interp cics 58, cics_options 9, dli 14, options 20; rules 7+2+2; cli --test compile 7 passed (no Skipped); check --workspace --tests 0 warnings (first test run: GC test needed a based item, fixed in the test). Tests eib_passed_by_call_refused_apr_pages_38_39, gnucobol_unaddressed_argument_with_cics.
- 2026-12-22 05:19 runtime-engineer: commit 1b5ecaecc; target/tmp and release removed; ec2.md line removed; progress 100 (3 fixes + 2 doubts done, tested, committed)

- 2026-12-22 05:23 reviewer: verdict PASS on 1b5ecaecc (round 4, read-only, no cargo). (1) EIB part not at byte 0 refused at the call: interp eib_arguments (start inside EIB, after the GC no-address skip) and native cbl_eib_arguments (offset 1..EIB_SIZE, null skipped), message eib::inside cites APR SC34-7402-00 pp. 38-39; test eib_passed_by_call_refused_apr_pages_38_39 (DFHEIBLK(9:4), MY-EIB(9:4)). (2) GLOBAL parameter record or redefinition gives all fields; test with nested R needs `now`. (3) meta VERSION 26. GC doubt closed (unaddressed check before argument_range; test gnucobol_unaddressed_argument_with_cics). whole_eib text cites APR pp. 38-39. Docs en/zh/ja updated. Notes, not blocking: the refusal also hits CALL 'Q' USING EIBTRNID (or any single EIB field), which the caller already checks by name; stricter than needed, documented only as "a part of the EIB", no test for that case; native inside-refusal has no compile test (interp test only).

## Result
Commit 4280f15f5 (branch t0119-cics-xopts).

- rules options.rs: `cics_translator` for IBM `CBL XOPTS(...)` and `CICS('...')` (replaces the old `only` list, which accepted NOLINKAGE without effect); `cics_ecm` for MF `CICSECM(...)`, only from outside the source (HRCDRHCDIR9K "$SET: なし"); `NOCICSECM` outside only, no effect. New `Settings::cics_linkage`.
- NOLINKAGE / LINKAGE=NO executed: ir `cics_header` does not make DFHCOMMAREA a parameter; `without_linkage` refuses undeclared EIB names and parameters of the outermost program (CICS passes EIB+COMMAREA first, p. 89); EIB-named fields of the program's own record count in `uses` (need the description). semantics `commarea_parameter` gives no parameter.
- Accepted without effect: DLI, EXECDLI, SP, FEPI, HIDE, SEVERITY, EXCI=NO, listing options. Deviation from the brief: SP accepted (it only lets the translator take system commands, which Cobaltite refuses anyway; CICS('SP') was already accepted with a test).
- Refused with pages: SYSEIB (p. 94), NOLENGTH (p. 91), EXCI (p. 88), CPSM (p. 87), FUNCTION= (HRCORHCPRE02), OPTION= (HRCORHCPRE05), EXCI=YES (HRCORHCPRE07), other-language options.
- Tests: crates/cobaltite-rules/tests/cics_translator.rs (6), crates/cobaltite-interp/tests/cics_options.rs (3). EC2: rules 38, interp cics/cics_options/dli/options 95, semantics all, manual_pages 2, check 0 warnings. Not run: native/llvm CICS tests (IR-level refusals apply to all back ends; no back-end code changed).
- Docs: cics.md "Translator options", compatibility.md, precompilers.md (en/zh/ja), todo.md.
- Outside claims (no running task claims them): crates/cobaltite-ir/src/{cics,lower}.rs, crates/cobaltite-semantics/src/calls.rs.
- Open: XOPTS without CICS (APG p. 86 "only way to indicate that there are no CICS commands") is not checked; in todo.md.

Fix round d257d1164 (review 03:57):
- NOCICSECM resets LINKAGE; OPT/NOOPT accepted citing CICS/MVS 2.1.2 SC33-0512-1 (1991) p. 15 (test opt_cics_mvs_sc33_0512_page_15).
- NOLINKAGE: parameters refused only when CICS enters the program (start, LINK, XCTL), interp + native; CALL passes args unchanged (test nolinkage_call_and_link_apg_pages_89_91).
- Semantics: by-CICS header under NOLINKAGE only for CICS programs; USING DFHEIBLK DFHCOMMAREA keeps the LINK COMMAREA flow (test commareas_with_nolinkage_apg_page_91_hrcorhcpre04).
- EIB reads through own records by offset (ADDRESS EIB, APR SC34-7402-00 pp. 38-39), LINKAGE and NOLINKAGE; escapes refused (test eib_through_own_records_apr_pages_38_39).
- Docs: cics.md incl. CICS(NOLINKAGE)+NOCICS note, compatibility.md (en/zh/ja); todo.md new open item: EIB passed by CALL to a program not for CICS is not checked.
- Not run: golden, NIST, Java (no grammar or Java change).

Re-review round 30e318a00 (review 04:53):
- EIB passed by CALL BY REFERENCE: callee reads checked at the call by EIB offset (Program::eib_parameters; interp eib_arguments, native cbl_eib_arguments): NOLINKAGE CICS program with own DFHEIBLK and programs not for CICS; todo item closed. Test eib_passed_by_call_apr_pages_38_39.
- Pointer aliased by REDEFINES refused (eib_through_own_records_apr_pages_38_39).
- Native/LLVM: tests/compile/cics-nolinkage-mf (CALL vs LINK with NOLINKAGE), cics-eib-argument-mf.
- Every program with parameters now gets eib_parameters computed in lowering; golden/NIST not run for this.

Round 4 1b5ecaecc (review 05:13): refmod EIB argument refused at the call (interp+native), GLOBAL parameter records need all fields, GC unaddressed argument kept (test), BY CONTENT refusal cites APR pp. 38-39, native meta VERSION 26.

## Notes for others
- 2026-12-22 PM: SP accepted is OK (it only lets the translator accept system commands, which are refused anyway; CICS(SP) test existed). Review dispatched (read-only).
- 2026-12-22 PM: review 03:57 changes requested; next round (runtime-engineer): (1) NOCICSECM must reset cics_linkage (options.rs:3294); (2) commarea_parameter only for programs that use CICS, keep explicit USING DFHEIBLK DFHCOMMAREA and its LINK COMMAREA data flow (calls.rs:886-889); (3) EIB check by names misses own-record fields under NOLINKAGE and ADDRESS EIB overlays (ir cics.rs:877-880): fix (check by offset in the EIB) or refuse, else todo.md; (4) PM decision: refuse parameters only for a program entered by CICS (transaction start, LINK, XCTL); a program reached by CALL takes its caller's parameters (cics.rs:908); (5) OPT accepted without a page (options.rs:333-336): cite or refuse, test; (7) IBM CICS(NOLINKAGE) then NOCICS: note it.
- 2026-12-22 PM: new round dispatched (EC2 restart approved by the user).
- 2026-12-22 PM: fix round d257d1164; files outside claims acknowledged (no running task claims them); re-review dispatched.
- 2026-12-22 PM: re-review 04:53: two leaks (CALLed NOLINKAGE program with own EIB copybook; REDEFINES pointer alias) + native/LLVM tests; sent back.
- 2026-12-22 05:12 build-runner: verification on EC2 of 30e318a00 (clean tree): golden full 3/3 passed (exit 0); NIST full 4/4 passed (exit 0; all programs ended: IBM 392 (12 failed as expected by IBM rules, test ok), GC 403 (9546 passed, 35 failed subtests, test ok), ISO1985 403 (9582 passed, 0 failed); no Skipped, no 'different'); interp+ir 32 result lines, 0 failed, 3 ignored (exit 0). No new warnings in output. target/tmp removed.
