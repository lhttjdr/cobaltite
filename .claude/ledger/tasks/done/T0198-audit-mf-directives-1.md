---
id: T0198
title: Audit refused directives - Micro Focus part 1
owner: manual-researcher
priority: high (user request 2026-12-22)
size: M
estimate_h: 1
actual_min: 16
progress: 100
state: merged
worktree: none (read-only audit of main)
branch: none
depends: []
claims: []
evidence: T0195 found HOSTARITHMETIC refused with a stale reason (runtime already cuts, number.rs:558) and NATIVE-FLOATING-POINT refused too broadly; refusal tests only pin "is refused", not that the reason still holds.
commits: []
updated: 2026-12-22
finished: 2026-12-22 14:18
started: 2026-12-22 14:02
---
## Brief
Scope: crates/cobaltite-rules/src/options.rs micro_focus() lines 2655-3030. Skip HOSTARITHMETIC and NATIVE-FLOATING-POINT (T0196). For every refused directive/option value in scope: read the refusal reason and its page, then check the current code (runtime, interp, IR, semantics, grammar) and the manual: does the gap still exist? Classify each: (S) stale - already implemented, can be accepted; (N) narrower - only part needs refusing; (V) valid - gap is real; (U) unclear - manual unclear, research needed. For S/N give the code location proving it and the test to add (page ID). Output a table in Result (directive, value, line, class, evidence, est. size); group S/N into implementation batches by file. No code changes, no EC2.
## Time
- 2026-12-22 14:02 → 14:18 manual-researcher (16 min)
## Log
- 2026-12-22 14:03 manual-researcher: started; read options.rs 2655-3033 (34 refused values incl. the no-$SET arm ending at 3033).
- 2026-12-22 14:08 manual-researcher: read VC 11.0-ja pages 1Z 1U 2A 32 8P 51 C9 3Z 1K 6V 2L 2B 6Q 9E 35 5R 5X 18 3V; code checks in ir/interp/runtime/semantics.
- 2026-12-22 14:10 manual-researcher: fetched VC 12.0 CHECKDIV (Z6vC1BSsRIsd7rmAXRBZ4A) to scratchpad: ILZERO "when compiling for JVM COBOL code"; NOCHECKDIV "behavior is undefined".
- 2026-12-22 14:16 manual-researcher: classified 34 values: S 2, N 13, V 15, U 4; progress 100% (all values in scope classified).
## Result
Read-only audit, no commits. Lines are options.rs on main (bb3aa4898). Pages are Visual COBOL 11.0 (ja, `reference/micro-focus/visual-cobol-11.0-ja/<id>.html`) unless said otherwise. Test table = `crates/cobaltite-rules/tests/mf_directives.rs` row of that page (move the value from refused to accepted, or keep it refused with the new reason).

| # | Directive / value | Line | Class | Evidence (code / manual) | Size |
|---|---|---|---|---|---|
| 1 | SSRANGE"3" | 2914 | S | 6Q: "3" = SSRANGE"2" but zero-length refmod allowed at run time, compile-time error if length 0 is known. Mechanism exists: `Effect::EmptyParts(true)` / `allows_empty_parts` (options.rs 1630, ir operands.rs 302, `Part::may_be_empty` ir lib.rs 944) used for IBM SSRANGE(ZLEN). Test: 6Q row + interp zero-length refmod run under SSRANGE"3" | S |
| 2 | COMP"DISPLAY" | 2922 | S | 1Z: COMP means display representation. COMP-as-DISPLAY already done for MS (semantics build.rs ~1440). Map COMP → Usage::Display. Test: 1Z row + layout test | S |
| 3 | COMP"PACKED" | 2922 | N | 1Z: packed, two digits a byte, trailing sign nibble *if signed*. Signed = COMP-3 (accept); unsigned has no sign nibble = COMP-6 form, which is refused for MF (options.rs 2840) → refuse unsigned COMP items only | S |
| 4 | NOCHECKDIV | 2677 | N | VC 12.0 Z6vC1BSsRIsd7rmAXRBZ4A: "With NOCHECKDIV set, the behavior is undefined" (only divide by zero without ON SIZE ERROR; same page: directive has no effect on statements with ON SIZE ERROR). Accept; refuse at run time on such a division (new DivisionByZero::Undefined in rules run.rs 196, hook at ir statements.rs 1186 / interp lib.rs 1502). Test: 1U row + interp test | M |
| 5 | COMP (no value) | 2681 | N | 1Z: non-ANSI behaviour only "in the case of numeric overflow of COMP items". Accept; refuse at run time when a store to a COMP item overflows (no such mode in run.rs 571 `binary` yet). Test: 1Z row + interp overflow refusal | M |
| 6 | NOPARAMCOUNTCHECK | 2678 | N | 51: needed only when called with fewer parameters, or main program with a Linkage Section. Accept; refuse at run time a CALL with fewer arguments than the callee's USING and a main run of such a program (interp lib.rs 898 `parameters_for`). Test: 51 row + interp | S-M |
| 7 | NOPRESERVECASE | 2679 | N, reason stale | C9: PRESERVECASE keeps case "so that it is not converted to upper case as COBOL normally does" → NO form = upper case; ED 2.1 HRLHLHPDFC0G (XML GENERATE): mixed case kept "only if you specify PRESERVECASE". Accept; XML GENERATE element names upper-cased (ir markup.rs); refuse PROPERTY external names / JSON (not told). Also update interp test micro_focus.rs 1520. | S |
| 8 | NOKEYCHECK | 2680 | N | 3Z: with NOKEYCHECK no key check at OPEN; I/O naming a mismatched key gets 3/9. Here 39 comes from runtime keyed.rs 354-373 at OPEN. Accept; where OPEN would give 39, refuse at run time (or defer 39 to keyed I/O). Test: 3Z row + runtime keyed test | M |
| 9 | SWITCH-TYPE"2" | 2758 | N | 6V: switches shared by the run unit; shared switches already exist (interp described.rs 168-180, `own_switches`). Only "if A ends before B is called, A's changes are lost" is open → refuse at run time reading a switch last set by a program that has ended. Test: 6V row + interp | M |
| 10 | CURRENCY-SIGN outside 33..126 | 2912 | N, reason empty | 2B: "ANSI(Windows) or ASCII(UNIX) code (decimal)" → 128-255 valid with an ANSI code page (Encoding::Ansi exists). Give a reason; accept 128-255 with a known code page. Side defect: page forbids a valid PICTURE symbol, but 33..126 incl. 9, X, A… is accepted | S |
| 11 | FDCLEAR"2" | 2935 | N, low | 35: "also cleared after the first OPEN". Clear after the first OPEN of the file; refuse at run time if that OPEN is not also the first of the run (the only ambiguous case). Reason lacks page ID | S |
| 12 | NOANS85 | 2968 | N, L | 18: ALPHABETIC with lowercase, PERFORM init order, variable-group move by max length are ANS85 behaviours; their NO forms are the inverse, so code comment at 2499 is partly stale. File statuses stay undocumented → refuse at run time only file I/O whose ANSI'74 status is not told; refuse PERFORM VARYING ... AFTER (order). | L |
| 13 | ANS85"SYNTAX" | 2969 | N, L | same as 12 (18: syntax only, behaviour of ANSI'74) | with 12 |
| 14 | ISO2002 (any) | 2970 | N, L, low | 3V lists the undescribed behaviours: file-status values, PROCEDURE DIVISION/CALL RETURNING, POINTER NULL init, CLASS-ID WITH DATA, OO. Refuse only programs using them; rest are syntax rules | L |
| 15 | ANALYZE … XNIM (no $SET) | 3028-3033 | N, low | Refused also outside the source; only $SET is forbidden. Tooling ones (ANALYZE, EANIM, GANIM, RNIM, XNIM, STRUCT, EDITOR, LOGICOPT; OC 4.1 cyadir 1149-1170, 436) → `Effect::OnlyOutside` as COBOLDIR (2683). CICSOPT/CICSOPTIMIZE stay refused (SE 2.0 cyadir: changes BLL addressability, SERVICE RELOAD). Levels ≤18 only | S |
| 16 | AMODE"24"/"31"/"64" | 2921 | U | 9E: pointers stored in mainframe format; example redefines POINTER as PIC 9(9) COMP and adds 24 → implies big-endian binary, top 8/1 bits masked on SET ADDRESS. Interp keeps virtual addresses readable as native bytes (micro_focus.rs 1251 test). Byte order not stated; "64" needs ENTCOBOL + P64 and forbids XML/JSON/ALTER/GO TO | research |
| 17 | COMP"UNPACKED" | 2922 | U | 1Z: one digit a byte, trailing sign byte if signed; digit byte values and sign byte values not told. `Comp::Decimal` (rules lib.rs 299, RM UG 12 pp. 461-462) is the likely target (DIALECT"RM" sets COMP"UNPACKED") but that is inference. No English copy of the page found locally | research |
| 18 | FDCLEAR"3" | 2936 | U | 35: print files not cleared; no MF page here defines "print file" (only ADV 7J / FILETYPE 37 use the term) | research |
| 19 | RM"BEEP" | 2951 | U | 5R: "prevents the beep when RM"ANSI" is set and ACCEPT is used"; whether RM"BEEP" itself applies the RM or the RM"ANSI" list is not told; beeps are not modelled | research |
| 20 | spaced parameter | 2660 | V | HHBUCHCOMP08 | - |
| 21 | NOCANCEL | 2675 | V (opt. N) | CF: "reserved for Micro Focus internal use", though the effect is described (CANCEL/CHAIN do not cancel). PM decision whether "reserved" alone justifies refusal | (S) |
| 22-24 | NOCSI, NOFASTSORT, NOFCD3 | 2676 | V | 2A, 32, 8P: reserved, "do not change this setting", no behaviour given | - |
| 25 | BS2000 | 2753 | V, reason stale | 1K is silent, but SE 4.0 SP2 lhdsni01 / NX 5.0 lhdsni01 "Siemens BS2000 COBOL Syntax Support" lists the syntax that "behaves differently". Gap real (not implemented, L); reason should cite that chapter | (L) |
| 26 | SWITCH-TYPE"3" | 2759 | V | 6V: needs the BS/2000 add-on. Reason lacks page ID | - |
| 27 | CHECKDIV"ILZERO" | 2780 | V, reason stale | VC 12.0 Z6vC1BSsRIsd7rmAXRBZ4A: "when compiling for JVM COBOL code" → native not told. Reason should cite the 12.0 page (not in reference/ yet) | - |
| 28 | DEFAULTBYTE ≥255 / not a number | 2800 | V | 2L: 0-254, "255 cannot be used". Reason lacks page ID | - |
| 29 | ODOOSVS | 2868 | V | 8Z + OC 4.1 / SE 2.0 / NX lrpdf4 / IBM MG 6.4 already searched | - |
| 30 | CALLFH"ACUFH" | 2919 | V | 1N: not supported | - |
| 31 | CALLFH"<other>" | 2920 | V | 1N: user file handler program; FCD protocol not executed | (L) |
| 32 | COMS85 at level ≥13 | 2941 | V | COBCH1895 | - |
| 33 | SEQUENTIAL"ANSI" | 2967 | V | 5X: only "ANSI-conforming record sequential"; OC 4.1, SE 1.0-4.0 SP2 cyadir nothing more | - |
| 34 | level-12-only directives at the last level | 3000 | V | HRCDRHCDIR01 / contents of VC 11.0 | - |

Counts: S 2, N 13, V 15, U 4 (34 values).

Implementation batches (S/N):
- B1 options.rs only, S (~0.5 h): #1 SSRANGE"3"; reason texts for #7 (if not done in B4), #10, #11, #25, #26, #27, #28. Tests: 6Q row + interp zero-length refmod.
- B2 options.rs + rules file.rs/lib.rs `storage.comp` + semantics build.rs, S-M (~1 h): #2 COMP"DISPLAY", #3 COMP"PACKED" signed. Tests: 1Z row + layout tests.
- B3 rules run.rs + ir + interp, M-L (~3-4 h): #4 NOCHECKDIV, #5 COMP overflow, #6 NOPARAMCOUNTCHECK, #9 SWITCH-TYPE"2". Tests: rows 1U, 1Z, 51, 6V + interp tests in micro_focus.rs naming the page.
- B4 ir markup.rs, S (~0.5-1 h): #7 NOPRESERVECASE (XML GENERATE upper case). Tests: C9 row, micro_focus.rs 1520.
- B5 runtime keyed.rs + interp files, M (~1-2 h): #8 NOKEYCHECK. Test: 3Z row + keyed test.
- B6 low: #10 CURRENCY-SIGN 128-255 (+ refuse PICTURE symbols), #11 FDCLEAR"2", #15 OnlyOutside, #12-14 NOANS85/ANS85"SYNTAX"/ISO2002 (L).

Side findings outside the brief: CHECKDIV / CHECKDIV"ANSI" map to "ignored" (2791-2792, evidence open), but VC 12.0 Z6vC1BSsRIsd7rmAXRBZ4A says "continues with an undefined result" → better refuse at run time like #4. CURRENCY-SIGN accepts PICTURE symbols which 2B forbids.

Searched without result (for docs/evidence.md, 2026-12-22): English text of COMP directive (UNPACKED/PACKED) in all non-ja folders of reference/micro-focus: none; definition of "print file" in SE 4.0 SP2, NX 5.0, ED 2.1-en, VC 11.0-en/ja: none (only ADV HRCDRHCDIR7J, FILETYPE HRCDRHCDIR37); SEQUENTIAL"ANSI" in SE 4.0 SP2 cyadir: none; VC 12.0 CHECKDIV page not in reference/ (fetched from docs.rocketsoftware.com khub map kqSEc7PNreRDjTSXypD2pg topic Z6vC1BSsRIsd7rmAXRBZ4A, answered).
## Notes for others
- PM: this task had no claims, so docs/evidence.md (en/zh/ja) was not edited; the "Searched without result" paragraph of Result should go there with the implementing task, and the VC 12.0 CHECKDIV page (Z6vC1BSsRIsd7rmAXRBZ4A) into reference/visual-cobol-12.0-en with README row and SHA256SUMS line.

- 2026-12-22 17:50 pm: merged in batch 200 (main 6b0d4db83, pushed).
