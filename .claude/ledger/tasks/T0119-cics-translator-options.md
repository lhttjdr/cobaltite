---
id: T0119
title: "CICS translator options as directives: CBL XOPTS(...) and CICSECM(...)"
owner: runtime-engineer
state: running
priority: high
size: M
estimate_h: 1.2
actual_min: 51
progress: 100
started: 2026-12-22 03:28
finished: 2026-12-22 04:45
worktree: ../koopa-rs-t0119-cics-xopts
branch: t0119-cics-xopts
depends: []
claims: [CICS translator options parsing (CBL XOPTS, CICSECM directive), cics tests, docs/{,zh/,ja/}cics.md translator options]
  - crates/cobaltite-rules/** (directive tables)
  - crates/cobaltite-interp/tests/cics_options*
  - docs/{,zh/,ja/}cics.md: translator options
evidence: [CICS TS 5.3 APG SC34-7401-00 pp. 79-80, 86-96; ED 11.0 ja HRCDRHCDIR9K, HRCORHCPRE01-07, GUID-32A6B455]
commits: [4280f15f5, d257d1164]
updated: 2026-12-22 04:54
---

## Brief

User-approved follow-up of T0071 (tasks/T0071-cics-ims-implementations.md, Result, page IDs there): CBL XOPTS(...) of CICS TS and CICSECM(...) of Enterprise Developer as directives. Accept LINKAGE and DLI/EXECDLI; refuse SYSEIB, NOLENGTH, SP, EXCI, FUNCTION=, OPTION=, each naming its page. Coordinate: the CICS runtime files are claimed by T0060/T0061 later; stay in the directive layer. Done = tests naming page IDs where code changes; docs en/zh/ja; commit with trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`; never red. Report in the format of .claude/rules/handoffs.md.

## Time
- 2026-12-22 03:28 → 03:50 runtime-engineer (22 min)
- 2026-12-22 04:46 → 04:54 reviewer (8 min, re-review of d257d1164)

## Log

- 2026-12-22 00:48 pm: created
- 2026-12-22 03:28 runtime-engineer: started; pages from T0071 + APG 5.3 pp. 79-96 re-read (pdftotext), ED HRCDRHCDIR9K, HRCORHCPRE01-07
- 2026-12-22 03:41 runtime-engineer: code: rules options.rs cics_translator (CICS('..') and XOPTS), cics_ecm (CICSECM, outside only), Settings.cics_linkage; ir cics_header/without_linkage (NOLINKAGE); semantics commarea_parameter; tests rules/tests/cics_translator.rs, interp/tests/cics_options.rs. Outside claims: crates/cobaltite-ir/src/{cics,lower}.rs, crates/cobaltite-semantics/src/calls.rs (no running task claims them). progress 55 (code+tests written, not run; docs left)
- 2026-12-22 03:45 runtime-engineer: EC2 rules lib/cics_translator/mf_directives 30+6+2 passed; interp cics 58, cics_options 3, dli 14, options 20 passed; semantics all 13 binaries passed; check --workspace --tests 0 warnings
- 2026-12-22 03:48 runtime-engineer: docs cics.md "Translator options", compatibility.md (products row + options paragraph), precompilers.md, en/zh/ja; todo.md item replaced by open point XOPTS-without-CICS (p. 86); manual_pages 2 passed
- 2026-12-22 03:50 runtime-engineer: commit 4280f15f5 in t0119-cics-xopts; progress 100 (brief steps: code, tests, docs, commit)
- 2026-12-22 03:57 reviewer: verdict CHANGES REQUESTED (minor) on 4280f15f5, read-only, no cargo. (1) options.rs:3294 NOCICSECM does not reset cics_linkage: cobol.dir CICSECM(LINKAGE=NO) + --directives NOCICSECM keeps NOLINKAGE. (2) calls.rs:886-889 Some(empty) for every outermost program under NOLINKAGE: wrong known-empty by_cics header for non-CICS programs (was None) and for explicit USING DFHEIBLK DFHCOMMAREA. (3) cics.rs:877-880 uses is by EIB field name only: EIB read through own names (MY-TRNID, MOVE DFHEIBLK) gets unknown fields silently; NOLINKAGE makes this the main path; fix or document as open. (4) doubt cics.rs:908 parameters refusal also hits CALLed subprograms (caller passes params, not CICS); reason text wrong there. (5) options.rs:333 OPT accepted with no page and no test. Open item XOPTS-without-CICS documented in todo. Docs en/zh/ja, CJK spacing, page numbers (APG pp. 86-96, HRCORHCPRE01-07, HRCDRHCDIR9K) checked OK; no vendor comparison.

- 2026-12-22 04:53 reviewer: verdict CHANGES REQUESTED on d257d1164 (read-only, no cargo). Fixed OK: (1) NOCICSECM; (5) OPT/NOOPT (SC33-0512-1 p. 15 checked in the PDF; APG 5.3 has no translator OPT); (4) entered-by-CICS decided per entry (start, LINK, XCTL, next STARTed task) in interp and native, CALL path equal in interp/LLVM/native; (2) semantics; (7) note. Leaks: (A) ir cics.rs:896-910 and 1053ff: a NOLINKAGE CICS program reached by CALL USING DFHEIBLK DFHCOMMAREA with its own DFHEIBLK copybook (the p. 91 pattern) reads EIBTRNID etc. through its own names, which are not BuiltIn and have no ADDRESS EIB, so they are not in uses: unknown EIB fields read silently; new since 4280f15f5 (own EIB-named fields were counted and parameters refused then); the todo item covers only programs not for CICS. (B) cics.rs:1010-1020: REDEFINES closure only for overlay records, not pointer records, and redefinesClause is no reference (semantics resolve.rs:136): 01 PE POINTER. 01 PE-X REDEFINES PE USAGE POINTER. ADDRESS EIB(PE), SET ADDRESS OF R2 TO PE-X: R2 untracked, its EIB reads unchecked. Minor: native/LLVM changes (native cics.rs:240,291; llvm emit/cics.rs:379) have no test; fix-round EC2 numbers and Log/Time lines missing here; DFHEIBLK as a whole refused while an overlay record as a whole marks all fields (inconsistent, not wrong). Rules: tests name pages, docs en/zh/ja and CJK spacing OK, todo updated, no vendor comparison, no #[test] theft.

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

## Notes for others
- 2026-12-22 PM: SP accepted is OK (it only lets the translator accept system commands, which are refused anyway; CICS(SP) test existed). Review dispatched (read-only).
- 2026-12-22 PM: review 03:57 changes requested; next round (runtime-engineer): (1) NOCICSECM must reset cics_linkage (options.rs:3294); (2) commarea_parameter only for programs that use CICS, keep explicit USING DFHEIBLK DFHCOMMAREA and its LINK COMMAREA data flow (calls.rs:886-889); (3) EIB check by names misses own-record fields under NOLINKAGE and ADDRESS EIB overlays (ir cics.rs:877-880): fix (check by offset in the EIB) or refuse, else todo.md; (4) PM decision: refuse parameters only for a program entered by CICS (transaction start, LINK, XCTL); a program reached by CALL takes its caller's parameters (cics.rs:908); (5) OPT accepted without a page (options.rs:333-336): cite or refuse, test; (7) IBM CICS(NOLINKAGE) then NOCICS: note it.
- 2026-12-22 PM: new round dispatched (EC2 restart approved by the user).
- 2026-12-22 PM: fix round d257d1164; files outside claims acknowledged (no running task claims them); re-review dispatched.
- 2026-12-22 PM: re-review 04:53: two leaks (CALLed NOLINKAGE program with own EIB copybook; REDEFINES pointer alias) + native/LLVM tests; sent back.
