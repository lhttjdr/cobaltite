---
id: T0128
title: MF directive ARITHMETIC"OSVS" — implement from GC26-3857-3 Appendix D, or correct the refusal
owner: runtime-engineer
priority: 2
size: M
estimate_h: 0.8
actual_min: 75
progress: 100
state: merged
worktree: ../koopa-rs-t0128-mf-arithmetic-osvs
branch: t0128-mf-arithmetic-osvs
depends: [T0106]
claims: [crates/cobaltite-rules/src/options.rs (ARITHMETIC OSVS), MF arithmetic rules, docs/{,zh/,ja/}compatibility.md ARITHMETIC"OSVS" paragraph]
evidence: [HRLHLPDF603S005, GC26-3857-3 Appendix D "Intermediate Results" pp. 419-421, Figure 105 (30 digits; read from the page image, the scan text is garbled)]
commits: [e1367c1aa, c4a0fb86b, dbcf80093]
updated: 2026-12-22 03:02
finished: 2026-12-22 03:02
started: 2026-12-22 01:31
---

## Brief

Found by T0106 (tasks/T0106-reference-registration.md, Result). ARITHMETIC"OSVS" is refused with "the rules are not in the manuals here" (crates/cobaltite-rules/src/options.rs:2558-2562). That is now untrue: HRLHLPDF603S005 points to the appendices of IBM VS COBOL for OS/VS, and GC26-3857-3 (reference/ibm, 1983) gives them in Appendix D. Implement it the way "VSC2" is implemented, with the same 18-digit and floating-point refusals from HRLHLPDF603S005, and tests naming the pages. If an exact implementation is not possible, refuse with a correct message ("not implemented", naming what is missing). Update the compatibility.md paragraph in en/zh/ja. Estimate = raw 3 h × runtime factor 0.26.

Added 2026-12-22 01:27 from the T0106 review: HRLHLPDF603S005 also points to the COBOL for OS/390 & VM V2R2 Programming Guide, now in reference/ibm (igypg205). Branch from the T0106 tip (it changes the same compatibility paragraph), not from main.

## Time
- 2026-12-22 01:31 → 02:06 runtime-engineer (35 min)
- 2026-12-22 02:07 → 02:17 reviewer (10 min)
- 2026-12-22 02:46 → 02:49 reviewer (3 min)
- 2026-12-22 02:18 → 02:46 runtime-engineer (28 min)
- 2026-12-22 02:50 → 03:02 runtime-engineer (12 min)

## Log

- 2026-12-22 01:23 pm: created from T0106's note

- 2026-12-22 01:30 pm: dispatched; branched from T0106 tip bd721d119; EC2 approved for the round
- 2026-12-22 01:31 runtime-engineer: started; state running; reading options.rs ARITHMETIC and the VSC2 implementation

- 2026-12-22 01:45 runtime-engineer: read GC26-3857-3 App. D pp. 419-421 from page images (rendered on EC2, poppler installed there): Figure 105 = same cut as VS COBOL II table (Form::limited, 30). OS/VS differs: i from the maximum value (literals by actual value, divisor by its least nonzero value), quotient decimals = dmax (not max(d1-d2,dmax)), ** decimals d1*n; ROUNDED may add an integer. Plan: Precision::OsVs ("os-vs"), IR shaping per App. D, refuse where the text is ambiguous (subtraction max value, ROUNDED in dmax, integer places cut by Fig. 105, functions, non-literal exponents). Size: M is low; new estimate 2.5 h remaining. progress 20% (evidence read, design done)
- 2026-12-22 01:57 runtime-engineer: implemented Precision::OsVs (run.arithmetic "os-vs"), cobaltite-ir/src/os_vs.rs (App. D + Fig. 105, refusals), shaped/shaped_for in operands.rs used by COMPUTE/arithmetic, conditions, reports, assign; num-bigint dep (Cargo.lock from EC2). cargo check clean; micro_focus os_vs_arithmetic/host_arithmetic/intermediate_results 3/3 on EC2. progress 60% (code+test done; docs, wider tests left)
- 2026-12-22 02:05 runtime-engineer: tests on EC2: cargo check --locked --workspace --tests clean (0 warnings); -p cobaltite-rules -p cobaltite-ir -p cobaltite-interp all binaries green (interp 26/26 binaries, micro_focus 125 ok/3 ignored; rules lib 30, manual_pages 2, mf_directives 2); cobaltite-java --test micro_focus 47/47. Docs en/zh/ja compatibility.md + semantic-rules.md. Commit e1367c1aa. progress 100% (all done-criteria of the brief met)
- 2026-12-22 02:07 pm: e1367c1aa; wider cobaltite-ir edits and num-bigint noted; sent to review
- 2026-12-22 02:17 reviewer: VERDICT changes requested (1 confirmed gap, coverage gaps). Checked e1367c1aa against GC26-3857-3 pp. 419-421 (pdf pp. 441-443; Fig. 105 text garbled but consistent with the VS COBOL II table): max-value integers, literal by value, divisor least nonzero (item, ir as picture), decimals +- max(d1,d2), * d1+d2, / dmax, ** d1*n, dmax excludes divisors/exponents (operands.rs decimals()), Fig. 105 rows 1-4 all match finished(). Non-OsVs routes unchanged (shaped_for gives the same wanted as before at every call site). num-bigint already in the workspace (runtime, plsql) and Cargo.lock 0.4.8: only an edge added, consistent. Counts 168+36+73=277. Docs en/zh/ja ok. CONFIRMED GAP: p. 419 "no intermediate results are generated, except when the TRUNC option is specified for COMPUTATIONAL items" is neither implemented nor refused; MF default is TRUNC"ANSI" (options.rs:2138 MF set), so COMPUTE Y ROUNDED = D / C with COMP items is executed as Direct (0.67) where by the appendix the quotient is an ir whose dmax-with-ROUNDED is open (would be refused or 0.66). Fix: refuse (or implement) single-pair statements with COMP operands/receivers under TRUNC with ARITHMETIC"OSVS", plus a test citing p. 419. COVERAGE: no os-vs program in apps/cobaltite-cli/tests/compile or tests/inline/rules, so compiled_programs_do_what_run_does and numbers_in_the_code_are_what_run_has do not cover it (LLVM passes IR forms to cbl_n_binary, likely equal, unproven); Java translates os-vs via form.decimals (numbers.rs:491) with no test. DOUBTS: Value(form) loses the ir max value (rule 3) and literal divisors of ADD/DIVIDE..INTO (over-counted integers, only false refusals); Direct top >30 refused with a Fig. 105 message though no ir exists; refusal of data-name exponents although p. 420 gives dmax; non-float non-number item message says "floating point". Not run by me (read-only).
- 2026-12-22 02:20 runtime-engineer: rework started (review 02:17). Read GC26-3857-3 p. 419 again and p. 67: TRUNC cuts what goes into a COMPUTATIONAL receiving field to its picture (default; NOTRUNC is the IBM extension) = MF TRUNC"ANSI" (Repr::Binary). Plan: single pair into a binary item -> intermediate result (defined by App. D); binary operand only and DIVIDE REMAINDER -> run only where both readings store the same; direct store: no Fig. 105/30-digit refusal. progress 20%
- 2026-12-22 02:32 runtime-engineer: implemented (os_vs.rs Top::Truncated/Either, Receiver, exact decimals; statements.rs callers; messages); tests os_vs_single_pair (interp), Java os_vs_arithmetic, compile/arithmetic-osvs-mf. progress 70%
- 2026-12-22 02:44 runtime-engineer: EC2: cargo check --locked --workspace --tests 0 warnings; -p cobaltite-ir -p cobaltite-interp -p cobaltite-rules 37 binaries all ok (manual_pages 2/2); cobaltite-java --test micro_focus 48/48; cobaltite-cli --test compile 7/7 (compiled_programs_do_what_run_does with --nocapture, no Skipped; the new program runs). Docs en/zh/ja compatibility.md. Commit c4a0fb86b. progress 100%

- 2026-12-22 02:49 reviewer: RE-REVIEW c4a0fb86b APPROVED (no confirmed bug). p. 67 (pdf 89) confirms TRUNC = cut COMPUTATIONAL receivers to picture, NOTRUNC the IBM extension, so TRUNC"ANSI" ~ TRUNC holds; Top::Truncated (single pair into Repr::Binary receiver) makes it an ir and refuses YB ROUNDED = DB/CB with the p. 419 reason; Top::Either refuses unless the ir form keeps the receiver's decimals (or the exact ones), and ir refusals propagate, which covers every way the two readings can differ; direct store no longer cites Fig. 105, >18 message correct; native case compiles everything (compile must succeed) and Java check_groups_by cross-checks the same statements; docs en/zh/ja match. Doubts (not blocking): pair = operations(IR)==1 counts after ** is expanded, so COMPUTE YB = DB ** 3 into a COMP item is two IR products and escapes Top::Truncated (differs only in Fig. 105 decimal cuts with dmax > 15, e.g. a S9(2)V9(16) COMP receiver); DIVIDE REMAINDER Either compares only the quotient, not whether OS/VS took the remainder from an ir quotient with more decimals; confirm the cli compile 7/7 run was not "Skipped:" (native options).

- 2026-12-22 02:52 runtime-engineer: re-review doubts: (1) pairs counted after ** expansion; fix: Lowerer.power_products (n - 2 per expansion) recorded by COMPUTE, compute_for counts source pairs. Analysis: expansion happens only if the power fits 30 digits, so the inner products are exact and Truncated vs Direct differ only in refusals; still fixed. (2) DIVIDE REMAINDER: remainder from quotient truncated to its receiver (GC26-3857-3 p. 170); Either now also requires the ir quotient to have exactly the receiver places. progress 60%
- 2026-12-22 03:01 runtime-engineer: EC2: check --workspace --tests 0 warnings; ir+interp+rules 37 binaries ok; manual_pages 2/2; java micro_focus 48/48; cli compile 7/7 with --nocapture, no Skipped. Docs en/zh/ja. Commit dbcf80093. progress 100%

## Result

- Commit e1367c1aa on t0128-mf-arithmetic-osvs (on top of T0106 bd721d119): ARITHMETIC"OSVS" implemented from GC26-3857-3 App. D pp. 419-421 / Figure 105 (page images); run.arithmetic = "os-vs" (Precision::OsVs, 30 digits), crates/cobaltite-ir/src/os_vs.rs; MF 18-digit and floating-point refusals as for VSC2; refusals where the appendix is open (integer cut by Fig. 105, uncertain largest value of a difference or with ROUNDED, ROUNDED changing dmax, non-literal or <1 exponents, functions, COMP-5-like items, floating receivers).
- igypg205 (OS/390 & VM 2.2 PG, App. A pp. 559-567) checked: rules of COBOL/370 and later (VSC2/ENTCOBOL/OS390), nothing of OS/VS; noted in compatibility.md.
- Tests: os_vs_arithmetic (micro_focus.rs, cites HRLHLPDF603S005 and GC26-3857-3 pages); options.rs and mf_directives updated (counts 73/36/168). manual_pages green.
- Docs: compatibility.md en/zh/ja (paragraph, refused-in-part table row removed, OSVS dialect list, directive counts), semantic-rules.md en/zh/ja (arithmetic = "os-vs").
- New dependency: num-bigint 0.4 in cobaltite-ir (Cargo.lock from EC2, committed).
- Not run: cobaltite-native tests, golden/NIST (no grammar change). Non-OSVS shaping routes unchanged in behaviour (same wanted/most); DISPLAY/report internals/subscripts/ALLOCATE/CICS keep the standard shape.
- Estimate: brief 0.8 h, actual 35 min.
- Rework c4a0fb86b (review 02:17):
  - p. 419 TRUNC exception: TRUNC = cut to picture of COMPUTATIONAL receiving fields (GC26-3857-3 p. 67) = MF TRUNC"ANSI" (Repr::Binary). Single pair into such an item → intermediate result (Top::Truncated), defined by App. D; the brief's `COMPUTE Y ROUNDED = D / C` (all COMP) is now refused (dmax with ROUNDED open) with the p. 419 reason. COMP operand into a non-COMP receiver (p. 419 does not tell) and DIVIDE REMAINDER into a COMP quotient (executed for the receiver) → run only where the intermediate reading stores the same (Top::Either), else refused. Multi-operation statements keep "yielding Y" of the p. 420 example (the exception is stated only for single pairs). NOTRUNC: COMP items are WholeBinary and still refused (more digits than picture).
  - Analysis: for a single pair, the intermediate reading stores the same as the direct one whenever it runs (dmax ≥ receiver decimals, Fig. 105 keeps ≥ dmax decimals); it differs only by refusals (ROUNDED dmax, 18 places, integer cut).
  - Direct store: no Fig. 105 / 30-digit refusal any more (G * H into V9(18) runs); >18 places refused with a message saying it is no intermediate result.
  - Messages: floating-point item vs item that is not a number (the latter unreachable in practice: semantics refuse earlier, noted in the test); exponent refusal says p. 420 gives dmax decimals but no way to compute the value.
  - Coverage: apps/cobaltite-cli/tests/compile/arithmetic-osvs-mf.{cbl,args} (native = run); cobaltite-java micro_focus os_vs_arithmetic (cross-check). Not added to tests/inline (arithmetic.cbl would hit OSVS refusals).
  - Doubts left as noted (only false refusals): Value(form) loses the ir max value and the literal divisors of ADD/DIVIDE INTO (over-counted integer places); ROUNDED into V9(18) needs 19 decimals and is refused by host_arithmetic.
  - Tests: check --workspace --tests 0 warnings; ir+interp+rules 37 binaries ok, manual_pages 2/2; java micro_focus 48/48; cli compile 7/7.
  - Time: 28 min.
- Re-review fixes dbcf80093: single pair counted on the source (`DB ** 3` is one pair, `DB * DB * DB` two; tests cite p. 419/420); DIVIDE REMAINDER where TRUNC may make the quotient an ir runs only if the ir has exactly the receiver places (p. 170), else refused (test). Note: in an expanded power under ROUNDED the inner products also get the ROUNDED integer place (extra refusals only). Time 12 min.

## Notes for others

- 2026-12-22 02:35 pm: review 02:17 requested changes; sent back (TRUNC/COMP single-pair exception p.419, native and Java os-vs coverage, misleading refusal messages).

- 2026-12-22 03:40 pm: re-review approved; sent back for two wrong-result doubts (** expanded before single-pair count; DIVIDE REMAINDER checks quotient only). Then ready-to-merge without another review if the fixes are small.

- 2026-12-22 04:45 pm: fixes dbcf80093 checked by PM (** counted before expansion; DIVIDE REMAINDER runs only with exact receiver places, p.170); compile without Skipped. Ready.

- 2026-12-22 06:10 pm: merged in batch 191 (main 9dee63d7e).
