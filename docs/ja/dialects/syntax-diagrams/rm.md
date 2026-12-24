# 構文図: RM/COBOL

最新版の構文図 335 個のうち 335 個を転記済みで、仕様は 328 個です（`crates/cobaltite-parser/tests/diagrams/rm/`）。版：12。

「厳格モード」の列：✔ テストで確認。`known:` 文法がわざと別に扱う文の数（理由はそれぞれ仕様にあります）。`before:` 図の最初の版より前のレベルがその構文をどう扱うか。✘ 未転記。– 確かめる構文がない。版は仕様ファイルごとの版です。

部：

- `c1`: Chapter 1: Language Structure, RM/COBOL Language Reference Manual, second edition (25/25)
- `c2`: Chapter 2: Identification Division, RM/COBOL Language Reference Manual, second edition (5/5)
- `c3`: Chapter 3: Environment Division, RM/COBOL Language Reference Manual, second edition (39/39)
- `c4`: Chapter 4: Data Division, RM/COBOL Language Reference Manual, second edition (82/82)
- `c5`: Chapter 5: Procedure Division, RM/COBOL Language Reference Manual, second edition (15/15)
- `c6`: Chapter 6: Procedure Division Statements, RM/COBOL Language Reference Manual, second edition (169/169)

## `c1`

Chapter 1: Language Structure, RM/COBOL Language Reference Manual, second edition

25 個のうち 25 個を転記済み。

| 構文図 | ページ | 仕様と版 | 厳格モード |
| --- | --- | --- | --- |
| ADDRESS special register `rm14a` | 14 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm14a.ebnf) 12 | ✔ |
| COUNT special register `rm14b` | 14 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm14b.ebnf) 12 | ✔ |
| COUNT-MAX special register `rm14c` | 14 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm14c.ebnf) 12 | ✔ |
| COUNT-MIN special register `rm14d` | 14 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm14d.ebnf) 12 | ✔ |
| HIGHEST-VALUE special register `rm15a` | 15 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm15a.ebnf) 12 | ✔ |
| INITIAL-VALUE special register `rm16a` | 16 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm16a.ebnf) 12 | ✔ |
| LENGTH special register `rm17a` | 17 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm17a.ebnf) 12 | ✔ |
| LINAGE-COUNTER special register `rm17b` | 17 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm17b.ebnf) 12 | ✔ |
| LOWEST-VALUE special register `rm17c` | 17 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm17c.ebnf) 12 | ✔ |
| MAX-VALUE special register `rm19a` | 19 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm19a.ebnf) 12 | ✔ |
| MIN-VALUE special register `rm20a` | 20 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm20a.ebnf) 12 | ✔ |
| PROCEDURE-NAME special register `rm21a` | 21 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm21a.ebnf) 12 | ✔ |
| PROGRAM-ID special register `rm21b` | 21 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm21b.ebnf) 12 | ✔ |
| RETURN-CODE special register `rm21c` | 21 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm21c.ebnf) 12 | ✔ |
| WHEN-COMPILED special register `rm22a` | 22 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm22a.ebnf) 12 | ✔ |
| figurative constant ALL literal `rm26a` | 26 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm26a.ebnf) 12 | ✔ |
| figurative constant of a symbolic character `rm26b` | 26 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm26b.ebnf) 12 | ✔ |
| Figure 1: Source Format `rm28f1` | 28 | – | – 構文ではない |
| Figure 2: Example of Traditional Source Format `rm29f2` | 29 | – | – 構文ではない |
| Source Program General Format `rm36a` | 36 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm36a.ebnf) 12 | ✔ (known: 1) |
| End Program Header `rm43a` | 43 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm43a.ebnf) 12 | ✔ |
| COPY Statement `rm44a` | 44 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm44a.ebnf) 12 | ✔ |
| REPLACE Statement, format 1 `rm48a` | 48 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm48a.ebnf) 12 | ✔ |
| REPLACE Statement, format 2 `rm48b` | 48 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm48b.ebnf) 12 | ✔ |
| IMP MARGIN-R directive `rm50a` | 50 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm50a.ebnf) 12 | ✔ |
| LISTING directive `rm51a` | 51 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm51a.ebnf) 12 | ✔ |
| PAGE directive `rm51b` | 51 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm51b.ebnf) 12 | ✔ |

## `c2`

Chapter 2: Identification Division, RM/COBOL Language Reference Manual, second edition

5 個のうち 5 個を転記済み。

| 構文図 | ページ | 仕様と版 | 厳格モード |
| --- | --- | --- | --- |
| Identification Division Structure `rm53a` | 53 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm53a.ebnf) 12 | ✔ |
| Program Identification, the division header `rm54a` | 54 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm54a.ebnf) 12 | ✔ |
| PROGRAM-ID Paragraph `rm54b` | 54 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm54b.ebnf) 12 | ✔ |
| AUTHOR, INSTALLATION, DATE-WRITTEN, SECURITY, and REMARKS Paragraphs `rm55a` | 55 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm55a.ebnf) 12 | ✔ |
| DATE-COMPILED Paragraph `rm55b` | 55 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm55b.ebnf) 12 | ✔ |

## `c3`

Chapter 3: Environment Division, RM/COBOL Language Reference Manual, second edition

39 個のうち 39 個を転記済み。

| 構文図 | ページ | 仕様と版 | 厳格モード |
| --- | --- | --- | --- |
| Environment Division Structure `rm58a` | 58 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm58a.ebnf) 12 | ✔ |
| Environment Division Structure, continued `rm59a` | 59 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm58a.ebnf) 12 | ✔ |
| Environment Division Structure, continued `rm60a` | 60 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm58a.ebnf) 12 | ✔ |
| SOURCE-COMPUTER Paragraph `rm61a` | 61 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm61a.ebnf) 12 | ✔ |
| OBJECT-COMPUTER Paragraph `rm62a` | 62 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm62a.ebnf) 12 | ✔ |
| SPECIAL-NAMES Paragraph `rm63a` | 63 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm63a.ebnf) 12 | ✔ |
| SPECIAL-NAMES Paragraph, continued `rm64a` | 64 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm63a.ebnf) 12 | ✔ |
| ALPHABET Clause `rm64b` | 64 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm64b.ebnf) 12 | ✔ |
| ALPHABET Clause, literals `rm67a` | 67 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm67a.ebnf) 12 | ✔ |
| CLASS Clause `rm68a` | 68 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm68a.ebnf) 12 | ✔ |
| CONSOLE IS CRT Clause `rm69a` | 69 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm69a.ebnf) 12 | ✔ |
| CRT STATUS Clause `rm69b` | 69 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm69b.ebnf) 12 | ✔ |
| CURRENCY SIGN Clause `rm70a` | 70 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm70a.ebnf) 12 | ✔ |
| CURSOR Clause `rm70b` | 70 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm70b.ebnf) 12 | ✔ |
| DECIMAL-POINT Clause `rm71a` | 71 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm71a.ebnf) 12 | ✔ |
| Mnemonic-Name Clause `rm71b` | 71 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm71b.ebnf) 12 | ✔ |
| NUMERIC SIGN Clause `rm72a` | 72 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm72a.ebnf) 12 | ✔ |
| SYMBOLIC CHARACTERS Clause `rm73a` | 73 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm73a.ebnf) 12 | ✔ |
| Input-Output Section `rm74a` | 74 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm74a.ebnf) 12 | ✔ |
| File Control Entry `rm75a` | 75 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm75a.ebnf) 12 | ✔ |
| File Control Entry, continued `rm76a` | 76 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm75a.ebnf) 12 | ✔ |
| SELECT Clause `rm76b` | 76 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm76b.ebnf) 12 | ✔ |
| ACCESS MODE Clause `rm77a` | 77 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm77a.ebnf) 12 | ✔ |
| ASSIGN Clause `rm79a` | 79 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm79a.ebnf) 12 | ✔ |
| CODE-SET Clause `rm80a` | 80 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm80a.ebnf) 12 | ✔ |
| COLLATING SEQUENCE Clause `rm81a` | 81 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm81a.ebnf) 12 | ✔ |
| FILE STATUS Clause `rm81b` | 81 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm81b.ebnf) 12 | ✔ |
| LOCK MODE Clause `rm82a` | 82 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm82a.ebnf) 12 | ✔ |
| ORGANIZATION Clause `rm83a` | 83 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm83a.ebnf) 12 | ✔ |
| PADDING CHARACTER Clause `rm84a` | 84 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm84a.ebnf) 12 | ✔ |
| RECORD DELIMITER Clause `rm84b` | 84 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm84b.ebnf) 12 | ✔ |
| RECORD KEY Clause `rm85a` | 85 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm85a.ebnf) 12 | ✔ |
| ALTERNATE RECORD KEY Clause `rm85b` | 85 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm85b.ebnf) 12 | ✔ |
| RESERVE Clause `rm87a` | 87 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm87a.ebnf) 12 | ✔ |
| Sort-Merge File Control Entry `rm87b` | 87 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm87b.ebnf) 12 | ✔ |
| I-O-CONTROL Paragraph `rm88a` | 88 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm88a.ebnf) 12 | ✔ |
| RERUN Clause `rm89a` | 89 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm89a.ebnf) 12 | ✔ |
| SAME Clause `rm90a` | 90 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm90a.ebnf) 12 | ✔ |
| MULTIPLE FILE TAPE Clause `rm91a` | 91 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm91a.ebnf) 12 | ✔ |

## `c4`

Chapter 4: Data Division, RM/COBOL Language Reference Manual, second edition

82 個のうち 82 個を転記済み。

| 構文図 | ページ | 仕様と版 | 厳格モード |
| --- | --- | --- | --- |
| Data Division Structure `rm95a` | 95 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm95a.ebnf) 12 | ✔ |
| File Section `rm96a` | 96 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm96a.ebnf) 12 | ✔ |
| File Description Entry `rm96b` | 96 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm96b.ebnf) 12 | ✔ |
| File Description Entry, continued `rm97a` | 97 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm96b.ebnf) 12 | ✔ |
| Sort-Merge File Description Entry `rm97b` | 97 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm97b.ebnf) 12 | ✔ |
| BLOCK CONTAINS Clause `rm98a` | 98 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm98a.ebnf) 12 | ✔ |
| CODE-SET Clause `rm99a` | 99 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm99a.ebnf) 12 | ✔ |
| DATA RECORDS Clause `rm99b` | 99 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm99b.ebnf) 12 | ✔ |
| EXTERNAL Clause `rm100a` | 100 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm100a.ebnf) 12 | ✔ |
| GLOBAL Clause `rm100b` | 100 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm100b.ebnf) 12 | ✔ |
| LABEL RECORDS Clause `rm100c` | 100 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm100c.ebnf) 12 | ✔ |
| LINAGE Clause `rm101a` | 101 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm101a.ebnf) 12 | ✔ |
| Figure 3: Logical Page Layout for a General LINAGE Clause `rm104f3` | 104 | – | – 構文ではない |
| RECORD Clause `rm105a` | 105 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm105a.ebnf) 12 | ✔ |
| Figure 4: Logical Page Layout for a Specific LINAGE Clause `rm105f4` | 105 | – | – 構文ではない |
| VALUE OF Clause `rm107a` | 107 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm107a.ebnf) 12 | ✔ |
| Working-Storage Section `rm108a` | 108 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm108a.ebnf) 12 | ✔ |
| Linkage Section `rm108b` | 108 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm108b.ebnf) 12 | ✔ |
| Communication Section `rm110a` | 110 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm110a.ebnf) 12 | ✔ |
| Screen Section `rm111a` | 111 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm111a.ebnf) 12 | ✔ |
| Record Description Entry `rm112a` | 112 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm112a.ebnf) 12 | ✔ |
| 77-Level Description Entry `rm113a` | 113 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm113a.ebnf) 12 | ✔ |
| Data Description Entry, Format 1: Data-Name Full Declaration `rm113b` | 113 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm113b.ebnf) 12 | ✔ |
| Data Description Entry, Format 1, continued `rm114a` | 114 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm113b.ebnf) 12 | ✔ |
| Data Description Entry, Format 2: Data-Name Renames `rm115a` | 115 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm115a.ebnf) 12 | ✔ |
| Data Description Entry, Format 3: Condition-Name Declaration `rm115b` | 115 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm115b.ebnf) 12 | ✔ |
| Data Description Entry, Format 4: Constant-Name Declaration `rm115c` | 115 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm115c.ebnf) 12 | ✔ |
| BLANK WHEN ZERO Clause `rm117a` | 117 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm117a.ebnf) 12 | ✔ |
| EXTERNAL Clause `rm117b` | 117 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm117b.ebnf) 12 | ✔ |
| GLOBAL Clause `rm118a` | 118 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm118a.ebnf) 12 | ✔ |
| JUSTIFIED Clause `rm119a` | 119 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm119a.ebnf) 12 | ✔ |
| OCCURS Clause, Format 1: Fixed Occurrences `rm120a` | 120 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm120a.ebnf) 12 | ✔ |
| OCCURS Clause, Format 2: Variable Occurrences `rm120b` | 120 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm120b.ebnf) 12 | ✔ |
| PICTURE Clause `rm122a` | 122 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm122a.ebnf) 12 | ✔ |
| REDEFINES Clause `rm134a` | 134 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm134a.ebnf) 12 | ✔ |
| RENAMES Clause `rm135a` | 135 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm135a.ebnf) 12 | ✔ |
| SAME AS Clause `rm136a` | 136 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm136a.ebnf) 12 | ✔ |
| SIGN Clause `rm137a` | 137 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm137a.ebnf) 12 | ✔ |
| SYNCHRONIZED Clause `rm139a` | 139 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm139a.ebnf) 12 | ✔ |
| USAGE Clause `rm140a` | 140 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm140a.ebnf) 12 | ✔ |
| VALUE Clause, Format 1: Data Item Initialization `rm146a` | 146 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm146a.ebnf) 12 | ✔ |
| VALUE Clause, Format 2: Condition-Name Values `rm146b` | 146 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm146b.ebnf) 12 | ✔ |
| VALUE Clause, Format 3: Constant-Name Value `rm146c` | 146 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm146c.ebnf) 12 | ✔ |
| Constant-Name Rules (Format 3 VALUE Clause): constant-expression `rm149a` | 149 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm149a.ebnf) 12 | ✔ |
| Communication Description Entry, Format 1: Input CD `rm151a` | 151 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm151a.ebnf) 12 | ✔ |
| Communication Description Entry, Format 2: Output CD `rm151b` | 151 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm151b.ebnf) 12 | ✔ |
| Communication Description Entry, Format 3: Input-Output CD `rm152a` | 152 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm152a.ebnf) 12 | ✔ |
| Screen Description Entry, Format 1: Screen Group `rm164a` | 164 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm164a.ebnf) 12 | ✔ |
| Screen Description Entry, Format 2: Screen Literal `rm165a` | 165 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm165a.ebnf) 12 | ✔ |
| Screen Description Entry, Format 3: Screen Field `rm166a` | 166 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm166a.ebnf) 12 | ✔ |
| Screen Description Entry, Format 3, continued `rm167a` | 167 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm166a.ebnf) 12 | ✔ |
| AUTO Clause `rm167b` | 167 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm167b.ebnf) 12 | ✔ |
| BACKGROUND Clause `rm168a` | 168 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm168a.ebnf) 12 | ✔ |
| BELL Clause `rm169a` | 169 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm169a.ebnf) 12 | ✔ |
| BLANK LINE Clause `rm169b` | 169 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm169b.ebnf) 12 | ✔ |
| BLANK REMAINDER Clause `rm169c` | 169 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm169c.ebnf) 12 | ✔ |
| BLANK SCREEN Clause `rm169d` | 169 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm169d.ebnf) 12 | ✔ |
| BLANK WHEN ZERO Clause `rm170a` | 170 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm170a.ebnf) 12 | ✔ |
| BLINK Clause `rm170b` | 170 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm170b.ebnf) 12 | ✔ |
| COLUMN Clause `rm170c` | 170 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm170c.ebnf) 12 | ✔ |
| ERASE Clause `rm171a` | 171 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm171a.ebnf) 12 | ✔ |
| FOREGROUND Clause `rm172a` | 172 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm172a.ebnf) 12 | ✔ |
| FULL Clause `rm172b` | 172 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm172b.ebnf) 12 | ✔ |
| HIGHLIGHT and LOWLIGHT Clauses `rm173a` | 173 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm173a.ebnf) 12 | ✔ |
| JUSTIFIED Clause `rm173b` | 173 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm173b.ebnf) 12 | ✔ |
| LINE Clause `rm173c` | 173 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm173c.ebnf) 12 | ✔ |
| PICTURE Clause `rm175a` | 175 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm175a.ebnf) 12 | ✔ |
| REQUIRED Clause `rm175b` | 175 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm175b.ebnf) 12 | ✔ |
| REVERSE Clause `rm176a` | 176 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm176a.ebnf) 12 | ✔ |
| SECURE Clause `rm176b` | 176 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm176b.ebnf) 12 | ✔ |
| SIGN Clause `rm176c` | 176 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm176c.ebnf) 12 | ✔ |
| UNDERLINE Clause `rm176d` | 176 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm176d.ebnf) 12 | ✔ |
| USAGE Clause `rm177a` | 177 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm177a.ebnf) 12 | ✔ |
| VALUE Clause `rm177b` | 177 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm177b.ebnf) 12 | ✔ |
| Qualification, Format 1: Data-Names, Index-Names and Condition-Names `rm180a` | 180 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm180a.ebnf) 12 | ✔ |
| Qualification, Format 2: LINAGE-COUNTER `rm180b` | 180 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm180b.ebnf) 12 | ✔ |
| Qualification, Format 3: Screen-Names `rm180c` | 180 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm180c.ebnf) 12 | ✔ |
| Qualification, Format 4: Split-Key-Names `rm180d` | 180 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm180d.ebnf) 12 | ✔ |
| Subscripting `rm181a` | 181 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm181a.ebnf) 12 | ✔ |
| Subscripting: the syntax of each subscript `rm181b` | 181 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm181b.ebnf) 12 | ✔ |
| Reference Modification `rm182a` | 182 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm182a.ebnf) 12 | ✔ |
| Identifier `rm184a` | 184 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm184a.ebnf) 12 | ✔ |
| Condition-Name `rm184b` | 184 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm184b.ebnf) 12 | ✔ |
| Index-Name `rm184c` | 184 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm184c.ebnf) 12 | ✔ |

## `c5`

Chapter 5: Procedure Division, RM/COBOL Language Reference Manual, second edition

15 個のうち 15 個を転記済み。

| 構文図 | ページ | 仕様と版 | 厳格モード |
| --- | --- | --- | --- |
| Procedure Division Header `rm189a` | 189 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm189a.ebnf) 12 | ✔ |
| Procedure Division Structure, Format 1: Declaratives or Sections `rm192a` | 192 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm192a.ebnf) 12 | ✔ |
| Procedure Division Structure, Format 2: Paragraphs `rm192b` | 192 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm192b.ebnf) 12 | ✔ |
| Procedure References `rm194a` | 194 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm194a.ebnf) 12 | ✔ |
| USE Statement `rm198a` | 198 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm198a.ebnf) 12 | ✔ |
| Relation Condition `rm206a` | 206 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm206a.ebnf) 12 | ✔ |
| Relation Condition: relational-operator `rm207a` | 207 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm207a.ebnf) 12 | ✔ |
| LIKE Condition (Special Case of Relation Condition) `rm210a` | 210 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm210a.ebnf) 12 | ✔ |
| Class Condition `rm218a` | 218 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm218a.ebnf) 12 | ✔ |
| Sign Condition `rm220a` | 220 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm220a.ebnf) 12 | ✔ |
| Condition-Name Condition (Conditional Variable) `rm220b` | 220 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm220b.ebnf) 12 | ✔ |
| Switch-Status Condition `rm220c` | 220 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm220c.ebnf) 12 | ✔ |
| Negated Conditions `rm221a` | 221 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm221a.ebnf) 12 | ✔ |
| Combined Conditions `rm222a` | 222 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm222a.ebnf) 12 | ✔ |
| Abbreviated Combined Relation Conditions `rm222b` | 222 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm222b.ebnf) 12 | ✔ |

## `c6`

Chapter 6: Procedure Division Statements, RM/COBOL Language Reference Manual, second edition

169 個のうち 169 個を転記済み。

| 構文図 | ページ | 仕様と版 | 厳格モード |
| --- | --- | --- | --- |
| Procedure Division Statements: statements connected by THEN `rm251a` | 251 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm251a.ebnf) 12 | ✔ |
| ACCEPT Statement, Format 1: Accept From System-Name `rm251b` | 251 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm251b.ebnf) 12 | ✔ |
| ACCEPT Statement, Format 2: Accept From Implicit Definition `rm252a` | 252 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm252a.ebnf) 12 | ✔ |
| ACCEPT Statement, Format 3: Accept Terminal I-O `rm255a` | 255 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm255a.ebnf) 12 | ✔ |
| ACCEPT Statement (Terminal I-O): AUTO Phrase `rm257a` | 257 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm257a.ebnf) 12 | ✔ |
| ACCEPT Statement (Terminal I-O): BEEP or NO BEEP Phrase `rm258a` | 258 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm258a.ebnf) 12 | ✔ |
| ACCEPT Statement (Terminal I-O): BLINK Phrase `rm258b` | 258 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm258b.ebnf) 12 | ✔ |
| ACCEPT Statement (Terminal I-O): CONTROL Phrase `rm258c` | 258 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm258c.ebnf) 12 | ✔ |
| ACCEPT Statement (Terminal I-O): CONVERT Phrase `rm259a` | 259 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm259a.ebnf) 12 | ✔ |
| ACCEPT Statement (Terminal I-O): CURSOR Phrase `rm261a` | 261 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm261a.ebnf) 12 | ✔ |
| ACCEPT Statement (Terminal I-O): ECHO Phrase `rm261b` | 261 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm261b.ebnf) 12 | ✔ |
| ACCEPT Statement (Terminal I-O): ERASE Phrase `rm261c` | 261 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm261c.ebnf) 12 | ✔ |
| ACCEPT Statement (Terminal I-O): ON EXCEPTION and NOT ON EXCEPTION Phrases `rm262a` | 262 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm262a.ebnf) 12 | ✔ |
| ACCEPT Statement (Terminal I-O): HIGH, LOW and OFF Phrases `rm263a` | 263 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm263a.ebnf) 12 | ✔ |
| ACCEPT Statement (Terminal I-O): LINE and POSITION Phrases `rm264a` | 264 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm264a.ebnf) 12 | ✔ |
| ACCEPT Statement (Terminal I-O): MODE IS BLOCK Phrase `rm265a` | 265 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm265a.ebnf) 12 | ✔ |
| ACCEPT Statement (Terminal I-O): PROMPT Phrase `rm266a` | 266 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm266a.ebnf) 12 | ✔ |
| ACCEPT Statement (Terminal I-O): REVERSE Phrase `rm266b` | 266 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm266b.ebnf) 12 | ✔ |
| ACCEPT Statement (Terminal I-O): SIZE Phrase `rm267a` | 267 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm267a.ebnf) 12 | ✔ |
| ACCEPT Statement (Terminal I-O): TAB Phrase `rm267b` | 267 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm267b.ebnf) 12 | ✔ |
| ACCEPT Statement (Terminal I-O): TIME Phrase `rm268a` | 268 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm268a.ebnf) 12 | ✔ |
| ACCEPT Statement (Terminal I-O): UNIT Phrase `rm268b` | 268 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm268b.ebnf) 12 | ✔ |
| ACCEPT Statement (Terminal I-O): UPDATE Phrase `rm269a` | 269 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm269a.ebnf) 12 | ✔ |
| ACCEPT Statement, Format 4: Accept Input CD Message Count `rm271a` | 271 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm271a.ebnf) 12 | ✔ |
| ACCEPT Statement, Format 5: Accept Screen-Name `rm272a` | 272 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm272a.ebnf) 12 | ✔ |
| ADD Statement, Format 1: Add…To `rm275a` | 275 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm275a.ebnf) 12 | ✔ |
| ADD Statement, Format 2: Add…Giving `rm275b` | 275 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm275b.ebnf) 12 | ✔ |
| ADD Statement, Format 3: Add Corresponding `rm275c` | 275 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm275c.ebnf) 12 | ✔ |
| ADD Statement: CORRESPONDING Phrase `rm276a` | 276 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm276a.ebnf) 12 | ✔ |
| ALTER Statement `rm278a` | 278 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm278a.ebnf) 12 | ✔ |
| CALL Statement, Format 1: Call…On Overflow `rm279a` | 279 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm279a.ebnf) 12 | ✔ |
| CALL Statement, Format 2: Call…On Exception `rm279b` | 279 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm279b.ebnf) 12 | ✔ |
| CALL Statement: USING Phrase `rm281a` | 281 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm281a.ebnf) 12 | ✔ |
| CALL Statement: GIVING Phrase `rm283a` | 283 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm283a.ebnf) 12 | ✔ |
| CALL Statement: OVERFLOW Phrase `rm283b` | 283 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm283b.ebnf) 12 | ✔ |
| CALL Statement: EXCEPTION Phrase `rm283c` | 283 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm283c.ebnf) 12 | ✔ |
| CALL Statement: NOT EXCEPTION Phrase `rm283d` | 283 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm283d.ebnf) 12 | ✔ |
| CALL PROGRAM Statement `rm285a` | 285 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm285a.ebnf) 12 | ✔ |
| CANCEL Statement `rm287a` | 287 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm287a.ebnf) 12 | ✔ |
| CLOSE Statement `rm289a` | 289 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm289a.ebnf) 12 | ✔ |
| CLOSE Statement: REEL and UNIT Phrases `rm290a` | 290 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm290a.ebnf) 12 | ✔ |
| CLOSE Statement: NO REWIND Phrase `rm290b` | 290 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm290b.ebnf) 12 | ✔ |
| CLOSE Statement: REMOVAL Phrase `rm291a` | 291 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm291a.ebnf) 12 | ✔ |
| CLOSE Statement: LOCK Phrase `rm291b` | 291 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm291b.ebnf) 12 | ✔ |
| COMPUTE Statement `rm292a` | 292 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm292a.ebnf) 12 | ✔ |
| CONTINUE Statement `rm294a` | 294 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm294a.ebnf) 12 | ✔ |
| DELETE Statement (Relative and Indexed I-O) `rm295a` | 295 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm295a.ebnf) 12 | ✔ |
| DELETE FILE Statement `rm297a` | 297 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm297a.ebnf) 12 | ✔ |
| DISABLE Statement `rm298a` | 298 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm298a.ebnf) 12 | ✔ |
| DISABLE Statement: INPUT Phrase `rm299a` | 299 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm299a.ebnf) 12 | ✔ |
| DISABLE Statement: I-O TERMINAL Phrase `rm299b` | 299 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm299b.ebnf) 12 | ✔ |
| DISABLE Statement: OUTPUT Phrase `rm299c` | 299 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm299c.ebnf) 12 | ✔ |
| DISABLE Statement: TERMINAL Phrase `rm299d` | 299 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm299d.ebnf) 12 | ✔ |
| DISABLE Statement: WITH KEY Phrase `rm300a` | 300 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm300a.ebnf) 12 | ✔ |
| DISPLAY Statement, Format 1: Display Upon System-Name `rm301a` | 301 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm301a.ebnf) 12 | ✔ |
| DISPLAY Statement, Format 2: Display Terminal I-O `rm303a` | 303 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm303a.ebnf) 12 | ✔ |
| DISPLAY Statement (Terminal I-O): BEEP Phrase `rm305a` | 305 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm305a.ebnf) 12 | ✔ |
| DISPLAY Statement (Terminal I-O): BLINK Phrase `rm305b` | 305 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm305b.ebnf) 12 | ✔ |
| DISPLAY Statement (Terminal I-O): CONTROL Phrase `rm305c` | 305 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm305c.ebnf) 12 | ✔ |
| DISPLAY Statement (Terminal I-O): CONVERT Phrase `rm306a` | 306 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm306a.ebnf) 12 | ✔ |
| DISPLAY Statement (Terminal I-O): ERASE Phrase `rm307a` | 307 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm307a.ebnf) 12 | ✔ |
| DISPLAY Statement (Terminal I-O): HIGH and LOW Phrases `rm307b` | 307 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm307b.ebnf) 12 | ✔ |
| DISPLAY Statement (Terminal I-O): LINE and POSITION Phrases `rm308a` | 308 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm308a.ebnf) 12 | ✔ |
| DISPLAY Statement (Terminal I-O): MODE IS BLOCK Phrase `rm309a` | 309 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm309a.ebnf) 12 | ✔ |
| DISPLAY Statement (Terminal I-O): REVERSE Phrase `rm309b` | 309 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm309b.ebnf) 12 | ✔ |
| DISPLAY Statement (Terminal I-O): SIZE Phrase `rm310a` | 310 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm310a.ebnf) 12 | ✔ |
| DISPLAY Statement (Terminal I-O): UNIT Phrase `rm310b` | 310 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm310b.ebnf) 12 | ✔ |
| DISPLAY Statement, Format 3: Display Screen-Name `rm312a` | 312 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm312a.ebnf) 12 | ✔ |
| DIVIDE Statement, Format 1: Divide…Into `rm314a` | 314 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm314a.ebnf) 12 | ✔ |
| DIVIDE Statement, Format 2: Divide…Into…Giving `rm314b` | 314 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm314b.ebnf) 12 | ✔ |
| DIVIDE Statement, Format 3: Divide…By…Giving `rm314c` | 314 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm314c.ebnf) 12 | ✔ |
| DIVIDE Statement, Format 4: Divide…Into…Giving…Remainder `rm315a` | 315 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm315a.ebnf) 12 | ✔ |
| DIVIDE Statement, Format 5: Divide…By…Giving…Remainder `rm315b` | 315 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm315b.ebnf) 12 | ✔ |
| DIVIDE Statement: REMAINDER Phrase `rm316a` | 316 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm316a.ebnf) 12 | ✔ |
| ENABLE Statement `rm318a` | 318 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm318a.ebnf) 12 | ✔ |
| ENABLE Statement: INPUT Phrase `rm318b` | 318 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm318b.ebnf) 12 | ✔ |
| ENABLE Statement: I-O TERMINAL Phrase `rm319a` | 319 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm319a.ebnf) 12 | ✔ |
| ENABLE Statement: OUTPUT Phrase `rm319b` | 319 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm319b.ebnf) 12 | ✔ |
| ENABLE Statement: TERMINAL Phrase `rm319c` | 319 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm319c.ebnf) 12 | ✔ |
| ENABLE Statement: WITH KEY Phrase `rm319d` | 319 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm319d.ebnf) 12 | ✔ |
| ENTER Statement `rm321a` | 321 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm321a.ebnf) 12 | ✔ |
| EVALUATE Statement `rm322a` | 322 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm322a.ebnf) 12 | ✔ |
| EXIT Statement, Format 1: Exit Paragraph `rm326a` | 326 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm326a.ebnf) 12 | ✔ |
| EXIT Statement, Format 2: Exit Program `rm326b` | 326 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm326b.ebnf) 12 | ✔ |
| EXIT Statement, Format 3: Exit In-Line Perform `rm326c` | 326 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm326c.ebnf) 12 | ✔ |
| EXIT Statement, Format 4: Exit Paragraph or Section `rm326d` | 326 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm326d.ebnf) 12 | ✔ |
| GOBACK Statement `rm328a` | 328 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm328a.ebnf) 12 | ✔ |
| GO TO Statement, Format 1: Go To (Alterable) `rm329a` | 329 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm329a.ebnf) 12 | ✔ |
| GO TO Statement, Format 2: Go To (Non-Alterable) `rm329b` | 329 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm329b.ebnf) 12 | ✔ |
| GO TO Statement, Format 3: Go To…Depending On `rm329c` | 329 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm329c.ebnf) 12 | ✔ |
| GO TO Statement: DEPENDING ON Phrase `rm329d` | 329 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm329d.ebnf) 12 | ✔ |
| IF Statement `rm331a` | 331 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm331a.ebnf) 12 | ✔ |
| INITIALIZE Statement `rm333a` | 333 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm333a.ebnf) 12 | ✔ |
| INITIALIZE Statement: category-name `rm333b` | 333 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm333b.ebnf) 12 | ✔ |
| INSPECT Statement, Format 1: Inspect…Tallying `rm337a` | 337 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm337a.ebnf) 12 | ✔ |
| INSPECT Statement, Format 2: Inspect…Replacing `rm337b` | 337 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm337b.ebnf) 12 | ✔ |
| INSPECT Statement, Format 3: Inspect…Tallying…Replacing `rm338a` | 338 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm338a.ebnf) 12 | ✔ |
| INSPECT Statement, Format 4: Inspect…Converting `rm338b` | 338 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm338b.ebnf) 12 | ✔ |
| MERGE Statement `rm346a` | 346 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm346a.ebnf) 12 | ✔ |
| MOVE Statement, Format 1: Move…To `rm351a` | 351 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm351a.ebnf) 12 | ✔ |
| MOVE Statement, Format 2: Move Corresponding `rm351b` | 351 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm351b.ebnf) 12 | ✔ |
| MOVE Statement: CORRESPONDING Phrase `rm354a` | 354 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm354a.ebnf) 12 | ✔ |
| MULTIPLY Statement, Format 1: Multiply…By `rm356a` | 356 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm356a.ebnf) 12 | ✔ |
| MULTIPLY Statement, Format 2: Multiply…Giving `rm356b` | 356 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm356b.ebnf) 12 | ✔ |
| OPEN Statement `rm358a` | 358 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm358a.ebnf) 12 | ✔ |
| OPEN Statement: INPUT Phrase `rm361a` | 361 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm361a.ebnf) 12 | ✔ |
| OPEN Statement: OUTPUT Phrase `rm361b` | 361 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm361b.ebnf) 12 | ✔ |
| OPEN Statement: I-O Phrase `rm362a` | 362 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm362a.ebnf) 12 | ✔ |
| OPEN Statement: EXTEND Phrase `rm362b` | 362 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm362b.ebnf) 12 | ✔ |
| OPEN Statement: NO REWIND Phrase `rm363a` | 363 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm363a.ebnf) 12 | ✔ |
| PERFORM Statement, Format 1: Perform (Once) `rm365a` | 365 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm365a.ebnf) 12 | ✔ (known: 1) |
| PERFORM Statement, Format 2: Perform…Times `rm365b` | 365 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm365b.ebnf) 12 | ✔ (known: 2) |
| PERFORM Statement, Format 3: Perform…Until `rm365c` | 365 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm365c.ebnf) 12 | ✔ (known: 4) |
| PERFORM Statement, Format 4: Perform…Varying `rm366a` | 366 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm366a.ebnf) 12 | ✔ (known: 13) |
| Figure 5: PERFORM . . . VARYING Statement `rm369f5` | 369 | – | – 構文ではない |
| Figure 6: PERFORM . . . VARYING Statement `rm371f6` | 371 | – | – 構文ではない |
| Figure 7: PERFORM . . . VARYING Statement `rm372f7` | 372 | – | – 構文ではない |
| Figure 8: PERFORM . . . VARYING Statement `rm373f8` | 373 | – | – 構文ではない |
| Figure 10: PERFORM Statement Examples `rm375f10` | 375 | – | – 構文ではない |
| Figure 11: PERFORM Statement Examples `rm375f11` | 375 | – | – 構文ではない |
| Figure 9: PERFORM Statement Examples `rm375f9` | 375 | – | – 構文ではない |
| PURGE Statement `rm378a` | 378 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm378a.ebnf) 12 | ✔ |
| READ Statement, Format 1: Read Sequential Access `rm379a` | 379 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm379a.ebnf) 12 | ✔ |
| READ Statement, Format 2: Read Random Access `rm379b` | 379 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm379b.ebnf) 12 | ✔ |
| READ Statement: KEY Phrase `rm383a` | 383 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm383a.ebnf) 12 | ✔ |
| READ Statement: LOCK Phrase `rm383b` | 383 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm383b.ebnf) 12 | ✔ |
| READ Statement: INTO Phrase `rm384a` | 384 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm384a.ebnf) 12 | ✔ |
| READ Statement: INVALID KEY Phrase `rm385a` | 385 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm385a.ebnf) 12 | ✔ |
| READ Statement: NOT INVALID KEY Phrase `rm385b` | 385 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm385b.ebnf) 12 | ✔ |
| RECEIVE Statement `rm386a` | 386 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm386a.ebnf) 12 | ✔ |
| RECEIVE Statement: NO DATA Phrase `rm387a` | 387 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm387a.ebnf) 12 | ✔ |
| RECEIVE Statement: WITH DATA Phrase `rm387b` | 387 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm387b.ebnf) 12 | ✔ |
| RECEIVE Statement: MESSAGE Phrase `rm388a` | 388 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm388a.ebnf) 12 | ✔ |
| RECEIVE Statement: SEGMENT Phrase `rm388b` | 388 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm388b.ebnf) 12 | ✔ |
| RELEASE Statement `rm390a` | 390 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm390a.ebnf) 12 | ✔ |
| RELEASE Statement: FROM Phrase `rm390b` | 390 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm390b.ebnf) 12 | ✔ |
| RETURN Statement `rm391a` | 391 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm391a.ebnf) 12 | ✔ |
| REWRITE Statement `rm393a` | 393 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm393a.ebnf) 12 | ✔ |
| REWRITE Statement: FROM Phrase `rm395a` | 395 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm395a.ebnf) 12 | ✔ |
| SEARCH Statement, Format 1: Search (Serial) `rm396a` | 396 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm396a.ebnf) 12 | ✔ |
| SEARCH Statement, Format 2: Search All (Binary) `rm396b` | 396 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm396b.ebnf) 12 | ✔ |
| Figure 12: SEARCH Statement `rm399f12` | 399 | – | – 構文ではない |
| SEND Statement, Format 1: Send (Simple) `rm401a` | 401 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm401a.ebnf) 12 | ✔ |
| SEND Statement, Format 2: Send (Advancing/Replacing) `rm401b` | 401 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm401b.ebnf) 12 | ✔ |
| SEND Statement: ADVANCING Phrase `rm403a` | 403 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm403a.ebnf) 12 | ✔ |
| SET Statement, Format 1: Set Index `rm405a` | 405 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm405a.ebnf) 12 | ✔ |
| SET Statement, Format 2: Set Index Up/Down `rm405b` | 405 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm405b.ebnf) 12 | ✔ |
| SET Statement, Format 3: Set Switch On/Off `rm405c` | 405 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm405c.ebnf) 12 | ✔ |
| SET Statement, Format 4: Set Condition-Name True/False `rm405d` | 405 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm405d.ebnf) 12 | ✔ |
| SET Statement, Format 5: Set Pointer `rm405e` | 405 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm405e.ebnf) 12 | ✔ |
| SET Statement, Format 6: Set Pointer Up/Down `rm406a` | 406 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm406a.ebnf) 12 | ✔ |
| SORT Statement `rm410a` | 410 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm410a.ebnf) 12 | ✔ |
| START Statement (Relative and Indexed I-O) `rm416a` | 416 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm416a.ebnf) 12 | ✔ |
| START Statement: SIZE Phrase `rm419a` | 419 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm419a.ebnf) 12 | ✔ |
| START Statement: WHILE Phrase `rm420a` | 420 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm420a.ebnf) 12 | ✔ |
| START Statement: INVALID KEY Phrase `rm422a` | 422 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm422a.ebnf) 12 | ✔ |
| START Statement: NOT INVALID KEY Phrase `rm422b` | 422 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm422b.ebnf) 12 | ✔ |
| STOP Statement `rm424a` | 424 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm424a.ebnf) 12 | ✔ |
| STRING Statement `rm425a` | 425 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm425a.ebnf) 12 | ✔ |
| STRING Statement: DELIMITED Phrase `rm426a` | 426 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm426a.ebnf) 12 | ✔ |
| STRING Statement: POINTER Phrase `rm426b` | 426 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm426b.ebnf) 12 | ✔ |
| STRING Statement: OVERFLOW Phrase `rm426c` | 426 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm426c.ebnf) 12 | ✔ |
| STRING Statement: NOT OVERFLOW Phrase `rm426d` | 426 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm426d.ebnf) 12 | ✔ |
| SUBTRACT Statement, Format 1: Subtract…From `rm428a` | 428 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm428a.ebnf) 12 | ✔ |
| SUBTRACT Statement, Format 2: Subtract…Giving `rm428b` | 428 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm428b.ebnf) 12 | ✔ |
| SUBTRACT Statement, Format 3: Subtract Corresponding `rm428c` | 428 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm428c.ebnf) 12 | ✔ |
| SUBTRACT Statement: CORRESPONDING Phrase `rm429a` | 429 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm429a.ebnf) 12 | ✔ |
| UNLOCK Statement `rm431a` | 431 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm431a.ebnf) 12 | ✔ |
| UNSTRING Statement `rm432a` | 432 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm432a.ebnf) 12 | ✔ |
| WRITE Statement, Format 1: Write Sequential File `rm436a` | 436 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm436a.ebnf) 12 | ✔ |
| WRITE Statement, Format 2: Write Relative and Indexed File `rm436b` | 436 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm436b.ebnf) 12 | ✔ |
| WRITE Statement: FROM Phrase `rm438a` | 438 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm438a.ebnf) 12 | ✔ |
| WRITE Statement: ADVANCING Phrase `rm439a` | 439 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm439a.ebnf) 12 | ✔ |
| WRITE Statement: END-OF-PAGE Phrase `rm440a` | 440 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm440a.ebnf) 12 | ✔ |
| WRITE Statement: NOT END-OF-PAGE Phrase `rm440b` | 440 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm440b.ebnf) 12 | ✔ |
| WRITE Statement: INVALID KEY Phrase `rm441a` | 441 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm441a.ebnf) 12 | ✔ |
| WRITE Statement: NOT INVALID KEY Phrase `rm441b` | 441 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/rm/rm441b.ebnf) 12 | ✔ |

`crates/cobaltite-parser/tests/diagrams.rs` のテスト `syntax_diagram_overview_is_current` が作ります。手で編集しないでください： `COBALTITE_WRITE_OVERVIEW=1 cargo test -p cobaltite-parser --test diagrams syntax_diagram_overview`.
