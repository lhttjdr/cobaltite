---
id: T0195
title: Downstream production MF directives - support status and gaps
owner: manual-researcher
priority: high (user feedback 2026-12-22)
size: S
estimate_h: 0.5
actual_min: 12
progress: 100
started: 2026-12-22 13:47
finished: 2026-12-22 13:59
state: merged
worktree: none (research)
branch: none
depends: []
claims: []
evidence: user screenshot 2026-12-22: production COBFLAGS = -P -C "COPYLIST HOSTARITHMETIC NOBWZSTAR NODBCHECK NATIVE-FLOATING-POINT NOQUERY STDERR"; Visual COBOL cob64 (cob32 for 32-bit); Oracle 19c client procob 64-bit; runtime -lsql19; COBCPY path list (common, dkz, dkn subsystems); precompiler options from .mak (no IRECLEN/ORECLEN); no NLS_LANG/NLS_NCHAR in libwork. DBCS"3", NOEOF-1A, SOURCETABSTOP were added by downstream only to get through Cobaltite.
commits: []
updated: 2026-12-22
---
## Brief
For each production directive (COPYLIST, HOSTARITHMETIC, NOBWZSTAR, NODBCHECK, NATIVE-FLOATING-POINT, NOQUERY, STDERR): what the MF manual says (page IDs), what the default is, and whether Cobaltite accepts/executes/refuses it today (grep crates/cobaltite-rules rules, MF-run.toml, compiler_directives). Effects on arithmetic and comparisons (HOSTARITHMETIC, NATIVE-FLOATING-POINT) in particular. List gaps as candidate implementation tasks with size. Also: does Cobaltite need SOURCETABSTOP/NOEOF-1A for anything a production build gets by default? No code, no EC2. Result + evidence draft in the task file; handoffs-format report.
## Time
- 2026-12-22 13:47 → 13:59 manual-researcher (12 min)
## Log
- 2026-12-22 13:47 manual-researcher: started; grepping reference/ and rules for the 7 directives
- 2026-12-22 13:50 manual-researcher: read the 7 directive pages, Visual COBOL 11.0 ja HRCDRHCDIR29/8C/1L/2H/BD/5D/6R (8.0 ja has the same defaults for 29/8C/BD), SE 4.0 SP2 cyadir (HOSTARITHMETIC), LRM 11.0 en yaGIFm~isanvDJYFRzN45g / X~izEPBZ_fizqEGvwTzZCw (ON SIZE ERROR)
- 2026-12-22 13:53 manual-researcher: code read: options.rs MF_WITHOUT_EFFECT (COPYLIST QUERY STDERR), flag_of BWZSTAR, :3265 NODBCHECK Effect::None, :3372 HOSTARITHMETIC refused, NATIVEFLOATINGPOINT refused; runtime number.rs:558 put() cuts value % 10^digits when unchecked; ir national.rs:95-114 DBCS literal check; source_characters.rs tabs/EOF-1A
- 2026-12-22 13:59 manual-researcher: Result written; progress 100 (basis: all 7 directives and the SOURCETABSTOP/EOF-1A question answered)
## Result
Conclusion: of the 7 production directives, 5 are accepted today: COPYLIST, NOBWZSTAR, NOQUERY and STDERR with the right effect, NODBCHECK only half right. HOSTARITHMETIC and NATIVE-FLOATING-POINT are refused, and both refusals are stricter than the manuals require. SOURCETABSTOP is not needed (Cobaltite's default is the MF default, 8). NOEOF-1A is replaced by `platform = "unix"` in the rules: production uses cob64 on UNIX, where the default is NOEOF-1A.

| Directive | Manual (page, default) | Cobaltite now | Gap |
| --- | --- | --- | --- |
| COPYLIST | lists copybooks in the listing; default COPYLIST (VC 11.0 ja HRCDRHCDIR29, VC 8.0 same) | accepted, no effect (options.rs MF_WITHOUT_EFFECT; mf_directives.rs:62) | none |
| HOSTARITHMETIC | native COBOL only; default NOHOSTARITHMETIC. Without ON SIZE ERROR the result is cut as a decimal when the target is DISPLAY/COMP-3/COMP-6, no source is floating point, there is no ** or function, and nothing exceeds 31 digits. With ON SIZE ERROR the target is unchanged. A $SET anywhere counts for the whole program (HRCDRHCDIR8C VC 11.0/8.0 ja; cyadir SE 4.0 SP2, same text) | **refused**: "results which do not fit are not cut as decimals here" (options.rs:3372; mf_directives.rs:214) | A: number.rs:558 already cuts value % 10^digits when unchecked. The LRM gives an undefined result under the default (yaGIFm~isanvDJYFRzN45g) and an unchanged target with ON SIZE ERROR (X~izEPBZ_fizqEGvwTzZCw). So HOSTARITHMETIC specifies what run already does, and the refusal reason looks wrong |
| NOBWZSTAR | BLANK WHEN ZERO is ignored for a PIC with `*`; default BWZSTAR (HRCDRHCDIR1L) | executed (lower.rs:1900; micro_focus.rs:3498 no_bwz_star) | none |
| NODBCHECK | under DBCHECK (the default) a DBCS literal with invalid 16-bit characters gives syntax error 1048; $SET only on the first line (HRCDRHCDIR2H) | accepted, Effect::None (options.rs:3265); national.rs:112 still rejects such a literal as an error | B: under NODBCHECK the literal is not an error, but no page says what bytes it gets. It should be a "not supported ... with NODBCHECK" refusal, not a syntax error |
| NATIVE-FLOATING-POINT | native COBOL only; IEEE for every floating-point item. Under NONATIVE (the default) MAINFRAME_FLOATING_POINT decides (HRCDRHCDIRBD VC 11.0/8.0 ja) | **refused**: "floating-point items are not told apart by format here" (options.rs; mf_directives.rs:253) | C: IEEE is the only format run executes (MF-run.toml floating-point = "binary"; compatibility.md, mainframe_floating_point). The only conflict is MAINFRAME_FLOATING_POINT=true, which NATIVE overrides |
| NOQUERY | missing copybook: error message, then continue; QUERY (the default) asks the user (HRCDRHCDIR5D) | accepted, no effect (mf_directives.rs:159) | none: Cobaltite never asks, and a missing copybook is an error |
| STDERR | echoes error messages to stderr instead of stdout; default NOSTDERR (HRCDRHCDIR6R) | accepted, no effect (mf_directives.rs:186) | none for check JSON |

Candidate tasks:
- A (S, ~1.5 h): accept HOSTARITHMETIC for MF. Tests naming HRCDRHCDIR8C: ADD/SUBTRACT/MULTIPLY/DIVIDE/COMPUTE into DISPLAY, COMP-3 and COMP-6 cut high-order digits without ON SIZE ERROR; the target is unchanged with it; a late $SET still counts. Leave the four excluded cases (floating-point source, ** or function, >31 digits, binary target) as they are today. Docs: compatibility.md directive list (take it off the refused list), en/zh/ja.
- B (S, ~0.5 h): NODBCHECK: when NODBCHECK is set, turn the "is not a DBCS literal" error of national.rs:112 into a refusal naming HRCDRHCDIR2H; test both settings. Overlaps T0190/T0193 (DBCS); check their claims.
- C (S, ~1 h): accept NATIVE-FLOATING-POINT: COMP-1/COMP-2 stay IEEE. The run-start refusal for MAINFRAME_FLOATING_POINT=true (or tuner TRUE) must not fire for programs compiled with it; a mix of programs with and without it under true stays refused. Tests naming HRCDRHCDIRBD and HRRTRHRTCF1I.
- D (S, ~0.5 h, a check): when no format is given, detect.rs:124 also tries tab length 4 (OTHER_TABS). For MF the command-line default is SOURCETABSTOP"8" (HRCDRHCDIRCE); make sure MF without SOURCETABSTOP never picks 4.

SOURCETABSTOP / NOEOF-1A:
- SOURCETABSTOP is not needed. The command-line default is "8" (HRCDRHCDIRCE), and Cobaltite uses tab length 8 (parser.rs:74; micro_focus.rs:2548 tab_stops gives "A   B" without the directive). Tabs in EXEC SQL lines are a Pro*COBOL matter (T0189): procob reads the .pco first, so SOURCETABSTOP does not affect them.
- NOEOF-1A: the default is EOF-1A on Windows and NOEOF-1A on UNIX (GUID-F58A04C3). Cobaltite refuses an x"1A" only while the platform is unknown (source_characters.rs:166), so downstream should set `platform = "unix"` in a rule file instead. Side note: `platform = "unix"` also makes the DBCS default NODBCS (HRCDRHCDIR2I: DBCS"3" on Windows, NODBCS on UNIX), but the same page says MF"n" with n>7 sets DBCS"3". How that dependency meets the UNIX default belongs to T0190/T0193.

Evidence draft for docs/evidence.md: no search failed, and every answer was found locally on 2026-12-22. Sources: reference/micro-focus/visual-cobol-11.0-ja HRCDRHCDIR{29,8C,1L,2H,BD,5D,6R,2I}.html; visual-cobol-8.0-ja HRCDRHCDIR{29,8C,BD}.html; server-express-4.0-sp2/cyadir.htm (HOSTARITHMETIC, same text); visual-cobol-11.0-en yaGIFm~isanvDJYFRzN45g.html and X~izEPBZ_fizqEGvwTzZCw.html. No English Visual COBOL directive page was fetched; it was not needed, as the Japanese text is the same in 8.0, 11.0 and SE 4.0 SP2.
No commits, no code, no EC2.
## Notes for others

- PM: candidate B (NODBCHECK refusal, national.rs:112, HRCDRHCDIR2H) folded into T0193 (national.rs owner) on resume; A+C -> T0196; D -> T0197.

- 2026-12-22 15:32 pm: merged in batch 199 (main 16a7154cb, pushed).
