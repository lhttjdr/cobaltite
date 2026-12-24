---
id: T0412
title: "Research: what MF 2.3 / Pro*COBOL do with the rule violations behind the 7 failures (message severity, extensions, dialect rules)"
owner: manual-researcher
priority: high
size: S
estimate_h: 1.0
actual_min: 15
progress: 100
started: 2026-12-25 02:08
finished: 2026-12-25 02:23
updated: 2026-12-25 02:23
state: merged
worktree: none
branch: none
depends: none
claims: none (research: findings into Result; no repo edits)
commits: []
---

## Brief

T0405 and T0406 (tasks/done/T0405-*.md, tasks/done/T0406-*.md, Result) checked the Language Reference / Programmer's Guide syntax rules and found these constructs invalid, yet real MF COBOL Server 2.3 Update 2 programs with them compile and run in production. The syntax-rule pages alone do not settle what the compiler does, so check the other books before any refusal stays:
1. MF compiler messages (COBCH…): which message each violation raises, and its severity (S/E/W/I). In MF an E or W level message may still give an object, and the message text may say what the compiler does instead (e.g. treat as alphanumeric). Sources: the 12.0 messages bundle already used in docs/evidence/README.md (~line 294, all 1939 COBCH), the ja 2.3/2.3U1/2.3U2 editions in reference/micro-focus (search for the messages book / エラーメッセージ), Server Express 4.0 SP2 messages on amc.rocketsoftware.co.jp. Also directives that change severity or acceptance: FLAG, FLAGSTD, WARNING, HIDE-MESSAGE, CHANGE-MESSAGE, MF/OSVS/VSC2/ENTCOBOL/COBOL370 dialect, ANS85, and what -P / COPYLIST / NOQUERY imply.
   - (a) parenthesized alphanumeric operand in a relation condition: `IF (A OF T1) NOT = (B OF T2)`;
   - (b) STRING … INTO a PIC 9(010) display item;
   - (c) any MF/OSVS/VSC2/COBOL370 extension pages ("MF extension", 「MF 拡張」 marks in the ja LR) for either.
2. Pro*COBOL: PCB-00224 severity and whether the precompiler still produces output (Error Messages book), and whether the COBOL compiler's qualification rules (A.1.2 GUID-B700D020) allow a unique-path resolution for `:KEIYK-CD` with two definitions.
3. The tab in an EXEC SQL line: whether the MF compiler / OpenESQL / the Pro*COBOL-MF integration pages (cob -k / Pro*COBOL with MF) state that tabs are expanded before the precompiler sees the source.
Record for each: message id, severity, text, page, versions; or "silent" with every place searched. Conclusion per item: does a page state what the compiler does (→ implement it exactly), or only that it is an error of severity X (→ what follows from that severity by the MF pages on message levels), or nothing (→ unspecified point as planned). Final message in the summary format.

## Time
- 2026-12-25 02:08 → 02:23 manual-researcher (15 min)

## Log

- 2026-12-25 pm: created after the user asked whether the research was thorough enough (the constructs compile in production); dispatched.
- 2026-12-25 02:08 manual-researcher: started; read T0405/T0406 Result (not repeated).
- 2026-12-25 02:11 manual-researcher: MF message books: severity is not listed per COBCH message in any edition (SE 4.0 SP2 emsynt, ED 2.3 / 2.3 U2 HRERRHSERR01, 12.0 muu1742953140145); S/E/W/I meaning and S → no code (HRERRHSERR02, HRCMRHCOML16, cob -W BKCYCYFLAGS001F029); CHANGE-MESSAGE cannot lower an S (HRCDRHCDIR1S). progress 40 (item 1 of 3 steps).
- 2026-12-25 02:15 manual-researcher: no COBCH title (12.0, 1939) and no SE 4.0 SP2 message names a STRING receiver or a parenthesized operand, or states an assumption for them; only generic COBCH0034/0036/0313. Level II COBOL 1985 STRING rule 3 same as later. progress 70.
- 2026-12-25 02:19 manual-researcher: Pro*COBOL: no severity per PCB message, no statement on output after an error; new: SQLCHECK pages class host-variable validity as semantic checking and say SYNTAX (default) does none, against the nested-program page that shows the ambiguous error without SQLCHECK. Tabs: nothing new in ED 2.3 COBSQL/OpenESQL pages. progress 100.

## Result

Conclusion first: no manual states what MF 2.3 or Pro*COBOL does with these constructs. The message books give no message id and no severity for them, so the refusals stay, as registered unspecified points (T0410, T0408), not as rules. What the books do settle is narrower: a program that builds with `cob` had no S-level message, so if MF raised anything for (a) or (b) it was E, W or I, and E means "the compiler will make an assumption", which no page states.

### 1. MF message severity (applies to (a) and (b))

- Severity is not documented per message, in any edition:
  - SE 4.0 SP2 ja `classic/emsynt.htm` §2: 「同じメッセージでも、指令の設定によって重大度が異なる可能性があるため、それぞれのメッセージの重大度については、この一覧に記載されていません。」
  - ED 2.3 ja `HRERRHSERR01` (amc ED23/html) and ED 2.3 U2 (ED23U2/Eclipse): 「指示の設定により、深刻度が異なるのに同じメッセージが表示される場合があるため、深刻度は表示されていません。」
  - VC/ED 12.0 `muu1742953140145`: "The severity is not listed, as the same message can be output with a different severity depending on the setting of directives."
- What the levels mean (ED 2.3 ja/U2 `HRERRHSERR02`; 12.0 `ckk1742953108921`): "S Severe. You must correct the syntax error or inconsistency in your program. Otherwise the compiler cannot generate code. E Error. The compiler will make an assumption about what you meant." … "Produce object code from intermediate code that has E-, W-, and I-level errors, but not S-level errors."
- ED 2.3 U2 ja `HRCMRHCOML16` (コンパイラが返すエラーコード): S = 12, 「コンパイルは続行されますが、誤りのある文はコンパイルされません。」 E = 8, 「コンパイラで修正を試みたエラーを示します。」
- ED/VC 2.3 U2 ja `BKCYCYFLAGS001F029` (cob -W err-level): 「デフォルトでは、cob コマンドは、ユーザーのコードに、「重大」以上のレベルのエラーが検知されると停止します。」
- ED 2.3 U2 ja `HRCDRHCDIR1S` CHANGE-MESSAGE: 「重大エラーの重大度を下げることはできない。ただし、他のCHANGE-MESSAGE指令またはFLAGAS指令ないしFLAGCD指令によって（重大度の低いものから）重大として変更されていたものは別である。」 HIDE-MESSAGE (`HRCDRHCDIR3J`) hides only E/W/I/flag messages. WARNING (`HRCDRHCDIR77`) only hides reporting, default WARNING"1" (U/S/E).
- FLAG / FLAGAS / FLAGSTD / FLAGMIG (`HRCDRHCDIR39`, `3A`, `3E`, `8Q`) only add flag messages for another dialect; default NOFLAG. No dialect directive page (MF, OSVS, VSC2, ANS85, `HRCDRHCDIRB0`–`BC`) and no directive page mentions parentheses around operands or STRING receivers (grep of all 344 2.3 U2 HRCDR pages; OLDSTRMIX is only PIC X / PIC N mixing).
- Follows from the pages: a 2.3 U2 program that `cob` turned into an executable raised no S-level message for these lines. That limits MF to "accepted, possibly with an E/W/I message"; it does not say what code MF generated.

### 1(a) `IF (A OF T1) NOT = (B OF T2)`

- No message names it. Candidates by title only: COBCH0034 "Operand operand should be numeric" (12.0 `jdf1742953142752`; ED 2.3 `HRERRHSERR1D`: 「作用対象 名前 は数字とする」), COBCH0313 "Invalid arithmetic expression" (12.0 `bml1742953163069`). Neither text states an assumption, unlike e.g. COBCH1108 "Signed numeric compared with group. Treated as alphanumeric comparison" or COBCH1025/1034 "treated as alphanumeric".
- Extension marks: only "[OSVS][VSC2] A nonnumeric literal can be enclosed in parentheses." (ED 2.3 U2 `HRLHLHPDF60A`; T0406). Icon key `HRLHLHNOTN`: the marks show IBM extensions to ANS 85; nothing makes an identifier operand in parentheses an extension.
- Conclusion: nothing → unspecified point as planned (T0410). If `unguaranteed`, the warning should say the MF compiler's handling is undocumented; the only measured behaviour is GnuCOBOL (alphanumeric compare), which is evidence for GC dialects only.
- Tests: the T0410 refusal test should name HRLHLHPDF60A, HRLHLPDF603 and, in its comment, HRERRHSERR01 (severity not documented) so the search is pinned.

### 1(b) `STRING … INTO` PIC 9(010)

- No message names it. Candidate by title: COBCH0036 "Should be alphanumeric" (12.0 `dhp1742953142885`; ED 2.3 `HRERRHSERR1F` 「英数字が必要である」), text "An alphanumeric value is required in this context, and you have specified a numeric value." No assumption stated. No STRING/receiver title among the 1939 COBCH titles (12.0 toc) or SE 4.0 SP2 emsynt.
- New older source, same rule: Level II COBOL Language Reference (May 1985, 09-01991-08), STRING p. 3-113, syntax rule 3: "identifier-7 must present an elementary alphanumeric data item without editing symbols or the JUSTIFIED clause."
- Conclusion: nothing → unspecified point for MF as planned (T0410); the ISO/IBM/GC acceptance from T0406 is unaffected.
- Tests: the T0410 MF refusal test names HRLHLHPDFC07 and, in the comment, HRERRHSERR01; no new test.

### 2. Pro*COBOL PCB-00224 / `:KEIYK-CD`

- Severity: not given. Error Messages 11.2 (E17766-03, p. 108-8) and 9.2 (A96525-01, ch. 43) list Cause/Action only; Programmer's Guide 26 / 19c / 8.0.5 have no severity scheme for PCB messages and no sentence on whether an output file is written after an error (ERRORS option 14.8.16 only says where messages go). Precompilers 1.8 ch. 6: "The precompiler can issue warnings and error messages", no list of which is which.
- New and unresolved: the SQLCHECK pages class host-variable checks as semantic checking, and the default SYNTAX does none:
  - 8.0.5 E-1 / 19c D.1 / 26 D.1: "semantic checking verifies that references to database objects and host variables are valid … -- undeclared host variable, EMP-NAME".
  - 26 SQLCHECK (14.8.x): "When SQLCHECK=SEMANTICS or FULL … The verification of the host and indicator variables … is done by using embedded DECLARE TABLE statement or by connecting to server"; "When SQLCHECK=SYNTAX … No semantic checking is done." (default SYNTAX; 8.0.5 7-35 same).
  - Against it: nested programs (26 GUID-1F3428EE, 19c 2.4.1) give "an ambiguous host variable error" with DECLARE_SECTION=YES and name no SQLCHECK value, i.e. at the default; PCB-00223's Cause ties the undeclared error to DECLARE_SECTION, not to SQLCHECK.
  - So the manuals contradict each other on whether the default SYNTAX checks host-variable references; none says which definition is bound if it does not. This does not ground acceptance; it is one more point for the user's facts: the SQLCHECK value used in production (pcbcfg.cfg / command line).
- COBOL qualification (A.1.2 GUID-B700D020 → COBOL rules): MF COBCH0093 "User-name not unique. Assumed qualified by current 01 level record" exists (12.0 toc) but is a COBOL compiler message, not a Pro*COBOL rule; the precompiler runs first. No change to T0405's conclusion.
- Tests: none new; if the docs cite the SQLCHECK contradiction, `unqualified_host_names` (cases.rs:2286) should name 19c D.1 / GUID-1F3428EE in its comment.

### 3. Tab in an EXEC SQL line

- Nothing new. ED 2.3 ja COBSQL pages (BKDBDBCSQL*, HRDBRHCSQL01–07) and OpenESQL pages say nothing on tabs; `BKUSUSCOMPS033` (ソースのフォーマット) says the compiler expands tabs to every 8 columns, which is the compiler, after procob. CSQL-I-049 (COBSQL, tab stop 8 only) first appears in 9.0 (T0405). T0408 stands.

### Searched without result (for docs/evidence/README.md en/zh/ja, by the implementing task)

- 2026-12-25 local: SE 4.0 SP2 ja `classic/emsynt.htm` (all syntax messages, grep 英数字/数字/算術/かっこ/STRING/受け取り側/拡張); ED 2.3 U2 ja all 344 `HRCDRHCDIR*` (かっこ, STRING, 重大度); ED/VC 2.3 ja, 2.3 U2 ja for 重大度/S-level; `vcedmessages-12.0-en/toc.json` 1939 COBCH titles (parenth, STRING, receiv, treat, assumed, ignored); Level II COBOL LR 1984 and 1985 (STRING, parentheses); Pro*COBOL 8.0.5, 19c, 26 guides (severity, warning, fatal, output file, return code, SQLCHECK); Error Messages 9.2, 11.2 (PCB chapter); Precompilers 1.8 ch. 6; ED 2.3 ja COBSQL/OpenESQL pages (tab, SOURCETABSTOP).
- 2026-12-25 web: amc `ED23/html/HRERRHSERR00` 404, `01`, `02`, `1D`, `1F` 200; `ED23U2/Eclipse/HRERRHSERR02`, `1D`, `1F`, `HRCMRHCOML16`, `BKCYCYFLAGS001F029` 200; `ED23U2/html`, `VC23U2/html`, `VC23/html`, `CS23/html` 404; `VC23U2/Eclipse/BKCYCYFLAGS001F029` 200. docs-be 12.0 API: `muu1742953140145`, `ckk1742953108921`, `jdf1742953142752`, `dhp1742953142885`, `bml1742953163069`. Web search "COBCH0034 OR COBCH0036 severity": no page gives a default severity.

## Notes for others

- PM: no repo edits. T0410 and T0408 can proceed as planned; suggested test comments above. For the user: besides the KEIYK-CD definitions and pcbcfg.cfg, the production SQLCHECK value matters (see 2).
- 2026-12-25 02:21 pm: research done; T0410/T0408 told to proceed with registered points; SQLCHECK value asked from the user. Closed.
