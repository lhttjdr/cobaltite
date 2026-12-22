---
id: T0189
title: Feedback: Pro*COBOL multibyte/tab in EXEC SQL lines, ambiguous host name, WHENEVER DO PERFORM undefined section
owner: manual-researcher
priority: high (user feedback 2026-12-22)
size: S
estimate_h: 1
actual_min: 29
progress: 100
started: 2026-12-22 12:31
finished: 2026-12-22 14:34
state: merged
worktree: none (research; records go to docs/evidence.md via a later docs commit)
branch: none
depends: []
claims: []
evidence: user feedback 2026-12-22 (screenshot of downstream report: 263 programs, 217 accepted, ~40 refused on purpose; run with --sql oracle:19 --directives "DBCS 3" NOEOF-1A --precompiler-option IRECLEN=200 ORECLEN=200)
  - Pro*COBOL 26 (G44201, JA G45628-02) GUID-776F3ADD Coding Areas, GUID-EA15DD4C Comments, GUID-11119814 Continuation Lines, GUID-0499C071 Copy Statements, GUID-1F3428EE Nested Programs, GUID-3B5CE55B Group Items as Host Variables, GUID-97E271FE DO PERFORM, GUID-CA276F71 Coding WHENEVER/DO PERFORM, GUID-0B66770E Scope
  - Pro*COBOL 19c E96466-02: 2.2.4 (2-9/2-10), 2.2.6, 2.2.8 (2-12), 2.3.2 (2-17), 2.4.1 (2-18/2-19), 4.3.2.1 (4-18), 8.3.8.8 (8-14), 8.3.9.1 (8-15), 8.3.9.3 (8-17), 14.4.3 (14-6)
  - Database Error Messages 9.2 A96525-01 p. 43-9 (PCB-00223, PCB-00224), p. 43-19 (PCB-00403); 11.2 E17766-03 p. 108-15 (PCB-00403); also in 8.0.5 and 10.2
  - Visual COBOL/ED Messages 12.0 COBCH0348 ovb1742952362934; SE 4.0 SP2 classic/emsynt.htm (severity rules); OCDS 4.2 cyadir.htm CHANGE-MESSAGE; VC 12.0 VS cpe1742952510998 (CP expands copybooks for COBSQL)
commits: []
updated: 2026-12-22
---
## Brief
Three downstream refusals:
(1) ~20 programs: Japanese comments/literals in EXEC SQL text. Cobaltite refuses 'a character of more than one byte in a line of EXEC SQL of Pro*COBOL in columns 11 to 12 counted in bytes of Shift_JIS, across the end of an area ... as no guide tells in which area Pro*COBOL takes it' and 'a tab in a line of EXEC SQL ... as no guide tells in which column the text after it is'. Find how Pro*COBOL (19c and other versions, NLS/multibyte, source format, FORMAT=ANSI/TERMINAL, margins) treats a multibyte char straddling an area boundary (col 7/8, 11/12, 72) and tabs. Downstream offers to run the real precompiler on a sample and send the output (that is evidence from the user's own environment, not a probe by us; note whether it would help).
(2) 1 program: host name KEIYK-CD has 3 definitions; Cobaltite refuses as ambiguous (PCB-00224), but the production precompile succeeds. Check DECLARE_SECTION option, which items are host variables, qualification and search order rules.
(3) EXEC SQL WHENEVER ... DO PERFORM <section> where the section does not exist (test doubles): Cobaltite errors 'there is no section or paragraph ...'. Find what Pro*COBOL and the COBOL compiler do / say; whether a warning-level path is grounded.
Research only: find what the manuals say (page IDs), what was searched, and propose the exact behaviour Cobaltite could implement (or a user-declared option, if manuals are silent). No code. Write findings in Result; search records as a draft for docs/evidence.md in Notes.
## Time
- 2026-12-22 12:31 → 12:54 manual-researcher (23 min)
- 2026-12-22 14:28 → 14:34 manual-researcher (6 min, follow-up for T0194)
## Log
- 2026-12-22 12:31 manual-researcher: started; reading reference/README, docs/input.md, evidence.md (procobol-multibyte-columns, euc-halfwidth-kana-columns already cover the byte count)
- 2026-12-22 12:38 manual-researcher: code read (read-only): crates/cobaltite-rules/src/oracle.rs:257-346 checks a straddle at every area end incl. 11/12, and checks comment lines of a block too (exec_after in crates/cobaltite-cobol/src/sources/compiler_directives.rs:603 sets touched for `*` lines); a tab is refused in any block line, comment lines included. progress 30% (1 of 3 items, by brief)
- 2026-12-22 12:42 manual-researcher: found PCB-00403 "EXEC statement cannot begin in Area A" (Error Messages 9.2 A96525-01 p. 43-19; 11.2 E17766-03 p. 108-15; also 8.0.5, 10.2): the only area-A rule for blocks. Comments GUID-EA15DD4C. progress 45%
- 2026-12-22 12:45 manual-researcher: item 2: COPY not parsed (GUID-0499C071), PCB-00223/00224 texts (A96525-01 43-9), nested example GUID-1F3428EE, pcbcfg.cfg (19c 14.4.3), COBSQL+CP expands copybooks (VC 12.0 cpe1742952510998); host_candidates (crates/cobaltite-semantics/src/resolve.rs:925) filters only by Declare Section, not by COPY. progress 70%
- 2026-12-22 12:50 manual-researcher: item 3: DO PERFORM GUID-97E271FE, GUID-CA276F71, scope GUID-0B66770E; MF COBCH0348 (vcedmessages_rg_120 ovb1742952362934); SE 4.0 SP2 emsynt: severities not listed, S = no code; CHANGE-MESSAGE cannot lower S (OCDS 4.2 cyadir). progress 90%
- 2026-12-22 12:54 manual-researcher: Result and evidence draft written; state review. progress 100% (3 of 3 items researched)
- 2026-12-22 14:34 manual-researcher: follow-up for T0194 (generated reference form): READMEs show CALL "SQLADR" USING <item> IN <group> chains (bugs 634854, 693570, 631374); MF qualification rule ED 2.1 HRLHLHCLANU045F001. Conclusion in Notes. state review
## Result

### (1) Multibyte characters and tabs in lines of EXEC SQL

Conclusion: the refusal at columns 11/12 and the refusal of comment lines in a block are not grounded and can go. Only three area ends change what Pro*COBOL reads: 6/7, 7/8 and 72/73. At 72/73 it matters only outside comments. A tab stays refused only in SQL text after column 7; in a comment line it changes nothing.

- **Areas A and B in a block.** The guide puts EXEC SQL in area B: "Other statements, including EXEC SQL and EXEC ORACLE statements, must be placed in area B (columns 12 through 72). These guidelines for source code format can be overridden by your compiler's rules." (26 GUID-776F3ADD; 19c 2.2.4, 2-10; JA 26 「EXEC SQL文、EXEC ORACLE文など、その他の文は、領域B (12から72桁)に記述する必要があります」).
- **The only message about area A in a block** is about where the EXEC keyword begins: "PCB-00403 EXEC statement cannot begin in Area A. Cause: An EXEC statement began in Area A (before column 12). Action: Shift the EXEC statement to the right to start it in Area B (in or after column 12)." (Error Messages 9.2 A96525-01, p. 43-19; 11.2 E17766-03, p. 108-15; also 8.0.5 and 10.2). Error Messages 12.1 and later have no PCB chapter, and docs.oracle.com/en/error-help/db/pcb-00403/ answers 404.
- **What follows for 11/12.** A multibyte character is never the E of EXEC. Cobaltite does not refuse ASCII text of a continuation line that starts in columns 8 to 11. So a character across 11/12 is read the same in either area, and the refusal treats that character differently from ASCII for no reason.
  - Proposed: drop the 11/12 end from `area()` in oracle.rs for block lines. If Cobaltite checks PCB-00403 at all, it does so only for the EXEC keyword.
- **Comment lines in a block.** "You can place COBOL comment lines within SQL statements. COBOL comment lines start with an asterisk (*) in the indicator area." (26 GUID-EA15DD4C; 19c 2.2.6, 2-10; JA 26 2.2.6 コメント). The whole line after column 7 is a comment, so no area end after 7 changes what it means.
  - Proposed: a line of a block with `*` or `/` in column 7 skips the straddle check and the tab check after column 7. Column 7 is ASCII, so 6/7 and 7/8 cannot be crossed in such a line.
  - Today exec_after (compiler_directives.rs:603) marks such lines `touched`, so they are checked; that is the likely bulk of the ~20 programs (Japanese comments indented to column 11).
- **SQL comments (`--`, `*>`, `/* */`, GUID-EA15DD4C).** A character across 72/73 inside a comment reads the same both ways: the bytes from 73 on are ignored ("columns 73 through 80 are ignored", Programmer's Guide 8.0.5, 3-2), and the comment text means nothing either way.
  - Proposed: no refusal for a straddle at 72/73 inside a comment.
  - Still refused: a straddle at 72/73 inside a literal or a word, and any straddle at 6/7 or 7/8. There the result does depend on the area.
- **Tabs.** No page of any release (8.0.5 to 26, 1.8, Getting Started, Release Notes) says how Pro*COBOL counts a tab. The web search found only other products (HP COBOL tab stops, Actian, Sun f77 tab format).
  - Proposed: a tab after column 7 of a comment line in a block is not refused (same reasoning as above).
  - Proposed: a tab in SQL text, or anywhere in columns 1 to 7, stays refused.
  - Optional, if the user wants it: a user-declared tab rule for Pro*COBOL (for example `tab = "byte"` or a tab stop such as 8), in the same way the byte count was a user decision on 2026-12-22. This rests on the user's environment, not on a manual.
- **The downstream offer (real procob output on a sample).** It would help only the residue: tabs in SQL text, and straddles at 72/73 in literals and words. The generated .cob shows where Pro*COBOL put the text, so it could ground the value of a user-declared option for that environment and version.
  - Decision for the user/PM: the forbidden list in .claude/rules/evidence.md names IBM, MF, Fujitsu and Hitachi, not Oracle, but Pro*COBOL output is not among "What counts" either.
  - The main fixes above do not need it.
- **Tests to pin:**
  - `pro_cobol_multibyte_across_area_a_and_b_in_a_block_is_read` (GUID-776F3ADD, PCB-00403 A96525-01 43-19);
  - `pro_cobol_comment_lines_of_a_block_have_no_area_check` (GUID-EA15DD4C), with a kanji at 11/12 and at 72/73 and a tab after column 7;
  - `pro_cobol_multibyte_across_72_in_an_sql_comment_is_read` (GUID-EA15DD4C; 8.0.5 3-2);
  - keep `..._across_72_in_a_literal_is_refused` and the 6/7 and 7/8 refusals;
  - keep the tab in SQL text refused (input.rs:406), and add a case for a tab in a comment line.

### (2) KEIYK-CD with three definitions (PCB-00224)

Conclusion: the most likely cause is that Cobaltite counts definitions which Pro*COBOL does not read. Pro*COBOL does not parse COPY, and Cobaltite's host-name lookup includes items from COPY copybooks. Other causes are possible, so the three definition sites are needed to decide.

- **Copy Statements:** "Copy statements are not parsed by Pro*COBOL. Therefore, files included with the COPY command should not contain definitions of Host variables or contain embedded SQL statements. Instead, use the INCLUDE precompiler statement" (26 GUID-0499C071; 19c 2.2.8, 2-12; 10.2, 2-10; JA 「Copy文はPro*COBOLでは解析されません」). Cobaltite already applies this to line checks (docs/input.md:1263). It does not apply it to host names: `host_candidates` (crates/cobaltite-semantics/src/resolve.rs:925) filters only by Declare Section.
- **The messages:**
  - "PCB-00224 Ambiguously referenced variable ... Cause: There is more than one variable of the same name and the qualification given was insufficient";
  - "PCB-00223 Undeclared variable ... Cause: A variable used in a SQL statement was not declared ... or if option DECLARE_SECTION=YES the declaration was not in a DECLARE SECTION" (Error Messages 9.2 A96525-01, p. 43-9; 11.2 E17766-03).
- **Other grounded causes, all already modelled when the options are given:**
  - DECLARE_SECTION=YES or MODE=ANSI. These may sit in the system configuration file pcbcfg.cfg or a user configuration file, not on the command line (19c 14.4.3, 14-6; 2.3.2, 2-17). The downstream run passed neither.
  - Nested programs and GLOBAL: the innermost definition wins (26 GUID-1F3428EE; 19c 2.4.1, 2-18/2-19).
  - Qualification `:GROUP.ITEM` (26 GUID-3B5CE55B area; 19c 4.3.2.1, 4-18).
- **Stays ambiguous, by the manual:** a level-01 item and a subordinate item of the same name that are both visible. GUID-1F3428EE: "would result in an ambiguous host variable error".
- **COBSQL.** With Micro Focus COBSQL plus CP, copybooks are expanded before Pro*COBOL runs: "it appears to the database precompiler that a single source file is being used" (Visual COBOL 12.0 for VS, cpe1742952510998). Cobaltite refuses PREPROCESS(cobsql) as a whole (input.md:1279), so the standalone procob rule applies.
- **Proposed:**
  - For `--sql oracle`, host-name candidates are only the items in the program text and in EXEC SQL INCLUDE members; items from COPY copybooks are left out (GUID-0499C071).
  - A name defined only in COPY copybooks would then be PCB-00223 by the manual.
  - Impact: measure against the 217 accepted downstream programs before switching. Some may take host variables from COPY.
  - Open: the generated code's form of the reference, qualified or not, is undocumented. So whether the compiler then sees three names is not known.
- **Needs from downstream:** for each of the three KEIYK-CD definitions, the file (main source, COPY member or INCLUDE member), the program (nested?), the level and parent group, and whether it is inside a Declare Section. Also the production procob options, including pcbcfg.cfg and any CONFIG= file, and whether the build uses COBSQL/CP.
- **Tests to pin:**
  - `host_names_from_copy_are_not_host_variables` (GUID-0499C071);
  - `host_name_only_in_copy_is_pcb_00223` (GUID-0499C071, A96525-01 43-9);
  - keep `cases.rs:2044ff` (PCB-00224), and add the 01-versus-subordinate case (GUID-1F3428EE).

### (3) WHENEVER ... DO PERFORM of a section that does not exist

Conclusion: the refusal is grounded and should stay. No warning-level path is grounded in a manual. The one option that would not run unknown behaviour is a user-declared deferred refusal for test doubles.

- **What Pro*COBOL generates.** DO PERFORM: "Your program transfers control to a COBOL section or paragraph" (26 GUID-97E271FE; 19c 8.3.8.8, 8-14). "the usual rules for PERFORMing a paragraph or section apply" (26 GUID-CA276F71; 19c 8.3.9.1, 8-15). The generated code is plain COBOL: the STOP note shows `IF SQLCODE IN SQLCA IS EQUAL TO 1403 THEN STOP RUN END-IF` (8-14).
- **Scope:** actions in another program unit cause "errors at compile or run time" (26 GUID-0B66770E; 19c 8.3.9.3, 8-17). No PCB message covers an unknown label; the 9.2 and 11.2 PCB lists were searched.
- **The compiler then reports it:**
  - "COBCH0348 Procedure name procedure-name undeclared, first used on line line-number. You have referred to a nonexistent paragraph or section ... Resolution: Ensure that the procedure you have referred to exists" (Visual COBOL/ED Messages Reference 12.0, vcedmessages_rg_120 page ovb1742952362934). The same message is in SE 4.0 SP2 (classic/emsynt.htm, 0348; utcsin.htm "syntax error 0348").
  - Severity: the message list does not give one, as severities depend on directives. S means "the compiler will not generate code unless corrected" (SE 4.0 SP2 classic/emsynt.htm, introduction, JA).
  - CHANGE-MESSAGE can change severities, but "Serious errors cannot have their severity reduced unless they were changed to serious ... by another CHANGEMESSAGE directive or the FLAGAS or FLAGCD directives" (Object COBOL Developer Suite 4.2, cyadir.htm, CHANGE-MESSAGE; also SE 4.0 SP2 JA cyadir.htm). The default severity of 0348 is on no page, so a warning cannot be derived from it.
- **Proposed:**
  - Keep the refusal before the run where a statement in the scope uses the name. That is today's behaviour (input.md "WHENEVER of Pro*COBOL").
  - Improve the message with GUID-CA276F71 and COBCH0348.
  - Optional, as a user decision for test doubles: a declared option that defers the refusal to the moment the action would fire. The program stops there with the refusal, and nothing unknown runs. This is not what the compiler accepts, so it should be named as such.
- **Tests to pin:** keep `whenever_of_pro_cobol` and name GUID-CA276F71 and ovb1742952362934. If the deferred option is adopted, add `whenever_perform_of_a_missing_section_deferred` (GUID-97E271FE, ovb1742952362934).

## Notes for others

PM:
- (1) can be implemented without new evidence; the paths are in oracle.rs and compiler_directives.rs above.
- (2) needs the downstream facts listed above before code.
- (3) needs a user decision on the deferred option.
- User decision: whether the procob output from the downstream environment may ground a user-declared tab option.
- The evidence.md draft is below, for the later docs commit (en/zh/ja).

### Draft for docs/evidence.md

<a id="procobol-areas-tabs-host-whenever"></a>

## Pro*COBOL: area ends in blocks, tabs, COPY and host names, WHENEVER DO PERFORM (T0189)

Checked on 2026-12-22. In a block of EXEC SQL, area A matters only for where the EXEC keyword starts (PCB-00403). Comment lines and SQL comments do not depend on any area end after column 7. Pro*COBOL does not parse COPY. A missing DO PERFORM target is reported by the COBOL compiler (COBCH0348). No page tells how a tab is counted.

- **Found.**
  - Pro*COBOL 26: GUID-776F3ADD, GUID-EA15DD4C, GUID-11119814, GUID-0499C071, GUID-1F3428EE, GUID-3B5CE55B, GUID-97E271FE, GUID-CA276F71 and GUID-0B66770E (`reference/oracle/pro-cobol-26-programmers-guide-ja/`).
  - Pro*COBOL 19c E96466-02: 2-9/2-10, 2-12, 2-17 to 2-19, 4-18, 8-14 to 8-17, 14-6.
  - Database Error Messages 9.2 A96525-01, pp. 43-9 and 43-19, and 11.2 E17766-03, p. 108-15: PCB-00223, PCB-00224 and PCB-00403. 8.0.5 and 10.2 have them as well.
  - Visual COBOL/ED Messages 12.0, COBCH0348 (ovb1742952362934, fetched through docs-be.rocketsoftware.com/api/bundle/vcedmessages_rg_120/page/).
  - SE 4.0 SP2 classic/emsynt.htm and utcsin.htm; Object COBOL Developer Suite 4.2 cyadir.htm (CHANGE-MESSAGE).
  - Visual COBOL 12.0 for VS cpe1742952510998 (CP).
- **Searched without a result.**
  - Programmer's Guides 8.0.5, 8.1.5, 9.2, 10.2, 11.1, 11.2, 12.1, 12.2, 18, 19, 21, 23, 26 (text of the PDFs in `reference/oracle/`): tab, tab stop, area A/B outside 2.2.4, PCB-; nothing on tabs or on multibyte characters at area ends.
  - Database Error Messages 12.1, 12.2, 18, 19, 21: no PCB chapter (0 hits for PCB-00403).
  - docs.oracle.com/en/error-help/db/pcb-00403/, pcb-00224, pcb-00223: 404. ora-01403 answers 200, so the PCB codes are simply absent.
  - COBSQL pages of Visual COBOL 12.0 for VS (the 13 in `reference/micro-focus/visual-cobol-12.0-en/`): no tab rule.
  - MF message lists: no severity for 0348.
  - Web searches on 2026-12-22: "Pro*COBOL precompiler tab character source line column" found only HP/Compaq COBOL tab stops, Actian Ingres ESQL, Sun f77 tab format and MF columns 73 to 80. "Pro*COBOL PCB-S-00224 ambiguously referenced variable COPY copybook" found only IBM pages. "Pro*COBOL プリコンパイル タブ 全角 コメント EXEC SQL 桁 エラー" found only the Oracle guides already held.

### Follow-up for T0194: how the generated code names a host variable (2026-12-22 14:34)

Conclusion: the T0194 rule is grounded only in part. Pro*COBOL passes each host variable to SQLLIB as `CALL "SQLADR" USING <item> IN <group> ...`, qualified by the groups of its declaration as Pro*COBOL parsed it, not by what the SQL statement says. So the one source definition passes only when that IN chain, as Pro*COBOL sees it, makes it unique for the COBOL compiler. When the chain is empty, the case must be refused. An empty chain means a level-01 item, or groups Pro*COBOL does not see (COPY, or outside a Declare Section with DECLARE_SECTION=YES or MODE=ANSI). Refuse it also where the chain is not unique against the COPY definitions.

- **Generated code, as Oracle prints it (fixed bugs in the READMEs):**
  - Bug 634854 (fixed in 8.0.4/8.0.5; Japanese README of 11.1, E05740-04, `reference/oracle/pro-cobol-11.1-readme-ja/procobol_readme.htm`; also the Japanese README of 10.1, ch09.htm). With MODE=ANSI and a Declare Section that starts below `01 EMP-REC-VARS. 10 EMP-REC.`, the wrong code was `CALL "SQLADR" USING EMP-NAME-LEN IN EMP-NAME IN ESS SQL-SQHSTV(1)`. The fix gives `EMP-NAME-LEN IN EMP-NAME`: qualified only by the groups inside the Declare Section, without EMP-REC or EMP-REC-VARS.
  - Bug 693570 (same READMEs). With a FILLER group in `01 EMP-REC`, the wrong code was `CALL "SQLADR" USING TEST-NUMBER IN EMP-NUMBER IN EMP-REC` and gave compile errors; the fix lets FILLER serve as the group.
  - Bug 631374 (README of 8.0.5, `reference/oracle/pro-cobol-1.8-8.0.5-readme/w28.htm` around line 1441; Japanese README of 11.1). An implicit VARCHAR `01 EMPNAME. 49 EMPNAME-LEN ...` generated `CALL "SQLADR" USING EMPNAME-LEN SQL-SQHSTV(1)`; the fix gives `EMPNAME-LEN IN EMPNAME`.
  - The guide: "The generated code includes data structures that contain the datatype, length, and address of each host variable" (26, 14.2 Actions During Precompilation; Precompilers 1.8 Programmer's Guide, ch06.htm).
- **The COBOL side (Micro Focus):** "If a data-name or a condition-name is assigned to more than one data item in a source program, the data-name or condition-name must be qualified each time it is referred to ... The complete set of qualifiers for a data-name must not be the same as any partial set of qualifiers for another data-name." (Object COBOL 4.1 LR 2.6.5.1, lrclan.htm; Enterprise Developer 2.1, HRLHLHCLANU045F001; Net Express 5.1 WP1 lhclan.htm).
  - So an unqualified generated `KEIYK-CD`, with two definitions in COPY members under other groups, is a compile error.
  - So is a level-01 `KEIYK-CD`, whose empty set of qualifiers is a partial set of every other one.
- **Inference, not stated in any manual:**
  - The examples show IN chains for subordinate items only. That a level-01 host variable is generated without qualifiers follows from them (nothing to qualify), but no page shows it.
  - The chain uses the groups Pro*COBOL parsed: bug 634854 shows that groups outside the Declare Section are left out. That groups in COPY members are left out as well follows from GUID-0499C071.
- **Rule proposed for T0194:**
  - Pass when the source definition is subordinate to groups which Pro*COBOL reads, and the item plus those groups (its full IN chain within Pro*COBOL's view) is unique under the MF rule above against every definition the compiler sees, COPY ones included.
  - Refuse otherwise, citing PCB-00224 or the compiler's qualification rule (HRLHLHCLANU045F001).
  - The pass rests on the README examples (8.0.5 era, still printed in the 11.1 README). The guides 8.0.5 to 26 do not show generated host references.
- **Tests to pin:**
  - `host_name_in_source_group_with_copy_twins_passes` (README bug 634854, E05740-04; HRLHLHCLANU045F001);
  - `host_name_level01_with_copy_twins_is_refused` (HRLHLHCLANU045F001);
  - `host_name_group_outside_declare_section_is_not_a_qualifier` (bug 634854, with MODE=ANSI).
- **Searched without a result:**
  - Programmer's Guides 8.0.5, 8.1.5, 9.2, 10.2, 11.1, 11.2, 12.1, 12.2, 18, 19, 21, 23, 26 (text of the PDFs) for SQLADR in generated code, "generated code", "precompiler generates", SQ0001, SQLCTX, qualif, IN/OF. The only generated listings are SQ0001 FILLER literals (26, 5.8.1.1 outline examples) and the WHENEVER STOP note.
  - The SQLADR sections concern the user's own calls for Method 4.
  - Pro*COBOL Supplement 1.8 ch1.htm: :GROUP.ITEM must be "fully qualif[ied] starting at the highest level -- even if that would be unnecessary in COBOL". This is about the SQL side and was dropped from 8.0.5 on.
  - Getting Started for Windows 10.1 and 10.2: nothing on generated references.
  - Database Error Messages 9.2 and 11.2: the PCB-00223/00224 texts do not mention the COBOL scope.
  - Web, 2026-12-22: "CALL "SQLADR" USING" "IN" Pro*COBOL generated code host variable qualified. Only Oracle guides (A58232 ch04, A96109 and mirrors), nothing on generated qualification.
  - Oracle support/community: not reachable without login, not tried.

- 2026-12-22 15:32 pm: merged in batch 199 (main 16a7154cb, pushed).
