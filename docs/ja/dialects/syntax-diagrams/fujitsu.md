# 構文図: Fujitsu NetCOBOL

最新版の構文図 575 個のうち 575 個を転記済みで、仕様は 598 個です（`crates/cobaltite-parser/tests/diagrams/fujitsu/`）。版：10.2, 10.5, 11.0, 11.1, 12.2。

「厳格モード」の列：✔ テストで確認。`known:` 文法がわざと別に扱う文の数（理由はそれぞれ仕様にあります）。`before:` 図の最初の版より前のレベルがその構文をどう扱うか。✘ 未転記。– 確かめる構文がない。版は仕様ファイルごとの版です。

部：

- `c1`: Chapter 1. General Rules, NetCOBOL V12.2 Language Reference (B1WD-3477-04ENZ0) (25/25)
- `c10`: Chapter 10. Micro Focus Native Functions, NetCOBOL V12.2 Language Reference (B1WD-3477-04ENZ0) (32/32)
- `c11`: Chapter 11. Object-oriented Programming, NetCOBOL V12.2 Language Reference (B1WD-3477-04ENZ0) (46/46)
- `c12`: Chapter 12. Microsoft .NET, NetCOBOL V12.2 Language Reference (B1WD-3477-04ENZ0) (75/75)
- `c2`: Chapter 2. COBOL Modules, NetCOBOL V12.2 Language Reference (B1WD-3477-04ENZ0) (0/0)
- `c3`: Chapter 3. Identification Division and End Program Header, NetCOBOL V12.2 Language Reference (B1WD-3477-04ENZ0) (4/4)
- `c4`: Chapter 4. Environment Division, NetCOBOL V12.2 Language Reference (B1WD-3477-04ENZ0) (72/72)
- `c5`: Chapter 5. Data Division, NetCOBOL V12.2 Language Reference (B1WD-3477-04ENZ0) (93/93)
- `c6`: Chapter 6. Procedure Division, NetCOBOL V12.2 Language Reference (B1WD-3477-04ENZ0) (159/159)
- `c7`: Chapter 7. Source Text Manipulation, NetCOBOL V12.2 Language Reference (B1WD-3477-04ENZ0) (5/5)
- `c8`: Chapter 8. Database (SQL), NetCOBOL V12.2 Language Reference (B1WD-3477-04ENZ0) (58/58)
- `c9`: Chapter 9. Communication Database, NetCOBOL V12.2 Language Reference (B1WD-3477-04ENZ0) (6/6)
- `cF`: Appendix F. Control Record Formats, NetCOBOL V12.2 Language Reference (B1WD-3477-04ENZ0) (0/0)

## `c1`

Chapter 1. General Rules, NetCOBOL V12.2 Language Reference (B1WD-3477-04ENZ0)

25 個のうち 25 個を転記済み。

| 構文図 | ページ | 仕様と版 | 厳格モード |
| --- | --- | --- | --- |
| 1.2.3.1 Numeric Literal, fixed-point literal `lr11a` | 11 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr11a.ebnf) 10.2-12.2 | – 文法の規則ではない（語の中） |
| 1.2.3.1 Numeric Literal, floating-point literal `lr12a` | 12 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr12a.ebnf) 10.2-12.2 | – 文法の規則ではない（語の中） |
| 1.2.3.2 Nonnumeric Literal `lr12b` | 12 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr12b.ebnf) 10.2-12.2 | ✔ |
| 1.2.3.3 Hexadecimal Nonnumeric Literal `lr13a` | 13 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr13a.ebnf) 10.2-12.2 | ✔ |
| 1.2.3.4 National Nonnumeric Literal, format 1 `lr14a` | 14 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr14a.ebnf) 10.2-12.2 | ✔ |
| 1.2.3.4 National Nonnumeric Literal, format 2 `lr14b` | 14 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr14b.ebnf) 10.2-12.2 | ✔ |
| 1.2.3.4 National Nonnumeric Literal `lr14c` | 14 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr14c.ebnf) 10.2-12.2 | ✔ |
| 1.2.3.5 Boolean Literal `lr15a` | 15 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr15a.ebnf) 10.2-12.2 | ✔ |
| 1.2.5 Concatenation Expression `lr17a` | 17 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr17a.ebnf) 10.2-12.2 | ✔ |
| 1.4.1 Qualification, format 1 `lr25a` | 25 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr25a.ebnf) 10.2-12.2 | ✔ |
| 1.4.1 Qualification, format 2 `lr25b` | 25 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr25b.ebnf) 10.2-12.2 | ✔ |
| 1.4.1 Qualification, format 3 `lr26a` | 26 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr26a.ebnf) 10.2-12.2 | ✔ |
| 1.4.1 Qualification, format 4 `lr26b` | 26 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr26b.ebnf) 10.2-12.2 | ✔ |
| 1.4.1 Qualification, format 5 `lr26c` | 26 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr26c.ebnf) 10.2-12.2 | ✔ |
| 1.4.1 Qualification, format 6 `lr26d` | 26 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr26d.ebnf) 10.2-12.2 | ✔ |
| 1.4.1 Qualification, format 7 `lr26e` | 26 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr26e.ebnf) 10.2-12.2 | ✔ |
| 1.4.2 Subscripting `lr28a` | 28 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr28a.ebnf) 10.2-12.2 | ✔ |
| 1.4.3 Reference Modification, format 1 `lr29a` | 29 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr29a.ebnf) 10.2-12.2 | ✔ |
| 1.4.3 Reference Modification, format 2 `lr30a` | 30 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr30a.ebnf) 10.2-12.2 | ✔ (known: 2) |
| 1.4.4 Pointer `lr31a` | 31 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr31a.ebnf) 12.2<br>[@10.2-11.1](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr31a@10.2-11.1.ebnf) 10.2-11.1 | ✔ |
| 1.4.5 Identifier `lr32a` | 32 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr32a.ebnf) 10.2-12.2 | ✔ |
| 1.4.6 Condition-name Uniqueness of Reference `lr33a` | 33 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr33a.ebnf) 10.2-12.2 | ✔ |
| 1.4.7 Function-identifier `lr33b` | 33 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr33b.ebnf) 10.2-12.2 | ✔ (known: 2) |
| 1.6 Program Configuration, format 1 `lr39a` | 39 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr39a.ebnf) 10.2-12.2 | ✔ |
| 1.6 Program Configuration, format 2 `lr39b` | 39 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr39b.ebnf) 10.2-12.2 | ✔ |

## `c10`

Chapter 10. Micro Focus Native Functions, NetCOBOL V12.2 Language Reference (B1WD-3477-04ENZ0)

32 個のうち 32 個を転記済み。

| 構文図 | ページ | 仕様と版 | 厳格モード |
| --- | --- | --- | --- |
| 10.1.3 Data Description Entry `lr481a` | 481 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr481a.ebnf) 10.2-12.2 | ✔ |
| 10.2 Hexadecimal Numeric Literal `lr482a` | 482 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr482a.ebnf) 10.2-12.2 | ✔ |
| 10.3.1.1 Special-names Paragraph `lr483a` | 483 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr483a.ebnf) 10.2-12.2 | ✔ |
| 10.3.1.1.1 CONSOLE IS CRT Clause `lr483b` | 483 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr483b.ebnf) 10.2-12.2 | ✔ |
| 10.3.2.1 Screen Data Description Entries, format 1 `lr483c` | 483 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr483c.ebnf) 10.2-12.2 | ✔ |
| 10.3.2.1 Screen Data Description Entries, format 2 `lr484a` | 484 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr484a.ebnf) 10.2-12.2 | ✔ |
| 10.3.2.1 Screen Data Description Entries, format 3 `lr485a` | 485 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr485a.ebnf) 10.2-12.2 | ✔ |
| 10.3.2.1.1 COLUMN NUMBER Clause `lr486a` | 486 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr486a.ebnf) 10.2-12.2 | ✔ |
| 10.3.2.1.2 CONTROL Clause `lr486b` | 486 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr486b.ebnf) 11.0-12.2 | ✔ |
| 10.3.2.1.3 GRID Clause `lr487a` | 487 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr487a.ebnf) 10.2-12.2 | ✔ |
| 10.3.2.1.4 LEFTLINE Clause `lr488a` | 488 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr488a.ebnf) 10.2-12.2 | ✔ |
| 10.3.2.1.5 LINE NUMBER Clause `lr488b` | 488 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr488b.ebnf) 10.2-12.2 | ✔ |
| 10.3.2.1.6 OCCURS Clause `lr488c` | 488 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr488c.ebnf) 10.2-12.2 | ✔ |
| 10.3.2.1.7 OVERLINE Clause `lr489a` | 489 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr489a.ebnf) 10.2-12.2 | ✔ |
| 10.3.2.1.8 PROMPT Clause `lr489b` | 489 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr489b.ebnf) 10.2-12.2 | ✔ |
| 10.3.2.1.9 SIZE Clause `lr490a` | 490 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr490a.ebnf) 10.2-12.2 | ✔ |
| 10.3.2.1.10 ZERO-FILL Clause `lr490b` | 490 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr490b.ebnf) 10.2-12.2 | ✔ |
| 10.3.3.1 ACCEPT Statement (Screen Operation), format 1 `lr490c` | 490 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr490c.ebnf) 11.1-12.2<br>[@10.2-11.0](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr490c@10.2-11.0.ebnf) 10.2-11.0 | ✔ |
| 10.3.3.1 ACCEPT Statement (Screen Operation), format 2 `lr491a` | 491 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr491a.ebnf) 11.1-12.2<br>[@10.2-10.5](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr491a@10.2-10.5.ebnf) 10.2-10.5<br>[@11.0](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr491a@11.0.ebnf) 11.0 | ✔ |
| 10.3.3.2 DISPLAY Statement (Screen Operation), format 1 `lr494a` | 494 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr494a.ebnf) 11.1-12.2<br>[@10.2-11.0](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr494a@10.2-11.0.ebnf) 10.2-11.0 | ✔ |
| 10.3.3.2 DISPLAY Statement (Screen Operation), format 2 `lr494b` | 494 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr494b.ebnf) 11.1-12.2<br>[@10.2-10.5](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr494b@10.2-10.5.ebnf) 10.2-10.5<br>[@11.0](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr494b@11.0.ebnf) 11.0 | ✔ |
| 10.4.1.1 Class Condition `lr497a` | 497 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr497a.ebnf) 10.2-12.2 | ✔ |
| 10.5.1.1 READ Statement (Relative File and Indexed File), format 1 `lr498a` | 498 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr498a.ebnf) 10.2-12.2 | ✔ |
| 10.5.1.1 READ Statement (Relative File and Indexed File), format 2 `lr498b` | 498 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr498b.ebnf) 10.2-12.2 | ✔ |
| 10.5.1.1 READ Statement (Relative File and Indexed File), format 3 `lr498c` | 498 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr498c.ebnf) 10.2-12.2 | ✔ |
| 10.5.1.2 START Statement (Relative File) `lr502a` | 502 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr502a.ebnf) 10.2-12.2 | ✔ |
| 10.5.1.3 START Statement (Indexed File), format 1 `lr502b` | 502 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr502b.ebnf) 10.2-12.2 | ✔ |
| 10.5.1.3 START Statement (Indexed File), format 2 `lr503a` | 503 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr503a.ebnf) 10.2-12.2 | ✔ |
| 10.5.1.3 START Statement (Indexed File), format 3 `lr503b` | 503 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr503b.ebnf) 10.2-12.2 | ✔ |
| 10.6.1.1 CALL Statement (Inter-program Communication), format 1 `lr505a` | 505 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr505a.ebnf) 10.2-12.2 | ✔ |
| 10.6.1.1 CALL Statement (Inter-program Communication), format 2 `lr505b` | 505 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr505b.ebnf) 10.2-12.2 | ✔ |
| 10.7.1.1 USAGE clause `lr506a` | 506 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr506a.ebnf) 12.2 | ✔ |

## `c11`

Chapter 11. Object-oriented Programming, NetCOBOL V12.2 Language Reference (B1WD-3477-04ENZ0)

46 個のうち 46 個を転記済み。

| 構文図 | ページ | 仕様と版 | 厳格モード |
| --- | --- | --- | --- |
| 11.3.3.1 Identifier, format 1 `lr513a` | 513 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr513a.ebnf) 10.2-12.2 | ✔ |
| 11.3.3.1 Identifier, format 2 `lr513b` | 513 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr513b.ebnf) 10.2-12.2 | ✔ |
| 11.3.3.1 Identifier, format 3 `lr513c` | 513 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr513c.ebnf) 10.2-12.2 | ✔ |
| 11.3.3.1 Identifier, format 4 `lr513d` | 513 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr513d.ebnf) 10.2-12.2 | ✔ |
| 11.3.3.1 Identifier, format 5 `lr513e` | 513 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr513e.ebnf) 10.2-12.2 | ✔ |
| 11.3.3.1 Identifier, format 6 `lr513f` | 513 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr513f.ebnf) 10.2-12.2 | ✔ |
| 11.3.3.1 Identifier, format 7 `lr513g` | 513 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr513g.ebnf) 10.2-12.2 | ✔ |
| 11.3.3.1 Identifier, format 8 `lr513h` | 513 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr513h.ebnf) 10.2-12.2 | ✔ |
| 11.3.3.1 Identifier, format 9 `lr514a` | 514 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr514a.ebnf) 10.2-12.2 | ✔ |
| 11.3.3.2 In-line Method Invocation `lr515a` | 515 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr515a.ebnf) 10.2-12.2 | ✔ |
| 11.3.3.3 Object-Modifier `lr516a` | 516 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr516a.ebnf) 10.2-12.2 | ✔ |
| 11.3.3.4.1 EXCEPTION-OBJECT `lr517a` | 517 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr517a.ebnf) 10.2-12.2 | ✔ |
| 11.3.3.4.2 NULL `lr518a` | 518 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr518a.ebnf) 10.2-12.2 | ✔ |
| 11.3.3.4.3 SELF and SUPER `lr518b` | 518 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr518b.ebnf) 10.2-12.2 | ✔ |
| 11.3.3.5 Object Property `lr518c` | 518 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr518c.ebnf) 10.2-12.2 | ✔ |
| 11.3.3.6 Class-Name `lr519a` | 519 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr519a.ebnf) 10.2-12.2 | ✔ |
| 11.4.1.1 COBOL Compilation Group `lr521a` | 521 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr521a.ebnf) 10.2-12.2 | ✔ |
| 11.5.1 Organization of the IDENTIFICATION DIVISION `lr526a` | 526 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr526a.ebnf) 10.2-12.2 | ✔ |
| 11.5.1.1 CLASS-ID Paragraph `lr527a` | 527 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr527a.ebnf) 10.2-12.2 | ✔ |
| 11.5.1.2 FACTORY Paragraph `lr527b` | 527 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr527b.ebnf) 10.2-12.2 | ✔ |
| 11.5.1.3 OBJECT Paragraph `lr527c` | 527 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr527c.ebnf) 10.2-12.2 | ✔ |
| 11.5.1.4 METHOD-ID Paragraph `lr528a` | 528 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr528a.ebnf) 10.2-12.2 | ✔ |
| 11.5.2 END Marker `lr530a` | 530 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr530a.ebnf) 10.2-12.2 | ✔ |
| 11.5.2.1 The END CLASS Header `lr530b` | 530 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr530b.ebnf) 10.2-12.2 | ✔ |
| 11.5.2.2 The END FACTORY Header `lr530c` | 530 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr530c.ebnf) 10.2-12.2 | ✔ |
| 11.5.2.3 The END OBJECT Header `lr531a` | 531 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr531a.ebnf) 10.2-12.2 | ✔ |
| 11.5.2.4 The END METHOD Header `lr531b` | 531 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr531b.ebnf) 10.2-12.2 | ✔ |
| 11.6.1 The CONFIGURATION SECTION `lr531c` | 531 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr531c.ebnf) 10.2-12.2 | ✔ |
| 11.6.1.1 The REPOSITORY Paragraph `lr532a` | 532 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr532a.ebnf) 10.2-12.2 | ✔ |
| 11.7.4 Data Description Entries, format 1 `lr535a` | 535 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr535a.ebnf) 10.2-12.2 | ✔ |
| 11.7.4.1 The ANY LENGTH clause `lr535b` | 535 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr535b.ebnf) 10.2-12.2 | ✔ |
| 11.7.4.7 The PROPERTY Clause `lr537a` | 537 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr537a.ebnf) 10.2-12.2 | ✔ |
| 11.7.4.8 The REDEFINES Clause `lr539a` | 539 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr539a.ebnf) 10.2-12.2 | ✔ |
| 11.7.4.12.1 The USAGE IS INDEX clause `lr540a` | 540 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr540a.ebnf) 10.2-12.2 | ✔ |
| 11.7.4.12.2 The USAGE IS OBJECT REFERENCE clause `lr541a` | 541 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr541a.ebnf) 10.2-12.2 | ✔ |
| 11.8.1 Composition of the PROCEDURE DIVISION, format 1 `lr542a` | 542 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr542a.ebnf) 10.2-12.2 | ✔ |
| 11.8.1 Composition of the PROCEDURE DIVISION, format 2 `lr542b` | 542 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr542b.ebnf) 10.2-12.2 | ✔ |
| 11.8.1 Composition of the PROCEDURE DIVISION, format 3 `lr543a` | 543 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr543a.ebnf) 10.2-12.2 | ✔ |
| 11.8.2 PROCEDURE DIVISION Header, format 1 `lr543b` | 543 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr543b.ebnf) 10.2-12.2 | ✔ |
| 11.8.2 PROCEDURE DIVISION Header, format 2 `lr543c` | 543 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr543c.ebnf) 10.2-12.2 | ✔ |
| 11.8.6.5 The EXIT Statement (Object-oriented Programming), format 1 `lr553a` | 553 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr553a.ebnf) 10.2-12.2 | ✔ |
| 11.8.6.5 The EXIT Statement (Object-oriented Programming), format 2 `lr553b` | 553 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr553b.ebnf) 10.2-12.2 | ✔ |
| 11.8.6.8 The INVOKE Statement (Object-oriented Programming) `lr555a` | 555 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr555a.ebnf) 10.2-12.2 | ✔ |
| 11.8.6.11 The RAISE Statement (Object-oriented Programming) `lr557a` | 557 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr557a.ebnf) 10.2-12.2 | ✔ |
| 11.8.6.12 The SET Statement (Object-oriented Programming) `lr558a` | 558 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr558a.ebnf) 10.2-12.2 | ✔ |
| 11.8.6.15 The USE Statement (Object-oriented Programming) `lr559a` | 559 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr559a.ebnf) 10.2-12.2 | ✔ |

## `c12`

Chapter 12. Microsoft .NET, NetCOBOL V12.2 Language Reference (B1WD-3477-04ENZ0)

75 個のうち 75 個を転記済み。

| 構文図 | ページ | 仕様と版 | 厳格モード |
| --- | --- | --- | --- |
| 12.3.4.1 Identifier, format 1 `lr570a` | 570 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr570a.ebnf) 11.0-12.2 | ✔ |
| 12.3.4.1 Identifier, format 2 `lr570b` | 570 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr570b.ebnf) 11.0-12.2 | ✔ |
| 12.3.4.1 Identifier, format 3 `lr570c` | 570 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr570c.ebnf) 11.0-12.2 | ✔ |
| 12.3.4.1 Identifier, format 4 `lr570d` | 570 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr570d.ebnf) 11.0-12.2 | ✔ |
| 12.3.4.1 Identifier, format 5 `lr570e` | 570 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr570e.ebnf) 11.0-12.2 | ✔ |
| 12.3.4.1 Identifier, format 6 `lr571a` | 571 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr571a.ebnf) 11.0-12.2 | ✔ |
| 12.3.4.1 Identifier, format 7 `lr571b` | 571 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr571b.ebnf) 11.0-12.2 | ✔ |
| 12.3.4.1 Identifier, format 8 `lr571c` | 571 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr571c.ebnf) 11.0-12.2 | ✔ |
| 12.3.4.1 Identifier, format 9 `lr571d` | 571 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr571d.ebnf) 11.0-12.2 | ✔ |
| 12.3.4.2 In-line Method Invocation `lr572a` | 572 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr572a.ebnf) 11.0-12.2 | ✔ |
| 12.3.4.3 Object Modifiers `lr573a` | 573 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr573a.ebnf) 11.0-12.2 | ✔ |
| 12.3.4.4.1 EXCEPTION-OBJECT `lr574a` | 574 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr574a.ebnf) 11.0-12.2 | ✔ |
| 12.3.4.4.2 NULL `lr575a` | 575 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr575a.ebnf) 11.0-12.2 | ✔ |
| 12.3.4.4.3 SELF and SUPER `lr575b` | 575 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr575b.ebnf) 11.0-12.2 | ✔ |
| 12.3.4.5 Object Property `lr575c` | 575 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr575c.ebnf) 11.0-12.2 | ✔ |
| 12.3.4.6 TYPE OF Operator `lr576a` | 576 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr576a.ebnf) 11.0-12.2 | ✔ |
| 12.3.4.7 Field References `lr577a` | 577 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr577a.ebnf) 11.0-12.2 | ✔ |
| 12.5 Identification Division `lr585a` | 585 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr585a.ebnf) 11.0-12.2 | ✔ |
| 12.5.1 PROGRAM-ID Paragraph, format 1 `lr585b` | 585 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr585b.ebnf) 11.0-12.2 | ✔ |
| 12.5.1 PROGRAM-ID Paragraph, format 2 `lr585c` | 585 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr585c.ebnf) 11.0-12.2 | ✔ |
| 12.5.2 CLASS-ID Paragraph `lr586a` | 586 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr586a.ebnf) 11.0-12.2 | ✔ |
| 12.5.3 STATIC Paragraph `lr588a` | 588 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr588a.ebnf) 11.0-12.2 | ✔ |
| 12.5.4 OBJECT Paragraph `lr588b` | 588 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr588b.ebnf) 11.0-12.2 | ✔ |
| 12.5.5 METHOD-ID Paragraph `lr588c` | 588 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr588c.ebnf) 11.0-12.2 | ✔ |
| 12.5.6 DELEGATE-ID Paragraph `lr591a` | 591 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr591a.ebnf) 11.0-12.2 | ✔ |
| 12.5.7 INTERFACE-ID Paragraph `lr592a` | 592 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr592a.ebnf) 11.0-12.2 | ✔ |
| 12.5.8 ENUM-ID Paragraph `lr593a` | 593 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr593a.ebnf) 11.0-12.2 | ✔ |
| 12.5.9 CUSTOM-ATTRIBUTE Phrase, format 1 `lr593b` | 593 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr593b.ebnf) 11.0-12.2 | ✔ |
| 12.5.9 CUSTOM-ATTRIBUTE Phrase, format 2 `lr593c` | 593 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr593c.ebnf) 11.0-12.2 | ✔ |
| 12.5.9 CUSTOM-ATTRIBUTE Phrase, format 3 `lr593d` | 593 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr593d.ebnf) 11.0-12.2 | ✔ |
| 12.5.10 END Markers `lr594a` | 594 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr594a.ebnf) 11.0-12.2 | ✔ |
| 12.6.1 CONFIGURATION SECTION `lr595a` | 595 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr595a.ebnf) 11.0-12.2 | ✔ |
| 12.6.1.1 SPECIAL-NAMES Paragraph `lr596a` | 596 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr596a.ebnf) 11.0-12.2 | ✔ |
| 12.6.1.2 CUSTOM-ATTRIBUTE Clause `lr596b` | 596 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr596b.ebnf) 11.0-12.2 | ✔ |
| 12.6.1.3 REPOSITORY Paragraph `lr597a` | 597 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr597a.ebnf) 11.0-12.2 | ✔ |
| 12.6.2 INPUT-OUTPUT Section `lr601a` | 601 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr601a.ebnf) 11.0-12.2 | ✔ |
| 12.7.5 Data Description Entry `lr603a` | 603 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr603a.ebnf) 11.0-12.2 | ✔ |
| 12.7.5.3 EXTERNAL Clause `lr604a` | 604 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr604a.ebnf) 11.0-12.2 | ✔ |
| 12.7.5.4 GLOBAL Clause `lr605a` | 605 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr605a.ebnf) 11.0-12.2 | ✔ |
| 12.7.5.7 PROPERTY Clause `lr605b` | 605 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr605b.ebnf) 11.0-12.2 | ✔ |
| 12.7.5.8 REDEFINES Clause `lr607a` | 607 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr607a.ebnf) 11.0-12.2 | ✔ |
| 12.7.5.9 USAGE Clause `lr608a` | 608 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr608a.ebnf) 11.1-12.2 | ✔ |
| 12.7.5.10 VALUE Clause, format 1 `lr610a` | 610 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr610a.ebnf) 11.0-12.2 | ✔ |
| 12.7.5.10 VALUE Clause, format 2 `lr610b` | 610 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr610b.ebnf) 11.0-12.2 | ✔ |
| 12.7.5.11 Accessibility Specifier Phrase (PUBLIC/PRIVATE/PROTECTED) `lr611a` | 611 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr611a.ebnf) 11.0-12.2 | ✔ |
| 12.8.1 PROCEDURE DIVISION Header, format 1 `lr612a` | 612 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr612a.ebnf) 11.0-12.2 | ✔ |
| 12.8.1 PROCEDURE DIVISION Header, format 2 `lr612b` | 612 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr612b.ebnf) 11.0-12.2 | ✔ |
| 12.8.1 PROCEDURE DIVISION Header, format 3 `lr612c` | 612 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr612c.ebnf) 11.0-12.2 | ✔ |
| 12.8.1 PROCEDURE DIVISION Header, format 4 `lr612d` | 612 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr612d.ebnf) 11.0-12.2 | ✔ |
| 12.8.2.1.1 Class Condition `lr614a` | 614 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr614a.ebnf) 11.0-12.2 | ✔ |
| 12.8.2.1.2 Type Condition `lr616a` | 616 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr616a.ebnf) 11.0-12.2 | ✔ |
| 12.8.3.3 CALL, format 1 `lr637a` | 637 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr637a.ebnf) 11.0-12.2 | ✔ |
| 12.8.3.3 CALL, format 2 `lr637b` | 637 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr637b.ebnf) 11.0-12.2 | ✔ |
| 12.8.3.3 CALL, format 3 `lr637c` | 637 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr637c.ebnf) 11.0-12.2 | ✔ |
| 12.8.3.6 EXIT, format 1 `lr640a` | 640 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr640a.ebnf) 11.0-12.2 | ✔ |
| 12.8.3.6 EXIT, format 2 `lr640b` | 640 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr640b.ebnf) 11.0-12.2 | ✔ |
| 12.8.3.6 EXIT, format 3 `lr640c` | 640 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr640c.ebnf) 11.0-12.2 | ✔ |
| 12.8.3.8 INVOKE, format 1 `lr641a` | 641 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr641a.ebnf) 11.0-12.2 | ✔ |
| 12.8.3.8 INVOKE, format 2 `lr641b` | 641 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr641b.ebnf) 11.0-12.2 | ✔ |
| 12.8.3.9 PERFORM, format 6 `lr645a` | 645 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr645a.ebnf) 11.0-12.2 | ✔ |
| 12.8.3.10 RAISE `lr646a` | 646 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr646a.ebnf) 11.0-12.2 | ✔ |
| 12.8.3.11 RESUME `lr646b` | 646 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr646b.ebnf) 11.0-12.2 | ✔ |
| 12.8.3.12 SET, format 1 `lr646c` | 646 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr646c.ebnf) 11.0-12.2 | ✔ |
| 12.8.3.12 SET, format 2 `lr646d` | 646 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr646d.ebnf) 11.0-12.2 | ✔ |
| 12.8.3.12 SET, format 3 `lr647a` | 647 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr647a.ebnf) 11.0-12.2 | ✔ |
| 12.8.3.12 SET, format 4 `lr647b` | 647 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr647b.ebnf) 11.0-12.2 | ✔ |
| 12.8.3.14 TRY `lr656a` | 656 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr656a.ebnf) 11.0-12.2 | ✔ (known: 1) |
| 12.8.3.15 USE `lr657a` | 657 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr657a.ebnf) 11.0-12.2 | ✔ |
| 12.9.1 ACP-OF Function `lr658a` | 658 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr658a.ebnf) 11.0-12.2 | ✔ |
| 12.9.2 DISPLAY-OF Function `lr659a` | 659 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr659a.ebnf) 11.0-12.2 | ✔ |
| 12.9.3 ENUM-OR Function `lr659b` | 659 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr659b.ebnf) 11.0-12.2 | ✔ |
| 12.9.4 ENUM-AND Function `lr659c` | 659 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr659c.ebnf) 11.0-12.2 | ✔ |
| 12.9.5 ENUM-NOT Function `lr660a` | 660 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr660a.ebnf) 11.0-12.2 | ✔ |
| 12.9.6 NATIONAL-OF Function `lr660b` | 660 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr660b.ebnf) 11.0-12.2 | ✔ |
| 12.9.7 UNICODE-OF Function `lr661a` | 661 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr661a.ebnf) 11.0-12.2 | ✔ |

## `c2`

Chapter 2. COBOL Modules, NetCOBOL V12.2 Language Reference (B1WD-3477-04ENZ0)

0 個のうち 0 個を転記済み。

| 構文図 | ページ | 仕様と版 | 厳格モード |
| --- | --- | --- | --- |
| 2.2.9 Record Format, format 1 `lr59a` | 59 | – | – 構文ではない |

## `c3`

Chapter 3. Identification Division and End Program Header, NetCOBOL V12.2 Language Reference (B1WD-3477-04ENZ0)

4 個のうち 4 個を転記済み。

| 構文図 | ページ | 仕様と版 | 厳格モード |
| --- | --- | --- | --- |
| 3.1 Composition of the Identification Division `lr82a` | 82 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr82a.ebnf) 10.2-12.2 | ✔ |
| 3.1.1 Program-Id Paragraph `lr82b` | 82 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr82b.ebnf) 11.0-12.2<br>[@10.2-10.5](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr82b@10.2-10.5.ebnf) 10.2-10.5 | ✔ |
| 3.1.2 DATE-COMPILED Paragraph `lr83a` | 83 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr83a.ebnf) 10.2-12.2 | ✔ |
| 3.2 End Program Header `lr84a` | 84 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr84a.ebnf) 10.2-12.2 | ✔ |

## `c4`

Chapter 4. Environment Division, NetCOBOL V12.2 Language Reference (B1WD-3477-04ENZ0)

72 個のうち 72 個を転記済み。

| 構文図 | ページ | 仕様と版 | 厳格モード |
| --- | --- | --- | --- |
| 4.1 Composition of the Environment Division `lr86a` | 86 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr86a.ebnf) 10.2-12.2 | ✔ |
| 4.2.1 SOURCE-COMPUTER Paragraph `lr86b` | 86 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr86b.ebnf) 10.2-12.2 | ✔ |
| 4.2.1.1 WITH DEBUGGING MODE Clause `lr87a` | 87 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr87a.ebnf) 10.2-12.2 | ✔ |
| 4.2.2 OBJECT-COMPUTER Paragraph `lr87b` | 87 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr87b.ebnf) 10.2-12.2 | ✔ |
| 4.2.2.1 MEMORY SIZE Clause `lr88a` | 88 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr88a.ebnf) 10.2-12.2 | ✔ |
| 4.2.2.2 PROGRAM COLLATING SEQUENCE Clause `lr88b` | 88 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr88b.ebnf) 10.2-12.2 | ✔ |
| 4.2.3 SPECIAL-NAMES Paragraph `lr89a` | 89 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr89a.ebnf) 10.2-12.2 | ✔ |
| 4.2.3.1 Function-name-1 Clause `lr89b` | 89 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr89b.ebnf) 10.2-12.2 | ✔ |
| 4.2.3.2 Function-name-2 Clause `lr92a` | 92 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr92a.ebnf) 10.2-12.2 | ✔ |
| 4.2.3.3 Function-name-3 Clause `lr93a` | 93 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr93a.ebnf) 10.2-12.2 | ✔ |
| 4.2.3.4 ALPHABET Clause `lr93b` | 93 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr93b.ebnf) 11.1-12.2<br>[@10.2-10.5](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr93b@10.2-10.5.ebnf) 10.2-10.5<br>[@11.0](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr93b@11.0.ebnf) 11.0 | ✔ |
| 4.2.3.5 CLASS Clause `lr96a` | 96 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr96a.ebnf) 10.2-12.2 | ✔ |
| 4.2.3.6 CRT STATUS Clause `lr97a` | 97 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr97a.ebnf) 10.2-12.2 | ✔ |
| 4.2.3.7 CURRENCY SIGN Clause `lr98a` | 98 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr98a.ebnf) 10.2-12.2 | ✔ |
| 4.2.3.8 CURSOR Clause `lr98b` | 98 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr98b.ebnf) 10.2-12.2 | ✔ |
| 4.2.3.9 DECIMAL-POINT IS COMMA Clause `lr99a` | 99 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr99a.ebnf) 10.2-12.2 | ✔ |
| 4.2.3.10 POSITIONING UNIT Clause `lr99b` | 99 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr99b.ebnf) 10.2-12.2 | ✔ |
| 4.2.3.11 PRINTING MODE Clause `lr100a` | 100 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr100a.ebnf) 10.2-12.2 | ✔ |
| 4.2.3.12 SYMBOLIC CHARACTERS Clause `lr101a` | 101 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr101a.ebnf) 10.2-12.2 | ✔ |
| 4.2.3.13 SYMBOLIC CONSTANT Clause `lr102a` | 102 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr102a.ebnf) 10.2-12.2 | ✔ |
| 4.3.1 File-Control Paragraph `lr103a` | 103 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr103a.ebnf) 10.2-12.2 | ✔ |
| 4.3.1 File-Control Paragraph, format 1 `lr103b` | 103 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr103b.ebnf) 10.2-12.2 | ✔ |
| 4.3.1 File-Control Paragraph, format 2 `lr103c` | 103 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr103c.ebnf) 10.2-12.2 | ✔ |
| 4.3.1 File-Control Paragraph, format 3 `lr103d` | 103 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr103d.ebnf) 10.2-12.2 | ✔ |
| 4.3.1 File-Control Paragraph, sort-merge file `lr105a` | 105 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr105a.ebnf) 10.2-12.2 | ✔ |
| 4.3.1 File-Control Paragraph, presentation file `lr105b` | 105 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr105b.ebnf) 10.2-12.2 | ✔ |
| 4.3.1 File-Control Paragraph, report writer file `lr110a` | 110 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr110a.ebnf) 10.2-12.2 | ✔ |
| 4.3.1.1 ACCESS MODE Clause (Sequential, Relative, Indexed, Presentation, format 1 `lr111a` | 111 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr111a.ebnf) 10.2-12.2 | ✔ |
| 4.3.1.1 ACCESS MODE Clause (Sequential, Relative, Indexed, Presentation, format 2 `lr111b` | 111 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr111b.ebnf) 10.2-12.2 | ✔ |
| 4.3.1.1 ACCESS MODE Clause (Sequential, Relative, Indexed, Presentation, format 3 `lr111c` | 111 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr111c.ebnf) 10.2-12.2 | ✔ |
| 4.3.1.2 ALTERNATE RECORD KEY Clause (Indexed File) `lr112a` | 112 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr112a.ebnf) 10.2-12.2 | ✔ |
| 4.3.1.3 ASSIGN Clause (Sequential File, Relative File, and Indexed File), format 1 `lr113a` | 113 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr113a.ebnf) 11.1-12.2 | ✔ |
| 4.3.1.3 ASSIGN Clause (Sequential File, Relative File, and Indexed File), format 2 `lr114a` | 114 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr114a.ebnf) 10.2-12.2 | ✔ |
| 4.3.1.4 ASSIGN Clause (Sort-merge and Report Writer) `lr115a` | 115 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr115a.ebnf) 10.2-12.2 | ✔ |
| 4.3.1.5 ASSIGN Clause (Presentation File) `lr115b` | 115 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr115b.ebnf) 10.2-12.2 | ✔ |
| 4.3.1.6 DESTINATION Clause (Presentation File) `lr116a` | 116 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr116a.ebnf) 10.2-12.2 | ✔ |
| 4.3.1.7 END KEY Clause (Presentation File) `lr116b` | 116 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr116b.ebnf) 10.2-12.2 | ✔ |
| 4.3.1.8 FILE STATUS Clause (Sequential File, Relative File, Indexed File, `lr117a` | 117 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr117a.ebnf) 10.2-12.2 | ✔ |
| 4.3.1.9 FORMAT Clause (Sequential File, Presentation File) `lr118a` | 118 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr118a.ebnf) 10.2-12.2 | ✔ |
| 4.3.1.10 GROUP Clause (Sequential File, Presentation File) `lr118b` | 118 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr118b.ebnf) 10.2-12.2 | ✔ |
| 4.3.1.11 LOCK MODE Clause (Sequential File, Relative File, and Indexed File), format 1 `lr119a` | 119 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr119a.ebnf) 10.2-12.2 | ✔ |
| 4.3.1.11 LOCK MODE Clause (Sequential File, Relative File, and Indexed File), format 2 `lr119b` | 119 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr119b.ebnf) 10.2-12.2 | ✔ |
| 4.3.1.12 MESSAGE CLASS Clause (Presentation File) `lr120a` | 120 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr120a.ebnf) 10.2-12.2 | ✔ |
| 4.3.1.13 MESSAGE CODE Clause (Presentation File) `lr121a` | 121 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr121a.ebnf) 10.2-12.2 | ✔ |
| 4.3.1.14 MESSAGE MODE Clause (Presentation File) `lr121b` | 121 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr121b.ebnf) 10.2-12.2 | ✔ |
| 4.3.1.15 MESSAGE OWNER Clause (Presentation File) `lr122a` | 122 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr122a.ebnf) 10.2-12.2 | ✔ |
| 4.3.1.16 MESSAGE SEQUENCE Clause (Presentation File) `lr122b` | 122 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr122b.ebnf) 10.2-12.2 | ✔ |
| 4.3.1.17 ORGANIZATION Clause (Sequential File) `lr123a` | 123 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr123a.ebnf) 10.2-12.2 | ✔ |
| 4.3.1.18 ORGANIZATION Clause (Relative File) `lr123b` | 123 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr123b.ebnf) 10.2-12.2 | ✔ |
| 4.3.1.19 ORGANIZATION Clause (Indexed File) `lr123c` | 123 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr123c.ebnf) 10.2-12.2 | ✔ |
| 4.3.1.20 ORGANIZATION Clause (Presentation File (*) and Report Writer) `lr124a` | 124 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr124a.ebnf) 10.2-12.2 | ✔ |
| 4.3.1.21 PADDING CHARACTER Clause (Sequential File) `lr124b` | 124 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr124b.ebnf) 10.2-12.2 | ✔ |
| 4.3.1.22 PROCESSING CONTROL Clause (Presentation File) `lr124c` | 124 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr124c.ebnf) 10.2-12.2 | ✔ |
| 4.3.1.23 PROCESSING MODE Clause (Presentation File) `lr125a` | 125 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr125a.ebnf) 10.2-12.2 | ✔ |
| 4.3.1.24 PROCESSING TIME Clause (Presentation File) `lr125b` | 125 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr125b.ebnf) 10.2-12.2 | ✔ |
| 4.3.1.25 RECORD DELIMITER Clause (Sequential File) `lr126a` | 126 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr126a.ebnf) 10.2-12.2 | ✔ |
| 4.3.1.26 RECORD KEY Clause (Indexed File) `lr126b` | 126 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr126b.ebnf) 10.2-12.2 | ✔ |
| 4.3.1.27 RESERVE Clause (Sequential File, Relative File, Indexed File, and `lr127a` | 127 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr127a.ebnf) 10.2-12.2 | ✔ |
| 4.3.1.28 SELECT Clause (Sequential File, Relative File, Indexed File, and `lr127b` | 127 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr127b.ebnf) 10.2-12.2 | ✔ |
| 4.3.1.29 SELECT Clause (Sort-merge and Presentation File (*)) `lr128a` | 128 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr128a.ebnf) 10.2-12.2 | ✔ |
| 4.3.1.30 SELECTED FUNCTION Clause (Presentation File) `lr128b` | 128 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr128b.ebnf) 10.2-12.2 | ✔ |
| 4.3.1.31 SESSION CONTROL Clause (Presentation File) `lr128c` | 128 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr128c.ebnf) 10.2-12.2 | ✔ |
| 4.3.1.32 SYMBOLIC DESTINATION Clause (Presentation File) `lr129a` | 129 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr129a.ebnf) 10.2-12.2 | ✔ |
| 4.3.1.33 UNIT CONTROL Clause (Presentation File) `lr130a` | 130 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr130a.ebnf) 10.2-12.2 | ✔ |
| 4.3.2 I-O-Control Paragraph (I-O-CONTROL) `lr130b` | 130 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr130b.ebnf) 10.2-12.2 | ✔ |
| 4.3.2.1 APPLY MULTICONVERSATION-MODE Clause (Presentation File) `lr131a` | 131 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr131a.ebnf) 10.2-12.2 | ✔ |
| 4.3.2.2 APPLY SAVED-AREA Clause (Presentation File) `lr132a` | 132 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr132a.ebnf) 10.2-12.2 | ✔ |
| 4.3.2.3 MULTIPLE FILE TAPE Clause (Sequential File and Report Writer) `lr132b` | 132 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr132b.ebnf) 10.2-12.2 | ✔ |
| 4.3.2.4 RERUN Clause (Sequential File, Relative File and Indexed File) `lr132c` | 132 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr132c.ebnf) 10.2-12.2 | ✔ |
| 4.3.2.5 SAME Clause (Sequential, Relative, Indexed, Sort-merge,, format 1 `lr133a` | 133 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr133a.ebnf) 10.2-12.2 | ✔ |
| 4.3.2.5 SAME Clause (Sequential, Relative, Indexed, Sort-merge,, format 2 `lr133b` | 133 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr133b.ebnf) 10.2-12.2 | ✔ |
| 4.3.2.5 SAME Clause (Sequential, Relative, Indexed, Sort-merge,, format 3 `lr133c` | 133 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr133c.ebnf) 10.2-12.2 | ✔ |

## `c5`

Chapter 5. Data Division, NetCOBOL V12.2 Language Reference (B1WD-3477-04ENZ0)

93 個のうち 93 個を転記済み。

| 構文図 | ページ | 仕様と版 | 厳格モード |
| --- | --- | --- | --- |
| 5.1 Composition of the Data Division `lr135a` | 135 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr135a.ebnf) 11.0-12.2<br>[@10.2-10.5](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr135a@10.2-10.5.ebnf) 10.2-10.5 | ✔ (known: 6) |
| 5.2 File Description Entry, format 1 `lr139a` | 139 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr139a.ebnf) 11.0-12.2<br>[@10.2-10.5](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr139a@10.2-10.5.ebnf) 10.2-10.5 | ✔ |
| 5.2 File Description Entry, format 2 `lr139b` | 139 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr139b.ebnf) 11.0-12.2<br>[@10.2-10.5](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr139b@10.2-10.5.ebnf) 10.2-10.5 | ✔ |
| 5.2 File Description Entry, format 3 `lr140a` | 140 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr140a.ebnf) 11.0-12.2<br>[@10.2-10.5](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr140a@10.2-10.5.ebnf) 10.2-10.5 | ✔ |
| 5.2 File Description Entry, format 4 `lr140b` | 140 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr140b.ebnf) 10.2-12.2 | ✔ |
| 5.2.1 BLOCK CONTAINS Clause (Sequential File, Relative File, `lr140c` | 140 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr140c.ebnf) 10.2-12.2 | ✔ |
| 5.2.2 CODE-SET Clause (Sequential File and Report Writer Module) `lr141a` | 141 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr141a.ebnf) 10.2-12.2 | ✔ |
| 5.2.3 CONTROL RECORDS Clause (Sequential File) `lr141b` | 141 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr141b.ebnf) 10.2-12.2 | ✔ |
| 5.2.4 DATA RECORDS Clause (Sequential File, Relative File, and `lr142a` | 142 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr142a.ebnf) 10.2-12.2 | ✔ |
| 5.2.5 ENCODING Clause (Sequential File, Relative File, Indexed File, `lr142b` | 142 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr142b.ebnf) 11.0-12.2 | ✔ (before: flagged) |
| 5.2.6 EXTERNAL Clause (Sequential File, Relative File, Indexed File, `lr143a` | 143 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr143a.ebnf) 10.2-12.2 | ✔ |
| 5.2.7 GLOBAL Clause (Sequential File, Relative File, Indexed File, `lr143b` | 143 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr143b.ebnf) 10.2-12.2 | ✔ |
| 5.2.8 LABEL RECORDS Clause (Sequential File, Relative File, `lr144a` | 144 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr144a.ebnf) 10.2-12.2 | ✔ |
| 5.2.9 LINAGE Clause (Sequential File) `lr144b` | 144 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr144b.ebnf) 10.2-12.2 | ✔ |
| 5.2.10 RECORD Clause (Sequential File, Relative File, and Indexed, format 1 `lr146a` | 146 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr146a.ebnf) 10.2-12.2 | ✔ |
| 5.2.10 RECORD Clause (Sequential File, Relative File, and Indexed, format 2 `lr146b` | 146 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr146b.ebnf) 10.2-12.2 | ✔ |
| 5.2.10 RECORD Clause (Sequential File, Relative File, and Indexed, format 3 `lr147a` | 147 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr147a.ebnf) 10.2-12.2 | ✔ |
| 5.2.11 RECORD Clause (Presentation File), format 1 `lr149a` | 149 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr149a.ebnf) 10.2-12.2 | ✔ |
| 5.2.11 RECORD Clause (Presentation File), format 2 `lr149b` | 149 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr149b.ebnf) 10.2-12.2 | ✔ |
| 5.2.12 RECORD Clause (Report Writer Module), format 1 `lr149c` | 149 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr149c.ebnf) 10.2-12.2 | ✔ |
| 5.2.12 RECORD Clause (Report Writer Module), format 2 `lr149d` | 149 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr149d.ebnf) 10.2-12.2 | ✔ |
| 5.2.13 REPORT Clause (Report Writer Module) `lr150a` | 150 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr150a.ebnf) 10.2-12.2 | ✔ |
| 5.2.14 VALUE OF Clause (Sequential File, Relative File, Indexed File, `lr150b` | 150 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr150b.ebnf) 10.2-12.2 | ✔ |
| 5.3 Sort-Merge File Description Entry `lr150c` | 150 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr150c.ebnf) 11.0-12.2<br>[@10.2-10.5](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr150c@10.2-10.5.ebnf) 10.2-10.5 | ✔ |
| 5.4 Data Description Entry, format 1 `lr151a` | 151 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr151a.ebnf) 11.0-12.2<br>[@10.2-10.5](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr151a@10.2-10.5.ebnf) 10.2-10.5 | ✔ |
| 5.4 Data Description Entry, format 2 `lr152a` | 152 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr152a.ebnf) 10.2-12.2 | ✔ |
| 5.4 Data Description Entry, format 3 `lr152b` | 152 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr152b.ebnf) 10.2-12.2 | ✔ |
| 5.4.1 BASED ON Clause `lr154a` | 154 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr154a.ebnf) 10.2-12.2 | ✔ |
| 5.4.2 BLANK WHEN ZERO Clause `lr155a` | 155 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr155a.ebnf) 10.2-12.2 | ✔ |
| 5.4.3 CHARACTER TYPE Clause, format 1 `lr155b` | 155 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr155b.ebnf) 10.2-12.2 | ✔ |
| 5.4.3 CHARACTER TYPE Clause, format 2 `lr155c` | 155 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr155c.ebnf) 10.2-12.2 | ✔ |
| 5.4.3 CHARACTER TYPE Clause, format 3 `lr156a` | 156 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr156a.ebnf) 10.2-12.2 | ✔ |
| 5.4.3 CHARACTER TYPE Clause, function-name of format 2 `lr158a` | 158 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr158a.ebnf) 10.2-12.2 | – 文法の規則ではない（語の中） |
| 5.4.4 ENCODING Clause `lr159a` | 159 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr159a.ebnf) 11.0-12.2 | ✔ (before: flagged) |
| 5.4.5 EXTERNAL Clause `lr161a` | 161 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr161a.ebnf) 10.2-12.2 | ✔ |
| 5.4.6 GLOBAL Clause `lr162a` | 162 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr162a.ebnf) 10.2-12.2 | ✔ |
| 5.4.7 JUSTIFIED Clause `lr162b` | 162 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr162b.ebnf) 10.2-12.2 | ✔ |
| 5.4.8 OCCURS Clause, format 1 `lr163a` | 163 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr163a.ebnf) 10.2-12.2 | ✔ |
| 5.4.8 OCCURS Clause, format 2 `lr163b` | 163 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr163b.ebnf) 10.2-12.2 | ✔ |
| 5.4.9 PICTURE Clause `lr165a` | 165 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr165a.ebnf) 10.2-12.2 | ✔ |
| 5.4.10 PRINTING POSITION Clause `lr176a` | 176 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr176a.ebnf) 10.2-12.2 | ✔ |
| 5.4.11 REDEFINES Clause `lr177a` | 177 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr177a.ebnf) 10.2-12.2 | ✔ |
| 5.4.12 RENAMES Clause `lr178a` | 178 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr178a.ebnf) 10.2-12.2 | ✔ |
| 5.4.13 SIGN Clause `lr179a` | 179 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr179a.ebnf) 10.2-12.2 | ✔ |
| 5.4.14 SYNCHRONIZED Clause `lr180a` | 180 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr180a.ebnf) 10.2-12.2 | ✔ |
| 5.4.15 TYPE Clause `lr182a` | 182 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr182a.ebnf) 10.2-12.2 | ✔ |
| 5.4.16 TYPEDEF Clause `lr183a` | 183 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr183a.ebnf) 10.2-12.2 | ✔ |
| 5.4.17 USAGE Clause `lr184a` | 184 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr184a.ebnf) 10.2-12.2 | ✔ |
| 5.4.18 VALUE Clause, format 1 `lr191a` | 191 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr191a.ebnf) 10.2-12.2 | ✔ |
| 5.4.18 VALUE Clause, format 2 `lr191b` | 191 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr191b.ebnf) 10.2-12.2 | ✔ |
| 5.5 Screen Data Description Entry, format 1 `lr193a` | 193 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr193a.ebnf) 10.2-12.2 | ✔ |
| 5.5 Screen Data Description Entry, format 2 `lr194a` | 194 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr194a.ebnf) 10.2-12.2 | ✔ |
| 5.5 Screen Data Description Entry, format 3 `lr194b` | 194 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr194b.ebnf) 10.2-12.2 | ✔ |
| 5.5.1 AUTO Clause `lr196a` | 196 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr196a.ebnf) 10.2-12.2 | ✔ |
| 5.5.2 BACKGROUND-COLOR Clause `lr196b` | 196 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr196b.ebnf) 10.2-12.2 | ✔ |
| 5.5.3 BELL Clause `lr197a` | 197 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr197a.ebnf) 10.2-12.2 | ✔ |
| 5.5.4 BLANK LINE Clause `lr197b` | 197 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr197b.ebnf) 10.2-12.2 | ✔ |
| 5.5.5 BLANK SCREEN Clause `lr197c` | 197 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr197c.ebnf) 10.2-12.2 | ✔ |
| 5.5.6 BLANK WHEN ZERO Clause `lr198a` | 198 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr198a.ebnf) 10.2-12.2 | ✔ |
| 5.5.7 BLINK Clause `lr198b` | 198 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr198b.ebnf) 10.2-12.2 | ✔ |
| 5.5.8 COLUMN NUMBER Clause `lr199a` | 199 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr199a.ebnf) 11.1-12.2<br>[@10.2-11.0](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr199a@10.2-11.0.ebnf) 10.2-11.0 | ✔ |
| 5.5.9 ERASE Clause `lr200a` | 200 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr200a.ebnf) 10.2-12.2 | ✔ |
| 5.5.10 FOREGROUND-COLOR Clause `lr200b` | 200 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr200b.ebnf) 10.2-12.2 | ✔ |
| 5.5.11 FULL Clause `lr201a` | 201 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr201a.ebnf) 10.2-12.2 | ✔ |
| 5.5.12 HIGHLIGHT Clause `lr202a` | 202 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr202a.ebnf) 10.2-12.2 | ✔ |
| 5.5.13 JUSTIFIED Clause `lr202b` | 202 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr202b.ebnf) 10.2-12.2 | ✔ |
| 5.5.14 LINE NUMBER Clause `lr202c` | 202 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr202c.ebnf) 10.2-12.2 | ✔ |
| 5.5.15 LOWLIGHT Clause `lr203a` | 203 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr203a.ebnf) 10.2-12.2 | ✔ |
| 5.5.16 PICTURE Clause `lr203b` | 203 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr203b.ebnf) 10.2-12.2 | ✔ |
| 5.5.17 REQUIRED Clause `lr205a` | 205 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr205a.ebnf) 10.2-12.2 | ✔ |
| 5.5.18 REVERSE-VIDEO Clause `lr205b` | 205 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr205b.ebnf) 10.2-12.2 | ✔ |
| 5.5.19 SECURE Clause `lr206a` | 206 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr206a.ebnf) 10.2-12.2 | ✔ |
| 5.5.20 SIGN Clause `lr206b` | 206 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr206b.ebnf) 10.2-12.2 | ✔ |
| 5.5.21 UNDERLINE Clause `lr206c` | 206 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr206c.ebnf) 10.2-12.2 | ✔ |
| 5.5.22 USAGE Clause `lr206d` | 206 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr206d.ebnf) 10.2-12.2 | ✔ |
| 5.5.23 VALUE Clause `lr207a` | 207 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr207a.ebnf) 10.2-12.2 | ✔ |
| 5.6 Report Description Entry `lr207b` | 207 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr207b.ebnf) 10.2-12.2 | ✔ |
| 5.6.1 CODE Clause `lr209a` | 209 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr209a.ebnf) 10.2-12.2 | ✔ |
| 5.6.2 CONTROL Clause `lr209b` | 209 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr209b.ebnf) 10.2-12.2 | ✔ |
| 5.6.3 PAGE Clause `lr210a` | 210 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr210a.ebnf) 10.2-12.2 | ✔ |
| 5.7 Report Group Description Entry, format 1 `lr212a` | 212 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr212a.ebnf) 10.2-12.2 | ✔ |
| 5.7 Report Group Description Entry, format 2 `lr213a` | 213 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr213a.ebnf) 10.2-12.2 | ✔ |
| 5.7 Report Group Description Entry, format 3 `lr213b` | 213 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr213b.ebnf) 10.2-12.2 | ✔ |
| 5.7.1 COLUMN NUMBER Clause `lr215a` | 215 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr215a.ebnf) 10.2-12.2 | ✔ |
| 5.7.2 GROUP INDICATE Clause `lr215b` | 215 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr215b.ebnf) 10.2-12.2 | ✔ |
| 5.7.3 LINE NUMBER Clause `lr216a` | 216 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr216a.ebnf) 10.2-12.2 | ✔ |
| 5.7.4 NEXT GROUP Clause `lr217a` | 217 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr217a.ebnf) 10.2-12.2 | ✔ |
| 5.7.5 SIGN Clause `lr217b` | 217 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr217b.ebnf) 10.2-12.2 | ✔ |
| 5.7.6 SOURCE Clause `lr218a` | 218 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr218a.ebnf) 10.2-12.2 | ✔ |
| 5.7.7 SUM Clause `lr218b` | 218 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr218b.ebnf) 10.2-12.2 | ✔ |
| 5.7.8 TYPE Clause `lr220a` | 220 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr220a.ebnf) 10.2-12.2 | ✔ |
| 5.7.9 USAGE Clause `lr224a` | 224 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr224a.ebnf) 10.2-12.2 | ✔ |
| 5.7.10 VALUE Clause `lr224b` | 224 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr224b.ebnf) 10.2-12.2 | ✔ |

## `c6`

Chapter 6. Procedure Division, NetCOBOL V12.2 Language Reference (B1WD-3477-04ENZ0)

159 個のうち 159 個を転記済み。

| 構文図 | ページ | 仕様と版 | 厳格モード |
| --- | --- | --- | --- |
| 6.1 Composition of the Procedure Division, format 1 `lr234a` | 234 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr234a.ebnf) 10.2-12.2 | ✔ |
| 6.1 Composition of the Procedure Division, format 2 `lr234b` | 234 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr234b.ebnf) 10.2-12.2 | ✔ |
| 6.1 Composition of the Procedure Division, format 3 `lr234c` | 234 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr234c.ebnf) 10.2-12.2 | ✔ |
| 6.2 Procedure Division Header `lr238a` | 238 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr238a.ebnf) 10.2-12.2 | ✔ |
| 6.3.3.1 Relation Condition `lr244a` | 244 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr244a.ebnf) 12.2<br>[@10.2-11.1](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr244a@10.2-11.1.ebnf) 10.2-11.1 | ✔ |
| 6.3.3.2 Class Condition `lr245a` | 245 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr245a.ebnf) 10.2-12.2 | ✔ |
| 6.3.3.3 Condition-name `lr247a` | 247 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr247a.ebnf) 10.2-12.2 | ✔ |
| 6.3.3.4 Switch-status Condition `lr248a` | 248 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr248a.ebnf) 10.2-12.2 | ✔ |
| 6.3.3.5 Sign Condition `lr248b` | 248 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr248b.ebnf) 10.2-12.2 | ✔ |
| 6.3.3.6 Complex Condition `lr249a` | 249 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr249a.ebnf) 10.2-12.2 | ✔ |
| 6.3.3.6 Complex Condition `lr249b` | 249 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr249b.ebnf) 10.2-12.2 | ✔ |
| 6.3.3.7 Abbreviating a Combined Relation Condition `lr255a` | 255 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr255a.ebnf) 10.2-12.2 | ✔ |
| 6.4.1 ACCEPT Statement (Nucleus), format 1 `lr269a` | 269 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr269a.ebnf) 10.2-12.2 | ✔ |
| 6.4.1 ACCEPT Statement (Nucleus), format 2 `lr269b` | 269 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr269b.ebnf) 10.2-12.2 | ✔ |
| 6.4.2 ACCEPT Statement (Screen Handling) `lr271a` | 271 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr271a.ebnf) 10.2-12.2 | ✔ |
| 6.4.3 ACCEPT Statement (Command Line Arguments and `lr272a` | 272 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr272a.ebnf) 10.2-12.2 | ✔ |
| 6.4.4 ADD Statement (Nucleus), format 1 `lr273a` | 273 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr273a.ebnf) 10.2-12.2 | ✔ |
| 6.4.4 ADD Statement (Nucleus), format 2 `lr273b` | 273 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr273b.ebnf) 10.2-12.2 | ✔ |
| 6.4.4 ADD Statement (Nucleus), format 3 `lr274a` | 274 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr274a.ebnf) 10.2-12.2 | ✔ |
| 6.4.5 ALTER Statement (Nucleus) `lr274b` | 274 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr274b.ebnf) 10.2-12.2 | ✔ |
| 6.4.6 CALL Statement (Inter-program Communication), format 1 `lr275a` | 275 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr275a.ebnf) 10.2-12.2 | ✔ |
| 6.4.6 CALL Statement (Inter-program Communication), format 2 `lr275b` | 275 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr275b.ebnf) 10.2-12.2 | ✔ |
| 6.4.7 CANCEL Statement (Inter-program Communication) `lr280a` | 280 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr280a.ebnf) 10.2-12.2 | ✔ |
| 6.4.8 CLOSE Statement (Sequential, Relative, Indexed, Presentation, format 1 `lr281a` | 281 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr281a.ebnf) 11.1-12.2<br>[@10.2-11.0](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr281a@10.2-11.0.ebnf) 10.2-11.0 | ✔ |
| 6.4.8 CLOSE Statement (Sequential, Relative, Indexed, Presentation, format 2 `lr281b` | 281 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr281b.ebnf) 10.2-12.2 | ✔ |
| 6.4.9 COMPUTE Statement (Nucleus), format 1 `lr284a` | 284 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr284a.ebnf) 11.1-12.2<br>[@10.2-11.0](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr284a@10.2-11.0.ebnf) 10.2-11.0 | ✔ |
| 6.4.9 COMPUTE Statement (Nucleus), format 2 `lr284b` | 284 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr284b.ebnf) 10.2-12.2 | ✔ |
| 6.4.10 CONTINUE Statement (Nucleus) `lr285a` | 285 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr285a.ebnf) 10.2-12.2 | ✔ |
| 6.4.11 DELETE Statement (Relative and Indexed Files) `lr285b` | 285 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr285b.ebnf) 10.2-12.2 | ✔ |
| 6.4.12 DISPLAY Statement (Nucleus) `lr287a` | 287 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr287a.ebnf) 10.2-12.2 | ✔ |
| 6.4.13 DISPLAY Statement (Screen Handling) `lr288a` | 288 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr288a.ebnf) 10.2-12.2 | ✔ |
| 6.4.14 DISPLAY Statement (Command Line Arguments and `lr289a` | 289 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr289a.ebnf) 10.2-12.2 | ✔ |
| 6.4.15 DIVIDE Statement (Nucleus), format 1 `lr290a` | 290 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr290a.ebnf) 10.2-12.2 | ✔ |
| 6.4.15 DIVIDE Statement (Nucleus), format 2 `lr291a` | 291 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr291a.ebnf) 10.2-12.2 | ✔ |
| 6.4.15 DIVIDE Statement (Nucleus), format 3 `lr291b` | 291 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr291b.ebnf) 10.2-12.2 | ✔ |
| 6.4.15 DIVIDE Statement (Nucleus), format 4 `lr291c` | 291 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr291c.ebnf) 10.2-12.2 | ✔ |
| 6.4.15 DIVIDE Statement (Nucleus), format 5 `lr291d` | 291 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr291d.ebnf) 10.2-12.2 | ✔ |
| 6.4.16 ENTRY Statement (Inter-program Communication) `lr293a` | 293 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr293a.ebnf) 10.2-12.2 | ✔ |
| 6.4.17 EVALUATE Statement (Nucleus) `lr294a` | 294 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr294a.ebnf) 10.2-12.2 | ✔ |
| 6.4.18 EXIT Statement (Nucleus), format 1 `lr298a` | 298 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr298a.ebnf) 10.2-12.2 | ✔ |
| 6.4.18 EXIT Statement (Nucleus), format 2 `lr298b` | 298 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr298b.ebnf) 10.2-12.2 | ✔ |
| 6.4.19 EXIT PERFORM Statement (Nucleus) `lr299a` | 299 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr299a.ebnf) 10.2-12.2 | ✔ |
| 6.4.20 EXIT PROGRAM Statement (Inter-program Communication) `lr299b` | 299 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr299b.ebnf) 10.2-12.2 | ✔ |
| 6.4.21 GENERATE Statement (Report writer) `lr300a` | 300 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr300a.ebnf) 10.2-12.2 | ✔ |
| 6.4.22 GO TO Statement (Nucleus), format 1 `lr301a` | 301 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr301a.ebnf) 10.2-12.2 | ✔ |
| 6.4.22 GO TO Statement (Nucleus), format 2 `lr301b` | 301 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr301b.ebnf) 10.2-12.2 | ✔ |
| 6.4.23 IF Statement (Nucleus) `lr302a` | 302 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr302a.ebnf) 10.2-12.2 | ✔ |
| 6.4.24 INITIALIZE Statement (Nucleus) `lr304a` | 304 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr304a.ebnf) 11.0-12.2<br>[@10.2-10.5](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr304a@10.2-10.5.ebnf) 10.2-10.5 | ✔ |
| 6.4.25 INITIATE Statement (Report writer) `lr307a` | 307 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr307a.ebnf) 10.2-12.2 | ✔ |
| 6.4.26 INSPECT Statement, format 1 `lr307b` | 307 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr307b.ebnf) 10.2-12.2 | ✔ |
| 6.4.26 INSPECT Statement, format 2 `lr307c` | 307 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr307c.ebnf) 10.2-12.2 | ✔ |
| 6.4.26 INSPECT Statement, format 3 `lr308a` | 308 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr308a.ebnf) 10.2-12.2 | ✔ |
| 6.4.26 INSPECT Statement, format 4 `lr308b` | 308 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr308b.ebnf) 10.2-12.2 | ✔ |
| 6.4.27 MERGE Statement (Sort-merge) `lr315a` | 315 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr315a.ebnf) 10.2-12.2 | ✔ |
| 6.4.28 MOVE Statement (Nucleus), format 1 `lr320a` | 320 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr320a.ebnf) 10.2-12.2 | ✔ |
| 6.4.28 MOVE Statement (Nucleus), format 2 `lr320b` | 320 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr320b.ebnf) 10.2-12.2 | ✔ |
| 6.4.28 MOVE Statement (Nucleus), format 3 `lr320c` | 320 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr320c.ebnf) 11.0-12.2 | ✔ (before: flagged) |
| 6.4.29 MULTIPLY Statement (Nucleus), format 1 `lr322a` | 322 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr322a.ebnf) 10.2-12.2 | ✔ |
| 6.4.29 MULTIPLY Statement (Nucleus), format 2 `lr322b` | 322 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr322b.ebnf) 10.2-12.2 | ✔ |
| 6.4.30 OPEN Statement (Sequential File, Relative File, Indexed File), format 1 `lr323a` | 323 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr323a.ebnf) 10.2-12.2 | ✔ |
| 6.4.30 OPEN Statement (Sequential File, Relative File, Indexed File), format 2 `lr323b` | 323 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr323b.ebnf) 10.2-12.2 | ✔ |
| 6.4.31 OPEN Statement (Presentation File) `lr327a` | 327 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr327a.ebnf) 10.2-12.2 | ✔ |
| 6.4.32 OPEN Statement (Report Writer) `lr328a` | 328 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr328a.ebnf) 10.2-12.2 | ✔ |
| 6.4.33 PERFORM Statement (Nucleus), format 1 `lr329a` | 329 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr329a.ebnf) 10.2-12.2 | ✔ |
| 6.4.33 PERFORM Statement (Nucleus), format 2 `lr329b` | 329 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr329b.ebnf) 10.2-12.2 | ✔ |
| 6.4.33 PERFORM Statement (Nucleus), format 3 `lr329c` | 329 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr329c.ebnf) 10.2-12.2 | ✔ |
| 6.4.33 PERFORM Statement (Nucleus), format 4 `lr329d` | 329 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr329d.ebnf) 10.2-12.2 | ✔ |
| 6.4.33 PERFORM Statement (Nucleus), format 5 `lr330a` | 330 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr330a.ebnf) 10.2-12.2 | ✔ |
| 6.4.34 READ Statement (Sequential File, Relative File, Indexed File), format 1 `lr338a` | 338 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr338a.ebnf) 10.2-12.2 | ✔ |
| 6.4.34 READ Statement (Sequential File, Relative File, Indexed File), format 2 `lr338b` | 338 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr338b.ebnf) 10.2-12.2 | ✔ |
| 6.4.34 READ Statement (Sequential File, Relative File, Indexed File), format 3 `lr338c` | 338 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr338c.ebnf) 10.2-12.2 | ✔ |
| 6.4.34 READ Statement (Sequential File, Relative File, Indexed File), format 4 `lr338d` | 338 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr338d.ebnf) 10.2-12.2 | ✔ |
| 6.4.35 READ Statement (Presentation File) `lr344a` | 344 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr344a.ebnf) 10.2-12.2 | ✔ |
| 6.4.36 RELEASE Statement (Sort-merge) `lr346a` | 346 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr346a.ebnf) 10.2-12.2 | ✔ |
| 6.4.37 RETURN Statement (Sort-merge) `lr346b` | 346 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr346b.ebnf) 10.2-12.2 | ✔ |
| 6.4.38 REWRITE Statement (Sequential File, Relative File, Indexed, format 1 `lr347a` | 347 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr347a.ebnf) 10.2-12.2 | ✔ |
| 6.4.38 REWRITE Statement (Sequential File, Relative File, Indexed, format 2 `lr347b` | 347 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr347b.ebnf) 10.2-12.2 | ✔ |
| 6.4.39 SEARCH Statement (Nucleus), format 1 `lr351a` | 351 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr351a.ebnf) 10.2-12.2 | ✔ |
| 6.4.39 SEARCH Statement (Nucleus), format 2 `lr351b` | 351 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr351b.ebnf) 10.2-12.2 | ✔ |
| 6.4.40 SET Statement (Nucleus), format 1 `lr355a` | 355 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr355a.ebnf) 10.2-12.2 | ✔ |
| 6.4.40 SET Statement (Nucleus), format 2 `lr355b` | 355 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr355b.ebnf) 10.2-12.2 | ✔ |
| 6.4.40 SET Statement (Nucleus), format 3 `lr355c` | 355 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr355c.ebnf) 10.2-12.2 | ✔ |
| 6.4.40 SET Statement (Nucleus), format 4 `lr356a` | 356 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr356a.ebnf) 10.2-12.2 | ✔ |
| 6.4.41 SORT Statement (Sort-merge) `lr357a` | 357 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr357a.ebnf) 10.2-12.2 | ✔ |
| 6.4.42 START Statement (Relative File) `lr362a` | 362 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr362a.ebnf) 10.2-12.2 | ✔ |
| 6.4.43 START Statement (Indexed File), format 1 `lr363a` | 363 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr363a.ebnf) 10.2-12.2 | ✔ |
| 6.4.43 START Statement (Indexed File), format 2 `lr363b` | 363 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr363b.ebnf) 10.2-12.2 | ✔ |
| 6.4.43 START Statement (Indexed File), format 3 `lr364a` | 364 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr364a.ebnf) 10.2-12.2 | ✔ |
| 6.4.44 STOP Statement (Nucleus) `lr368a` | 368 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr368a.ebnf) 10.2-12.2 | ✔ |
| 6.4.45 STRING Statement (Nucleus), format 1 `lr368b` | 368 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr368b.ebnf) 10.2-12.2 | ✔ |
| 6.4.45 STRING Statement (Nucleus), format 2 `lr369a` | 369 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr369a.ebnf) 10.2-12.2 | ✔ |
| 6.4.46 SUBTRACT Statement (Nucleus), format 1 `lr374a` | 374 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr374a.ebnf) 10.2-12.2 | ✔ |
| 6.4.46 SUBTRACT Statement (Nucleus), format 2 `lr374b` | 374 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr374b.ebnf) 10.2-12.2 | ✔ |
| 6.4.46 SUBTRACT Statement (Nucleus), format 3 `lr375a` | 375 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr375a.ebnf) 10.2-12.2 | ✔ |
| 6.4.47 SUPPRESS Statement (Report Writer) `lr376a` | 376 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr376a.ebnf) 10.2-12.2 | ✔ |
| 6.4.48 TERMINATE Statement (Report Writer) `lr376b` | 376 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr376b.ebnf) 10.2-12.2 | ✔ |
| 6.4.49 UNLOCK Statement (Sequential File, Relative File, Indexed `lr377a` | 377 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr377a.ebnf) 10.2-12.2 | ✔ |
| 6.4.50 UNSTRING Statement (Nucleus), format 1 `lr377b` | 377 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr377b.ebnf) 10.2-12.2 | ✔ |
| 6.4.50 UNSTRING Statement (Nucleus), format 2 `lr378a` | 378 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr378a.ebnf) 10.2-12.2 | ✔ |
| 6.4.51 USE Statement (Sequential, Relative, Indexed, Presentation, format 1 `lr386a` | 386 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr386a.ebnf) 10.2-12.2 | ✔ |
| 6.4.51 USE Statement (Sequential, Relative, Indexed, Presentation, format 2 `lr387a` | 387 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr387a.ebnf) 10.2-12.2 | ✔ |
| 6.4.51 USE Statement (Sequential, Relative, Indexed, Presentation, format 3 `lr387b` | 387 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr387b.ebnf) 10.2-12.2 | ✔ |
| 6.4.52 USE BEFORE REPORTING Statement (Report Writer) `lr388a` | 388 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr388a.ebnf) 10.2-12.2 | ✔ |
| 6.4.53 USE FOR DEAD-LOCK Statement `lr389a` | 389 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr389a.ebnf) 10.2-12.2 | ✔ |
| 6.4.54 WRITE Statement (Sequential File) `lr390a` | 390 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr390a.ebnf) 10.2-12.2 | ✔ |
| 6.4.55 WRITE Statement (Relative and Indexed Files) `lr395a` | 395 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr395a.ebnf) 10.2-12.2 | ✔ |
| 6.4.56 WRITE Statement (Presentation File) `lr398a` | 398 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr398a.ebnf) 10.2-12.2 | ✔ |
| 6.5.1 Function Call Format `lr399a` | 399 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr399a.ebnf) 10.2-12.2 | ✔ (known: 2) |
| 6.6.1 ACOS Function `lr401a` | 401 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr401a.ebnf) 10.2-12.2 | ✔ |
| 6.6.2 ADDR Function `lr401b` | 401 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr401b.ebnf) 10.2-12.2 | ✔ |
| 6.6.3 ANNUITY Function `lr402a` | 402 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr402a.ebnf) 10.2-12.2 | ✔ |
| 6.6.4 ASIN Function `lr403a` | 403 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr403a.ebnf) 10.2-12.2 | ✔ |
| 6.6.5 ATAN Function `lr403b` | 403 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr403b.ebnf) 10.2-12.2 | ✔ |
| 6.6.6 CAST-ALPHANUMERIC Function `lr403c` | 403 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr403c.ebnf) 10.2-12.2 | ✔ |
| 6.6.7 CHAR Function `lr404a` | 404 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr404a.ebnf) 10.2-12.2 | ✔ |
| 6.6.8 COS Function `lr404b` | 404 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr404b.ebnf) 10.2-12.2 | ✔ |
| 6.6.9 CURRENT-DATE Function `lr405a` | 405 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr405a.ebnf) 10.2-12.2 | ✔ |
| 6.6.10 DATE-OF-INTEGER Function `lr406a` | 406 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr406a.ebnf) 10.2-12.2 | ✔ |
| 6.6.11 DAY-OF-INTEGER Function `lr406b` | 406 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr406b.ebnf) 10.2-12.2 | ✔ |
| 6.6.12 DISPLAY-OF Function `lr406c` | 406 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr406c.ebnf) 10.2-12.2 | ✔ |
| 6.6.13 FACTORIAL Function `lr407a` | 407 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr407a.ebnf) 10.2-12.2 | ✔ |
| 6.6.14 INTEGER Function `lr408a` | 408 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr408a.ebnf) 10.2-12.2 | ✔ |
| 6.6.15 INTEGER-OF-DATE Function `lr408b` | 408 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr408b.ebnf) 10.2-12.2 | ✔ |
| 6.6.16 INTEGER-OF-DAY Function `lr409a` | 409 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr409a.ebnf) 10.2-12.2 | ✔ |
| 6.6.17 INTEGER-PART Function `lr409b` | 409 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr409b.ebnf) 10.2-12.2 | ✔ |
| 6.6.18 LENG Function `lr410a` | 410 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr410a.ebnf) 10.2-12.2 | ✔ |
| 6.6.19 LENGTH Function `lr410b` | 410 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr410b.ebnf) 10.2-12.2 | ✔ |
| 6.6.20 LOG Function `lr411a` | 411 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr411a.ebnf) 10.2-12.2 | ✔ |
| 6.6.21 LOG10 Function `lr412a` | 412 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr412a.ebnf) 10.2-12.2 | ✔ |
| 6.6.22 LOWER-CASE Function `lr412b` | 412 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr412b.ebnf) 10.2-12.2 | ✔ |
| 6.6.23 MAX Function `lr413a` | 413 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr413a.ebnf) 10.2-12.2 | ✔ |
| 6.6.24 MEAN Function `lr413b` | 413 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr413b.ebnf) 10.2-12.2 | ✔ |
| 6.6.25 MEDIAN Function `lr413c` | 413 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr413c.ebnf) 10.2-12.2 | ✔ |
| 6.6.26 MIDRANGE Function `lr414a` | 414 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr414a.ebnf) 10.2-12.2 | ✔ |
| 6.6.27 MIN Function `lr414b` | 414 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr414b.ebnf) 10.2-12.2 | ✔ |
| 6.6.28 MOD Function `lr415a` | 415 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr415a.ebnf) 10.2-12.2 | ✔ |
| 6.6.29 NATIONAL Function `lr415b` | 415 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr415b.ebnf) 10.2-12.2 | ✔ |
| 6.6.30 NATIONAL-OF Function `lr416a` | 416 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr416a.ebnf) 10.2-12.2 | ✔ |
| 6.6.31 NUMVAL Function `lr417a` | 417 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr417a.ebnf) 10.2-12.2 | ✔ |
| 6.6.32 NUMVAL-C Function `lr417b` | 417 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr417b.ebnf) 10.2-12.2 | ✔ |
| 6.6.33 ORD Function `lr418a` | 418 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr418a.ebnf) 10.2-12.2 | ✔ |
| 6.6.34 ORD-MAX Function `lr419a` | 419 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr419a.ebnf) 10.2-12.2 | ✔ |
| 6.6.35 ORD-MIN Function `lr419b` | 419 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr419b.ebnf) 10.2-12.2 | ✔ |
| 6.6.36 PRESENT-VALUE Function `lr420a` | 420 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr420a.ebnf) 10.2-12.2 | ✔ |
| 6.6.37 RANDOM Function `lr420b` | 420 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr420b.ebnf) 10.2-12.2 | ✔ |
| 6.6.38 RANGE Function `lr421a` | 421 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr421a.ebnf) 10.2-12.2 | ✔ |
| 6.6.39 REM Function `lr421b` | 421 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr421b.ebnf) 10.2-12.2 | ✔ |
| 6.6.40 REVERSE Function `lr422a` | 422 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr422a.ebnf) 10.2-12.2 | ✔ |
| 6.6.41 SIN Function `lr422b` | 422 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr422b.ebnf) 10.2-12.2 | ✔ |
| 6.6.42 SQRT Function `lr423a` | 423 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr423a.ebnf) 10.2-12.2 | ✔ |
| 6.6.43 STANDARD-DEVIATION Function `lr423b` | 423 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr423b.ebnf) 10.2-12.2 | ✔ |
| 6.6.44 STORED-CHAR-LENGTH Function `lr425a` | 425 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr425a.ebnf) 10.2-12.2 | ✔ |
| 6.6.45 SUM Function `lr425b` | 425 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr425b.ebnf) 10.2-12.2 | ✔ |
| 6.6.46 TAN Function `lr425c` | 425 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr425c.ebnf) 10.2-12.2 | ✔ |
| 6.6.47 UCS2-OF Function `lr425d` | 425 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr425d.ebnf) 10.2-12.2 | ✔ |
| 6.6.48 UPPER-CASE Function `lr426a` | 426 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr426a.ebnf) 10.2-12.2 | ✔ |
| 6.6.49 UTF8-OF Function `lr426b` | 426 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr426b.ebnf) 10.2-12.2 | ✔ |
| 6.6.50 VARIANCE Function `lr427a` | 427 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr427a.ebnf) 10.2-12.2 | ✔ |
| 6.6.51 WHEN-COMPLIED Function `lr427b` | 427 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr427b.ebnf) 10.2-12.2 | ✔ |

## `c7`

Chapter 7. Source Text Manipulation, NetCOBOL V12.2 Language Reference (B1WD-3477-04ENZ0)

5 個のうち 5 個を転記済み。

| 構文図 | ページ | 仕様と版 | 厳格モード |
| --- | --- | --- | --- |
| 7.1 COPY Statement, format 1 `lr429a` | 429 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr429a.ebnf) 10.2-12.2 | ✔ |
| 7.1 COPY Statement, format 2 `lr430a` | 430 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr430a.ebnf) 10.2-12.2 | ✔ |
| 7.1 COPY Statement, format 3 `lr430b` | 430 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr430b.ebnf) 11.0-12.2<br>[@10.2-10.5](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr430b@10.2-10.5.ebnf) 10.2-10.5 | ✔ |
| 7.2 REPLACE Statement, format 1 `lr434a` | 434 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr434a.ebnf) 10.2-12.2 | ✔ |
| 7.2 REPLACE Statement, format 2 `lr434b` | 434 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr434b.ebnf) 10.2-12.2 | ✔ |

## `c8`

Chapter 8. Database (SQL), NetCOBOL V12.2 Language Reference (B1WD-3477-04ENZ0)

58 個のうち 58 個を転記済み。

| 構文図 | ページ | 仕様と版 | 厳格モード |
| --- | --- | --- | --- |
| 8.2.1 Embedded SQL Declare Section `lr438a` | 438 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr438a.ebnf) 10.2-12.2 | ✔ |
| 8.2.2 Host Variable Definitions `lr438b` | 438 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr438b.ebnf) 10.2-12.2 | ✔ |
| 8.2.6 SQLERRD, format 1 `lr442a` | 442 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr442a.ebnf) 10.2-12.2 | ✔ |
| 8.2.6 SQLERRD, format 2 `lr442b` | 442 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr442b.ebnf) 10.2-12.2 | ✔ |
| 8.3.2.1 Numeric Literal `lr443a` | 443 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr443a.ebnf) 10.2-12.2 | – 文法の規則ではない（語の中） |
| 8.3.2.2 Character String Literal `lr444a` | 444 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr444a.ebnf) 10.2-12.2 | ✔ |
| 8.3.2.3 National Character String Literal `lr445a` | 445 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr445a.ebnf) 10.2-12.2 | ✔ |
| 8.3.3 Token `lr445b` | 445 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr445b.ebnf) 10.2-12.2 | – 文法の規則ではない（語の中） |
| 8.3.5 Value Specification and Target Specification `lr447a` | 447 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr447a.ebnf) 10.2-12.2 | ✔ |
| 8.3.7 Set Function Specification, format 1 `lr449a` | 449 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr449a.ebnf) 10.2-12.2 | ✔ |
| 8.3.7 Set Function Specification, format 2 `lr449b` | 449 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr449b.ebnf) 10.2-12.2 | ✔ |
| 8.3.7 Set Function Specification, format 3 `lr449c` | 449 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr449c.ebnf) 10.2-12.2 | ✔ |
| 8.3.8 Value Expression `lr449d` | 449 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr449d.ebnf) 10.2-12.2 | ✔ |
| 8.3.9.1 Comparison Predicate `lr450a` | 450 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr450a.ebnf) 10.2-12.2 | ✔ |
| 8.3.9.2 BETWEEN Predicate `lr451a` | 451 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr451a.ebnf) 10.2-12.2 | ✔ |
| 8.3.9.3 IN Predicate `lr451b` | 451 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr451b.ebnf) 10.2-12.2 | ✔ |
| 8.3.9.4 LIKE Predicate `lr452a` | 452 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr452a.ebnf) 10.2-12.2 | ✔ |
| 8.3.9.5 NULL Predicate `lr452b` | 452 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr452b.ebnf) 10.2-12.2 | ✔ |
| 8.3.9.6 Quantified Predicate `lr453a` | 453 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr453a.ebnf) 10.2-12.2 | ✔ |
| 8.3.9.7 EXISTS Predicate `lr453b` | 453 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr453b.ebnf) 10.2-12.2 | ✔ |
| 8.3.10 Search Condition `lr453c` | 453 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr453c.ebnf) 10.2-12.2 | ✔ |
| 8.3.11 Table Expression `lr453d` | 453 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr453d.ebnf) 10.2-12.2 | ✔ |
| 8.3.11.1 FROM Clause `lr454a` | 454 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr454a.ebnf) 10.2-12.2 | ✔ |
| 8.3.11.2 WHERE Clause `lr454b` | 454 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr454b.ebnf) 10.2-12.2 | ✔ |
| 8.3.11.3 GROUP BY Clause `lr454c` | 454 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr454c.ebnf) 10.2-12.2 | ✔ |
| 8.3.11.4 HAVING Clause `lr454d` | 454 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr454d.ebnf) 10.2-12.2 | ✔ |
| 8.3.12 Query Specification `lr455a` | 455 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr455a.ebnf) 10.2-12.2 | ✔ |
| 8.3.13 Query Expression `lr455b` | 455 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr455b.ebnf) 10.2-12.2 | ✔ |
| 8.3.14 Subquery `lr455c` | 455 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr455c.ebnf) 10.2-12.2 | ✔ |
| 8.3.15 FOR Clause `lr456a` | 456 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr456a.ebnf) 10.2-12.2 | ✔ |
| 8.4 Embedded Exception Declaration `lr456b` | 456 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr456b.ebnf) 10.2-12.2 | ✔ |
| 8.5.1 SELECT Statement `lr457a` | 457 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr457a.ebnf) 10.2-12.2 | ✔ |
| 8.5.2 DELETE Statement (Searched) `lr458a` | 458 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr458a.ebnf) 10.2-12.2 | ✔ |
| 8.5.3 INSERT Statement `lr458b` | 458 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr458b.ebnf) 10.2-12.2 | ✔ |
| 8.5.4 UPDATE Statement (Searched) `lr459a` | 459 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr459a.ebnf) 10.2-12.2 | ✔ |
| 8.6.1 Declare Cursor `lr460a` | 460 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr460a.ebnf) 10.2-12.2 | ✔ |
| 8.6.2 OPEN Statement `lr461a` | 461 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr461a.ebnf) 10.2-12.2 | ✔ |
| 8.6.3 CLOSE Statement `lr462a` | 462 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr462a.ebnf) 10.2-12.2 | ✔ |
| 8.6.4 FETCH Statement `lr462b` | 462 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr462b.ebnf) 11.0-12.2<br>[@10.2-10.5](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr462b@10.2-10.5.ebnf) 10.2-10.5 | ✔ (known: 2) |
| 8.6.5 DELETE Statement (Positioned) `lr463a` | 463 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr463a.ebnf) 10.2-12.2 | ✔ |
| 8.6.6 UPDATE Statement (Positioned) `lr463b` | 463 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr463b.ebnf) 10.2-12.2 | ✔ |
| 8.7.1 INTO Clause / USING Clause `lr464a` | 464 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr464a.ebnf) 10.2-12.2 | ✔ |
| 8.7.2 PREPARE Statement `lr464b` | 464 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr464b.ebnf) 10.2-12.2 | ✔ |
| 8.7.3 EXECUTE Statement, format 1 `lr465a` | 465 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr465a.ebnf) 10.2-12.2 | ✔ |
| 8.7.3 EXECUTE Statement, format 2 `lr465b` | 465 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr465b.ebnf) 10.2-12.2 | ✔ |
| 8.7.4 EXECUTE IMMEDIATE Statement `lr466a` | 466 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr466a.ebnf) 10.2-12.2 | ✔ |
| 8.7.6 Dynamic Declare Cursor `lr467a` | 467 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr467a.ebnf) 10.2-12.2 | ✔ |
| 8.7.7 Dynamic OPEN Statement `lr467b` | 467 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr467b.ebnf) 10.2-12.2 | ✔ |
| 8.7.8 Dynamic CLOSE Statement `lr468a` | 468 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr468a.ebnf) 10.2-12.2 | ✔ |
| 8.7.9 Dynamic FETCH Statement `lr468b` | 468 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr468b.ebnf) 10.2-12.2 | ✔ |
| 8.7.10 Dynamic DELETE Statement (Positioned) `lr469a` | 469 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr469a.ebnf) 10.2-12.2 | ✔ |
| 8.7.11 Dynamic UPDATE Statement (Positioned) `lr469b` | 469 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr469b.ebnf) 10.2-12.2 | ✔ |
| 8.8.1 COMMIT Statement `lr470a` | 470 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr470a.ebnf) 10.2-12.2 | ✔ |
| 8.8.2 ROLLBACK Statement `lr470b` | 470 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr470b.ebnf) 10.2-12.2 | ✔ |
| 8.9.1 CONNECT Statement `lr470c` | 470 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr470c.ebnf) 10.2-12.2 | ✔ |
| 8.9.2 SET CONNECTION Statement `lr471a` | 471 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr471a.ebnf) 10.2-12.2 | ✔ |
| 8.9.3 DISCONNECT Statement `lr472a` | 472 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr472a.ebnf) 10.2-12.2 | ✔ |
| 8.10.1 The CALL Statement `lr472b` | 472 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr472b.ebnf) 10.2-12.2 | ✔ |

## `c9`

Chapter 9. Communication Database, NetCOBOL V12.2 Language Reference (B1WD-3477-04ENZ0)

6 個のうち 6 個を転記済み。

| 構文図 | ページ | 仕様と版 | 厳格モード |
| --- | --- | --- | --- |
| 9.1.7.1 Character String Literal `lr475a` | 475 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr475a.ebnf) 10.2-12.2 | – 文法の規則ではない（語の中） |
| 9.1.7.2 National Character String Literal `lr476a` | 476 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr476a.ebnf) 10.2-12.2 | – 文法の規則ではない（語の中） |
| 9.1.7.3 Exact Numeric Literal `lr476b` | 476 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr476b.ebnf) 10.2-12.2 | – 文法の規則ではない（語の中） |
| 9.1.7.4 Approximate Literal `lr476c` | 476 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr476c.ebnf) 10.2-12.2 | – 文法の規則ではない（語の中） |
| 9.3.1.1 Embedded DCSQL Declare Section `lr478a` | 478 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr478a.ebnf) 10.2-12.2 | ✔ |
| 9.3.1.2 Host Variable Definitions `lr478b` | 478 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/fujitsu/lr478b.ebnf) 10.2-12.2 | ✔ |

## `cF`

Appendix F. Control Record Formats, NetCOBOL V12.2 Language Reference (B1WD-3477-04ENZ0)

0 個のうち 0 個を転記済み。

| 構文図 | ページ | 仕様と版 | 厳格モード |
| --- | --- | --- | --- |
| F.1 I Control Record, format 1 `lr704a` | 704 | – | – 構文ではない |
| F.1 I Control Record, format 2 `lr704b` | 704 | – | – 構文ではない |

`crates/cobaltite-parser/tests/diagrams.rs` のテスト `syntax_diagram_overview_is_current` が作ります。手で編集しないでください： `COBALTITE_WRITE_OVERVIEW=1 cargo test -p cobaltite-parser --test diagrams syntax_diagram_overview`.
