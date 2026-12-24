---
id: T0412
title: "Research: what MF 2.3 / Pro*COBOL do with the rule violations behind the 7 failures (message severity, extensions, dialect rules)"
owner: manual-researcher
priority: high
size: S
estimate_h: 1.0
actual_min: 0
progress: 0
state: running
worktree: none
branch: none
depends: none
claims: none (research: findings into Result; no repo edits)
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

## Log

- 2026-12-25 pm: created after the user asked whether the research was thorough enough (the constructs compile in production); dispatched.

## Result

## Notes for others
