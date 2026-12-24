---
id: T0405
title: "Pro*COBOL: tab in EXEC SQL lines; same-named host variables without DECLARE_SECTION"
owner: manual-researcher
priority: high
size: S
estimate_h: 1.0
actual_min: 13
progress: 100
state: merged
started: 2026-12-25 01:43
finished: 2026-12-25 01:56
updated: 2026-12-25 01:56
commits: []
evidence:
  - Pro*COBOL 26 GUID-776F3ADD (2.2.4), GUID-B054DAC4 (14.8.19 FORMAT), GUID-B700D020 (A.1.2), GUID-0499C071 (2.2.8), GUID-1F3428EE (2.4.1)
  - Pro*COBOL 19c E96466 2-9/2-10, 2-17 to 2-19, 4-18, 14-20, A-1
  - Error Messages 11.2 E17766-03 p. 108-8 PCB-00223/00224
  - Admin Reference 19c unxar GUID-455A7B49 (6.4.5 FORMAT)
  - VC 9.0 / ED 12.0 CSQL-I-049 (GUID-B8B69057, aqq1742952538749)
worktree: none
branch: none
depends: none
claims: none (research: findings into Result only, no repo edits)
---

## Brief

Two refusals seen on real Pro*COBOL programs (19c, MF 2.3J host). (1) A tab inside an EXEC SQL line: Cobaltite refuses with 'the manual does not say in which column the text after a tab is' (docs/using/input/README.md lines ~100-103). Find what the Pro*COBOL Programmer's Guide (19c, also 12c/18c/21c/23ai), Pro*COBOL precompiler options (FORMAT=ANSI/TERMINAL), Pro*C, and the MF 2.3J SOURCETABSTOP/tab pages say about tabs in source given to Pro*COBOL. (2) 'KEIYK-CD is ambiguous': a host variable name in VALUES (:KEIYK-CD, ...) has two definitions (group members), PROFLAGS have no DECLARE_SECTION, yet the precompiler accepts it. Find the rules for unqualified host variable references when DECLARE_SECTION=NO (all of WORKING-STORAGE is host variables), qualification with group.item, and whether a unique-path/first-definition rule exists; check PCB- messages (PCB-00224 etc.) in the Error Messages book. Page IDs for every conclusion; search record into docs/evidence/README.md is for later (no repo edits now: docs are being edited by T0399/T0404). Result: per item, the rule + page IDs, or 'silent' + every place searched.

## Time

- 2026-12-25 01:43 → 01:56 manual-researcher (13 min)

## Log

- 2026-12-25 pm: created from a user-shown list of 7 failures of Cobaltite on real MF 2.3J + Pro*COBOL programs (screenshot 01:40); dispatched.
- 2026-12-25 01:45 manual-researcher: started; found that both items were already researched in T0189 (tasks/done/T0189-…md, Result (1) and (2), follow-up for T0194) and are implemented (crates/cobaltite-rules/src/oracle.rs:425 tab refusal; crates/cobaltite-semantics/src/resolve.rs host_candidates and the PCB-00224 message, test crates/cobaltite-interp/tests/sql/cases.rs `unqualified_host_names`). Searched only for what T0189 did not cover. progress 20% (by steps of brief)
- 2026-12-25 01:48 manual-researcher: tabs: Programmer's Guides 8.0.5/10.2/11.1/11.2/12.1/12.2/19/23/26 text, JA HTML 11.1–26 (タブ), JA PDF 10.1/10.2, Getting Started Windows 8.1.6–10.2, Release Notes 12.1–23, Precompilers 1.8 guide, Pro*COBOL 1.8 supplement, 8.0.5 README, Pro*C 19, Pro*C 9.2 options, Error Messages 11.2 PCB list (all 156 PCB lines), procobol-samples (no tab bytes): silent. New: FORMAT usage note defers to "system-specific Oracle manuals, or your COBOL compiler" (26 GUID-B054DAC4; 19c 14-20; 8.0.5 7-21 names only the Oracle manuals); Admin Reference 19c unxar 6.4.5 GUID-455A7B49 has no tab rule. progress 50%
- 2026-12-25 01:51 manual-researcher: CSQL-I-049 ("COBSQL supports only a SOURCETABSTOP value of 8") is in VC/ED 9.0 and later only; ED 2.3 ja to 8.0 list CSQL messages without 049 (ED 3.0–8.0 ja end at F-050 without I-049; ED 2.3 ja ends at F-046). Already cited in docs/evidence/micro-focus.md#mf-tab-stops-in-bytes. progress 65%
- 2026-12-25 01:54 manual-researcher: ambiguity: 19c A.1.2 (26 GUID-B700D020) "How you declare and name host variables depends on which COBOL compiler you use"; no first-definition or unique-path rule in any guide 8.0.5–26 (grep unique/same name/first/nearest/ambigu/qualif); READMEs 8.0.5, 10.1 ja, 11.1 ja: only bugs 550512, 557123, 447329, none on PCB-00224; samples: no name defined twice and used unqualified; web "PCB-00224" no hits; docs.oracle.com/en/error-help/db/pcb-00224, -00223, -00403 404 (pcc-02324 200). progress 100%

## Result

Both items were already researched in T0189 (2026-12-22) and the conclusions are implemented. This session found nothing that changes either refusal. It found one new hook for tabs, a referral to the compiler. That is a decision for the PM/user, not a rule.

### (1) Tab in an EXEC SQL line

Conclusion: no Oracle page says how Pro*COBOL counts a tab. The refusal of a tab in SQL text stays grounded. The guides do pass the source format on to the system-specific manuals and the COBOL compiler. The UNIX one is silent. Micro Focus, the compiler, has SOURCETABSTOP with a default of 8 (◐, already documented). So "tab stops as the compiler's SOURCETABSTOP, 8" would rest on a referral, not on a statement. Whether to accept it is for the PM/user. If accepted, it would be a value with the `unguaranteed` warning, or a declared option.

- Referral, Coding Areas: "These guidelines for source code format can be overridden by your compiler's rules." … "This format is also subject to the rules of your compiler." … "Consult your COBOL compiler documentation for your own platform to determine the actual acceptable formats for COBOL statements." (Pro*COBOL 26 2.2.4, GUID-776F3ADD; 19c E96466 2.2.4, p. 2-9/2-10).
- Referral, FORMAT: "The format of input lines is system-dependent. Check your system-specific Oracle manuals, or your COBOL compiler." (26 14.8.19, GUID-B054DAC4; 19c 14.7.x FORMAT, p. 14-20; JA 26 「入力行の書式はシステムによって異なります。システム固有のOracleのマニュアルまたはCOBOLコンパイラをチェックしてください。」). 8.0.5 (p. 7-21) names only "your system-specific Oracle manuals".
- The system-specific manual, Database Administrator's Reference 19c for Linux and UNIX, 6.4.5 FORMAT Precompiler Option (GUID-455A7B49-DAE8-4C10-9AE6-FEDC578E0F1E) says: "If you specify the value TERMINAL, then columns 1 to 6 are dropped, making column 7 the left most column". It has nothing on tabs. Note: the Programmer's Guide says that with TERMINAL "input lines can start in column 1". That is the same rule in other words.
- The compiler side, already in docs/evidence/micro-focus.md#mf-tab-stops-in-bytes: SOURCETABSTOP (HRCDRHCDIRCE), the stops counted in bytes (◐).
- COBSQL only: "SOURCETABSTOP is set to a value other than 8, and as COBSQL supports only a SOURCETABSTOP value of 8, it defaults to 8." (CSQL-I-049, Visual COBOL 9.0 ja GUID-B8B69057-9E0A-4AFF-A4B6-D40298210748; VC 9.0 en adh1743705326097; ED 12.0 en aqq1742952538749, parent "CSQL-E-024 to CSQL-F-050" lqu1742952537480).
  - It first appears in 9.0. ED 2.3 ja to 8.0 do not have it.
  - It covers COBSQL, which Cobaltite refuses as a whole, not standalone procob. It says nothing on who expands the tab.
- Tests to pin, if the PM keeps the refusal: the existing `apps/cobaltite-cli/tests/input.rs:483` should name GUID-B054DAC4 next to GUID-776F3ADD.
- Tests to pin, if the referral is accepted: `procobol_tab_in_sql_text_uses_compiler_tab_stops_guid_b054dac4` (a tab after a DBCS character in SQL text, with SOURCETABSTOP 8 and 4; with 4, refuse or warn per CSQL-I-049 only under COBSQL), plus a refusal test where FORMAT=TERMINAL meets a tab in columns 1–7.

### (2) KEIYK-CD: an unqualified host name with two definitions, DECLARE_SECTION=NO

Conclusion: the manuals have no first-definition or unique-path rule. With DECLARE_SECTION=NO, every item Pro*COBOL reads is a host variable (except under the nested-program rule). An unqualified name with two such definitions is PCB-00224. So the refusal is right by the manual. A clean precompile in production means that Pro*COBOL saw only one definition. The manual-grounded ways this can happen are all already modelled:
- one definition is in a COPY member (Pro*COBOL does not parse COPY, GUID-0499C071);
- DECLARE_SECTION=YES or MODE=ANSI comes from pcbcfg.cfg or a CONFIG= file;
- the definitions sit in nested programs (the innermost wins, GUID-1F3428EE).
Which one applies needs the user's facts: the file and level of each definition, the parent group, the program, and the pcbcfg.cfg/CONFIG contents.

- PCB-00224: "Ambiguously referenced variable "string". Cause: There is more than one variable of the same name and the qualification given was insufficient to determine which variable the reference was to. Action: Use more complete qualification in the variable reference." (Error Messages 11.2 E17766-03, p. 108-8; 9.2 A96525-01, p. 43-9). Error Messages 12.1 and later have no PCB chapter, and docs.oracle.com/en/error-help/db/pcb-00224 returns 404.
- DECLARE_SECTION=NO: "declarations of host variables and indicator variables can be made either inside or outside a Declare Section" (19c 2.3.2, p. 2-17; 14.7.12). With YES, only items in a Declare Section count (2-17).
- Qualification: "elementary names need not be unique because you can qualify them using the following syntax: group_item.elementary_item" … "Qualify elementary names to avoid ambiguity." (19c 4.3.x, p. 4-18; 26 GUID-3B5CE55B area).
- Nested programs: with NO, the local VAR1 overrides the global one. With YES, "the second select statement would result in an ambiguous host variable error" (26 GUID-1F3428EE; 19c 2.4.1, p. 2-18/2-19).
- COPY: "Copy statements are not parsed by Pro*COBOL. Therefore, files included with the COPY command should not contain definitions of Host variables" (26 GUID-0499C071; 19c 2.2.8, p. 2-12).
- New, but it changes nothing: "How you declare and name host variables depends on which COBOL compiler you use. Check your COBOL user's guide for details about declaring and naming host variables." and "Declare host variables according to COBOL rules" (26 A.1.2/A.1.2.1, GUID-B700D020 and GUID-DAE85F0C; 19c A-1). These sentences defer naming to COBOL. Under the COBOL rule, a non-unique data-name must be qualified (HRLHLHCLANU045F001), so the result is still ambiguous.
- Tests: the existing `unqualified_host_names` (cases.rs:2286) already pins PCB-00224, :GROUP.ITEM and the nested rule. Add GUID-B700D020 to its comment only if the docs cite it. The COPY tests come from T0194. No new test is needed until the user's facts show a case that is not modelled.

### Searched without a result (for docs/evidence/README.md later, en/zh/ja)

- reference/oracle (2026-12-25):
  - Programmer's Guides 8.0.5, 10.2, 11.1, 11.2, 12.1, 12.2, 19, 23 and 26 (pdftotext), for tab, tabs, white space, input lines, unique, same name, first, nearest, ambigu, qualif.
  - Programmer's Guide JA HTML 11.1–26 and JA PDF 10.1/10.2, for タブ.
  - Getting Started for Windows 8.1.6, 9.0, 9.2, 10.1 and 10.2; Release Notes 12.1–23.
  - Precompilers 1.8 guide; Pro*COBOL 1.8 supplement; READMEs 8.0.5, 10.1 ja and 11.1 ja; Pro*C 19; Pro*C 9.2 options.
  - Error Messages 11.2: all PCB messages; none on tabs or source columns except PCB-00403.
  - procobol-samples: no tab bytes, and no name defined twice and referenced unqualified.
- Web (2026-12-25):
  - docs.oracle.com unxar 19c chapter 6 (WebFetch): no tabs and no host-variable rules.
  - Search "Pro*COBOL" "tab characters": only HP COBOL, RM/COBOL tabx, ACUCOBOL and Actian.
  - Search procob tab PCB-00400/00401: only CSQL-I-049 (Rocket community KM000011842, 2022-11-14; full article behind login).
  - Search "PCB-00224" "Ambiguously referenced variable": no hits.
  - docs.oracle.com/en/error-help/db/pcb-00224, pcb-00223, pcb-00403: 404 (pcc-02324: 200).
  - 10252761.microfocus.com: DNS failure; the same page is held locally.
- reference/micro-focus: CSQL-I-049 in VC/ED 9.0–12.0 only. Not in ED 2.3 ja (CSQL messages end at F-046), nor in ED 3.0–8.0 ja or VC 3.0/5.0/8.0 ja (they end at F-050 without I-049). VC 2.3 ja and 2.3 U2 ja have no CSQL pages.

## Notes for others

- PM: no repo edits made. Decision needed for (1): whether the referral to the compiler (GUID-776F3ADD, GUID-B054DAC4) may ground a tab rule in SQL text from MF SOURCETABSTOP (◐), or the refusal stays. For (2): ask the user for the three facts above, especially the pcbcfg.cfg on the production host.
- 2026-12-25 01:57 pm: research done, no commit. (1) tab -> T0408 (registered unspecified point, unguaranteed = compiler tab stops; search record goes to docs there). (2) KEIYK-CD: refusal PCB-00224 is correct per manuals; asked the user for the definitions/pcbcfg.cfg. Closed.
