# Syntax diagrams: IBM Enterprise COBOL

298 of 300 diagrams of the newest version are transcribed, in 315 specifications (`crates/cobaltite-parser/tests/diagrams/ibm/`). Versions: 4.2, 5.2, 6.1, 6.2, 6.3, 6.4.

The column "Strict mode": ✔ checked by the test; `known:` the number of sentences which the grammar does otherwise on purpose, each with its reason in the spec; `before:` what the levels before the first version of the diagram do with its syntax; ✘ not transcribed; – no syntax to check. The versions are those of each specification file.

Parts:

- `p1`: Part 1. COBOL language structure, Enterprise COBOL for z/OS 6.4 Language Reference (SC27-8713-03) (13/13)
- `p2`: Part 2. COBOL source unit structure, Enterprise COBOL for z/OS 6.4 Language Reference (SC27-8713-03) (6/6)
- `p3`: Part 3. IDENTIFICATION DIVISION, Enterprise COBOL for z/OS 6.4 Language Reference (SC27-8713-03) (7/7)
- `p4`: Part 4. ENVIRONMENT DIVISION, Enterprise COBOL for z/OS 6.4 Language Reference (SC27-8713-03) (21/23)
- `p5`: Part 5. DATA DIVISION, Enterprise COBOL for z/OS 6.4 Language Reference (SC27-8713-03) (32/32)
- `p6`: Part 6. PROCEDURE DIVISION, Enterprise COBOL for z/OS 6.4 Language Reference (SC27-8713-03) (104/104)
- `p7`: Part 7. Intrinsic functions, Enterprise COBOL for z/OS 6.4 Language Reference (SC27-8713-03) (86/86)
- `p8`: Part 8. Compiler-directing statements and compiler directives, Enterprise COBOL for z/OS 6.4 Language Reference (SC27-8713-03) (27/27)
- `p9`: Appendixes, Enterprise COBOL for z/OS 6.4 Language Reference (SC27-8713-03) (2/2)

## `p1`

Part 1. COBOL language structure, Enterprise COBOL for z/OS 6.4 Language Reference (SC27-8713-03)

13 of 13 transcribed.

| Diagram | Page | Specification and versions | Strict mode |
| --- | --- | --- | --- |
| Note Before using this information and the product it supports, be sur `front2a` | pdf 2 | – | – not syntax |
| Format STATEMENT required item `front21a` | pdf 21 | – | – not syntax |
| Format STATEMENT optional item `front21b` | pdf 21 | – | – not syntax |
| Format STATEMENT required choice 1 required choice 2 `front21c` | pdf 21 | – | – not syntax |
| Format STATEMENT optional choice 1 optional choice 2 `front22a` | pdf 22 | – | – not syntax |
| Format STATEMENT repeatable item `front22b` | pdf 22 | – | – not syntax |
| Format STATEMENT 1 identifier-1 2 item 1 literal-1 TO 3 4 identifier-3 `front22c` | pdf 22 | – | – not syntax |
| Format mantissa E exponent + + - - `lr45a` | 45 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr45a.ebnf) 4.2-6.4 | ✔ |
| Format text-name-1 IN OF library-name-1 `lr68a` | 68 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr68a.ebnf) 4.2-6.4 | ✔ |
| Format 1 paragraph-name-1 IN OF section-name-1 `lr68b` | 68 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr68b.ebnf) 4.2-6.4 | ✔ |
| Format 2 section-name-1 `lr68c` | 68 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr68c.ebnf) 4.2-6.4 | ✔ |
| Format data-name-1 `lr69a` | 69 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr69a.ebnf) 4.2-6.4 | ✔ |
| Format 1 data-name-1 IN data-name-2 IN OF ( ( subscript OF ) leftmost- `lr69b` | 69 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr69b.ebnf) 4.2-6.4 | ✔ |
| Format 2 condition-name-1 IN data-name-1 OF IN OF file-name-1 data-nam `lr70a` | 70 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr70a.ebnf) 4.2-6.4 | ✔ |
| Format 3 LINAGE-COUNTER IN OF file-name-2 `lr70b` | 70 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr70b.ebnf) 4.2-6.4 | ✔ |
| Format 1: condition-name in data division condition-name-1 IN data-nam `lr71a` | 71 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr71a.ebnf) 4.2-6.4 | ✔ |
| Format 2: condition-name in SPECIAL-NAMES paragraph condition-name-1 I `lr71b` | 71 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr71b.ebnf) 4.2-6.4 | ✔ |
| Format condition-name-1 IN data-name-1 data-name-2 OF ( IN file-name-1 `lr72a` | 72 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr72a.ebnf) 4.2-6.4 | ✔ |
| Format: reference modification data-name-1 FUNCTION function-name-1 ( `lr75a` | 75 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr75a.ebnf) 4.2-6.4 | ✔ (known: 6) |
| Format FUNCTION function-name-1 ( reference-modifier argument-1 ) `lr77a` | 77 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr77a.ebnf) 4.2-6.4 | ✔ (known: 6) |

## `p2`

Part 2. COBOL source unit structure, Enterprise COBOL for z/OS 6.4 Language Reference (SC27-8713-03)

6 of 6 transcribed.

| Diagram | Page | Specification and versions | Strict mode |
| --- | --- | --- | --- |
| mat: COBOL source program IDENTIFICATION DIVISION. PROGRAM-ID program- `lr84a` | 84 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr84a.ebnf) 4.2-6.4 | ✔ |
| Format: sequence of COBOL source programs COBOL-source-program `lr85a` | 85 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr85a.ebnf) 4.2-6.4 | ✔ |
| mat: COBOL class definition IDENTIFICATION DIVISION. CLASS-ID . class- `lr91a` | 91 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr91a.ebnf) 4.2-6.4 | ✔ |
| at: method definition IDENTIFICATION DIVISION. METHOD-ID method-name-1 `lr93a` | 93 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr93a.ebnf) 4.2-6.4 | ✔ |
| mat: COBOL user-defined function definition IDENTIFICATION DIVISION. F `lr95a` | 95 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr95a.ebnf) 6.4 | ✔ (before: flagged) |
| mat: COBOL function prototype definition IDENTIFICATION DIVISION. FUNC `lr97a` | 97 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr97a.ebnf) 6.4 | ✔ (before: flagged) |

## `p3`

Part 3. IDENTIFICATION DIVISION, Enterprise COBOL for z/OS 6.4 Language Reference (SC27-8713-03)

7 of 7 transcribed.

| Diagram | Page | Specification and versions | Strict mode |
| --- | --- | --- | --- |
| Format: program identification division IDENTIFICATION DIVISION. PROGR `lr101a` | 101 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr101a.ebnf) 4.2-6.4 | ✔ |
| Format: class identification division IDENTIFICATION DIVISION. CLASS-I `lr105a` | 105 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr105a.ebnf) 4.2-6.4 | ✔ |
| Format: factory identification division IDENTIFICATION ID DIVISION. FA `lr107a` | 107 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr107a.ebnf) 4.2-6.4 | ✔ |
| Format: object identification division IDENTIFICATION ID DIVISION. OBJ `lr109a` | 109 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr109a.ebnf) 4.2-6.4 | ✔ |
| Format: method identification division IDENTIFICATION DIVISION. METHOD `lr111a` | 111 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr111a.ebnf) 4.2-6.4 | ✔ |
| Format: function identification division IDENTIFICATION DIVISION. FUNC `lr114a` | 114 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr114a.ebnf) 6.4 | ✔ (known: 6, before: flagged) |
| Format: function prototype identification division IDENTIFICATION DIVI `lr115a` | 115 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr115a.ebnf) 6.4 | ✔ (before: flagged) |

## `p4`

Part 4. ENVIRONMENT DIVISION, Enterprise COBOL for z/OS 6.4 Language Reference (SC27-8713-03)

21 of 23 transcribed.

| Diagram | Page | Specification and versions | Strict mode |
| --- | --- | --- | --- |
| Format: CONFIGURATION SECTION. source-computer-paragraph object-comput `lr121a` | 121 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr121a.ebnf) 4.2-6.4 | ✔ |
| Format SOURCE-COMPUTER. computer-name . DEBUGGING MODE WITH `lr122a` | 122 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr122a.ebnf) 4.2-6.4 | ✔ |
| mat BJECT-COMPUTER. computer-name entry 1 MEMORY integer SIZE WORDS CH `lr123a` | 123 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr123a.ebnf) 4.2-6.4 | ✔ |
| Format: SPECIAL-NAMES paragraph SPECIAL-NAMES. environment-name-1 mnem `lr125a` | 125 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr125a.ebnf) 4.2-6.4 | ✔ |
| Format: environment variable for XML schema in an MVS data set, DSN op `lr132a` | 132 | – | – no rule of the grammar (inside a word) |
| Format: environment variable for XML schema in a z/OS UNIX file, PATH `lr132b` | 132 | – | – no rule of the grammar (inside a word) |
| at: REPOSITORY paragraph POSITORY. CLASS class-name-1 external-class-n `lr133a` | 133 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr133a.ebnf) 6.4<br>[@4.2-6.2](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr133a@4.2-6.2.ebnf) 4.2-6.2<br>[@6.3](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr133a@6.3.ebnf) 6.3 | ✔ |
| Format: input-output section INPUT-OUTPUT SECTION. FILE-CONTROL. file- `lr137a` | 137 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr137a.ebnf) 4.2-6.4 | ✔ |
| at 1: sequential-file-control-entry LECT file-name-1 ASSIGN OPTIONAL a `lr139a` | 139 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr139a.ebnf) 4.2-6.4 | ✔ |
| mat 2: indexed-file-control-entry CT file-name-1 ASSIGN OPTIONAL assig `lr140a` | 140 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr140a.ebnf) 4.2-6.4 | ✔ |
| at 3: relative-file-control-entry ECT file-name-1 ASSIGN OPTIONAL assi `lr141a` | 141 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr141a.ebnf) 4.2-6.4 | ✔ |
| at 4: line-sequential-file-control-entry LECT file-name-1 ASSIGN OPTIO `lr141b` | 141 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr141b.ebnf) 4.2-6.4 | ✔ |
| Format: assignment-name for QSAM files name label- S- `lr142a` | 142 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr142a.ebnf) 6.4 | ✔ checked at run time |
| Format: assignment-name for VSAM sequential file ASlabel- name `lr142b` | 142 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr142b.ebnf) 6.4 | ✔ checked at run time |
| Format: assignment-name for line-sequential, VSAM indexed, or VSAM rel `lr142c` | 142 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr142c.ebnf) 6.4 | ✔ checked at run time |
| Format: environment variable for QSAM files, DSN option DSN( data-set- `lr144a` | 144 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr144a.ebnf) 6.4 | ✔ checked at run time |
| Format: environment variable for QSAM files, PATH option PATH( path-na `lr144b` | 144 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr144b.ebnf) 6.4 | ✔ checked at run time |
| Format: environment variable for line-sequential files PATH( path-name `lr145a` | 145 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr145a.ebnf) 6.4 | ✔ checked at run time |
| Format: environment variable for VSAM files, DSN option DSN( data-set- `lr145b` | 145 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr145b.ebnf) 6.4 | ✔ checked at run time |
| mat: QSAM-i-o-control-entry RERUN assignment-name-1 ON phrase 1 EVERY `lr154a` | 154 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr154a.ebnf) 4.2-6.4 | ✔ |
| mat: VSAM-i-o-control-entry RERUN assignment-name-1 ON file-name-1 SAM `lr154b` | 154 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr154b.ebnf) 4.2-6.4 | ✔ |
| at: line-sequential-i-o-control-entry ME file-name-3 RECORD AREA FOR f `lr155a` | 155 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr155a.ebnf) 4.2-6.4 | ✔ |
| mat: sort/merge-i-o-control-entry RERUN assignment-name-1 ON SAME RECO `lr155b` | 155 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr155b.ebnf) 4.2-6.4 | ✔ |

## `p5`

Part 5. DATA DIVISION, Enterprise COBOL for z/OS 6.4 Language Reference (SC27-8713-03)

32 of 32 transcribed.

| Diagram | Page | Specification and versions | Strict mode |
| --- | --- | --- | --- |
| at: program and method data division TA DIVISION. FILE SECTION. file-d `lr162a` | 162 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr162a.ebnf) 4.2-6.4 | ✔ |
| at: object and factory data division TA DIVISION. WORKING-STORAGE SECT `lr162b` | 162 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr162b.ebnf) 4.2-6.4 | ✔ |
| at: function prototype data division TA DIVISION. LINKAGE SECTION. rec `lr163a` | 163 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr163a.ebnf) 6.4 | ✔ (before: flagged) |
| mat 1: sequential file description entry file-name-1 se 1 EXTERNAL GLO `lr179a` | 179 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr179a.ebnf) 4.2-6.4 | ✔ |
| mat 2: relative or indexed file description entry D file-name-1 EXTERN `lr181a` | 181 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr181a.ebnf) 4.2-6.4 | ✔ |
| mat 3: line-sequential file description entry D file-name-1 EXTERNAL G `lr182a` | 182 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr182a.ebnf) 4.2-6.4 | ✔ |
| mat 4: sort/merge file description entry file-name-1 RECORD integer-3 `lr183a` | 183 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr183a.ebnf) 4.2-6.4 | ✔ |
| FOOTING data-name-6 WITH AT integer-9 TOP LINES AT LINES AT data-name- `lr184a` | 184 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr183a.ebnf) 4.2-6.4 | ✔ |
| Format 1 RECORD integer-3 CONTAINS CHARACTERS `lr186a` | 186 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr186a.ebnf) 4.2-6.4 | ✔ |
| Format 2 RECORD integer-4 CONTAINS TO integer-5 CHARACTERS `lr187a` | 187 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr187a.ebnf) 4.2-6.4 | ✔ |
| Format 3 RECORD VARYING IN IS integer-6 SIZE TO FROM DEPENDING data-na `lr187b` | 187 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr187b.ebnf) 4.2-6.4 | ✔ |
| at 1: data description entry el-number data-name-1 redefines-clause FI `lr193a` | 193 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr193a.ebnf) 6.3-6.4<br>[@4.2](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr193a@4.2.ebnf) 4.2<br>[@5.2-6.2](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr193a@5.2-6.2.ebnf) 5.2-6.2 | ✔ |
| Format 2: renames 66 data-name-1 renames-clause. `lr193b` | 193 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr193b.ebnf) 4.2-6.4 | ✔ |
| Format 3: condition-name 88 condition-name-1 value-clause. `lr194a` | 194 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr194a.ebnf) 4.2-6.4 | ✔ |
| Format level-number data-name-1 FILLER `lr194b` | 194 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr194b.ebnf) 4.2-6.4 | ✔ |
| Format ZERO BLANK WHEN ZEROS ZEROES `lr195a` | 195 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr195a.ebnf) 4.2-6.4 | ✔ |
| Format DYNAMIC LENGTH LIMIT integer-1 IS `lr196a` | 196 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr196a.ebnf) 6.3-6.4 | ✔ (before: flagged) |
| Format JUSTIFIED JUST RIGHT `lr198a` | 198 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr198a.ebnf) 4.2-6.4 | ✔ |
| Format GROUP-USAGE NATIONAL IS UTF-8 `lr198b` | 198 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr198b.ebnf) 6.3-6.4<br>[@4.2-6.2](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr198b@4.2-6.2.ebnf) 4.2-6.2 | ✔ |
| Format 1: fixed-length tables OCCURS integer-2 TIMES ASCENDING DESCEND `lr201a` | 201 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr201a.ebnf) 4.2-6.4 | ✔ |
| Format 2: variable-length tables OCCURS integer-2 integer-1 TO DEPENDI `lr204a` | 204 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr204a.ebnf) 5.2-6.4<br>[@4.2](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr204a@4.2.ebnf) 4.2 | ✔ |
| Format PICTURE character-string IS PIC BYTE-LENGTH integer-1 IS `lr207a` | 207 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr207a.ebnf) 6.3-6.4<br>[@4.2-6.2](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr207a@4.2-6.2.ebnf) 4.2-6.2 | ✔ (known: 18) |
| A character position that can contain only a letter of the Latin alpha `lr208a` | 208 | – | – not syntax |
| A DBCS character position when specified with usage DISPLAY-1 or when `lr209a` | 209 | – | – not syntax |
| A character position that contains a numeral. Each nine specifies one `lr210a` | 210 | – | – not syntax |
| Format + - mantissa E + - exponent `lr214a` | 214 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr214a.ebnf) 4.2-6.4 | ✔ |
| Format level-number REDEFINES data-name-1 FILLER data-name-2 `lr225a` | 225 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr225a.ebnf) 4.2-6.4 | ✔ |
| Format 66 data-name-1 RENAMES data-name-2 THROUGH THRU data-name-3 `lr228a` | 228 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr228a.ebnf) 4.2-6.4 | ✔ |
| Format LEADING SIGN TRAILING IS SEPARATE CHARACTER `lr230a` | 230 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr230a.ebnf) 4.2-6.4 | ✔ |
| Format SYNCHRONIZED SYNC LEFT RIGHT `lr231a` | 231 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr231a.ebnf) 4.2-6.4 | ✔ |
| Format 1 BINARY NATIVE USAGE IS COMP NATIVE COMP-1 NATIVE COMP-2 NATIV `lr237a` | 237 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr237a.ebnf) 6.3-6.4<br>[@4.2-6.2](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr237a@4.2-6.2.ebnf) 4.2-6.2 | ✔ |
| Format 1: literal value VALUE literal IS `lr245a` | 245 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr245a.ebnf) 4.2-6.4 | ✔ |
| Format 2: condition-name value 88 condition-name-1 VALUE IS VALUES ARE `lr248a` | 248 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr248a.ebnf) 6.2-6.4<br>[@4.2-6.1](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr248a@4.2-6.1.ebnf) 4.2-6.1 | ✔ |
| National group item (treated as elementary data item of class national `lr250a` | 250 | – | – not syntax |
| Format 3: NULL value VALUE NULL IS NULLS `lr251a` | 251 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr251a.ebnf) 4.2-6.4 | ✔ |
| Format VOLATILE `lr252a` | 252 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr252a.ebnf) 5.2-6.4 | ✔ (before: flagged) |

## `p6`

Part 6. PROCEDURE DIVISION, Enterprise COBOL for z/OS 6.4 Language Reference (SC27-8713-03)

104 of 104 transcribed.

| Diagram | Page | Specification and versions | Strict mode |
| --- | --- | --- | --- |
| mat: procedure division procedure-division-header factory-or-object-pr `lr257a` | 257 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr257a.ebnf) 6.4<br>[@4.2-6.3](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr257a@4.2-6.3.ebnf) 4.2-6.3 | ✔ |
| Format: program procedure division header PROCEDURE DIVISION data-name `lr259a` | 259 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr259a.ebnf) 4.2-6.4 | ✔ |
| Format: factory and object procedure division header PROCEDURE DIVISIO `lr259b` | 259 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr259b.ebnf) 4.2-6.4 | ✔ |
| Format: method procedure division header PROCEDURE DIVISION USING VALU `lr259c` | 259 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr259c.ebnf) 4.2-6.4 | ✔ |
| Format: function procedure division header PROCEDURE DIVISION data-nam `lr260a` | 260 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr260a.ebnf) 6.4 | ✔ (before: flagged) |
| Format: function prototype procedure division header PROCEDURE DIVISIO `lr260b` | 260 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr260b.ebnf) 6.4 | ✔ (before: flagged) |
| Format identifier-1 NUMERIC IS NOT ALPHABETIC ALPHABETIC-LOWER ALPHABE `lr269a` | 269 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr269a.ebnf) 4.2-6.4 | ✔ |
| Format condition-name-1 `lr271a` | 271 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr271a.ebnf) 4.2-6.4 | ✔ |
| Format 1: general relation condition operand-1 GREATER IS THAN NOT > L `lr273a` | 273 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr273a.ebnf) 4.2-6.4 | ✔ |
| Format 2: data-pointer relation condition ADDRESS OF EQUAL identifier- `lr281a` | 281 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr281a.ebnf) 4.2-6.4 | ✔ |
| Format 3: procedure-pointer and function-pointer relation condition EQ `lr282a` | 282 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr282a.ebnf) 4.2-6.4 | ✔ |
| Format 4: object-reference relation condition object-reference-identif `lr282b` | 282 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr282b.ebnf) 4.2-6.4 | ✔ |
| Format: sign condition operand-1 POSITIVE IS NOT NEGATIVE ZERO `lr283a` | 283 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr283a.ebnf) 4.2-6.4 | ✔ |
| Format condition-name `lr283b` | 283 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr283b.ebnf) 4.2-6.4 | ✔ |
| Format NOT condition-1 `lr284a` | 284 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr284a.ebnf) 4.2-6.4 | ✔ |
| Format condition-1 AND OR condition-2 `lr285a` | 285 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr285a.ebnf) 4.2-6.4 | ✔ |
| Format relation-condition AND OR object NOT relational-operator `lr287a` | 287 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr287a.ebnf) 4.2-6.4 | ✔ |
| r Meaning Loworder digit Meaning Implementordefined condition 0 • For `lr303a` | 303 | – | – not syntax |
| Format: INTO and FROM phrases of input-output statements READ file-nam `lr304a` | 304 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr304a.ebnf) 4.2-6.4 | ✔ |
| Format 1: data transfer ACCEPT identifier-1 FROM mnemonic-name-1 envir `lr307a` | 307 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr307a.ebnf) 4.2-6.4 | ✔ |
| Format 2: system information transfer ACCEPT identifier-2 FROM DATE YY `lr309a` | 309 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr309a.ebnf) 4.2-6.4 | ✔ |
| Format 1: ADD statement ADD identifier-1 TO identifier-2 ROUNDED liter `lr311a` | 311 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr311a.ebnf) 4.2-6.4 | ✔ |
| Format 2: ADD statement with GIVING phrase ADD identifier-1 identifier `lr312a` | 312 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr312a.ebnf) 4.2-6.4 | ✔ |
| Format 3: ADD statement with CORRESPONDING phrase ADD CORRESPONDING id `lr312b` | 312 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr312b.ebnf) 4.2-6.4 | ✔ |
| Format ALLOCATE arithmetic-expression-1 CHARACTERS INITIALIZED data-na `lr313a` | 313 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr313a.ebnf) 6.1-6.4 | ✔ (before: flagged) |
| Format ALTER procedure-name-1 TO procedure-name-2 PROCEED TO `lr317a` | 317 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr317a.ebnf) 4.2-6.4 | ✔ |
| mat LL identifier-1 literal-1 procedure-pointer-1 function-pointer-1 U `lr318a` | 318 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr318a.ebnf) 6.3-6.4<br>[@4.2-6.2](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr318a@4.2-6.2.ebnf) 4.2-6.2 | ✔ |
| Format CANCEL identifier-1 literal-1 `lr326a` | 326 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr326a.ebnf) 4.2-6.4 | ✔ |
| Format 1: CLOSE statement for sequential files CLOSE file-name-1 REEL `lr327a` | 327 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr327a.ebnf) 4.2-6.4 | ✔ |
| Format 2: CLOSE statement for indexed and relative files CLOSE file-na `lr328a` | 328 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr328a.ebnf) 4.2-6.4 | ✔ |
| Format 3: CLOSE statement for line-sequential files CLOSE file-name-1 `lr328b` | 328 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr328b.ebnf) 4.2-6.4 | ✔ |
| Format COMPUTE identifier-1 = ROUNDED SIZE ERROR EQUAL imperative-stat `lr331a` | 331 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr331a.ebnf) 4.2-6.4 | ✔ |
| Format CONTINUE `lr331b` | 331 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr331b.ebnf) 4.2-6.4 | ✔ |
| Format DELETE file-name-1 RECORD INVALID imperative-statement-1 KEY NO `lr332a` | 332 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr332a.ebnf) 4.2-6.4 | ✔ |
| Format DISPLAY identifier-1 literal-1 UPON mnemonic-name-1 environment `lr333a` | 333 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr333a.ebnf) 4.2-6.4 | ✔ |
| Format 1: DIVIDE statement DIVIDE identifier-1 INTO identifier-2 ROUND `lr335a` | 335 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr335a.ebnf) 4.2-6.4 | ✔ |
| Format 2: DIVIDE statement with INTO and GIVING phrases DIVIDE identif `lr336a` | 336 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr336a.ebnf) 4.2-6.4 | ✔ |
| Format 3: DIVIDE statement with BY and GIVING phrases DIVIDE identifie `lr336b` | 336 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr336b.ebnf) 4.2-6.4 | ✔ |
| Format 4: DIVIDE statement with INTO and REMAINDER phrases DIVIDE iden `lr337a` | 337 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr337a.ebnf) 4.2-6.4 | ✔ |
| Format 5: DIVIDE statement with BY and REMAINDER phrases DIVIDE identi `lr337b` | 337 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr337b.ebnf) 4.2-6.4 | ✔ |
| Format ENTRY literal-1 . USING identifier-1 REFERENCE BY VALUE BY `lr339a` | 339 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr339a.ebnf) 4.2-6.4 | ✔ |
| mat ALUATE identifier-1 literal-1 expression-1 ALSO identifier-2 TRUE `lr340a` | 340 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr340a.ebnf) 4.2-6.4 | ✔ |
| Format 1 paragraph-name . EXIT `lr343a` | 343 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr343a.ebnf) 4.2-6.4 | ✔ |
| Format 2 EXIT PROGRAM `lr343b` | 343 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr343b.ebnf) 4.2-6.4 | ✔ |
| Format 3 EXIT METHOD `lr343c` | 343 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr343c.ebnf) 4.2-6.4 | ✔ |
| Format 5 EXIT PERFORM CYCLE `lr344a` | 344 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr344a.ebnf) 5.2-6.4 | ✔ (before: flagged) |
| Format 6 EXIT PARAGRAPH SECTION `lr344b` | 344 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr344b.ebnf) 5.2-6.4 | ✔ (before: flagged) |
| Format FREE data-name-1 `lr345a` | 345 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr345a.ebnf) 6.1-6.4 | ✔ (before: flagged) |
| Format GOBACK `lr346a` | 346 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr346a.ebnf) 4.2-6.4 | ✔ |
| Format 1: unconditional GO TO statement GO procedure-name-1 TO `lr346b` | 346 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr346b.ebnf) 4.2-6.4 | ✔ |
| Format 2: conditional GO TO statement GO procedure-name-1 TO DEPENDING `lr347a` | 347 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr347a.ebnf) 4.2-6.4 | ✔ |
| Format 3: altered GO TO statement paragraph-name . GO . TO `lr347b` | 347 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr347b.ebnf) 4.2-6.4 | ✔ |
| Format IF condition-1 statement-1 THEN NEXT SENTENCE END-IF ELSE 1 sta `lr348a` | 348 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr348a.ebnf) 4.2-6.4 | ✔ |
| Format INITIALIZE identifier-1 FILLER WITH ALL VALUE TO category-name `lr350a` | 350 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr350a.ebnf) 6.1-6.4<br>[@4.2-5.2](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr350a@4.2-5.2.ebnf) 4.2-5.2 | ✔ |
| mat 1: INSPECT statement with TALLYING phrase NSPECT identifier-1 iden `lr353a` | 353 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr353a.ebnf) 4.2-6.4 | ✔ |
| mat 2: INSPECT statement with REPLACING phrase NSPECT identifier-1 REP `lr354a` | 354 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr354a.ebnf) 4.2-6.4 | ✔ |
| mat 3: INSPECT statement with TALLYING and REPLACING phrases NSPECT id `lr354b` | 354 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr354b.ebnf) 4.2-6.4 | ✔ |
| at 4: INSPECT statement with CONVERTING phrase SPECT identifier-1 CONV `lr355a` | 355 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr355a.ebnf) 4.2-6.4 | ✔ |
| Format INVOKE identifier-1 literal-1 class-name-1 identifier-2 SELF NE `lr362a` | 362 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr362a.ebnf) 4.2-6.4 | ✔ |
| at ON GENERATE identifier-1 COUNT FROM identifier-2 identifier-3 IN IN `lr370a` | 370 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr370a.ebnf) 6.4<br>[@6.1](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr370a@6.1.ebnf) 6.1<br>[@6.2-6.3](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr370a@6.2-6.3.ebnf) 6.2-6.3 | ✔ (before: flagged) |
| when-phrase Format WHEN ZERO ZERO ZEROES OR ZEROS ZEROES SPACE ZEROS S `lr371a` | 371 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr370a.ebnf) 6.4 | ✔ |
| at ON PARSE identifier-1 INTO identifier-2 DETAIL WITH IGNORING ignori `lr383a` | 383 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr383a.ebnf) 6.4<br>[@6.2-6.3](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr383a@6.2-6.3.ebnf) 6.2-6.3 | ✔ (known: 2, before: flagged) |
| converting-phrase-1 Format 2 identifier-8 NULL FROM JSON fig-con-1 USI `lr384a` | 384 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr383a.ebnf) 6.4 | ✔ (known: 2) |
| at RGE file-name-1 ASCENDING ON DESCENDING data-name-1 KEY USING SEQUE `lr396a` | 396 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr396a.ebnf) 4.2-6.4 | ✔ |
| Format 1: MOVE statement MOVE identifier-1 literal-1 TO identifier-2 `lr400a` | 400 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr400a.ebnf) 4.2-6.4 | ✔ |
| Format 2: MOVE statement with CORRESPONDING phrase MOVE CORRESPONDING `lr400b` | 400 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr400b.ebnf) 4.2-6.4 | ✔ |
| Format 1: MULTIPLY statement MULTIPLY identifier-1 BY identifier-2 ROU `lr406a` | 406 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr406a.ebnf) 4.2-6.4 | ✔ |
| Format 2: MULTIPLY statement with GIVING phrase MULTIPLY identifier-1 `lr406b` | 406 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr406b.ebnf) 4.2-6.4 | ✔ |
| Format 1: OPEN statement for sequential files OPEN INPUT file-name-1 R `lr408a` | 408 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr408a.ebnf) 4.2-6.4 | ✔ |
| Format 2: OPEN statement for indexed and relative files OPEN INPUT fil `lr408b` | 408 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr408b.ebnf) 4.2-6.4 | ✔ |
| Format 3: OPEN statement for line-sequential files OPEN INPUT file-nam `lr409a` | 409 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr409a.ebnf) 4.2-6.4 | ✔ |
| Format 1: Basic PERFORM statement PERFORM procedure-name-1 THROUGH pro `lr413a` | 413 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr413a.ebnf) 4.2-6.4 | ✔ |
| Format 2: PERFORM statement with TIMES phrase PERFORM procedure-name-1 `lr417a` | 417 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr417a.ebnf) 4.2-6.4 | ✔ |
| Format 3: PERFORM statement with UNTIL phrase PERFORM procedure-name-1 `lr417b` | 417 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr417b.ebnf) 6.4<br>[@4.2-6.3](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr417b@4.2-6.3.ebnf) 4.2-6.3 | ✔ |
| mat 4: PERFORM statement with VARYING phrase ERFORM procedure-name-1 p `lr419a` | 419 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr419a.ebnf) 4.2-6.4 | ✔ |
| Format 1: READ statement for sequential retrieval READ file-name-1 NEX `lr424a` | 424 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr424a.ebnf) 4.2-6.4 | ✔ |
| Format 2: READ statement for random retrieval READ file-name-1 RECORD `lr424b` | 424 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr424b.ebnf) 4.2-6.4 | ✔ |
| Format: RELEASE RELEASE record-name-1 FROM identifier-1 `lr429a` | 429 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr429a.ebnf) 4.2-6.4 | ✔ |
| Format: RETURN statement RETURN file-name-1 RECORD END INTO identifier `lr431a` | 431 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr431a.ebnf) 4.2-6.4 | ✔ |
| Format: REWRITE statement REWRITE record-name-1 FROM INVALID identifie `lr432a` | 432 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr432a.ebnf) 4.2-6.4 | ✔ |
| at 1: SEARCH statement for serial search ARCH identifier-1 VARYING ide `lr434a` | 434 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr434a.ebnf) 4.2-6.4 | ✔ |
| at 2: SEARCH statement for binary search ARCH ALL identifier-1 WHEN EN `lr435a` | 435 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr435a.ebnf) 4.2-6.4 | ✔ |
| Format 1: SET statement for basic table handling SET index-name-1 iden `lr441a` | 441 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr441a.ebnf) 4.2-6.4 | ✔ |
| Format 2: SET statement for adjusting indexes SET index-name-3 UP BY i `lr442a` | 442 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr442a.ebnf) 4.2-6.4 | ✔ |
| Format 3: SET statement for external switches SET mnemonic-name-1 TO O `lr442b` | 442 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr442b.ebnf) 4.2-6.4 | ✔ |
| Format 4: SET statement for condition-names SET condition-name-1 TO TR `lr443a` | 443 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr443a.ebnf) 6.2-6.4<br>[@4.2-6.1](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr443a@4.2-6.1.ebnf) 4.2-6.1 | ✔ |
| Format 5: SET statement for USAGE IS POINTER or USAGE IS POINTER-32 da `lr443b` | 443 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr443b.ebnf) 4.2-6.4 | ✔ |
| Format 6: SET statement for procedure-pointers and function-pointers S `lr445a` | 445 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr445a.ebnf) 6.4<br>[@4.2-6.3](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr445a@4.2-6.3.ebnf) 4.2-6.3 | ✔ (known: 5) |
| Format 7: SET statement for object references SET object-reference-id- `lr446a` | 446 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr446a.ebnf) 4.2-6.4 | ✔ |
| Format 8: SET for length of dynamic-length elementary items SET LENGTH `lr446b` | 446 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr446b.ebnf) 6.3-6.4 | ✔ (before: flagged) |
| at 1: SORT statement RT file-name-1 ASCENDING ON data-name-1 KEY DESCE `lr447a` | 447 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr447a.ebnf) 4.2-6.4 | ✔ |
| at 2: Table SORT statement RT data-name-2 ASCENDING ON KEY DESCENDING `lr448a` | 448 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr448a.ebnf) 5.2-6.4 | ✔ (before: flagged) |
| Format START file-name-1 KEY EQUAL data-name-1 IS TO = GREATER THAN > `lr455a` | 455 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr455a.ebnf) 4.2-6.4 | ✔ |
| Format STOP RUN literal `lr457a` | 457 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr457a.ebnf) 4.2-6.4 | ✔ |
| Format STRING identifier-1 DELIMITED identifier-2 BY literal-1 literal `lr458a` | 458 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr458a.ebnf) 4.2-6.4 | ✔ |
| Format 1: SUBTRACT statement SUBTRACT identifier-1 FROM identifier-2 R `lr462a` | 462 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr462a.ebnf) 4.2-6.4 | ✔ |
| Format 2: SUBTRACT statement with GIVING phrase SUBTRACT identifier-1 `lr463a` | 463 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr463a.ebnf) 4.2-6.4 | ✔ |
| Format 3: SUBTRACT statement with CORRESPONDING phrase SUBTRACT CORRES `lr463b` | 463 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr463b.ebnf) 4.2-6.4 | ✔ |
| at STRING identifier-1 DELIMITED identifier-2 BY ALL literal-1 OR iden `lr465a` | 465 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr465a.ebnf) 4.2-6.4 | ✔ |
| mat 1: WRITE statement for sequential files WRITE record-name-1 FROM i `lr472a` | 472 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr472a.ebnf) 4.2-6.4 | ✔ |
| Format 2: WRITE statement for indexed and relative files WRITE record- `lr472b` | 472 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr472b.ebnf) 4.2-6.4 | ✔ |
| Format 3: WRITE statement for line-sequential files WRITE record-name- `lr473a` | 473 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr473a.ebnf) 4.2-6.4 | ✔ |
| at L GENERATE identifier-1 FROM COUNT identifier-2 identifier-3 IN ENC `lr479a` | 479 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr479a.ebnf) 5.2-6.4<br>[@4.2](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr479a@4.2.ebnf) 4.2 | ✔ |
| when-phrase Format WHEN ZERO ZERO ZEROES OR ZEROS ZEROES SPACE ZEROS S `lr480a` | 480 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr479a.ebnf) 5.2-6.4 | ✔ |
| at L PARSE identifier-1 ENCODING codepage WITH RETURNING NATIONAL VALI `lr489a` | 489 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr489a.ebnf) 4.2-6.4 | ✔ |

## `p7`

Part 7. Intrinsic functions, Enterprise COBOL for z/OS 6.4 Language Reference (SC27-8713-03)

86 of 86 transcribed.

| Diagram | Page | Specification and versions | Strict mode |
| --- | --- | --- | --- |
| Format: Function-identifier FUNCTION function-name-1 ( reference-modif `lr497a` | 497 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr497a.ebnf) 4.2-6.4 | ✔ (known: 2) |
| Format FUNCTION ABS ( argument-1 ) `lr517a` | 517 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr517a.ebnf) 6.2-6.4 | ✔ (before: flagged) |
| Format FUNCTION ACOS ( argument-1 ) `lr519a` | 519 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr519a.ebnf) 4.2-6.4 | ✔ |
| Format FUNCTION ANNUITY ( argument-1 argument-2 ) `lr521a` | 521 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr521a.ebnf) 4.2-6.4 | ✔ |
| Format FUNCTION ASIN ( argument-1 ) `lr523a` | 523 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr523a.ebnf) 4.2-6.4 | ✔ |
| Format FUNCTION ATAN ( argument-1 ) `lr525a` | 525 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr525a.ebnf) 4.2-6.4 | ✔ |
| Format FUNCTION BIT-OF ( argument-1 ) `lr527a` | 527 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr527a.ebnf) 6.2-6.4 | ✔ (before: flagged) |
| Format FUNCTION BIT-TO-CHAR ( argument-1 ) `lr529a` | 529 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr529a.ebnf) 6.2-6.4 | ✔ (before: flagged) |
| Format FUNCTION BYTE-LENGTH ( argument-1 ) `lr531a` | 531 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr531a.ebnf) 6.2-6.4 | ✔ (before: flagged) |
| Format FUNCTION CHAR ( argument-1 ) `lr533a` | 533 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr533a.ebnf) 4.2-6.4 | ✔ |
| Format FUNCTION COMBINED-DATETIME ( argument-1 argument-2 ) `lr535a` | 535 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr535a.ebnf) 6.3-6.4 | ✔ (before: flagged) |
| Format FUNCTION CONTENT-OF ( argument-1 ) `lr537a` | 537 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr537a.ebnf) 6.4 | ✔ (before: flagged) |
| Format FUNCTION COS ( argument-1 ) `lr539a` | 539 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr539a.ebnf) 4.2-6.4 | ✔ |
| Format FUNCTION CURRENT-DATE `lr541a` | 541 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr541a.ebnf) 4.2-6.4 | ✔ |
| Format FUNCTION DATE-OF-INTEGER ( argument-1 ) `lr543a` | 543 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr543a.ebnf) 4.2-6.4 | ✔ |
| Format FUNCTION DATE-TO-YYYYMMDD ( argument-1 ) argument-2 `lr545a` | 545 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr545a.ebnf) 4.2-6.4 | ✔ |
| Format FUNCTION DAY-OF-INTEGER ( argument-1 ) `lr547a` | 547 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr547a.ebnf) 4.2-6.4 | ✔ |
| Format FUNCTION DAY-TO-YYYYDDD ( argument-1 ) argument-2 `lr549a` | 549 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr549a.ebnf) 4.2-6.4 | ✔ |
| Format FUNCTION DISPLAY-OF ( argument-1 ) argument-2 `lr551a` | 551 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr551a.ebnf) 4.2-6.4 | ✔ |
| Format FUNCTION E `lr553a` | 553 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr553a.ebnf) 6.2-6.4 | ✔ (before: flagged) |
| Format FUNCTION EXP ( argument-1 ) `lr555a` | 555 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr555a.ebnf) 6.2-6.4 | ✔ (before: flagged) |
| Format FUNCTION EXP10 ( argument-1 ) `lr557a` | 557 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr557a.ebnf) 6.2-6.4 | ✔ (before: flagged) |
| Format FUNCTION FACTORIAL ( argument-1 ) `lr559a` | 559 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr559a.ebnf) 4.2-6.4 | ✔ |
| Format FUNCTION FORMATTED-CURRENT-DATE ( argument-1 ) `lr561a` | 561 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr561a.ebnf) 6.3-6.4 | ✔ (before: flagged) |
| Format FUNCTION FORMATTED-DATE ( argument-1 argument-2 ) `lr563a` | 563 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr563a.ebnf) 6.3-6.4 | ✔ (before: flagged) |
| Format FUNCTION FORMATTED-DATETIME ) argument-4 ( argument-1 argument- `lr565a` | 565 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr565a.ebnf) 6.3-6.4 | ✔ (before: flagged) |
| Format FUNCTION FORMATTED-TIME ( argument-1 argument-2 ) argument-3 `lr567a` | 567 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr567a.ebnf) 6.3-6.4 | ✔ (before: flagged) |
| Format FUNCTION HEX-OF ( argument-1 ) `lr569a` | 569 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr569a.ebnf) 6.2-6.4 | ✔ (before: flagged) |
| Format FUNCTION HEX-TO-CHAR ( argument-1 ) `lr571a` | 571 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr571a.ebnf) 6.2-6.4 | ✔ (before: flagged) |
| Format FUNCTION INTEGER ( argument-1 ) `lr573a` | 573 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr573a.ebnf) 4.2-6.4 | ✔ |
| Format FUNCTION INTEGER-OF-DATE ( argument-1 ) `lr575a` | 575 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr575a.ebnf) 4.2-6.4 | ✔ |
| Format FUNCTION INTEGER-OF-DAY ( argument-1 ) `lr577a` | 577 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr577a.ebnf) 4.2-6.4 | ✔ |
| Format FUNCTION INTEGER-OF-FORMATTED-DATE ( argument-1 argument-2 ) `lr579a` | 579 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr579a.ebnf) 6.3-6.4 | ✔ (before: flagged) |
| Format FUNCTION INTEGER-PART ( argument-1 ) `lr581a` | 581 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr581a.ebnf) 4.2-6.4 | ✔ |
| Format FUNCTION LENGTH ( argument-1 ) `lr583a` | 583 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr583a.ebnf) 4.2-6.4 | ✔ |
| Format FUNCTION LOG ( argument-1 ) `lr585a` | 585 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr585a.ebnf) 4.2-6.4 | ✔ |
| Format FUNCTION LOG10 ( argument-1 ) `lr587a` | 587 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr587a.ebnf) 4.2-6.4 | ✔ |
| Format FUNCTION LOWER-CASE ( argument-1 ) `lr589a` | 589 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr589a.ebnf) 4.2-6.4 | ✔ |
| Format FUNCTION MAX ( argument-1 ) `lr591a` | 591 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr591a.ebnf) 4.2-6.4 | ✔ |
| Format FUNCTION MEAN ( argument-1 ) `lr593a` | 593 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr593a.ebnf) 4.2-6.4 | ✔ |
| Format FUNCTION MEDIAN ( argument-1 ) `lr595a` | 595 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr595a.ebnf) 4.2-6.4 | ✔ |
| Format FUNCTION MIDRANGE ( argument-1 ) `lr597a` | 597 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr597a.ebnf) 4.2-6.4 | ✔ |
| Format FUNCTION MIN ( argument-1 ) `lr599a` | 599 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr599a.ebnf) 4.2-6.4 | ✔ |
| Format FUNCTION MOD ( argument-1 argument-2 ) `lr601a` | 601 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr601a.ebnf) 4.2-6.4 | ✔ |
| Format FUNCTION NATIONAL-OF ( argument-1 ) argument-2 `lr603a` | 603 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr603a.ebnf) 4.2-6.4 | ✔ |
| Format FUNCTION NUMVAL ( argument-1 ) `lr605a` | 605 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr605a.ebnf) 4.2-6.4 | ✔ |
| Format 1: argument-1 digit space + space . - digit . space digit `lr605b` | 605 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr605b.ebnf) 6.4 | ✔ checked at run time |
| Format 2: argument-1, monetary format digit . space space digit . digi `lr605c` | 605 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr605c.ebnf) 6.4 | ✔ checked at run time |
| Format FUNCTION NUMVAL-C ( argument-1 ) argument-2 `lr607a` | 607 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr607a.ebnf) 4.2-6.4 | ✔ |
| Format FUNCTION NUMVAL-F ( argument-1 ) `lr609a` | 609 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr609a.ebnf) 6.2-6.4 | ✔ (before: flagged) |
| Format: argument-1 digit space + . space - digit . digit space E + spa `lr609b` | 609 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr609b.ebnf) 6.4 | ✔ checked at run time |
| Format FUNCTION ORD ( argument-1 ) `lr611a` | 611 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr611a.ebnf) 4.2-6.4 | ✔ |
| Format FUNCTION ORD-MAX ( argument-1 ) `lr613a` | 613 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr613a.ebnf) 4.2-6.4 | ✔ |
| Format FUNCTION ORD-MIN ( argument-1 ) `lr615a` | 615 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr615a.ebnf) 4.2-6.4 | ✔ |
| Format FUNCTION PI `lr617a` | 617 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr617a.ebnf) 6.2-6.4 | ✔ (before: flagged) |
| Format FUNCTION PRESENT-VALUE ( argument-1 argument-2 ) `lr619a` | 619 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr619a.ebnf) 4.2-6.4 | ✔ |
| Format FUNCTION RANDOM ( argument-1 ) `lr621a` | 621 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr621a.ebnf) 4.2-6.4 | ✔ |
| Format FUNCTION RANGE ( argument-1 ) `lr623a` | 623 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr623a.ebnf) 4.2-6.4 | ✔ |
| Format FUNCTION REM ( argument-1 argument-2 ) `lr625a` | 625 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr625a.ebnf) 4.2-6.4 | ✔ |
| Format FUNCTION REVERSE ( argument-1 ) `lr627a` | 627 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr627a.ebnf) 4.2-6.4 | ✔ |
| Format FUNCTION SECONDS-FROM-FORMATTED-TIME ( argument-1 argument-2 ) `lr629a` | 629 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr629a.ebnf) 6.3-6.4 | ✔ (before: flagged) |
| Format FUNCTION SECONDS-PAST-MIDNIGHT `lr631a` | 631 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr631a.ebnf) 6.3-6.4 | ✔ (before: flagged) |
| Format FUNCTION SIGN ( argument-1 ) `lr633a` | 633 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr633a.ebnf) 6.2-6.4 | ✔ (before: flagged) |
| Format FUNCTION SIN ( argument-1 ) `lr635a` | 635 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr635a.ebnf) 4.2-6.4 | ✔ |
| Format FUNCTION SQRT ( argument-1 ) `lr637a` | 637 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr637a.ebnf) 4.2-6.4 | ✔ |
| Format FUNCTION STANDARD-DEVIATION ( argument-1 ) `lr639a` | 639 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr639a.ebnf) 4.2-6.4 | ✔ |
| Format FUNCTION SUM ( argument-1 ) `lr641a` | 641 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr641a.ebnf) 4.2-6.4 | ✔ |
| Format FUNCTION TAN ( argument-1 ) `lr643a` | 643 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr643a.ebnf) 4.2-6.4 | ✔ |
| Format FUNCTION TEST-DATE-YYYYMMDD ( argument-1 ) `lr645a` | 645 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr645a.ebnf) 6.3-6.4 | ✔ (before: flagged) |
| Format FUNCTION TEST-DAY-YYYYDDD ( argument-1 ) `lr647a` | 647 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr647a.ebnf) 6.3-6.4 | ✔ (before: flagged) |
| Format FUNCTION TEST-FORMATTED-DATETIME ( argument-1 argument-2 ) `lr649a` | 649 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr649a.ebnf) 6.3-6.4 | ✔ (before: flagged) |
| Format FUNCTION TEST-NUMVAL ( argument-1 ) `lr651a` | 651 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr651a.ebnf) 6.2-6.4 | ✔ (before: flagged) |
| Format FUNCTION TEST-NUMVAL-C ( argument-1 ) argument-2 `lr653a` | 653 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr653a.ebnf) 6.2-6.4 | ✔ (before: flagged) |
| Format FUNCTION TEST-NUMVAL-F ( argument-1 ) `lr655a` | 655 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr655a.ebnf) 6.2-6.4 | ✔ (before: flagged) |
| Format FUNCTION TRIM ( argument-1 ) LEADING TRAILING `lr657a` | 657 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr657a.ebnf) 6.2-6.4 | ✔ (before: flagged) |
| Format FUNCTION ULENGTH ( argument-1 ) `lr659a` | 659 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr659a.ebnf) 5.2-6.4 | ✔ (before: flagged) |
| Format FUNCTION UPOS ( argument-1 argument-2 ) `lr661a` | 661 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr661a.ebnf) 5.2-6.4 | ✔ (before: flagged) |
| Format FUNCTION UPPER-CASE ( argument-1 ) `lr663a` | 663 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr663a.ebnf) 4.2-6.4 | ✔ |
| Format FUNCTION USUBSTR ( argument-1 argument-2 argument-3 ) `lr665a` | 665 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr665a.ebnf) 5.2-6.4 | ✔ (before: flagged) |
| Format FUNCTION USUPPLEMENTARY ( argument-1 ) `lr667a` | 667 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr667a.ebnf) 5.2-6.4 | ✔ (before: flagged) |
| Format Function UUID4 `lr669a` | 669 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr669a.ebnf) 6.1-6.4 | ✔ (before: flagged) |
| Format FUNCTION UVALID ( argument-1 ) `lr671a` | 671 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr671a.ebnf) 5.2-6.4 | ✔ (before: flagged) |
| Format FUNCTION UWIDTH ( argument-1 argument-2 ) `lr675a` | 675 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr675a.ebnf) 5.2-6.4 | ✔ (before: flagged) |
| Format FUNCTION VARIANCE ( argument-1 ) `lr677a` | 677 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr677a.ebnf) 4.2-6.4 | ✔ |
| Format FUNCTION WHEN-COMPILED `lr679a` | 679 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr679a.ebnf) 4.2-6.4 | ✔ |
| Format FUNCTION YEAR-TO-YYYY ( argument-1 ) argument-2 `lr681a` | 681 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr681a.ebnf) 4.2-6.4 | ✔ |

## `p8`

Part 8. Compiler-directing statements and compiler directives, Enterprise COBOL for z/OS 6.4 Language Reference (SC27-8713-03)

27 of 27 transcribed.

| Diagram | Page | Specification and versions | Strict mode |
| --- | --- | --- | --- |
| Format BASIS sequence-number basis-name literal-1 `lr685a` | 685 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr685a.ebnf) 4.2-6.4 | ✔ (known: 6) |
| Format PROCESS CBL options-list `lr686a` | 686 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr686a.ebnf) 4.2-6.4 | ✔ |
| Format *CONTROL SOURCE *CBL NOSOURCE LIST NOLIST MAP NOMAP . `lr686b` | 686 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr686b.ebnf) 4.2-6.4 | ✔ |
| Format COPY text-name literal-1 OF library-name IN literal-2 REPLACING `lr688a` | 688 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr688a.ebnf) 5.2-6.4<br>[@4.2](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr688a@4.2.ebnf) 4.2 | ✔ |
| Format DELETE sequence-number sequence-number-field `lr697a` | 697 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr697a.ebnf) 4.2-6.4 | ✔ (known: 6) |
| Format EJECT . `lr698a` | 698 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr698a.ebnf) 4.2-6.4 | ✔ |
| Format ENTER language-name-1 . routine-name-1 `lr699a` | 699 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr699a.ebnf) 4.2-6.4 | ✔ |
| Format INSERT sequence-number sequence-number-field `lr699b` | 699 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr699b.ebnf) 4.2-6.4 | ✔ (known: 6) |
| Format READY RESET TRACE . `lr699c` | 699 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr699c.ebnf) 4.2-6.4 | ✔ |
| Format 1 REPLACE == LEADING TRAILING . pseudo-text-1 == == partial-wor `lr700a` | 700 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr700a.ebnf) 5.2-6.4<br>[@4.2](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr700a@4.2.ebnf) 4.2 | ✔ |
| Format 2 REPLACE OFF. `lr700b` | 700 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr700b.ebnf) 4.2-6.4 | ✔ |
| Format SERVICE LABEL `lr704a` | 704 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr704a.ebnf) 4.2-6.4 | ✔ |
| Format SERVICE RELOAD identifier-1 `lr704b` | 704 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr704b.ebnf) 4.2-6.4 | ✔ |
| Format SKIP1 SKIP2 SKIP3 . `lr704c` | 704 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr704c.ebnf) 4.2-6.4 | ✔ |
| Format TITLE literal . `lr705a` | 705 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr705a.ebnf) 4.2-6.4 | ✔ |
| Format 1: USE statement for EXCEPTION/ERROR declarative USE AFTER GLOB `lr706a` | 706 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr706a.ebnf) 4.2-6.4 | ✔ |
| Format 2: USE statement for DEBUGGING declarative USE DEBUGGING FOR pr `lr708a` | 708 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr708a.ebnf) 4.2-6.4 | ✔ |
| Format >>CALLINTERFACE >>CALLINT DLL DYNAMIC STATIC `lr709a` | 709 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr709a.ebnf) 5.2-6.4 | ✔ (before: flagged) |
| Format >>DATA integer-1 `lr710a` | 710 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr710a.ebnf) 6.3-6.4 | ✔ (before: flagged) |
| Format >>INLINE ON OFF `lr710b` | 710 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr710b.ebnf) 6.1-6.4 | ✔ (before: flagged) |
| Format >>DEFINE compilation-variable-name-1 AS arith-expr-1 OVERRIDE l `lr713a` | 713 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr713a.ebnf) 6.2-6.4 | ✔ (before: flagged) |
| Format 1 >>EVALUATE literal-1 arith-expr-1 >>WHEN literal-2 arith-expr `lr714a` | 714 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr714a.ebnf) 6.2-6.4 | ✔ (before: flagged) |
| Format >>IF constant-conditional-expression-1 text-1 >>ELSE text-2 >>E `lr716a` | 716 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr716a.ebnf) 6.2-6.4 | ✔ (before: flagged) |
| Format compilation-variable-name-1 DEFINED IS NOT `lr719a` | 719 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr719a.ebnf) 6.2-6.4 | ✔ (before: flagged) |
| Format boolean-literal-1 NOT `lr719b` | 719 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr719b.ebnf) 6.2-6.4 | ✔ (before: flagged) |
| Predefined compilation variable name1 Description Value IGY-ARCH Indic `lr720a` | 720 | – | – not syntax |
| Predefined compilation variable name1 Description Value IGY-SQL Indica `lr721a` | 721 | – | – not syntax |
| Format >>JAVA-CALLABLE `lr721b` | 721 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr721b.ebnf) 6.4 | ✔ (before: flagged) |
| Format >>JAVA-SHAREABLE ON OFF `lr723a` | 723 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr723a.ebnf) 6.4 | ✔ (before: flagged) |
| OL words onal character support (Unicode ort) User-defined words writt `lr729a` | 729 | – | – not syntax |
| icit items rative constants Special object references: • SELF • SUPER `lr730a` | 730 | – | – not syntax |
| als ments markers xing and subscripting Use of apostrophe (') as an al `lr731a` | 731 | – | – not syntax |
| NTIFICATION DIVISION for rams Abbreviation ID for IDENTIFICATION RECUR `lr732a` | 732 | – | – not syntax |
| CIAL-NAMES paragraph The optional order of clauses. [The 85 COBOL Stan `lr733a` | 733 | – | – not syntax |
| UT-OUTPUT SECTION, FILETROL paragraph UT-OUTPUT SECTION, I-OTROL parag `lr734a` | 734 | – | – not syntax |
| A DIVISION LOCAL-STORAGE SECTION The GLOBAL clause in the LINKAGE SECT `lr735a` | 735 | – | – not syntax |
| URS clause URE clause EFINES clause Omission of "integer-1 TO" for var `lr736a` | 736 | – | – not syntax |
| GE clause UE clause for condition-name es The following phrases: • NAT `lr737a` | 737 | – | – not syntax |
| CEDURE DIVISION Omission of a section-name Omission of a paragraph-nam `lr737b` | 737 | – | – not syntax |
| CEDURE DIVISION header arative Procedures edures ditional expressions `lr738a` | 738 | – | – not syntax |
| tion condition Enclosing an alphanumeric, DBCS, or national literal in `lr739a` | 739 | – | – not syntax |
| ALID KEY phrase Omission of both the INVALID KEY phrase and an applica `lr739b` | 739 | – | – not syntax |
| L statement The procedure-pointer and function-pointer operands for id `lr739c` | 739 | – | – not syntax |
| CEL statement SE statement Specifying the name of the program to be ca `lr740a` | 740 | – | – not syntax |
| PLAY statement The environment-name operand of the UPON phrase Display `lr740b` | 740 | – | – not syntax |
| statement Specifying the EXIT statement in a sentence that has stateme `lr740c` | 740 | – | – not syntax |
| N statement FORM statement The line-sequential format Specifying the E `lr740d` | 740 | – | – not syntax |
| D statement Omission of both the AT END phrase and an applicable decla `lr741a` | 741 | – | – not syntax |
| RT statement P statement Omission of both the INVALID KEY phrase and a `lr741b` | 741 | – | – not syntax |
| TE statement INVALID KEY and NOT ON INVALID KEY phrases The line-seque `lr741c` | 741 | – | – not syntax |
| nsic functions The effect of the INTDATE compiler options on the INTEG `lr742a` | 742 | – | – not syntax |
| piler-directing statements The following statements: • BASIS • CBL(PRO `lr743a` | 743 | – | – not syntax |
| Y statement The optionality of the syntax "OF library-name" for specif `lr743b` | 743 | – | – not syntax |

## `p9`

Appendixes, Enterprise COBOL for z/OS 6.4 Language Reference (SC27-8713-03)

2 of 2 transcribed.

| Diagram | Page | Specification and versions | Strict mode |
| --- | --- | --- | --- |
| Format SOURCE-COMPUTER. computer-name . DEBUGGING MODE WITH `lr760a` | 760 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr760a.ebnf) 4.2-6.4 | ✔ |
| Format: assignment-name for QSAM files name label- S- `lr782a` | 782 | [spec](../../../crates/cobaltite-parser/tests/diagrams/ibm/lr782a.ebnf) 6.4 | ✔ checked at run time |
| EPT statement four-digit year The capability to access the four-digit `lr788a` | 788 | – | – not syntax |

Made by the test `syntax_diagram_overview_is_current` of `crates/cobaltite-parser/tests/diagrams.rs`; do not edit it by hand: `COBALTITE_WRITE_OVERVIEW=1 cargo test -p cobaltite-parser --test diagrams syntax_diagram_overview`.
