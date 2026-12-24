# 構文図: ACUCOBOL-GT

最新版の構文図 275 個のうち 275 個を転記済みで、仕様は 275 個です（`crates/cobaltite-parser/tests/diagrams/acucobol/`）。版：8.1.3, 9.0, 9.1, 10.0, 10.1, 10.2。

「厳格モード」の列：✔ テストで確認。`known:` 文法がわざと別に扱う文の数（理由はそれぞれ仕様にあります）。`before:` 図の最初の版より前のレベルがその構文をどう扱うか。✘ 未転記。– 確かめる構文がない。版は仕様ファイルごとの版です。

部：

- `c2`: Chapter 2. Program Structure, ACUCOBOL-GT 8.1.3 Reference Manual (reference/acucobol/acucobol-gt-8.1.3-reference-manual.pdf) (16/16)
- `c3`: Chapter 3. Identification Division, ACUCOBOL-GT 8.1.3 Reference Manual (reference/acucobol/acucobol-gt-8.1.3-reference-manual.pdf) (2/2)
- `c4`: Chapter 4. Environment Division, ACUCOBOL-GT 8.1.3 Reference Manual (reference/acucobol/acucobol-gt-8.1.3-reference-manual.pdf) (12/12)
- `c5`: Chapter 5. Data Division, ACUCOBOL-GT 8.1.3 Reference Manual (reference/acucobol/acucobol-gt-8.1.3-reference-manual.pdf) (55/55)
- `c6a`: Chapter 6. Procedure Division, 6.1 to 6.5, ACUCOBOL-GT 8.1.3 Reference Manual (reference/acucobol/acucobol-gt-8.1.3-reference-manual.pdf) (46/46)
- `c6b`: Chapter 6. Procedure Division, 6.6 Procedure Division Statements, ACCEPT to DIVIDE, ACUCOBOL-GT 8.1.3 Reference Manual (reference/acucobol/acucobol-gt-8.1.3-reference-manual.pdf) (61/61)
- `c6c`: Chapter 6. Procedure Division, 6.6 Procedure Division Statements, ENTRY to XML PARSE, ACUCOBOL-GT 8.1.3 Reference Manual (reference/acucobol/acucobol-gt-8.1.3-reference-manual.pdf) (83/83)

## `c2`

Chapter 2. Program Structure, ACUCOBOL-GT 8.1.3 Reference Manual (reference/acucobol/acucobol-gt-8.1.3-reference-manual.pdf)

16 個のうち 16 個を転記済み。

| 構文図 | ページ | 仕様と版 | 厳格モード |
| --- | --- | --- | --- |
| 2.1.2.1 Numeric literals, floating-point literal `acu2-5a` | 2-5 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu2-5a.ebnf) 8.1.3-10.2 | ✔ |
| 2.1.2.2 Nonnumeric literals, hexadecimal literal `acu2-6a` | 2-6 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu2-6a.ebnf) 8.1.3-10.2 | ✔ |
| 2.4.1 COPY Statement, format 1 `acu2-15a` | 2-15 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu2-15a.ebnf) 8.1.3-10.2 | ✔ |
| 2.4.1 COPY Statement, format 2 `acu2-15b` | 2-15 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu2-15b.ebnf) 8.1.3-10.2 | ✔ |
| 2.4.3 REPLACE Statement, format 1 `acu2-24a` | 2-24 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu2-24a.ebnf) 8.1.3-10.2 | ✔ |
| 2.4.3 REPLACE Statement, format 2 `acu2-24b` | 2-24 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu2-24b.ebnf) 8.1.3-10.2 | ✔ |
| 2.5.1 $DISPLAY Statement, format 1 `acu2-29a` | 2-29 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu2-29a.ebnf) 8.1.3-10.2 | ✔ |
| 2.5.1 $DISPLAY Statement, format 2 `acu2-29b` | 2-29 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu2-29b.ebnf) 8.1.3-10.2 | ✔ |
| 2.5.2 $END Statement `acu2-30a` | 2-30 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu2-30a.ebnf) 8.1.3-10.2 | ✔ |
| 2.5.3 $ELSE Statement `acu2-31a` | 2-31 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu2-31a.ebnf) 8.1.3-10.2 | ✔ |
| 2.5.4 $IF Statement, format 1 `acu2-31b` | 2-31 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu2-31b.ebnf) 8.1.3-10.2 | ✔ |
| 2.5.4 $IF Statement, format 2 `acu2-31c` | 2-31 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu2-31c.ebnf) 8.1.3-10.2 | ✔ |
| 2.5.4 $IF Statement, format 3 `acu2-31d` | 2-31 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu2-31d.ebnf) 8.1.3-10.2 | ✔ |
| 2.5.5 $SET Statement, format 1 `acu2-32a` | 2-32 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu2-32a.ebnf) 8.1.3-10.2 | ✔ |
| 2.5.5 $SET Statement, format 2 `acu2-32b` | 2-32 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu2-32b.ebnf) 8.1.3-10.2 | ✔ |
| 2.6 Program Organization, program `acu2-34a` | 2-34 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu2-34a.ebnf) 8.1.3-10.2 | ✔ |

## `c3`

Chapter 3. Identification Division, ACUCOBOL-GT 8.1.3 Reference Manual (reference/acucobol/acucobol-gt-8.1.3-reference-manual.pdf)

2 個のうち 2 個を転記済み。

| 構文図 | ページ | 仕様と版 | 厳格モード |
| --- | --- | --- | --- |
| 3.1 Identification Division `acu3-2a` | 3-2 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu3-2a.ebnf) 8.1.3-10.2 | ✔ |
| 3.2 PROGRAM-ID Paragraph `acu3-3a` | 3-3 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu3-3a.ebnf) 8.1.3-10.2 | ✔ |

## `c4`

Chapter 4. Environment Division, ACUCOBOL-GT 8.1.3 Reference Manual (reference/acucobol/acucobol-gt-8.1.3-reference-manual.pdf)

12 個のうち 12 個を転記済み。

| 構文図 | ページ | 仕様と版 | 厳格モード |
| --- | --- | --- | --- |
| 4.1 Environment Division `acu4-2a` | 4-2 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu4-2a.ebnf) 8.1.3-10.2 | ✔ |
| 4.2.1 Source-Computer Paragraph `acu4-3a` | 4-3 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu4-3a.ebnf) 8.1.3-10.2 | ✔ |
| 4.2.2 Object-Computer Paragraph `acu4-3b` | 4-3 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu4-3b.ebnf) 8.1.3-10.2 | ✔ |
| 4.2.3 Special-Names Paragraph `acu4-5a` | 4-5 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu4-5a.ebnf) 8.1.3-10.2 | ✔ |
| 4.2.3 Special-Names Paragraph, format 1 `acu4-6a` | 4-6 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu4-6a.ebnf) 8.1.3-10.2 | ✔ |
| 4.2.3 Special-Names Paragraph, format 2 `acu4-6b` | 4-6 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu4-6b.ebnf) 8.1.3-10.2 | ✔ |
| 4.3.1 File-Control Paragraph `acu4-23a` | 4-23 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu4-23a.ebnf) 8.1.3-10.2 | ✔ |
| 4.3.1 File-Control Paragraph, format 1 (Sequential Files) `acu4-24a` | 4-24 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu4-24a.ebnf) 8.1.3-10.2 | ✔ |
| 4.3.1 File-Control Paragraph, format 2 (Relative Files) `acu4-24b` | 4-24 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu4-24b.ebnf) 8.1.3-10.2 | ✔ |
| 4.3.1 File-Control Paragraph, format 3 (Indexed Files) `acu4-25a` | 4-25 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu4-25a.ebnf) 8.1.3-10.2 | ✔ |
| 4.3.1 File-Control Paragraph, format 4 (Sort Files) `acu4-26a` | 4-26 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu4-26a.ebnf) 8.1.3-10.2 | ✔ |
| 4.3.2 I-O-Control Paragraph `acu4-34a` | 4-34 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu4-34a.ebnf) 8.1.3-10.2 | ✔ |

## `c5`

Chapter 5. Data Division, ACUCOBOL-GT 8.1.3 Reference Manual (reference/acucobol/acucobol-gt-8.1.3-reference-manual.pdf)

55 個のうち 55 個を転記済み。

| 構文図 | ページ | 仕様と版 | 厳格モード |
| --- | --- | --- | --- |
| 5.2.1 Qualification, format 1 `acu5-11a` | 5-11 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu5-11a.ebnf) 8.1.3-10.2 | ✔ |
| 5.2.1 Qualification, format 2 `acu5-11b` | 5-11 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu5-11b.ebnf) 8.1.3-10.2 | ✔ |
| 5.2.1 Qualification, format 3 `acu5-11c` | 5-11 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu5-11c.ebnf) 8.1.3-10.2 | ✔ |
| 5.2.1 Qualification, format 4 `acu5-11d` | 5-11 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu5-11d.ebnf) 8.1.3-10.2 | ✔ |
| 5.2.1 Qualification, format 5 `acu5-11e` | 5-11 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu5-11e.ebnf) 8.1.3-10.2 | ✔ |
| 5.2.2 Subscripting `acu5-12a` | 5-12 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu5-12a.ebnf) 8.1.3-10.2 | ✔ |
| 5.2.3 Reference Modification `acu5-14a` | 5-14 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu5-14a.ebnf) 8.1.3-10.2 | ✔ |
| 5.2.5 RECORD-POSITION `acu5-19a` | 5-19 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu5-19a.ebnf) 8.1.3-10.2 | ✔ (known: 1) |
| 5.3 Data Division Format `acu5-21a` | 5-21 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu5-21a.ebnf) 8.1.3-10.2 | ✔ |
| 5.4 File Section `acu5-23a` | 5-23 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu5-23a.ebnf) 8.1.3-10.2 | ✔ |
| 5.4.1 File Description Entry `acu5-23b` | 5-23 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu5-23b.ebnf) 8.1.3-10.2 | ✔ |
| 5.4.2 Sort File Description Entry `acu5-25a` | 5-25 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu5-25a.ebnf) 8.1.3-10.2 | ✔ |
| 5.4.3 IS EXTERNAL Clause `acu5-26a` | 5-26 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu5-26a.ebnf) 8.1.3-10.2 | ✔ |
| 5.4.4 BLOCK CONTAINS Clause `acu5-27a` | 5-27 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu5-27a.ebnf) 8.1.3-10.2 | ✔ |
| 5.4.5 RECORD Clause `acu5-28a` | 5-28 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu5-28a.ebnf) 8.1.3-10.2 | ✔ |
| 5.4.6 LABEL RECORDS Clause `acu5-30a` | 5-30 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu5-30a.ebnf) 8.1.3-10.2 | ✔ |
| 5.4.7 VALUE OF LABEL Clause `acu5-30b` | 5-30 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu5-30b.ebnf) 8.1.3-10.2 | ✔ |
| 5.4.8 VALUE OF FILE-ID Clause `acu5-30c` | 5-30 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu5-30c.ebnf) 8.1.3-10.2 | ✔ |
| 5.4.9 CODE-SET Clause `acu5-31a` | 5-31 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu5-31a.ebnf) 8.1.3-10.2 | ✔ |
| 5.4.10 DATA RECORDS Clause `acu5-32a` | 5-32 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu5-32a.ebnf) 8.1.3-10.2 | ✔ |
| 5.4.11 LINAGE Clause `acu5-32b` | 5-32 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu5-32b.ebnf) 8.1.3-10.2 | ✔ |
| 5.5 WORKING-STORAGE Section `acu5-34a` | 5-34 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu5-34a.ebnf) 8.1.3-10.2 | ✔ |
| 5.6 LINKAGE Section `acu5-35a` | 5-35 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu5-35a.ebnf) 8.1.3-10.2 | ✔ |
| 5.7 Record Description Entry `acu5-36a` | 5-36 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu5-36a.ebnf) 8.1.3-10.2 | ✔ |
| 5.7.1 Data Description Entry, format 1 `acu5-37a` | 5-37 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu5-37a.ebnf) 8.1.3-10.2 | ✔ (known: 1) |
| 5.7.1 Data Description Entry, format 2 `acu5-38a` | 5-38 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu5-38a.ebnf) 8.1.3-10.2 | ✔ |
| 5.7.1 Data Description Entry, format 3 `acu5-38b` | 5-38 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu5-38b.ebnf) 8.1.3-10.2 | ✔ |
| 5.7.1 Data Description Entry, format 4 `acu5-38c` | 5-38 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu5-38c.ebnf) 8.1.3-10.2 | ✔ |
| 5.7.1.2 The data-name or FILLER clause `acu5-41a` | 5-41 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu5-41a.ebnf) 8.1.3-10.2 | ✔ |
| 5.7.1.3 REDEFINES clause `acu5-42a` | 5-42 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu5-42a.ebnf) 8.1.3-10.2 | ✔ |
| 5.7.1.4 IS EXTERNAL clause `acu5-44a` | 5-44 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu5-44a.ebnf) 8.1.3-10.2 | ✔ |
| 5.7.1.5 IS SPECIAL-NAMES clause `acu5-45a` | 5-45 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu5-45a.ebnf) 8.1.3-10.2 | ✔ (known: 1) |
| 5.7.1.6 IS EXTERNAL-FORM clause `acu5-46a` | 5-46 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu5-46a.ebnf) 8.1.3-10.2 | ✔ |
| 5.7.1.7 PICTURE clause `acu5-51a` | 5-51 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu5-51a.ebnf) 8.1.3-10.2 | ✔ |
| 5.7.1.8 USAGE clause `acu5-60a` | 5-60 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu5-60a.ebnf) 8.1.3-10.2 | ✔ (known: 1) |
| 5.7.1.9 SIGN clause `acu5-75a` | 5-75 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu5-75a.ebnf) 8.1.3-10.2 | ✔ |
| 5.7.1.10 OCCURS clause, format 1 `acu5-76a` | 5-76 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu5-76a.ebnf) 8.1.3-10.2 | ✔ |
| 5.7.1.10 OCCURS clause, format 2 `acu5-76b` | 5-76 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu5-76b.ebnf) 8.1.3-10.2 | ✔ |
| 5.7.1.11 SYNCHRONIZED clause `acu5-78a` | 5-78 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu5-78a.ebnf) 8.1.3-10.2 | ✔ |
| 5.7.1.12 JUSTIFIED clause `acu5-80a` | 5-80 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu5-80a.ebnf) 8.1.3-10.2 | ✔ |
| 5.7.1.13 BLANK WHEN ZERO clause `acu5-81a` | 5-81 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu5-81a.ebnf) 8.1.3-10.2 | ✔ |
| 5.7.1.14 VALUE clause, format 1 `acu5-82a` | 5-82 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu5-82a.ebnf) 8.1.3-10.2 | ✔ |
| 5.7.1.14 VALUE clause, format 2 `acu5-82b` | 5-82 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu5-82b.ebnf) 8.1.3-10.2 | ✔ |
| 5.7.1.14 VALUE clause, format 3 `acu5-82c` | 5-82 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu5-82c.ebnf) 8.1.3-10.2 | ✔ |
| 5.7.1.15 RENAMES clause `acu5-87a` | 5-87 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu5-87a.ebnf) 8.1.3-10.2 | ✔ |
| 5.8 Screen Section `acu5-89a` | 5-89 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu5-89a.ebnf) 8.1.3-10.2 | ✔ |
| 5.9 Screen Description Entry, format 1 `acu5-89b` | 5-89 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu5-89b.ebnf) 8.1.3-10.2 | ✔ (known: 25) |
| 5.9 Screen Description Entry, format 2 `acu5-92a` | 5-92 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu5-92a.ebnf) 8.1.3-10.2 | ✔ (known: 111) |
| 5.9 Screen Description Entry, format 3 `acu5-95a` | 5-95 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu5-95a.ebnf) 8.1.3-10.2 | ✔ (known: 36) |
| 5.9.1 PICTURE, FROM, TO, and USING Clauses `acu5-108a` | 5-108 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu5-108a.ebnf) 8.1.3-10.2 | ✔ |
| 5.9.2 VALUE Clause `acu5-110a` | 5-110 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu5-110a.ebnf) 8.1.3-10.2 | ✔ |
| 5.9.3 OCCURS Clause `acu5-110b` | 5-110 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu5-110b.ebnf) 8.1.3-10.2 | ✔ |
| 5.9.4 LINE Clause `acu5-114a` | 5-114 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu5-114a.ebnf) 8.1.3-10.2 | ✔ |
| 5.9.5 COLUMN Clause `acu5-115a` | 5-115 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu5-115a.ebnf) 8.1.3-10.2 | ✔ (known: 2) |
| 5.9.6 PROCEDURE Clause `acu5-117a` | 5-117 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu5-117a.ebnf) 8.1.3-10.2 | ✔ (known: 9) |

## `c6a`

Chapter 6. Procedure Division, 6.1 to 6.5, ACUCOBOL-GT 8.1.3 Reference Manual (reference/acucobol/acucobol-gt-8.1.3-reference-manual.pdf)

46 個のうち 46 個を転記済み。

| 構文図 | ページ | 仕様と版 | 厳格モード |
| --- | --- | --- | --- |
| 6.3.1 Relation Conditions, relation condition `acu6-8a` | 6-8 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-8a.ebnf) 8.1.3-10.2 | ✔ |
| 6.3.2 Class Condition, class condition `acu6-10a` | 6-10 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-10a.ebnf) 8.1.3-10.2 | ✔ |
| 6.3.3 Sign Condition, sign condition `acu6-11a` | 6-11 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-11a.ebnf) 8.1.3-10.2 | ✔ |
| 6.3.6 Complex Conditions, negated condition `acu6-13a` | 6-13 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-13a.ebnf) 8.1.3-10.2 | ✔ |
| 6.3.6.1 Combined conditions, combined condition `acu6-13b` | 6-13 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-13b.ebnf) 8.1.3-10.2 | ✔ |
| 6.3.8 Abbreviated Combined Relation Conditions, abbreviated combined relation condition `acu6-15a` | 6-15 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-15a.ebnf) 8.1.3-10.2 | ✔ |
| 6.4.9 Common Screen Options, AUTO Phrase `acu6-22a` | 6-22 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-22a.ebnf) 8.1.3-10.2 | ✔ |
| 6.4.9 Common Screen Options, BACKGROUND-STANDARD Phrases `acu6-22b` | 6-22 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-22b.ebnf) 8.1.3-10.2 | ✔ |
| 6.4.9 Common Screen Options, BELL Phrase `acu6-23a` | 6-23 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-23a.ebnf) 8.1.3-10.2 | ✔ |
| 6.4.9 Common Screen Options, COLOR Phrase `acu6-25a` | 6-25 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-25a.ebnf) 8.1.3-10.2 | ✔ |
| 6.4.9 Common Screen Options, COLUMN NUMBER Phrase `acu6-27a` | 6-27 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-27a.ebnf) 8.1.3-10.2 | ✔ |
| 6.4.9 Common Screen Options, CONTROL Phrase `acu6-28a` | 6-28 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-28a.ebnf) 8.1.3-10.2 | ✔ |
| 6.4.9 Common Screen Options, CONVERT Phrase `acu6-29a` | 6-29 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-29a.ebnf) 8.1.3-10.2 | ✔ |
| 6.4.9 Common Screen Options, DEFAULT Phrase `acu6-32a` | 6-32 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-32a.ebnf) 8.1.3-10.2 | ✔ (known: 3) |
| 6.4.9 Common Screen Options, ECHO Phrase `acu6-32b` | 6-32 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-32b.ebnf) 8.1.3-10.2 | ✔ |
| 6.4.9 Common Screen Options, ENABLED Phrase `acu6-33a` | 6-33 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-33a.ebnf) 8.1.3-10.2 | ✔ (known: 1) |
| 6.4.9 Common Screen Options, ERASE Phrase `acu6-33b` | 6-33 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-33b.ebnf) 8.1.3-10.2 | ✔ |
| 6.4.9 Common Screen Options, EVENT-LIST, AX-EVENT-LIST, EXCLUDE-EVENT-LIST Phrases `acu6-34a` | 6-34 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-34a.ebnf) 8.1.3-10.2 | ✔ (known: 3) |
| 6.4.9 Common Screen Options, FONT Phrase `acu6-35a` | 6-35 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-35a.ebnf) 8.1.3-10.2 | ✔ (known: 1) |
| 6.4.9 Common Screen Options, FULL Phrase `acu6-37a` | 6-37 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-37a.ebnf) 8.1.3-10.2 | ✔ |
| 6.4.9 Common Screen Options, HELP-ID Phrase `acu6-38a` | 6-38 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-38a.ebnf) 8.1.3-10.2 | ✔ (known: 1) |
| 6.4.9 Common Screen Options, IDENTIFICATION Phrase `acu6-39a` | 6-39 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-39a.ebnf) 8.1.3-10.2 | ✔ (known: 4) |
| 6.4.9 Common Screen Options, KEY Phrase `acu6-39b` | 6-39 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-39b.ebnf) 8.1.3-10.2 | ✔ (known: 1) |
| 6.4.9 Common Screen Options, LAYOUT-DATA Phrase `acu6-41a` | 6-41 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-41a.ebnf) 8.1.3-10.2 | ✔ (known: 1) |
| 6.4.9 Common Screen Options, LINE NUMBER Phrase `acu6-41b` | 6-41 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-41b.ebnf) 8.1.3-10.2 | ✔ |
| 6.4.9 Common Screen Options, LINES Phrase `acu6-43a` | 6-43 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-43a.ebnf) 8.1.3-10.2 | ✔ (known: 1) |
| 6.4.9 Common Screen Options, MAX-HEIGHT, MAX-WIDTH, MIN-HEIGHT, MIN-WIDTH Phrases `acu6-43b` | 6-43 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-43b.ebnf) 8.1.3-10.2 | ✔ (known: 4) |
| 6.4.9 Common Screen Options, NO ADVANCING Phrase `acu6-44a` | 6-44 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-44a.ebnf) 8.1.3-10.2 | ✔ (known: 2) |
| 6.4.9 Common Screen Options, NO ECHO Phrase `acu6-45a` | 6-45 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-45a.ebnf) 8.1.3-10.2 | ✔ |
| 6.4.9 Common Screen Options, OUTPUT Phrase `acu6-45b` | 6-45 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-45b.ebnf) 8.1.3-10.2 | ✔ (known: 1) |
| 6.4.9 Common Screen Options, PROMPT Phrase `acu6-45c` | 6-45 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-45c.ebnf) 8.1.3-10.2 | ✔ |
| 6.4.9 Common Screen Options, object-expression `acu6-49a` | 6-49 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-49a.ebnf) 8.1.3-10.2 | ✔ (known: 7) |
| 6.4.9 Common Screen Options, REQUIRED Phrase `acu6-50a` | 6-50 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-50a.ebnf) 8.1.3-10.2 | ✔ |
| 6.4.9 Common Screen Options, REVERSED Phrase `acu6-51a` | 6-51 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-51a.ebnf) 8.1.3-10.2 | ✔ |
| 6.4.9 Common Screen Options, SAME Phrase `acu6-51b` | 6-51 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-51b.ebnf) 8.1.3-10.2 | ✔ |
| 6.4.9 Common Screen Options, SCROLL Phrase `acu6-51c` | 6-51 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-51c.ebnf) 8.1.3-10.2 | ✔ (known: 5) |
| 6.4.9 Common Screen Options, SIZE Phrase (with a text entry field) `acu6-52a` | 6-52 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-52a.ebnf) 8.1.3-10.2 | ✔ |
| 6.4.9 Common Screen Options, SIZE Phrase (with Windows and Controls) `acu6-53a` | 6-53 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-53a.ebnf) 8.1.3-10.2 | ✔ (known: 1) |
| 6.4.9 Common Screen Options, TAB Phrase `acu6-55a` | 6-55 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-55a.ebnf) 8.1.3-10.2 | ✔ |
| 6.4.9 Common Screen Options, TITLE Phrase `acu6-55b` | 6-55 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-55b.ebnf) 8.1.3-10.2 | ✔ (known: 3) |
| 6.4.9 Common Screen Options, UNDERLINED Phrase `acu6-55c` | 6-55 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-55c.ebnf) 8.1.3-10.2 | ✔ |
| 6.4.9 Common Screen Options, UPON Phrase `acu6-56a` | 6-56 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-56a.ebnf) 8.1.3-10.2 | ✔ |
| 6.4.9 Common Screen Options, VALUE Phrase `acu6-57a` | 6-57 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-57a.ebnf) 8.1.3-10.2 | ✔ (known: 1) |
| 6.4.9 Common Screen Options, VISIBLE Phrase `acu6-58a` | 6-58 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-58a.ebnf) 8.1.3-10.2 | ✔ (known: 1) |
| 6.5 Procedure Division Format, format 1 `acu6-59a` | 6-59 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-59a.ebnf) 8.1.3-10.2 | ✔ |
| 6.5 Procedure Division Format, format 2 `acu6-59b` | 6-59 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-59b.ebnf) 8.1.3-10.2 | ✔ |

## `c6b`

Chapter 6. Procedure Division, 6.6 Procedure Division Statements, ACCEPT to DIVIDE, ACUCOBOL-GT 8.1.3 Reference Manual (reference/acucobol/acucobol-gt-8.1.3-reference-manual.pdf)

61 個のうち 61 個を転記済み。

| 構文図 | ページ | 仕様と版 | 厳格モード |
| --- | --- | --- | --- |
| 6.6 ACCEPT Statement, format 1 `acu6-64a` | 6-64 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-64a.ebnf) 8.1.3-10.2 | ✔ (known: 29) |
| 6.6 ACCEPT Statement, format 2 `acu6-67a` | 6-67 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-67a.ebnf) 8.1.3-10.2 | ✔ (known: 10) |
| 6.6 ACCEPT Statement, format 3 `acu6-68a` | 6-68 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-68a.ebnf) 8.1.3-10.2 | ✔ (known: 2) |
| 6.6 ACCEPT Statement, format 4 `acu6-68b` | 6-68 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-68b.ebnf) 8.1.3-10.2 | ✔ (known: 3) |
| 6.6 ACCEPT Statement, format 5 `acu6-68c` | 6-68 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-68c.ebnf) 8.1.3-10.2 | ✔ (known: 6) |
| 6.6 ACCEPT Statement, format 6 `acu6-69a` | 6-69 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-69a.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 ACCEPT Statement, format 7 `acu6-69b` | 6-69 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-69b.ebnf) 8.1.3-10.2 | ✔ (known: 66) |
| 6.6 ACCEPT Statement, format 8 `acu6-70a` | 6-70 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-70a.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 ACCEPT Statement, format 9 `acu6-70b` | 6-70 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-70b.ebnf) 8.1.3-10.2 | ✔ (known: 6) |
| 6.6 ACCEPT Statement, format 10 (HP COBOL) `acu6-70c` | 6-70 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-70c.ebnf) 8.1.3-10.2 | ✔ (known: 1) |
| 6.6 ACCEPT Statement, format 11 (HP COBOL) `acu6-70d` | 6-70 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-70d.ebnf) 8.1.3-10.2 | ✔ (known: 9) |
| 6.6 ACCEPT Statement, format 12 (HP COBOL) `acu6-71a` | 6-71 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-71a.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 ACCEPT Statement, format 13 `acu6-71b` | 6-71 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-71b.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 ADD Statement, format 1 `acu6-104a` | 6-104 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-104a.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 ADD Statement, format 2 `acu6-104b` | 6-104 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-104b.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 ADD Statement, format 3 `acu6-105a` | 6-105 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-105a.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 ADD Statement, format 4 `acu6-105b` | 6-105 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-105b.ebnf) 8.1.3-10.2 | ✔ (known: 4) |
| 6.6 ALTER Statement `acu6-108a` | 6-108 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-108a.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 CALL Statement, format 1 `acu6-109a` | 6-109 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-109a.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 CALL Statement, format 2 `acu6-109b` | 6-109 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-109b.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 CALL Statement, format 3 `acu6-110a` | 6-110 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-110a.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 CALL Statement, format 4 (HP COBOL) `acu6-110b` | 6-110 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-110b.ebnf) 8.1.3-10.2 | ✔ (known: 5) |
| 6.6 CANCEL Statement, format 1 `acu6-118a` | 6-118 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-118a.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 CANCEL Statement, format 2 `acu6-118b` | 6-118 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-118b.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 CANCEL Statement, format 3 `acu6-118c` | 6-118 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-118c.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 CHAIN Statement `acu6-119a` | 6-119 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-119a.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 CLOSE Statement, format 1 `acu6-121a` | 6-121 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-121a.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 CLOSE Statement, format 2 `acu6-121b` | 6-121 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-121b.ebnf) 8.1.3-10.2 | ✔ (known: 3) |
| 6.6 COMMIT Statement `acu6-123a` | 6-123 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-123a.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 COMPUTE Statement `acu6-124a` | 6-124 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-124a.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 CONTINUE Statement `acu6-125a` | 6-125 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-125a.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 CREATE Statement, format 1 `acu6-126a` | 6-126 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-126a.ebnf) 8.1.3-10.2 | ✔ (known: 15) |
| 6.6 CREATE Statement, format 2 `acu6-126b` | 6-126 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-126b.ebnf) 8.1.3-10.2 | ✔ (known: 18) |
| 6.6 DELETE Statement, format 1 `acu6-130a` | 6-130 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-130a.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 DELETE Statement, format 2 `acu6-130b` | 6-130 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-130b.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 DESTROY Statement, format 1 `acu6-132a` | 6-132 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-132a.ebnf) 8.1.3-10.2 | ✔ (known: 3) |
| 6.6 DESTROY Statement, format 2 `acu6-132b` | 6-132 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-132b.ebnf) 8.1.3-10.2 | ✔ (known: 2) |
| 6.6 DESTROY Statement, format 3 `acu6-132c` | 6-132 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-132c.ebnf) 8.1.3-10.2 | ✔ (known: 36) |
| 6.6 DISPLAY Statement, format 1 `acu6-137a` | 6-137 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-137a.ebnf) 8.1.3-10.2 | ✔ (known: 11) |
| 6.6 DISPLAY Statement, format 2 `acu6-141a` | 6-141 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-141a.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 DISPLAY Statement, format 3 `acu6-143a` | 6-143 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-143a.ebnf) 8.1.3-10.2 | ✔ (known: 14) |
| 6.6 DISPLAY Statement, format 4 `acu6-152a` | 6-152 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-152a.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 DISPLAY Statement, format 5 `acu6-153a` | 6-153 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-153a.ebnf) 8.1.3-10.2 | ✔ (known: 28) |
| 6.6 DISPLAY Statement, format 6 `acu6-156a` | 6-156 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-156a.ebnf) 8.1.3-10.2 | ✔ (known: 26) |
| 6.6 DISPLAY Statement, format 7 `acu6-159a` | 6-159 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-159a.ebnf) 8.1.3-10.2 | ✔ (known: 6) |
| 6.6 DISPLAY Statement, format 8 `acu6-160a` | 6-160 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-160a.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 DISPLAY Statement, format 9 `acu6-160b` | 6-160 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-160b.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 DISPLAY Statement, format 10 `acu6-163a` | 6-163 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-163a.ebnf) 8.1.3-10.2 | ✔ (known: 4) |
| 6.6 DISPLAY Statement, format 11 `acu6-164a` | 6-164 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-164a.ebnf) 8.1.3-10.2 | ✔ (known: 64) |
| 6.6 DISPLAY Statement, format 12 `acu6-183a` | 6-183 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-183a.ebnf) 8.1.3-10.2 | ✔ (known: 60) |
| 6.6 DISPLAY Statement, format 13 `acu6-193a` | 6-193 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-193a.ebnf) 8.1.3-10.2 | ✔ (known: 3) |
| 6.6 DISPLAY Statement, format 14 `acu6-197a` | 6-197 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-197a.ebnf) 8.1.3-10.2 | ✔ (known: 37) |
| 6.6 DISPLAY Statement, format 15 `acu6-205a` | 6-205 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-205a.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 DISPLAY Statement, format 16 `acu6-209a` | 6-209 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-209a.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 DISPLAY Statement, format 17 `acu6-212a` | 6-212 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-212a.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 DISPLAY Statement, format 18 `acu6-213a` | 6-213 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-213a.ebnf) 8.1.3-10.2 | ✔ (known: 3) |
| 6.6 DIVIDE Statement, format 1 `acu6-216a` | 6-216 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-216a.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 DIVIDE Statement, format 2 `acu6-216b` | 6-216 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-216b.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 DIVIDE Statement, format 3 `acu6-216c` | 6-216 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-216c.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 DIVIDE Statement, format 4 `acu6-216d` | 6-216 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-216d.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 DIVIDE Statement, format 5 `acu6-217a` | 6-217 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-217a.ebnf) 8.1.3-10.2 | ✔ |

## `c6c`

Chapter 6. Procedure Division, 6.6 Procedure Division Statements, ENTRY to XML PARSE, ACUCOBOL-GT 8.1.3 Reference Manual (reference/acucobol/acucobol-gt-8.1.3-reference-manual.pdf)

83 個のうち 83 個を転記済み。

| 構文図 | ページ | 仕様と版 | 厳格モード |
| --- | --- | --- | --- |
| 6.6 ENTRY Statement `acu6-219a` | 6-219 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-219a.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 EVALUATE Statement `acu6-221a` | 6-221 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-221a.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 EXHIBIT Statement `acu6-226a` | 6-226 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-226a.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 EXIT Statement, format 1 `acu6-227a` | 6-227 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-227a.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 EXIT Statement, format 2 `acu6-227b` | 6-227 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-227b.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 EXIT Statement, format 3 `acu6-227c` | 6-227 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-227c.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 EXIT Statement, format 4 `acu6-227d` | 6-227 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-227d.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 GOBACK Statement `acu6-229a` | 6-229 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-229a.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 GO TO Statement, format 1 `acu6-230a` | 6-230 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-230a.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 GO TO Statement, format 2 `acu6-230b` | 6-230 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-230b.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 IF Statement `acu6-231a` | 6-231 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-231a.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 INITIALIZE Statement `acu6-232a` | 6-232 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-232a.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 INQUIRE Statement, format 1 `acu6-234a` | 6-234 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-234a.ebnf) 8.1.3-10.2 | ✔ (known: 242) |
| 6.6 INQUIRE Statement, format 2 `acu6-236a` | 6-236 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-236a.ebnf) 8.1.3-10.2 | ✔ (known: 48) |
| 6.6 INSPECT Statement, format 1 `acu6-245a` | 6-245 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-245a.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 INSPECT Statement, format 2 `acu6-246a` | 6-246 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-246a.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 INSPECT Statement, format 3 `acu6-246b` | 6-246 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-246b.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 LOCK Statement `acu6-256a` | 6-256 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-256a.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 MERGE Statement `acu6-257a` | 6-257 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-257a.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 MODIFY Statement, format 1 `acu6-267a` | 6-267 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-267a.ebnf) 8.1.3-10.2 | ✔ (known: 407) |
| 6.6 MODIFY Statement, format 2 `acu6-270a` | 6-270 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-270a.ebnf) 8.1.3-10.2 | ✔ (known: 55) |
| 6.6 MOVE Statement, format 1 `acu6-283a` | 6-283 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-283a.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 MOVE Statement, format 2 `acu6-283b` | 6-283 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-283b.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 MOVE Statement, format 3 `acu6-283c` | 6-283 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-283c.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 MULTIPLY Statement, format 1 `acu6-287a` | 6-287 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-287a.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 MULTIPLY Statement, format 2 `acu6-287b` | 6-287 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-287b.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 NEXT SENTENCE Statement `acu6-288a` | 6-288 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-288a.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 OPEN Statement `acu6-288b` | 6-288 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-288b.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 PERFORM Statement, format 1 `acu6-293a` | 6-293 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-293a.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 PERFORM Statement, format 2 `acu6-293b` | 6-293 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-293b.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 PERFORM Statement, format 3 `acu6-294a` | 6-294 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-294a.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 PERFORM Statement, format 4 `acu6-294b` | 6-294 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-294b.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 READ Statement, format 1 `acu6-300a` | 6-300 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-300a.ebnf) 8.1.3-10.2 | ✔ (known: 1) |
| 6.6 READ Statement, format 2 `acu6-300b` | 6-300 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-300b.ebnf) 8.1.3-10.2 | ✔ (known: 1) |
| 6.6 RECEIVE Statement `acu6-305a` | 6-305 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-305a.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 RELEASE Statement `acu6-308a` | 6-308 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-308a.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 RETURN Statement `acu6-309a` | 6-309 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-309a.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 REWRITE Statement `acu6-311a` | 6-311 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-311a.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 ROLLBACK Statement `acu6-313a` | 6-313 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-313a.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 SEARCH Statement, format 1 `acu6-314a` | 6-314 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-314a.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 SEARCH Statement, format 2 `acu6-315a` | 6-315 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-315a.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 SEND Statement `acu6-325a` | 6-325 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-325a.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 SET Statement, format 1 `acu6-327a` | 6-327 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-327a.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 SET Statement, format 2 `acu6-327b` | 6-327 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-327b.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 SET Statement, format 3 `acu6-327c` | 6-327 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-327c.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 SET Statement, format 4 `acu6-327d` | 6-327 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-327d.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 SET Statement, format 5 `acu6-328a` | 6-328 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-328a.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 SET Statement, format 6 `acu6-328b` | 6-328 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-328b.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 SET Statement, format 7 `acu6-328c` | 6-328 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-328c.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 SET Statement, format 8 `acu6-328d` | 6-328 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-328d.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 SET Statement, format 9 `acu6-328e` | 6-328 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-328e.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 SET Statement, format 10 `acu6-328f` | 6-328 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-328f.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 SET Statement, format 11 `acu6-328g` | 6-328 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-328g.ebnf) 8.1.3-10.2 | ✔ (known: 4) |
| 6.6 SET Statement, format 12 `acu6-328h` | 6-328 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-328h.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 SET Statement, format 13 `acu6-328i` | 6-328 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-328i.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 SORT Statement `acu6-336a` | 6-336 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-336a.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 SORT Statement, SORT of a table `acu6-344a` | 6-344 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-344a.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 START Statement, format 1 `acu6-350a` | 6-350 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-350a.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 START Statement, format 2 `acu6-351a` | 6-351 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-351a.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 STOP Statement, format 1 `acu6-354a` | 6-354 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-354a.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 STOP Statement, format 2 `acu6-354b` | 6-354 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-354b.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 STOP Statement, format 3 `acu6-354c` | 6-354 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-354c.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 STRING Statement `acu6-356a` | 6-356 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-356a.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 SUBTRACT Statement, format 1 `acu6-360a` | 6-360 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-360a.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 SUBTRACT Statement, format 2 `acu6-361a` | 6-361 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-361a.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 SUBTRACT Statement, format 3 `acu6-361b` | 6-361 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-361b.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 SUBTRACT Statement, format 4 `acu6-361c` | 6-361 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-361c.ebnf) 8.1.3-10.2 | ✔ (known: 4) |
| 6.6 UNLOCK Statement, format 1 `acu6-363a` | 6-363 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-363a.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 UNLOCK Statement, format 2 `acu6-363b` | 6-363 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-363b.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 UNLOCK Statement, format 3 `acu6-363c` | 6-363 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-363c.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 UNSTRING Statement `acu6-365a` | 6-365 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-365a.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 USE Statement, format 1 `acu6-374a` | 6-374 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-374a.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 USE Statement, format 2 `acu6-374b` | 6-374 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-374b.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 USE Statement, format 3 `acu6-374c` | 6-374 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-374c.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 USE Statement, format 4 `acu6-374d` | 6-374 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-374d.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 USE Statement, format 5 `acu6-374e` | 6-374 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-374e.ebnf) 8.1.3-10.2 | ✔ (known: 8) |
| 6.6 USE Statement, format 6 `acu6-374f` | 6-374 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-374f.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 WAIT Statement `acu6-382a` | 6-382 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-382a.ebnf) 8.1.3-10.2 | ✔ (known: 1) |
| 6.6 WRITE Statement, format 1 `acu6-384a` | 6-384 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-384a.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 WRITE Statement, format 2 `acu6-385a` | 6-385 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-385a.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 WRITE Statement, format 3 `acu6-385b` | 6-385 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-385b.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 XML GENERATE Statement `acu6-390a` | 6-390 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-390a.ebnf) 8.1.3-10.2 | ✔ |
| 6.6 XML PARSE Statement `acu6-397a` | 6-397 | [spec](../../../../crates/cobaltite-parser/tests/diagrams/acucobol/acu6-397a.ebnf) 8.1.3-10.2 | ✔ |

`crates/cobaltite-parser/tests/diagrams.rs` のテスト `syntax_diagram_overview_is_current` が作ります。手で編集しないでください： `COBALTITE_WRITE_OVERVIEW=1 cargo test -p cobaltite-parser --test diagrams syntax_diagram_overview`.
