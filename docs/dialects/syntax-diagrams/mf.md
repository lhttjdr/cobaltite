# Syntax diagrams: Micro Focus

654 of 654 diagrams of the newest version are transcribed, in 861 specifications (`crates/cobaltite-parser/tests/diagrams/mf/`). Versions: 2.1, 2.2, 2.2U1, 2.2U2, 2.3, 2.3U1, 2.3U2, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0.

The column "Strict mode": ✔ checked by the test; `known:` the number of sentences which the grammar does otherwise on purpose, each with its reason in the spec; `before:` what the levels before the first version of the diagram do with its syntax; ✘ not transcribed; – no syntax to check. The versions are those of each specification file.

Parts:

- `b1`: Part 2: the identification and environment divisions, the compilation group, compiler-directing statements, Enterprise Developer 11.0 (72/72)
- `b12`: Visual COBOL 12.0 (English pages, docs.rocketsoftware.com, 2026-12-18): the images whose name 11.0 does not have, or which a spec of another name transcribes; the page is the content ID (26/26)
- `b2`: Part 2: the data division, Enterprise Developer 11.0 (77/77)
- `b3a`: Part 2: the procedure division, its header, conditions, functions, ACCEPT, ADD, managed statements, Enterprise Developer 11.0 (108/108)
- `b3b`: Part 2: the procedure division, the statements from ALTER to XML, Enterprise Developer 11.0 (108/108)
- `b4`: Part 1, the concepts, and part 3, the additional topics, Enterprise Developer 11.0 (77/77)
- `b6`: The second count of 11.0: images under other headings than the general format, Enterprise Developer 11.0 (102/102)
- `jvm`: The JVM COBOL reference: images of Visual COBOL 8.0 which are the same bytes as those of 11.0, whose pages are not here; the versions before 8.0 are those whose pages (the managed COBOL reference) reference the image with the same bytes on www.amc.rocketsoftware.co.jp/manuals/VC30 to VC70/Eclipse (2026-12-18) (84/84)
- `old`: The images which only Visual COBOL and Enterprise Developer 2.1 to 10.0 have (not counted in the 628 of 11.0); of 2.1 to 2.3 Update 2 only those of families which no later version has (351/351)

## `b1`

Part 2: the identification and environment divisions, the compilation group, compiler-directing statements, Enterprise Developer 11.0

72 of 72 transcribed.

| Diagram | Page | Specification and versions | Strict mode |
| --- | --- | --- | --- |
| 付録 D - ブール条件 (appendix D - ブール condition) `GUID-14C1BFE4-6B61-4F86-BC76-0172B2BFF4CB` | GUID-0A232387-3620-48A8-8794-BEE6FA9D02D8 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-14C1BFE4-6B61-4F86-BC76-0172B2BFF4CB.ebnf) 5.0-12.0 | ✔ (before: flagged) |
| DEFINE 指令 `GUID-5EE24FE6-0405-4521-8B63-CC50AB9A69C1` | GUID-1A4F8633-96F0-435D-B0EE-99BD5F32C491 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-5EE24FE6-0405-4521-8B63-CC50AB9A69C1.ebnf) 5.0-12.0 | ✔ (before: flagged) |
| 付録 C - 定義済み条件 (appendix C - 定義済み condition) `GUID-C2794E6B-651A-4285-9F70-D769B73D812C` | GUID-55BBB7F9-492D-4D3C-BC45-DA6191289C7A | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-C2794E6B-651A-4285-9F70-D769B73D812C.ebnf) 5.0-12.0 | ✔ (before: flagged) |
| $REGION 文 ($REGION statement) `GUID-C858519F-7D8C-46F0-95C9-E76416320A9B` | GUID-9D3EA245-E93B-41F8-9C99-AE700EB20A98 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-C858519F-7D8C-46F0-95C9-E76416320A9B.ebnf) 2.3U2-12.0 | ✔ (before: flagged) |
| IF 指令 `GUID-0663983E-39ED-41F3-B820-C527A00242F3` | GUID-FA468BC8-3A5E-4D04-9909-CDC7EA625A6E | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-0663983E-39ED-41F3-B820-C527A00242F3.ebnf) 5.0-12.0 | ✔ (before: flagged) |
| COPY 文 (COPY statement) `HRLHLHCOMP02IMG` | HRLHLHCOMP02 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHCOMP02IMG.ebnf) 5.0-12.0<br>[@3.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHCOMP02IMG@3.0.ebnf) 2.1-3.0 | ✔ |
| REPLACE 文 (REPLACE statement) `HRLHLHCOMP13IMG` | HRLHLHCOMP03 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHCOMP13IMG.ebnf) 2.1-12.0 | ✔ |
| REPLACE 文 (REPLACE statement) `HRLHLHCOMP14IMG` | HRLHLHCOMP03 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHCOMP14IMG.ebnf) 2.1-12.0 | ✔ |
| BASIS 文 (BASIS statement) `HRLHLHCOMP01IMG` | HRLHLHCOMP0D | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHCOMP01IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ (known: 24) |
| DELETE 文 - BASIS 制御 (DELETE statement - BASIS 制御) `HRLHLHCOMP03IMG` | HRLHLHCOMP0E | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHCOMP03IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ (known: 48) |
| INSERT 文 - BASIS 制御 (INSERT statement - BASIS 制御) `HRLHLHCOMP12IMG` | HRLHLHCOMP0F | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHCOMP12IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ (known: 33) |
| -INC 文 (-INC statement) `HRLHLHCOMP10IMG` | HRLHLHCOMP0H | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHCOMP10IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ (known: 8) |
| ++INCLUDE 文 (++INCLUDE statement) `HRLHLHCOMP11IMG` | HRLHLHCOMP0I | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHCOMP11IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ (known: 11) |
| $DISPLAY 文 ($DISPLAY statement) `HRLHLHCOMP04IMG` | HRLHLHCOMP0K | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHCOMP04IMG.ebnf) 2.1-12.0 | ✔ |
| $DISPLAY 文 ($DISPLAY statement) `HRLHLHCOMP24IMG` | HRLHLHCOMP0K | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHCOMP24IMG.ebnf) 2.1-12.0 | ✔ |
| $ELSE 文 ($ELSE statement) `HRLHLHCOMP06IMG` | HRLHLHCOMP0L | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHCOMP06IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| $END 文 ($END statement) `HRLHLHCOMP07IMG` | HRLHLHCOMP0M | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHCOMP07IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| $IF 文 ($IF statement) `HRLHLHCOMP08IMG` | HRLHLHCOMP0N | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHCOMP08IMG.ebnf) 2.1-12.0 | ✔ |
| $IF 文 ($IF statement) `HRLHLHCOMP09IMG` | HRLHLHCOMP0N | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHCOMP09IMG.ebnf) 2.1-12.0 | ✔ |
| $IF 文 ($IF statement) `HRLHLHCOMP23IMG` | HRLHLHCOMP0N | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHCOMP23IMG.ebnf) 2.1-12.0 | ✔ |
| EJECT 文 (EJECT statement) `HRLHLHCOMP05IMG` | HRLHLHCOMP0P | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHCOMP05IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| SKIP1、SKIP2、および SKIP3 文 (SKIP1、SKIP2、および SKIP3 statement) `HRLHLHCOMP15IMG` | HRLHLHCOMP0Q | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHCOMP15IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| TITLE 文 (TITLE statement) `HRLHLHCOMP16IMG` | HRLHLHCOMP0R | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHCOMP16IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| 翻訳群 (compilation group) `GUID-2E962680-1B04-479D-9509-82295C9EFFF4` | HRLHLHPDF101 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-2E962680-1B04-479D-9509-82295C9EFFF4.ebnf) 5.0-11.0<br>[@12.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-2E962680-1B04-479D-9509-82295C9EFFF4@12.0.ebnf) 11.0 12.0<br>[@3.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-2E962680-1B04-479D-9509-82295C9EFFF4@3.0.ebnf) 2.1-3.0 | ✔ (known: 6) |
| 翻訳群 (compilation group) `HRLHLHPDZ112IMG` | HRLHLHPDF101 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDZ112IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| 翻訳群 (compilation group) `HRLHLHPDZ117IMG` | HRLHLHPDF101 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDZ117IMG.ebnf) 2.1-3.0 5.0-11.0<br>[@12.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDZ117IMG@12.0.ebnf) 11.0 12.0 | ✔ |
| 翻訳群 (compilation group) `HRLHLHPDZ119IMG` | HRLHLHPDF101 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDZ119IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| 翻訳群 (compilation group) `HRLHLHPDZ113IMG` | HRLHLHPDF101 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDZ113IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ (known: 12) |
| 翻訳群 (compilation group) `HRLHLHPDZ118IMG` | HRLHLHPDF101 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDZ118IMG.ebnf) 2.1-3.0 5.0-11.0<br>[@12.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDZ118IMG@12.0.ebnf) 11.0 12.0 | ✔ |
| 翻訳群 (compilation group) `HRLHLHPDZ114IMG` | HRLHLHPDF101 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDZ114IMG.ebnf) 2.1-3.0 5.0-11.0<br>[@12.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDZ114IMG@12.0.ebnf) 11.0 12.0 | ✔ (known: 54) |
| 翻訳群 (compilation group) `HRLHLHPDZ115IMG` | HRLHLHPDF101 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDZ115IMG.ebnf) 2.1-3.0 5.0-11.0<br>[@12.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDZ115IMG@12.0.ebnf) 11.0 12.0 | ✔ (known: 4) |
| 翻訳群 (compilation group) `HRLHLHPDZ116IMG` | HRLHLHPDF101 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDZ116IMG.ebnf) 2.1-3.0 5.0-11.0<br>[@12.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDZ116IMG@12.0.ebnf) 11.0 12.0 | ✔ |
| 終了見出し `ENDMARKERID2010IMG` | HRLHLHPDF102 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/ENDMARKERID2010IMG.ebnf) 5.0-12.0<br>[@3.0](../../../crates/cobaltite-parser/tests/diagrams/mf/ENDMARKERID2010IMG@3.0.ebnf) 2.1-3.0 | ✔ (known: 11) |
| 構成節 (構成 section) `GUID-D063F048-2CC6-4F06-BEFE-25492E76F30E` | HRLHLHPDF202 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-D063F048-2CC6-4F06-BEFE-25492E76F30E.ebnf) 5.0-12.0<br>[@3.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-D063F048-2CC6-4F06-BEFE-25492E76F30E@3.0.ebnf) 2.1-3.0 | ✔ (known: 6) |
| 翻訳用計算機段落 (SOURCE-COMPUTER paragraph) `HRLHLHPDF202IMG` | HRLHLHPDF203 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF202IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| 実行用計算機段落 (実行用計算機 paragraph) `HRLHLHPDF203IMG` | HRLHLHPDF204 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF203IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ (known: 11) |
| 特殊名段落 (SPECIAL-NAMES paragraph) `GUID-E680C92B-2CBF-4411-9F72-FC9D4307D7F8` | HRLHLHPDF205 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-E680C92B-2CBF-4411-9F72-FC9D4307D7F8.ebnf) 6.0-12.0<br>[@3.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-E680C92B-2CBF-4411-9F72-FC9D4307D7F8@3.0.ebnf) 2.1-3.0 | ✔ (known: 3) |
| リポジトリ段落 (REPOSITORY paragraph) `GUID-958C77DD-6861-430C-811B-3D876931B8C0` | HRLHLHPDF206 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-958C77DD-6861-430C-811B-3D876931B8C0.ebnf) 8.0-12.0<br>[@3.0-7.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-958C77DD-6861-430C-811B-3D876931B8C0@3.0-7.0.ebnf) 2.1-7.0 | ✔ |
| リポジトリ段落 (REPOSITORY paragraph) `GUID-56416943-AF54-4F46-BEC2-1DD2C107D787` | HRLHLHPDF206 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-56416943-AF54-4F46-BEC2-1DD2C107D787.ebnf) 2.1-12.0 | ✔ |
| リポジトリ段落 (REPOSITORY paragraph) `GUID-6528D8C4-88D9-487C-B869-589962AA42B7` | HRLHLHPDF206 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-6528D8C4-88D9-487C-B869-589962AA42B7.ebnf) 2.1-12.0 | ✔ |
| リポジトリ段落 (REPOSITORY paragraph) `GUID-AA41CC19-4E55-46AC-9BD4-115C2548F271` | HRLHLHPDF206 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-AA41CC19-4E55-46AC-9BD4-115C2548F271.ebnf) 2.1-12.0 | ✔ |
| リポジトリ段落 (REPOSITORY paragraph) `GUID-70DC1648-9BFA-4C1A-83F7-51C016295093` | HRLHLHPDF206 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-70DC1648-9BFA-4C1A-83F7-51C016295093.ebnf) 2.1-12.0 | ✔ |
| リポジトリ段落 (REPOSITORY paragraph) `GUID-BCF10108-9F8F-4AB3-9319-A4DAF8B5C90E` | HRLHLHPDF206 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-BCF10108-9F8F-4AB3-9319-A4DAF8B5C90E.ebnf) 2.1-11.0<br>[@12.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-BCF10108-9F8F-4AB3-9319-A4DAF8B5C90E@12.0.ebnf) 11.0 12.0 | ✔ (known: 1) |
| リポジトリ段落 (REPOSITORY paragraph) `GUID-C15CCEE4-CCD8-4F5F-8CDD-AFB5344AC4F3` | HRLHLHPDF206 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-C15CCEE4-CCD8-4F5F-8CDD-AFB5344AC4F3.ebnf) 8.0-12.0<br>[@3.0-7.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-C15CCEE4-CCD8-4F5F-8CDD-AFB5344AC4F3@3.0-7.0.ebnf) 2.1-7.0 | ✔ |
| リポジトリ段落 (REPOSITORY paragraph) `GUID-D8CE0A3D-AC3E-4FDC-9A8A-0E444597CB3D` | HRLHLHPDF206 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-D8CE0A3D-AC3E-4FDC-9A8A-0E444597CB3D.ebnf) 2.1-12.0 | ✔ |
| リポジトリ段落 (REPOSITORY paragraph) `GUID-988723B4-20EB-4FAB-BB8A-C905096689D3` | HRLHLHPDF206 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-988723B4-20EB-4FAB-BB8A-C905096689D3.ebnf) 8.0-12.0<br>[@3.0-7.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-988723B4-20EB-4FAB-BB8A-C905096689D3@3.0-7.0.ebnf) 2.1-7.0 | ✔ |
| ファイル管理段落 (FILE-CONTROL paragraph) `HRLHLHPDF205IMG` | HRLHLHPDF208 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF205IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| ファイル管理記述項 (file control entry) `HRLHLHPDF206IMG` | HRLHLHPDF209 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF206IMG.ebnf) 6.0-12.0<br>[@3.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF206IMG@3.0.ebnf) 2.1-3.0<br>[@4.0-5.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF206IMG@4.0-5.0.ebnf) 4.0-5.0 | ✔ (known: 80) |
| ファイル管理記述項 (file control entry) `GUID-C7FFE7AA-B02D-4BF4-8540-01D3A24A9A58` | HRLHLHPDF209 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-C7FFE7AA-B02D-4BF4-8540-01D3A24A9A58.ebnf) 4.0-11.0<br>[@12.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-C7FFE7AA-B02D-4BF4-8540-01D3A24A9A58@12.0.ebnf) 11.0 12.0<br>[@3.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-C7FFE7AA-B02D-4BF4-8540-01D3A24A9A58@3.0.ebnf) 2.1-3.0 | ✔ (known: 48) |
| ファイル管理記述項 (file control entry) `HRLHLHPDF208IMG` | HRLHLHPDF209 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF208IMG.ebnf) 6.0-12.0<br>[@3.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF208IMG@3.0.ebnf) 2.1-3.0<br>[@4.0-5.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF208IMG@4.0-5.0.ebnf) 4.0-5.0 | ✔ (known: 96) |
| ファイル管理記述項 (file control entry) `GUID-7691A938-367F-4C32-BBA3-3F6D499895E6` | HRLHLHPDF209 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-7691A938-367F-4C32-BBA3-3F6D499895E6.ebnf) 6.0-12.0<br>[@3.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-7691A938-367F-4C32-BBA3-3F6D499895E6@3.0.ebnf) 2.1-3.0<br>[@4.0-5.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-7691A938-367F-4C32-BBA3-3F6D499895E6@4.0-5.0.ebnf) 4.0-5.0 | ✔ (known: 138) |
| ファイル管理記述項 (file control entry) `HRLHLHPDF210IMG` | HRLHLHPDF209 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF210IMG.ebnf) 2.1-12.0 | ✔ (known: 18) |
| 入出力管理段落 (I-O-CONTROL paragraph) `HRLHLHPDF211IMG` | HRLHLHPDF20A | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF211IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ (known: 59) |
| 制約段落 (制約 paragraph) `HRLHLHPDF212IMG` | HRLHLHPDF210 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF212IMG.ebnf) 2.1-2.3U2 5.0-12.0 | ✔ (before: accepted) |
| 見出し部 - 概要 (identification division - overview) `GUID-B2F1DD02-CA55-4E54-A65D-7F85D03B6F2B` | HRLHLHPDFX01 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-B2F1DD02-CA55-4E54-A65D-7F85D03B6F2B.ebnf) 5.0-11.0<br>[@12.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-B2F1DD02-CA55-4E54-A65D-7F85D03B6F2B@12.0.ebnf) 11.0 12.0<br>[@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-B2F1DD02-CA55-4E54-A65D-7F85D03B6F2B@3.0-4.0.ebnf) 2.1-4.0 | ✔ (known: 15) |
| プログラム名段落 (PROGRAM-ID paragraph) `HRLHLHPDFX05IMG` | HRLHLHPDFX02 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFX05IMG.ebnf) 2.1-12.0 | ✔ |
| プログラム名段落 (PROGRAM-ID paragraph) `HRLHLHPDFX06IMG` | HRLHLHPDFX02 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFX06IMG.ebnf) 2.1-11.0<br>[@12.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFX06IMG@12.0.ebnf) 11.0 12.0 | ✔ |
| プログラム名段落 (PROGRAM-ID paragraph) `HRLHLHPDFX08IMG` | HRLHLHPDFX02 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFX08IMG.ebnf) 2.1-12.0 | ✔ |
| プログラム名段落 (PROGRAM-ID paragraph) `HRLHLHPDFX20IMG` | HRLHLHPDFX02 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFX20IMG.ebnf) 2.1-12.0 | ✔ |
| クラス名段落 (クラス名 paragraph) `CLASSIDID2010IMG` | HRLHLHPDFX03 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/CLASSIDID2010IMG.ebnf) 5.0-12.0<br>[@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/CLASSIDID2010IMG@3.0-4.0.ebnf) 2.1-4.0 | ✔ (known: 8) |
| ファクトリ段落 (ファクトリ paragraph) `HRLHLHPDFX12IMG` | HRLHLHPDFX04 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFX12IMG.ebnf) 2.1-12.0 | ✔ (known: 1) |
| オブジェクト段落 (オブジェクト paragraph) `HRLHLHPDFX14IMG` | HRLHLHPDFX05 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFX14IMG.ebnf) 2.1-2.3U2 5.0-12.0 | ✔ (before: accepted) |
| メソッド名段落 (METHOD-ID paragraph) `GUID-AFDE1C5D-DCFC-4210-A4D1-31C53A3474BD` | HRLHLHPDFX06 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-AFDE1C5D-DCFC-4210-A4D1-31C53A3474BD.ebnf) 5.0-11.0<br>[@12.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-AFDE1C5D-DCFC-4210-A4D1-31C53A3474BD@12.0.ebnf) 11.0 12.0<br>[@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-AFDE1C5D-DCFC-4210-A4D1-31C53A3474BD@3.0-4.0.ebnf) 2.1-4.0 | ✔ (known: 33) |
| インターフェイス名段落 (インターフェイス名 paragraph) `INTERFACEID2010IMG` | HRLHLHPDFX07 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/INTERFACEID2010IMG.ebnf) 2.1-2.3U2 5.0-12.0 | ✔ (before: accepted) |
| 関数名段落 (FUNCTION-ID paragraph) `HRLHLHPDFX16IMG` | HRLHLHPDFX08 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFX16IMG.ebnf) 2.1-2.3U2 5.0-11.0 | ✔ (before: accepted) |
| 関数名段落 (FUNCTION-ID paragraph) `HRLHLHPDFX17IMG` | HRLHLHPDFX08 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFX17IMG.ebnf) 2.1-2.3U2 5.0-11.0 | ✔ (before: accepted) |
| 翻訳日付段落 (DATE-COMPILED paragraph) `HRLHLHPDFX07IMG` | HRLHLHPDFX09 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFX07IMG.ebnf) 2.1-12.0 | ✔ |
| デリゲート名段落 (デリゲート名 paragraph) `DELEGATEID2010IMG` | HRLHLHPDFX10 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/DELEGATEID2010IMG.ebnf) 2.1-12.0 | ✔ |
| 演算子名段落 (演算子名 paragraph) `OPERATORIDEXT2010IMG` | HRLHLHPDFX11 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/OPERATORIDEXT2010IMG.ebnf) 2.3U1-12.0<br>[@2.1-2.3](../../../crates/cobaltite-parser/tests/diagrams/mf/OPERATORIDEXT2010IMG@2.1-2.3.ebnf) 2.1-2.3 | ✔ (known: 1) |
| ValueType 名段落 (ValueType 名 paragraph) `VALUETYPEID2010IMG` | HRLHLHPDFX12 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/VALUETYPEID2010IMG.ebnf) 2.1-12.0 | ✔ |
| 列挙名段落 (列挙名 paragraph) `ENUMID2010IMG` | HRLHLHPDFX13 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/ENUMID2010IMG.ebnf) 2.2U2-12.0<br>[@2.1-2.2U1](../../../crates/cobaltite-parser/tests/diagrams/mf/ENUMID2010IMG@2.1-2.2U1.ebnf) 2.1-2.2U1 | ✔ (known: 8) |
| 反復子名段落 (反復子名 paragraph) `ITERATORID2010IMG` | HRLHLHPDFX14 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/ITERATORID2010IMG.ebnf) 2.2U2-12.0<br>[@2.1-2.2U1](../../../crates/cobaltite-parser/tests/diagrams/mf/ITERATORID2010IMG@2.1-2.2U1.ebnf) 2.1-2.2U1 | ✔ (known: 8) |

## `b12`

Visual COBOL 12.0 (English pages, docs.rocketsoftware.com, 2026-12-18): the images whose name 11.0 does not have, or which a spec of another name transcribes; the page is the content ID

26 of 26 transcribed.

| Diagram | Page | Specification and versions | Strict mode |
| --- | --- | --- | --- |
| SET Statement `set_statement_format_24` | 7A6BlEpmwqreZvI6BpDx7Q | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/set_statement_format_24.ebnf) 12.0 | ✔ (before: flagged) |
| SET Statement `set_statement_format_25` | 7A6BlEpmwqreZvI6BpDx7Q | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/set_statement_format_25.ebnf) 12.0 | ✔ (before: flagged) |
| Control Literals `control_literal` | 8kfo6_Dgq24rHRNIhKKfRg | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/control_literal.ebnf) 12.0 | ✔ (before: flagged) |
| Uniqueness of Reference `qualification_format_6` | rdKjEpNx2UUJISRjn3bDAA | [@12.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-CC7AE3C9-9CBB-40FB-A43E-F68A84CAC505@12.0.ebnf) 12.0 | ✔ |
| ENTRY Statement `ENTRY_statement_format2` | GQH1BBHH6I~gnP8hKL_d3Q | [@12.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF902IMG@12.0.ebnf) 12.0 | ✔ |
| GROUP-USAGE Clause `group-usage` | a09B7syyxsNhkU3kKbcPiw | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-B59C563A-10BC-42B3-B3F4-8D770C5C3617.ebnf) 6.0-12.0 | ✔ |
| JSON GENERATE Statement `json-generate-statement-mf-cobol_guid-4ce79c7a` | bo4qNheOXKz7ZQdSPlaI1g | [@12.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-AB420206-DA84-4E01-B5C6-4E4519430A0B@12.0.ebnf) 12.0 | ✔ (known: 5) |
| JSON PARSE Statement `json-parse-statement-mf-cobol_guid-eb630bc2-5a` | 5REaL_eZtlBY1RU2381z3w | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/json-parse-statement-mf-cobol_guid-eb630bc2-5a.ebnf) 11.0-12.0 | ✔ (known: 193, before: accepted) |
| JSON PARSE Statement / ignoring-phrase-1 `ignoring-phrase-1_guid-747d3026-f133-407c-8bd8` | 5REaL_eZtlBY1RU2381z3w | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/ignoring-phrase-1_guid-747d3026-f133-407c-8bd8.ebnf) 11.0-12.0 | ✔ (before: flagged) |
| JSON PARSE Statement / indicating-phrase-1 `indicating_phrase_1_json_parse` | 5REaL_eZtlBY1RU2381z3w | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/indicating_phrase_1_json_parse.ebnf) 11.0-12.0 | ✔ (before: flagged) |
| JSON PARSE Statement / using-phrase-2 `using_phrase_2_json_parse` | 5REaL_eZtlBY1RU2381z3w | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/using_phrase_2_json_parse.ebnf) 11.0-12.0 | ✔ (before: flagged) |
| JSON PARSE Statement / converting-phrase format 2 `converting-phrase-2-json-parse_guid-557e1ee7-9` | 5REaL_eZtlBY1RU2381z3w | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/converting-phrase-2-json-parse_guid-557e1ee7-9.ebnf) 11.0-12.0 | ✔ (before: flagged) |
| JSON GENERATE Statement / converting-phrase 2 `converting-phrase-2_guid-a9804747-89c7-4d8e-b3` | bo4qNheOXKz7ZQdSPlaI1g | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/converting-phrase-2_guid-a9804747-89c7-4d8e-b3.ebnf) 11.0-12.0 | ✔ (before: flagged) |
| JSON GENERATE Statement / indicating-phrase 1 `indicating-phrase-1_guid-10ea18f2-cb39-41bd-80` | bo4qNheOXKz7ZQdSPlaI1g | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/indicating-phrase-1_guid-10ea18f2-cb39-41bd-80.ebnf) 11.0-12.0 | ✔ (before: flagged) |
| Comparisons Involving Data Items with USAGE PROCEDURE-POINTER `simple-condition-object-reference-comparison_h` | ~W1acGljC5oJWtGmKyH_3Q | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/simple-condition-object-reference-comparison_h.ebnf) 11.0-12.0 | ✔ (known: 9, before: accepted) |
| Compilation Groups / method definition format 2 `method_definition_format_2` | _cdi6HjLoEw9PYM6Cg2uvA | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/method_definition_format_2.ebnf) 11.0-12.0 | ✔ (before: accepted) |
| Concatenation Expressions / format 2 `concat-expression-2` | Br7jRs6Obyt80MqOHldhNQ | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/concat-expression-2.ebnf) 11.0-12.0 | ✔ (before: accepted) |
| SET Statement / format 23 `set-size-of-dynamic_guid-ca163582-1519-4a3a-af` | 7A6BlEpmwqreZvI6BpDx7Q | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/set-size-of-dynamic_guid-ca163582-1519-4a3a-af.ebnf) 11.0-12.0 | ✔ (known: 21, before: accepted) |
| MOVE Statement / format 3 `move-format-3_guid-65484b9b-bc9b-4616-9183-d55` | Dia~MFEhXJ0FD4eLtnMpHQ | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/move-format-3_guid-65484b9b-bc9b-4616-9183-d55.ebnf) 11.0-12.0 | ✔ (known: 18, before: accepted) |
| The Function-ID Paragraph / format 1 `function-id-definition_guid-715f3638-107b-45be` | JrYtsZRwwNWhagbXKWHN8Q | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/function-id-definition_guid-715f3638-107b-45be.ebnf) 11.0-12.0 | ✔ (known: 42, before: accepted) |
| The Function-ID Paragraph / format 2 `function-id-prototype_guid-fecbb10f-1387-4b8b-` | JrYtsZRwwNWhagbXKWHN8Q | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/function-id-prototype_guid-fecbb10f-1387-4b8b-.ebnf) 11.0-12.0 | ✔ (known: 43, before: accepted) |
| The OCCURS Clause / format 4 `occurs-clause-format-4_guid-6c1d6850-e8dc-4144` | bydc4iedN5~W13byVI1Hnw | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/occurs-clause-format-4_guid-6c1d6850-e8dc-4144.ebnf) 9.0-12.0 | ✔ (before: flagged) |
| Uniqueness of Reference / qualification format 5 `qualiformat5_guid-5ca233fe-e0e8-4269-8261-1c3e` | rdKjEpNx2UUJISRjn3bDAA | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/qualiformat5_guid-5ca233fe-e0e8-4269-8261-1c3e.ebnf) 10.0-12.0 | ✔ (known: 4, before: accepted) |
| Pointer Dereferencing / format 1 `coloncolonpointers_guid-d7476b0f-919b-4771-b36` | 6fVuN8Enwj7ZJXsKAYELdw | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/coloncolonpointers_guid-d7476b0f-919b-4771-b36.ebnf) 10.0-12.0 | ✔ (known: 10, before: flagged) |
| Pointer Dereferencing / format 2 `data-at_guid-0f617e97-f3c1-43a4-bf8e-c02e0b787` | 6fVuN8Enwj7ZJXsKAYELdw | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/data-at_guid-0f617e97-f3c1-43a4-bf8e-c02e0b787.ebnf) 10.0-12.0 | ✔ (before: flagged) |
| MOVE Statement (JVM COBOL) / format 2 `move-mgd-format-2_guid-6ffa3f49-b5c2-4da2-9c3d` | bBo6axTYuIzaqkZiP20YOA | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/move-mgd-format-2_guid-6ffa3f49-b5c2-4da2-9c3d.ebnf) 12.0 | ✔ (before: accepted, FLAG not checked) |

## `b2`

Part 2: the data division, Enterprise Developer 11.0

77 of 77 transcribed.

| Diagram | Page | Specification and versions | Strict mode |
| --- | --- | --- | --- |
| DYNAMIC LENGTH 句 (DYNAMIC LENGTH clause) `GUID-A3722925-09A7-4B1C-9373-55AABE97BB72` | GUID-281996F7-C260-462F-A03A-7864CE24FDA9 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-A3722925-09A7-4B1C-9373-55AABE97BB72.ebnf) 7.0-12.0 | ✔ (before: flagged) |
| CONSTANT 句 (CONSTANT clause) `GUID-E062B05B-9519-41F6-831A-C9E046F97962` | GUID-7F6B6B3B-09B5-4969-AF1A-056C072CA748 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-E062B05B-9519-41F6-831A-C9E046F97962.ebnf) 6.0-12.0 | ✔ (before: accepted from 2.2U1) |
| 概要 (データ部) (overview (data division)) `HRLHLHPDF330IMG` | HRLHLHPDF301 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF330IMG.ebnf) 8.0-11.0<br>[@12.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF330IMG@12.0.ebnf) 11.0 12.0<br>[@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF330IMG@3.0-4.0.ebnf) 2.1-4.0<br>[@5.0-7.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF330IMG@5.0-7.0.ebnf) 5.0-7.0 | ✔ (known: 39) |
| 作業場所節 (作業場所 section) `HRLHLHPDF305IMG` | HRLHLHPDF303 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF305IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| スレッド局所記憶節 (スレッド局所記憶 section) `HRLHLHPDF325IMG` | HRLHLHPDF304 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF325IMG.ebnf) 2.1-12.0 | ✔ |
| 局所記憶節 (局所記憶 section) `HRLHLHPDF306IMG` | HRLHLHPDF306 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF306IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| 画面節 (screen section) `HRLHLHPDF500IMG` | HRLHLHPDF308 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF500IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| データ記述項の骨組み (data description entry skeleton) `GUID-BAE7479C-3D38-4E18-BA0D-E9CDB074F28D` | HRLHLHPDF402 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-BAE7479C-3D38-4E18-BA0D-E9CDB074F28D.ebnf) 2.1-11.0<br>[@12.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-BAE7479C-3D38-4E18-BA0D-E9CDB074F28D@12.0.ebnf) 12.0 | ✔ (known: 44) |
| データ記述項の骨組み (data description entry skeleton) `HRLHLHPDF308IMG` | HRLHLHPDF402 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF308IMG.ebnf) 2.1-12.0 | ✔ |
| データ記述項の骨組み (data description entry skeleton) `GUID-EF1A710F-B44B-4EDD-9D2C-D6C8EE608CDF` | HRLHLHPDF402 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-EF1A710F-B44B-4EDD-9D2C-D6C8EE608CDF.ebnf) 6.0-12.0<br>[@2.1-5.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-EF1A710F-B44B-4EDD-9D2C-D6C8EE608CDF@2.1-5.0.ebnf) 2.1-5.0 | ✔ |
| データ記述項の骨組み (data description entry skeleton) `HRLHLHPDF310IMG` | HRLHLHPDF402 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF310IMG.ebnf) 2.3U2-12.0<br>[@2.1-2.3](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF310IMG@2.1-2.3.ebnf) 2.1-2.3U1 | ✔ (known: 19) |
| BLANK WHEN ZERO 句 (BLANK WHEN ZERO clause) `HRLHLHPDF311IMG` | HRLHLHPDF404 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF311IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| BLOCK CONTAINS 句 (BLOCK CONTAINS clause) `HRLHLHPDF312IMG` | HRLHLHPDF405 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF312IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| CODE-SET 句 (CODE-SET clause) `HRLHLHPDF313IMG` | HRLHLHPDF406 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF313IMG.ebnf) 2.1-3.0 5.0-11.0<br>[@12.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF313IMG@12.0.ebnf) 11.0 12.0 | ✔ |
| DATA RECORDS 句 (DATA RECORDS clause) `HRLHLHPDF314IMG` | HRLHLHPDF407 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF314IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| data-name および FILLER 句 (data-name および FILLER clause) `HRLHLHPDF315IMG` | HRLHLHPDF408 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF315IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| EXTERNAL 句 (EXTERNAL clause) `HRLHLHPDF316IMG` | HRLHLHPDF409 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF316IMG.ebnf) 5.0-11.0<br>[@12.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF316IMG@12.0.ebnf) 11.0 12.0<br>[@3.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF316IMG@3.0.ebnf) 2.1-3.0 | ✔ (known: 2) |
| GLOBAL 句 (GLOBAL clause) `HRLHLHPDF317IMG` | HRLHLHPDF40A | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF317IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| JUSTIFIED 句 (JUSTIFIED clause) `HRLHLHPDF318IMG` | HRLHLHPDF40B | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF318IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| LABEL RECORDS 句 (LABEL RECORDS clause) `HRLHLHPDF319IMG` | HRLHLHPDF40C | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF319IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| レベル番号 (level number) `HRLHLHPDF320IMG` | HRLHLHPDF40D | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF320IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| LINAGE 句 (LINAGE clause) `HRLHLHPDF321IMG` | HRLHLHPDF40E | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF321IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| OCCURS 句 (OCCURS clause) `HRLHLHPDF322IMG` | HRLHLHPDF40F | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF322IMG.ebnf) 2.1-12.0 | ✔ |
| OCCURS 句 (OCCURS clause) `GUID-4336DCA4-61DC-4233-9918-5074EF628F86` | HRLHLHPDF40F | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-4336DCA4-61DC-4233-9918-5074EF628F86.ebnf) 3.0-12.0<br>[@2.1-2.3](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-4336DCA4-61DC-4233-9918-5074EF628F86@2.1-2.3.ebnf) 2.1-2.3U2 | ✔ |
| OCCURS 句 (OCCURS clause) `HRLHLHPDF333IMG` | HRLHLHPDF40F | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF333IMG.ebnf) 2.1-12.0 | ✔ (known: 1) |
| PICTURE 句 (PICTURE clause) `GUID-9DDB723C-1BD1-4398-B20F-C01120D41F39` | HRLHLHPDF40G | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-9DDB723C-1BD1-4398-B20F-C01120D41F39.ebnf) 6.0-12.0<br>[@3.0-5.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-9DDB723C-1BD1-4398-B20F-C01120D41F39@3.0-5.0.ebnf) 2.1-5.0 | ✔ |
| PROPERTY 句 (PROPERTY clause) `HRLHLHPDF419IMG` | HRLHLHPDF40H | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF419IMG.ebnf) 2.1-12.0 | ✔ |
| RECORD 句 (RECORD clause) `HRLHLHPDF402IMG` | HRLHLHPDF40I | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF402IMG.ebnf) 2.1-12.0 | ✔ |
| RECORD 句 (RECORD clause) `HRLHLHPDF403IMG` | HRLHLHPDF40I | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF403IMG.ebnf) 2.1-12.0 | ✔ |
| RECORD 句 (RECORD clause) `HRLHLHPDF404IMG` | HRLHLHPDF40I | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF404IMG.ebnf) 2.1-12.0 | ✔ |
| RECORDING MODE 句 (RECORDING MODE clause) `HRLHLHPDF405IMG` | HRLHLHPDF40J | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF405IMG.ebnf) 2.1-12.0 | ✔ |
| RECORDING MODE 句 (RECORDING MODE clause) `HRLHLHPDF406IMG` | HRLHLHPDF40J | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF406IMG.ebnf) 2.1-12.0 | ✔ |
| REDEFINES 句 (REDEFINES clause) `HRLHLHPDF408IMG` | HRLHLHPDF40K | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF408IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ (known: 1) |
| RENAMES 句 (RENAMES clause) `HRLHLHPDF409IMG` | HRLHLHPDF40L | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF409IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| SIGN 句 (SIGN clause) `HRLHLHPDF410IMG` | HRLHLHPDF40M | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF410IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| SYNCHRONIZED 句 (SYNCHRONIZED clause) `HRLHLHPDF411IMG` | HRLHLHPDF40N | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF411IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| TYPEDEF 句 (TYPEDEF clause) `HRLHLHPDF412IMG` | HRLHLHPDF40P | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF412IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| USAGE 句 (USAGE clause) `GUID-2A637728-1E7B-4C7F-8292-EC3D462A569B` | HRLHLHPDF40Q | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-2A637728-1E7B-4C7F-8292-EC3D462A569B.ebnf) 8.0-11.0<br>[@12.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-2A637728-1E7B-4C7F-8292-EC3D462A569B@12.0.ebnf) 11.0 12.0<br>[@3.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-2A637728-1E7B-4C7F-8292-EC3D462A569B@3.0.ebnf) 2.1-3.0<br>[@4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-2A637728-1E7B-4C7F-8292-EC3D462A569B@4.0.ebnf) 4.0 | ✔ (known: 32) |
| VALUE 句 (VALUE clause) `HRLHLHPDF414IMG` | HRLHLHPDF40R | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF414IMG.ebnf) 2.1-11.0<br>[@12.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF414IMG@12.0.ebnf) 11.0 12.0 | ✔ |
| VALUE 句 (VALUE clause) `HRLHLHPDF415IMG` | HRLHLHPDF40R | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF415IMG.ebnf) 5.0-12.0<br>[@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF415IMG@3.0-4.0.ebnf) 2.1-4.0 | ✔ (known: 5) |
| VALUE 句 (VALUE clause) `GUID-A32EF5B3-30F3-49D5-98E1-87FCF2BC0B41` | HRLHLHPDF40R | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-A32EF5B3-30F3-49D5-98E1-87FCF2BC0B41.ebnf) 2.1-12.0 | ✔ |
| VALUE 句 (VALUE clause) `HRLHLHPDF420IMG` | HRLHLHPDF40R | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF420IMG.ebnf) 2.1-12.0 | ✔ |
| VALUE 句 (VALUE clause) `HRLHLHPDF421IMG` | HRLHLHPDF40R | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF421IMG.ebnf) 2.1-2.3U2 5.0-12.0 | ✔ (before: accepted) |
| GROUP-USAGE 句 (GROUP-USAGE clause) `GUID-B59C563A-10BC-42B3-B3F4-8D770C5C3617` | HRLHLHPDF40V | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-B59C563A-10BC-42B3-B3F4-8D770C5C3617.ebnf) 6.0-12.0<br>[@3.0-5.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-B59C563A-10BC-42B3-B3F4-8D770C5C3617@3.0-5.0.ebnf) 2.1-5.0 | ✔ |
| 画面節の概要 (screen section の overview) `HRLHLHPDF501IMG` | HRLHLHPDF501 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF501IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| AUTO 句 (AUTO clause) `HRLHLHPDF502IMG` | HRLHLHPDF502 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF502IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| BACKGROUND-COLOR 句 (BACKGROUND-COLOR clause) `HRLHLHPDF503IMG` | HRLHLHPDF503 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF503IMG.ebnf) 2.1-3.0 5.0-11.0<br>[@12.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF503IMG@12.0.ebnf) 11.0 12.0 | ✔ |
| BELL 句 (BELL clause) `HRLHLHPDF504IMG` | HRLHLHPDF504 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF504IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| BLANK 句 (BLANK clause) `HRLHLHPDF505IMG` | HRLHLHPDF505 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF505IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| 画面節の BLANK WHEN ZERO 句 (screen section の BLANK WHEN ZERO clause) `HRLHLHPDF506IMG` | HRLHLHPDF506 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF506IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| BLINK 句 (BLINK clause) `HRLHLHPDF507IMG` | HRLHLHPDF507 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF507IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| COLUMN 句 (COLUMN clause) `HRLHLHPDF508IMG` | HRLHLHPDF508 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF508IMG.ebnf) 2.1-12.0 | ✔ |
| ERASE 句 (ERASE clause) `HRLHLHPDF511IMG` | HRLHLHPDF50A | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF511IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| FOREGROUND-COLOR 句 (FOREGROUND-COLOR clause) `HRLHLHPDF512IMG` | HRLHLHPDF50B | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF512IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| FROM 句 (FROM clause) `HRLHLHPDF513IMG` | HRLHLHPDF50C | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF513IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| FULL 句 (FULL clause) `HRLHLHPDF514IMG` | HRLHLHPDF50D | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF514IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| GRID 句 (GRID clause) `HRLHLHPDF515IMG` | HRLHLHPDF50E | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF515IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| HIGHLIGHT 句 (HIGHLIGHT clause) `HRLHLHPDF516IMG` | HRLHLHPDF50F | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF516IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| JUSTIFIED 句 - 画面節内 (JUSTIFIED clause - screen section 内) `HRLHLHPDF517IMG` | HRLHLHPDF50G | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF517IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| LEFTLINE 句 (LEFTLINE clause) `HRLHLHPDF518IMG` | HRLHLHPDF50H | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF518IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| LINE 句 (LINE clause) `HRLHLHPDF519IMG` | HRLHLHPDF50I | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF519IMG.ebnf) 2.1-12.0 | ✔ |
| LOWLIGHT 句 (LOWLIGHT clause) `HRLHLHPDF520IMG` | HRLHLHPDF50J | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF520IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| OCCURS 句 - 画面節内 (OCCURS clause - screen section 内) `HRLHLHPDF521IMG` | HRLHLHPDF50K | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF521IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| OVERLINE 句 (OVERLINE clause) `HRLHLHPDF522IMG` | HRLHLHPDF50L | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF522IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| PICTURE 句 - 画面節内 (PICTURE clause - screen section 内) `HRLHLHPDF523IMG` | HRLHLHPDF50M | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF523IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| PROMPT 句 (PROMPT clause) `HRLHLHPDF524IMG` | HRLHLHPDF50N | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF524IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| REQUIRED 句 (REQUIRED clause) `HRLHLHPDF525IMG` | HRLHLHPDF50O | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF525IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| REVERSE-VIDEO 句 (REVERSE-VIDEO clause) `HRLHLHPDF526IMG` | HRLHLHPDF50P | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF526IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| SECURE 句 (SECURE clause) `HRLHLHPDF527IMG` | HRLHLHPDF50Q | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF527IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| SIGN 句 - 画面節内 (SIGN clause - screen section 内) `HRLHLHPDF528IMG` | HRLHLHPDF50R | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF528IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| SIZE 句 (SIZE clause) `HRLHLHPDF529IMG` | HRLHLHPDF50S | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF529IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| TO 句 (TO clause) `HRLHLHPDF530IMG` | HRLHLHPDF50T | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF530IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| UNDERLINE 句 (UNDERLINE clause) `HRLHLHPDF531IMG` | HRLHLHPDF50U | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF531IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| USAGE 句 - 画面節内 (USAGE clause - screen section 内) `HRLHLHPDF532IMG` | HRLHLHPDF50V | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF532IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| USING 句 (USING clause) `HRLHLHPDF533IMG` | HRLHLHPDF50W | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF533IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| VALUE 句 - 画面節内 (VALUE clause - screen section 内) `HRLHLHPDF534IMG` | HRLHLHPDF50X | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF534IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| ZERO-FILL 句 (ZERO-FILL clause) `HRLHLHPDF535IMG` | HRLHLHPDF50Y | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF535IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |

## `b3a`

Part 2: the procedure division, its header, conditions, functions, ACCEPT, ADD, managed statements, Enterprise Developer 11.0

108 of 108 transcribed.

| Diagram | Page | Specification and versions | Strict mode |
| --- | --- | --- | --- |
| HEX-TO-CHAR `GUID-11A5C99A-59FE-4572-9BE1-CAAAF7E2CD3B` | GUID-03D87BDE-53ED-4C32-8620-1CDDF4D890C7 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-11A5C99A-59FE-4572-9BE1-CAAAF7E2CD3B.ebnf) 6.0-12.0 | ✔ (before: flagged) |
| CREATE コレクション文 (CREATE collection statement) `GUID-D782A2EF-7CAE-40A4-A060-3E5BF4FADCB1` | GUID-057A5A55-5AAC-47C0-971B-04AFCD4F4A9E | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-D782A2EF-7CAE-40A4-A060-3E5BF4FADCB1.ebnf) 2.1-11.0<br>[@12.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-D782A2EF-7CAE-40A4-A060-3E5BF4FADCB1@12.0.ebnf) 11.0 12.0 | ✔ (known: 4) |
| TEST-DATE-YYYYMMDD `GUID-1822C6C6-89A6-4365-8BE9-89A16ED46E40` | GUID-0F1A0721-A0A6-4ECA-90A5-A94592F88A84 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-1822C6C6-89A6-4365-8BE9-89A16ED46E40.ebnf) 7.0-12.0 | ✔ (before: flagged) |
| TEST-DAY-YYYYDDD `GUID-92EF57AD-2280-41E3-B11F-3F1D35B53212` | GUID-384016F7-734E-4418-99E1-338F5ACFF9AC | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-92EF57AD-2280-41E3-B11F-3F1D35B53212.ebnf) 7.0-12.0 | ✔ (before: flagged) |
| TEST-NUMVAL-C `GUID-2F3635EB-D392-4368-97A4-C45948886661` | GUID-3BEA678D-314E-493A-9A05-B61093CFB52A | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-2F3635EB-D392-4368-97A4-C45948886661.ebnf) 6.0-12.0 | ✔ (before: flagged) |
| RESET コレクション文 (RESET collection statement) `GUID-52989D8B-864E-4CD5-A406-5C462373A226` | GUID-47BAB18A-8652-424F-B2D4-53B7AF2AC5C6 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-52989D8B-864E-4CD5-A406-5C462373A226.ebnf) 2.1-12.0 | ✔ |
| UPOS `GUID-C4662DEF-19A6-4B82-9C11-188230D46C95` | GUID-4ED395D8-CC9A-4C26-BDEC-9D981967465E | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-C4662DEF-19A6-4B82-9C11-188230D46C95.ebnf) 2.2U2-12.0 | ✔ (before: flagged) |
| NUMVAL-F `GUID-966A7D65-1631-4134-B25B-4BCC949A765E` | GUID-5166B535-29DF-4F74-AC15-82BC53FAE363 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-966A7D65-1631-4134-B25B-4BCC949A765E.ebnf) 6.0-12.0 | ✔ (before: flagged) |
| DETACH 文 (DETACH statement) `GUID-DB8D444E-0890-40B1-A6C6-758155ECBBD9` | GUID-55B785D7-6DA6-44F6-9ECF-40F5AB654754 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-DB8D444E-0890-40B1-A6C6-758155ECBBD9.ebnf) 2.3-12.0 | ✔ (before: accepted) |
| BIT-TO-CHAR `GUID-64EF8F43-564F-4339-B534-EAA693CE1A6A` | GUID-5706A65A-A7EE-4F32-AC56-FFCD36C7A3B4 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-64EF8F43-564F-4339-B534-EAA693CE1A6A.ebnf) 6.0-12.0 | ✔ (before: flagged) |
| SYNC 文 (SYNC statement) `GUID-B920BABB-A067-44D7-9093-00BA839DCE59` | GUID-5BF8A7DA-7FD6-4B57-8C08-36B71B1ACF65 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-B920BABB-A067-44D7-9093-00BA839DCE59.ebnf) 2.1-12.0 | ✔ |
| TEST-NUMVAL-F `GUID-E5D100E0-BA03-4B26-A998-1FC04CF8730F` | GUID-65449310-F027-48D6-9CB8-8D77404E6194 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-E5D100E0-BA03-4B26-A998-1FC04CF8730F.ebnf) 6.0-12.0 | ✔ (before: flagged) |
| HEX-OF `GUID-C417ACF5-DACD-4E9C-AE71-A0A32C080DCC` | GUID-8FC4B55B-DEA8-44EF-8C69-CA800E9A9A87 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-C417ACF5-DACD-4E9C-AE71-A0A32C080DCC.ebnf) 6.0-12.0 | ✔ (before: flagged) |
| TRIM `GUID-94F4AF3B-3C9C-4519-AF35-1AA3FBFECAE6` | GUID-9DE0BF67-C84A-4810-A084-00CC3CDADCC2 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-94F4AF3B-3C9C-4519-AF35-1AA3FBFECAE6.ebnf) 6.0-12.0 | ✔ (before: flagged) |
| USUPPLEMENTARY `GUID-D2247C4E-B5E2-4A5B-AD20-80BED537680D` | GUID-AB0600F2-7B04-4A71-B29E-57F431451FDF | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-D2247C4E-B5E2-4A5B-AD20-80BED537680D.ebnf) 2.2U2-12.0 | ✔ (before: flagged) |
| JSON PARSE 文 (JSON PARSE statement) `GUID-680B224B-38F3-4997-8585-48B69C76D4C9` | GUID-B0078DBA-1185-4A09-8A60-E9C9868569B0 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-680B224B-38F3-4997-8585-48B69C76D4C9.ebnf) 5.0-11.0 | ✔ (before: flagged) |
| ULENGTH `GUID-089C6A29-68F8-4C5F-9F15-079FEA4F829C` | GUID-B1074B5A-DD84-47FE-A4C4-114A9211E77A | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-089C6A29-68F8-4C5F-9F15-079FEA4F829C.ebnf) 2.2U2-11.0<br>[@12.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-089C6A29-68F8-4C5F-9F15-079FEA4F829C@12.0.ebnf) 12.0 | ✔ (before: flagged) |
| UVALID `GUID-479B0384-A14C-497D-938D-9BED2AB28BA3` | GUID-BA1875E8-6D5D-45E6-BF76-97626BF66CA1 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-479B0384-A14C-497D-938D-9BED2AB28BA3.ebnf) 2.2U2-12.0 | ✔ (before: flagged) |
| USUBSTR `GUID-D7B34C6C-8A53-4EE4-A134-26AA6F1AD2A4` | GUID-BC61942A-0304-4ACD-A9B1-A0920D3DC305 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-D7B34C6C-8A53-4EE4-A134-26AA6F1AD2A4.ebnf) 2.2U2-12.0 | ✔ (before: flagged) |
| TEST-NUMVAL `GUID-C1E6F5C5-3181-4CA5-AD21-F7094FF54A10` | GUID-BDDC067E-3867-4400-813A-262927FCFA2B | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-C1E6F5C5-3181-4CA5-AD21-F7094FF54A10.ebnf) 6.0-12.0 | ✔ (before: flagged) |
| ATTACH 文 (ATTACH statement) `GUID-75666983-2D4F-4DA9-9AB2-1382F5C7163C` | GUID-C8E7DF38-011E-4826-86FB-1F5E468C77C8 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-75666983-2D4F-4DA9-9AB2-1382F5C7163C.ebnf) 2.3-12.0 | ✔ (before: accepted) |
| 動的長基本項目の比較 `GUID-DE5C25AD-269B-4FEE-8DD1-AD4534B743AB` | GUID-CFCE74C5-ABBD-4461-911B-11A1E85D1D44 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-DE5C25AD-269B-4FEE-8DD1-AD4534B743AB.ebnf) 7.0-12.0 | ✔ (known: 4, before: accepted) |
| BIT-OF `GUID-5C44960A-C114-4662-A9A9-A963549976A1` | GUID-DC1BCD67-E5A6-4E1B-A13E-4F1D11C0B07C | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-5C44960A-C114-4662-A9A9-A963549976A1.ebnf) 6.0-12.0 | ✔ (before: flagged) |
| DECLARE 文 (DECLARE statement) `GUID-CEC56D88-6C6A-4208-92CE-8B1D363CE254` | GUID-E7356F19-9001-44B2-A9BD-1A4364AEC664 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-CEC56D88-6C6A-4208-92CE-8B1D363CE254.ebnf) 2.3U2-12.0 | ✔ (before: accepted) |
| DECLARE 文 (DECLARE statement) `GUID-F772A985-2BEE-4F53-9B90-5384D821CE4B` | GUID-E7356F19-9001-44B2-A9BD-1A4364AEC664 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-F772A985-2BEE-4F53-9B90-5384D821CE4B.ebnf) 2.1-11.0<br>[@12.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-F772A985-2BEE-4F53-9B90-5384D821CE4B@12.0.ebnf) 11.0 12.0 | ✔ |
| UWIDTH `GUID-820A7196-D7FD-41EE-A7A9-3F23CF159E15` | GUID-E7A9FEE0-95A9-47AF-99E1-753B3C2F0552 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-820A7196-D7FD-41EE-A7A9-3F23CF159E15.ebnf) 2.2U2-12.0 | ✔ (before: flagged) |
| JSON GENERATE 文 (JSON GENERATE statement) `GUID-AB420206-DA84-4E01-B5C6-4E4519430A0B` | GUID-EA039140-85C3-4F53-83E8-7493B3BF1AFE | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-AB420206-DA84-4E01-B5C6-4E4519430A0B.ebnf) 3.0-11.0<br>[@12.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-AB420206-DA84-4E01-B5C6-4E4519430A0B@12.0.ebnf) 12.0 | ✔ (known: 5, before: flagged) |
| ALLOCATE 文 (ALLOCATE statement) `GUID-501EA7C4-A0B0-4D96-837D-163F1AADB82E` | GUID-EE81BF4C-1152-4654-A509-77E0C90B0444 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-501EA7C4-A0B0-4D96-837D-163F1AADB82E.ebnf) 3.0-11.0<br>[@12.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-501EA7C4-A0B0-4D96-837D-163F1AADB82E@12.0.ebnf) 11.0 12.0 | ✔ (known: 2, before: flagged) |
| FREE 文 (FREE statement) `GUID-AA225442-024F-49F4-8C6F-224FAE927D1E` | GUID-FBF60E44-0B22-4C04-9450-5BA39779FBF1 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-AA225442-024F-49F4-8C6F-224FAE927D1E.ebnf) 3.0-11.0<br>[@12.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-AA225442-024F-49F4-8C6F-224FAE927D1E@12.0.ebnf) 11.0 12.0 | ✔ (before: flagged) |
| PERFORM 文 (PERFORM statement) `GUID-1C3D56C7-59CB-41A6-9335-69B1A7C964D0` | GUID-FF194F09-5D0D-4AC3-BF72-1550018197C4 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-1C3D56C7-59CB-41A6-9335-69B1A7C964D0.ebnf) 6.0-11.0<br>[@12.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-1C3D56C7-59CB-41A6-9335-69B1A7C964D0@12.0.ebnf) 11.0 12.0<br>[@4.0-5.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-1C3D56C7-59CB-41A6-9335-69B1A7C964D0@4.0-5.0.ebnf) 4.0-5.0 | ✔ (known: 5, before: accepted) |
| PERFORM 文 (PERFORM statement) `GUID-4FAFD785-B048-4A2D-A722-19B8B10AD7EE` | GUID-FF194F09-5D0D-4AC3-BF72-1550018197C4 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-4FAFD785-B048-4A2D-A722-19B8B10AD7EE.ebnf) 4.0-11.0<br>[@12.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-4FAFD785-B048-4A2D-A722-19B8B10AD7EE@12.0.ebnf) 11.0 12.0<br>[@3.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-4FAFD785-B048-4A2D-A722-19B8B10AD7EE@3.0.ebnf) 2.1-3.0 | ✔ (known: 76) |
| PERFORM 文 (PERFORM statement) `GUID-77BEC52C-017B-4C27-BAFB-F13709B9ACD3` | GUID-FF194F09-5D0D-4AC3-BF72-1550018197C4 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-77BEC52C-017B-4C27-BAFB-F13709B9ACD3.ebnf) 6.0-11.0<br>[@12.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-77BEC52C-017B-4C27-BAFB-F13709B9ACD3@12.0.ebnf) 11.0 12.0<br>[@4.0-5.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-77BEC52C-017B-4C27-BAFB-F13709B9ACD3@4.0-5.0.ebnf) 4.0-5.0 | ✔ (known: 29, before: accepted) |
| 手続き部の見出し (procedure division header) `GUID-429DB6B2-8A8B-4BEF-9C15-EB79F3D08F3F` | HRLHLHDPF602 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-429DB6B2-8A8B-4BEF-9C15-EB79F3D08F3F.ebnf) 2.1-11.0<br>[@12.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-429DB6B2-8A8B-4BEF-9C15-EB79F3D08F3F@12.0.ebnf) 12.0 | ✔ (known: 4) |
| 手続き部の見出し (procedure division header) `GUID-A39F9673-A55C-4072-9436-7756E53215BA` | HRLHLHDPF602 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-A39F9673-A55C-4072-9436-7756E53215BA.ebnf) 2.1-11.0<br>[@12.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-A39F9673-A55C-4072-9436-7756E53215BA@12.0.ebnf) 11.0 12.0 | ✔ (known: 87) |
| 手続き部の見出し (procedure division header) `HRLHLHPDF604IMG` | HRLHLHDPF602 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF604IMG.ebnf) 2.1-12.0 | ✔ (known: 25) |
| 数字作用対象の比較 (比較条件) (数字作用対象の比較 (relation condition)) `HRLHLHPDF605IMG` | HRLHLHPDF60B | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF605IMG.ebnf) 2.3U1-12.0<br>[@2.1-2.3](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF605IMG@2.1-2.3.ebnf) 2.1-2.3 | ✔ (known: 3) |
| 指標名および指標データ項目を含む比較 (比較条件) (指標名および指標データ項目を含む比較 (relation condition)) `GUID-63DF25DD-677A-4C1A-AD77-57B9F9ACB5D2` | HRLHLHPDF60D | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-63DF25DD-677A-4C1A-AD77-57B9F9ACB5D2.ebnf) 2.1-12.0 | ✔ |
| USAGE POINTER または USAGE-POINTER-32 を用いたデータ項目を含む比較 (比較条件) (USAGE POINTER または USAGE-POINTER-32 を用いたデータ項目を含む比較 (relation condition)) `HRLHLHPDF606IMG` | HRLHLHPDF60E | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF606IMG.ebnf) 2.1-12.0 | ✔ |
| USAGE PROCEDURE-POINTER を用いたデータ項目を含む比較 (比較条件) (USAGE PROCEDURE-POINTER を用いたデータ項目を含む比較 (relation condition)) `HRLHLHPDF607IMG` | HRLHLHPDF60F | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF607IMG.ebnf) 5.0-11.0 | ✔ (known: 9, before: accepted) |
| USAGE OBJECT を用いたデータ項目の比較 (比較条件) (USAGE OBJECT を用いたデータ項目の比較 (relation condition)) `HRLHLHOOXT12IMG` | HRLHLHPDF60G | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHOOXT12IMG.ebnf) 2.1-12.0 | ✔ (known: 24) |
| 字類条件 (class condition) `HRLHLHPDF608IMG` | HRLHLHPDF60H | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF608IMG.ebnf) 2.1-12.0 | ✔ |
| 条件名条件 (条件変数) (condition 名 condition (condition 変数)) `HRLHLHPDF609IMG` | HRLHLHPDF60I | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF609IMG.ebnf) 2.1-12.0 | ✔ |
| 正負条件 (正負 condition) `HRLHLHPDF610IMG` | HRLHLHPDF60K | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF610IMG.ebnf) 2.1-12.0 | ✔ |
| INSTANCE OF 条件 (INSTANCE OF condition) `HRLHLHPDF624IMG` | HRLHLHPDF60M | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF624IMG.ebnf) 2.1-12.0 | ✔ |
| 否定単純条件 (否定単純 condition) `HRLHLHPDF611IMG` | HRLHLHPDF60O | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF611IMG.ebnf) 2.1-12.0 | ✔ |
| 組み合わせ条件と否定組み合わせ条件 (組み合わせ condition と否定組み合わせ condition) `HRLHLHPDF612IMG` | HRLHLHPDF60P | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF612IMG.ebnf) 2.1-12.0 | ✔ |
| ABS `HRLHLHPDF701IMG` | HRLHLHPDF701 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF701IMG.ebnf) 6.0-12.0<br>[@3.0-5.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF701IMG@3.0-5.0.ebnf) 2.1-5.0 | ✔ (known: 2) |
| ACOS `HRLHLHPDF702IMG` | HRLHLHPDF702 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF702IMG.ebnf) 2.1-12.0 | ✔ |
| ANNUITY `HRLHLHPDF703IMG` | HRLHLHPDF703 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF703IMG.ebnf) 2.1-12.0 | ✔ |
| ASIN `HRLHLHPDF704IMG` | HRLHLHPDF704 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF704IMG.ebnf) 2.1-12.0 | ✔ |
| ATAN `HRLHLHPDF705IMG` | HRLHLHPDF705 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF705IMG.ebnf) 2.1-12.0 | ✔ |
| CHAR `HRLHLHPDF706IMG` | HRLHLHPDF706 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF706IMG.ebnf) 2.1-12.0 | ✔ |
| CHAR-NATIONAL `HRLHLHPDF707IMG` | HRLHLHPDF707 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF707IMG.ebnf) 2.1-12.0 | ✔ |
| COS `HRLHLHPDF708IMG` | HRLHLHPDF708 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF708IMG.ebnf) 2.1-12.0 | ✔ |
| CURRENT-DATE `HRLHLHPDF709IMG` | HRLHLHPDF709 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF709IMG.ebnf) 2.1-12.0 | ✔ |
| DATE-OF-INTEGER `HRLHLHPDF710IMG` | HRLHLHPDF70A | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF710IMG.ebnf) 2.1-12.0 | ✔ |
| DAY-OF-INTEGER `HRLHLHPDF711IMG` | HRLHLHPDF70C | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF711IMG.ebnf) 2.1-12.0 | ✔ |
| DISPLAY-OF `HRLHLHPDF712IMG` | HRLHLHPDF70E | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF712IMG.ebnf) 2.1-12.0 | ✔ |
| E `HRLHLHPDF713IMG` | HRLHLHPDF70F | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF713IMG.ebnf) 6.0-12.0<br>[@3.0-5.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF713IMG@3.0-5.0.ebnf) 2.1-5.0 | ✔ (known: 2) |
| EXP `HRLHLHPDF714IMG` | HRLHLHPDF70G | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF714IMG.ebnf) 6.0-12.0<br>[@3.0-5.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF714IMG@3.0-5.0.ebnf) 2.1-5.0 | ✔ (known: 2) |
| EXP10 `HRLHLHPDF715IMG` | HRLHLHPDF70H | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF715IMG.ebnf) 6.0-12.0<br>[@3.0-5.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF715IMG@3.0-5.0.ebnf) 2.1-5.0 | ✔ (known: 2) |
| FACTORIAL `HRLHLHPDF716IMG` | HRLHLHPDF70I | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF716IMG.ebnf) 2.1-12.0 | ✔ |
| FRACTION-PART `HRLHLHPDF717IMG` | HRLHLHPDF70J | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF717IMG.ebnf) 2.1-12.0 | ✔ |
| INTEGER `HRLHLHPDF718IMG` | HRLHLHPDF70K | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF718IMG.ebnf) 2.1-12.0 | ✔ |
| INTEGER-OF-DATE `HRLHLHPDF719IMG` | HRLHLHPDF70L | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF719IMG.ebnf) 2.1-12.0 | ✔ |
| INTEGER-OF-DAY `HRLHLHPDF720IMG` | HRLHLHPDF70M | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF720IMG.ebnf) 2.1-12.0 | ✔ |
| INTEGER-PART `HRLHLHPDF721IMG` | HRLHLHPDF70N | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF721IMG.ebnf) 2.1-12.0 | ✔ |
| LENGTH `HRLHLHPDF722IMG` | HRLHLHPDF70O | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF722IMG.ebnf) 2.1-12.0 | ✔ |
| LENGTH-AN `HRLHLHPDF723IMG` | HRLHLHPDF70P | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF723IMG.ebnf) 2.1-12.0 | ✔ |
| LOG `HRLHLHPDF724IMG` | HRLHLHPDF70Q | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF724IMG.ebnf) 2.1-12.0 | ✔ |
| LOG10 `HRLHLHPDF725IMG` | HRLHLHPDF70R | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF725IMG.ebnf) 2.1-12.0 | ✔ |
| LOWER-CASE `HRLHLHPDF726IMG` | HRLHLHPDF70S | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF726IMG.ebnf) 2.1-12.0 | ✔ |
| MAX `HRLHLHPDF727IMG` | HRLHLHPDF70T | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF727IMG.ebnf) 2.1-12.0 | ✔ |
| MEAN `HRLHLHPDF728IMG` | HRLHLHPDF70U | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF728IMG.ebnf) 2.1-12.0 | ✔ |
| MEDIAN `HRLHLHPDF729IMG` | HRLHLHPDF70V | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF729IMG.ebnf) 2.1-12.0 | ✔ |
| MIDRANGE `HRLHLHPDF730IMG` | HRLHLHPDF70W | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF730IMG.ebnf) 2.1-12.0 | ✔ |
| MIN `HRLHLHPDF731IMG` | HRLHLHPDF70X | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF731IMG.ebnf) 2.1-12.0 | ✔ |
| MOD `HRLHLHPDF732IMG` | HRLHLHPDF70Y | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF732IMG.ebnf) 2.1-12.0 | ✔ |
| NATIONAL-OF `HRLHLHPDF733IMG` | HRLHLHPDF70Z | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF733IMG.ebnf) 2.1-12.0 | ✔ |
| NUMVAL `HRLHLHPDF734IMG` | HRLHLHPDF710 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF734IMG.ebnf) 2.1-12.0 | ✔ |
| NUMVAL-C `HRLHLHPDF737IMG` | HRLHLHPDF711 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF737IMG.ebnf) 2.1-12.0 | ✔ |
| ORD `HRLHLHPDF740IMG` | HRLHLHPDF712 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF740IMG.ebnf) 2.1-12.0 | ✔ |
| ORD-MAX `HRLHLHPDF741IMG` | HRLHLHPDF713 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF741IMG.ebnf) 2.1-12.0 | ✔ |
| ORD-MIN `HRLHLHPDF742IMG` | HRLHLHPDF714 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF742IMG.ebnf) 2.1-12.0 | ✔ |
| PI `HRLHLHPDF743IMG` | HRLHLHPDF715 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF743IMG.ebnf) 6.0-12.0<br>[@3.0-5.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF743IMG@3.0-5.0.ebnf) 2.1-5.0 | ✔ (known: 2) |
| PRESENT-VALUE `HRLHLHPDF744IMG` | HRLHLHPDF716 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF744IMG.ebnf) 2.1-12.0 | ✔ |
| RANDOM `HRLHLHPDF745IMG` | HRLHLHPDF717 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF745IMG.ebnf) 2.1-12.0 | ✔ |
| RANGE `HRLHLHPDF746IMG` | HRLHLHPDF718 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF746IMG.ebnf) 2.1-12.0 | ✔ |
| REM `HRLHLHPDF747IMG` | HRLHLHPDF719 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF747IMG.ebnf) 2.1-12.0 | ✔ |
| REVERSE `HRLHLHPDF748IMG` | HRLHLHPDF71A | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF748IMG.ebnf) 2.1-12.0 | ✔ |
| SIGN `HRLHLHPDF749IMG` | HRLHLHPDF71B | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF749IMG.ebnf) 6.0-12.0<br>[@3.0-5.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF749IMG@3.0-5.0.ebnf) 2.1-5.0 | ✔ (known: 2) |
| SIN `HRLHLHPDF750IMG` | HRLHLHPDF71C | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF750IMG.ebnf) 2.1-12.0 | ✔ |
| SQRT `HRLHLHPDF751IMG` | HRLHLHPDF71D | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF751IMG.ebnf) 2.1-12.0 | ✔ |
| STANDARD-DEVIATION `HRLHLHPDF752IMG` | HRLHLHPDF71E | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF752IMG.ebnf) 2.1-12.0 | ✔ |
| SUM `HRLHLHPDF753IMG` | HRLHLHPDF71F | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF753IMG.ebnf) 2.1-12.0 | ✔ |
| TAN `HRLHLHPDF754IMG` | HRLHLHPDF71G | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF754IMG.ebnf) 2.1-12.0 | ✔ |
| UPPER-CASE `HRLHLHPDF755IMG` | HRLHLHPDF71H | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF755IMG.ebnf) 2.1-12.0 | ✔ |
| VARIANCE `HRLHLHPDF756IMG` | HRLHLHPDF71I | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF756IMG.ebnf) 2.1-12.0 | ✔ |
| WHEN-COMPILED `HRLHLHPDF757IMG` | HRLHLHPDF71J | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF757IMG.ebnf) 2.1-12.0 | ✔ |
| ACCEPT 文 (ACCEPT statement) `GUID-2C833D31-5AAD-4EFB-B312-A20A2627200E` | HRLHLHPDF801 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-2C833D31-5AAD-4EFB-B312-A20A2627200E.ebnf) 4.0-12.0<br>[@3.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-2C833D31-5AAD-4EFB-B312-A20A2627200E@3.0.ebnf) 2.1-3.0 | ✔ |
| ACCEPT 文 (ACCEPT statement) `GUID-8DFE6307-C6BF-464D-8A0C-20A528E38BE4` | HRLHLHPDF801 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-8DFE6307-C6BF-464D-8A0C-20A528E38BE4.ebnf) 4.0-12.0 | ✔ (before: flagged) |
| ACCEPT 文 (ACCEPT statement) `HRLHLHPDF801IMG` | HRLHLHPDF801 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF801IMG.ebnf) 2.1-12.0 | ✔ |
| ACCEPT 文 (ACCEPT statement) `HRLHLHPDF803IMG` | HRLHLHPDF801 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF803IMG.ebnf) 2.1-12.0 | ✔ |
| ACCEPT 文 (ACCEPT statement) `HRLHLHPDF804IMG` | HRLHLHPDF801 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF804IMG.ebnf) 4.0-12.0<br>[@3.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF804IMG@3.0.ebnf) 2.1-3.0 | ✔ (known: 13) |
| ACCEPT 文 (ACCEPT statement) `HRLHLHPDF805IMG` | HRLHLHPDF801 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF805IMG.ebnf) 4.0-12.0<br>[@3.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF805IMG@3.0.ebnf) 2.1-3.0 | ✔ (known: 13) |
| ADD 文 (ADD statement) `HRLHLHPDF806IMG` | HRLHLHPDF802 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF806IMG.ebnf) 2.1-12.0 | ✔ |
| ADD 文 (ADD statement) `HRLHLHPDF807IMG` | HRLHLHPDF802 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF807IMG.ebnf) 5.0-12.0<br>[@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF807IMG@3.0-4.0.ebnf) 2.1-4.0 | ✔ (known: 37) |
| ADD 文 (ADD statement) `HRLHLHPDF808IMG` | HRLHLHPDF802 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF808IMG.ebnf) 2.1-12.0 | ✔ |

## `b3b`

Part 2: the procedure division, the statements from ALTER to XML, Enterprise Developer 11.0

108 of 108 transcribed.

| Diagram | Page | Specification and versions | Strict mode |
| --- | --- | --- | --- |
| ALTER 文 (ALTER statement) `HRLHLHPDF809IMG` | HRLHLHPDF803 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF809IMG.ebnf) 2.1-12.0 | ✔ |
| CALL 文 (CALL statement) `GUID-53ED6D97-6A04-4518-98A4-86DE85FCDC2E` | HRLHLHPDF804 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-53ED6D97-6A04-4518-98A4-86DE85FCDC2E.ebnf) 4.0-11.0<br>[@12.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-53ED6D97-6A04-4518-98A4-86DE85FCDC2E@12.0.ebnf) 12.0<br>[@3.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-53ED6D97-6A04-4518-98A4-86DE85FCDC2E@3.0.ebnf) 2.1-3.0 | ✔ (known: 81) |
| CANCEL 文 (CANCEL statement) `HRLHLHPDF811IMG` | HRLHLHPDF805 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF811IMG.ebnf) 2.1-12.0 | ✔ |
| CHAIN 文 (CHAIN statement) `GUID-0A73140E-019E-4E5E-9D7E-3D9B2A90AF34` | HRLHLHPDF806 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-0A73140E-019E-4E5E-9D7E-3D9B2A90AF34.ebnf) 4.0-12.0<br>[@3.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-0A73140E-019E-4E5E-9D7E-3D9B2A90AF34@3.0.ebnf) 2.1-3.0 | ✔ |
| COMMIT 文 (COMMIT statement) `HRLHLHPDF815IMG` | HRLHLHPDF808 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF815IMG.ebnf) 2.1-12.0 | ✔ |
| CONTINUE 文 (CONTINUE statement) `HRLHLHPDF817IMG` | HRLHLHPDF80A | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF817IMG.ebnf) 2.1-12.0 | ✔ |
| DELETE 文 (DELETE statement) `HRLHLHPDF818IMG` | HRLHLHPDF80B | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF818IMG.ebnf) 5.0-12.0<br>[@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF818IMG@3.0-4.0.ebnf) 2.1-4.0 | ✔ (known: 1) |
| DELETE FILE 文 (DELETE FILE statement) `HRLHLHPDF819IMG` | HRLHLHPDF80C | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF819IMG.ebnf) 2.1-12.0 | ✔ |
| DISPLAY 文 (DISPLAY statement) `GUID-E9E78C9E-A3AD-423E-8300-92F573A95356` | HRLHLHPDF80D | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-E9E78C9E-A3AD-423E-8300-92F573A95356.ebnf) 2.1-12.0 | ✔ |
| DISPLAY 文 (DISPLAY statement) `HRLHLHPDF821IMG` | HRLHLHPDF80D | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF821IMG.ebnf) 4.0-12.0<br>[@3.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF821IMG@3.0.ebnf) 2.1-3.0 | ✔ (known: 13) |
| DISPLAY 文 (DISPLAY statement) `HRLHLHPDF822IMG` | HRLHLHPDF80D | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF822IMG.ebnf) 4.0-12.0<br>[@3.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF822IMG@3.0.ebnf) 2.1-3.0 | ✔ (known: 37) |
| DIVIDE 文 (DIVIDE statement) `HRLHLHPDF823IMG` | HRLHLHPDF80E | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF823IMG.ebnf) 2.1-12.0 | ✔ |
| DIVIDE 文 (DIVIDE statement) `HRLHLHPDF824IMG` | HRLHLHPDF80E | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF824IMG.ebnf) 2.1-12.0 | ✔ |
| DIVIDE 文 (DIVIDE statement) `HRLHLHPDF825IMG` | HRLHLHPDF80E | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF825IMG.ebnf) 5.0-12.0<br>[@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF825IMG@3.0-4.0.ebnf) 2.1-4.0 | ✔ (known: 2) |
| DIVIDE 文 (DIVIDE statement) `HRLHLHPDF826IMG` | HRLHLHPDF80E | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF826IMG.ebnf) 2.1-12.0 | ✔ |
| DIVIDE 文 (DIVIDE statement) `HRLHLHPDF827IMG` | HRLHLHPDF80E | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF827IMG.ebnf) 5.0-12.0<br>[@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF827IMG@3.0-4.0.ebnf) 2.1-4.0 | ✔ (known: 2) |
| ENTER 文 (ENTER statement) `HRLHLHPDF828IMG` | HRLHLHPDF901 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF828IMG.ebnf) 2.1-12.0 | ✔ |
| ENTRY 文 (ENTRY statement) `HRLHLHPDF901IMG` | HRLHLHPDF902 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF901IMG.ebnf) 3.0-12.0<br>[@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF901IMG@3.0-4.0.ebnf) 2.1-4.0 | ✔ (known: 1) |
| ENTRY 文 (ENTRY statement) `HRLHLHPDF902IMG` | HRLHLHPDF902 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF902IMG.ebnf) 2.1-11.0<br>[@12.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF902IMG@12.0.ebnf) 12.0 | ✔ |
| EVALUATE 文 (EVALUATE statement) `HRLHLHPDF903IMG` | HRLHLHPDF903 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF903IMG.ebnf) 5.0-12.0<br>[@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF903IMG@3.0-4.0.ebnf) 2.1-4.0 | ✔ (known: 7) |
| EXAMINE 文 (EXAMINE statement) `HRLHLHPDF904IMG` | HRLHLHPDF904 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF904IMG.ebnf) 2.1-12.0 | ✔ (known: 20) |
| EXAMINE 文 (EXAMINE statement) `HRLHLHPDF905IMG` | HRLHLHPDF904 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF905IMG.ebnf) 2.1-12.0 | ✔ (known: 20) |
| EXEC(UTE) 文 (EXEC(UTE) statement) `HRLHLHPDF906IMG` | HRLHLHPDF905 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF906IMG.ebnf) 2.1-12.0 | ✔ |
| EXEC(UTE) 文 (EXEC(UTE) statement) `HRLHLHPDF924IMG` | HRLHLHPDF905 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF924IMG.ebnf) 5.0-12.0<br>[@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF924IMG@3.0-4.0.ebnf) 2.1-4.0 | ✔ (known: 12) |
| EXHIBIT 文 (EXHIBIT statement) `HRLHLHPDF12907IMG` | HRLHLHPDF906 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF12907IMG.ebnf) 5.0-12.0<br>[@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF12907IMG@3.0-4.0.ebnf) 2.1-4.0 | ✔ (known: 3) |
| EXIT 文 (EXIT statement) `GUID-08D4E27F-2FA0-4899-92C6-714CE8320DEA` | HRLHLHPDF907 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-08D4E27F-2FA0-4899-92C6-714CE8320DEA.ebnf) 5.0-12.0 | ✔ (known: 1, before: accepted) |
| EXIT 文 (EXIT statement) `HRLHLHPDF907IMG` | HRLHLHPDF907 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF907IMG.ebnf) 5.0-12.0<br>[@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF907IMG@3.0-4.0.ebnf) 2.1-4.0 | ✔ (known: 2) |
| EXIT 文 (EXIT statement) `HRLHLHPDF908IMG` | HRLHLHPDF907 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF908IMG.ebnf) 2.1-12.0 | ✔ |
| EXIT 文 (EXIT statement) `HRLHLHPDF909IMG` | HRLHLHPDF907 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF909IMG.ebnf) 2.1-12.0 | ✔ |
| EXIT 文 (EXIT statement) `HRLHLHPDF911IMG` | HRLHLHPDF907 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF911IMG.ebnf) 2.1-12.0 | ✔ |
| EXIT 文 (EXIT statement) `HRLHLHPDF921IMG` | HRLHLHPDF907 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF921IMG.ebnf) 2.1-12.0 | ✔ |
| EXIT 文 (EXIT statement) `HRLHLHPDF923IMG` | HRLHLHPDF907 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF923IMG.ebnf) 2.1-12.0 | ✔ |
| GOBACK 文 (GOBACK statement) `HRLHLHPDF912IMG` | HRLHLHPDF908 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF912IMG.ebnf) 5.0-12.0<br>[@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF912IMG@3.0-4.0.ebnf) 2.1-4.0 | ✔ (known: 1) |
| GO TO 文 (GO TO statement) `HRLHLHPDF913IMG` | HRLHLHPDF909 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF913IMG.ebnf) 5.0-12.0<br>[@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF913IMG@3.0-4.0.ebnf) 2.1-4.0 | ✔ (known: 1) |
| GO TO 文 (GO TO statement) `HRLHLHPDF914IMG` | HRLHLHPDF909 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF914IMG.ebnf) 2.1-12.0 | ✔ |
| IF 文 (IF statement) `GUID-49AC93D0-D118-4AEB-9DB4-7B56C4CE0A4A` | HRLHLHPDF90A | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-49AC93D0-D118-4AEB-9DB4-7B56C4CE0A4A.ebnf) 6.0-12.0<br>[@3.0-5.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-49AC93D0-D118-4AEB-9DB4-7B56C4CE0A4A@3.0-5.0.ebnf) 2.1-5.0 | ✔ (known: 8) |
| INITIALIZE 文 (INITIALIZE statement) `GUID-5BB3B26E-9F92-4290-A98D-42D1FF648349` | HRLHLHPDF90B | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-5BB3B26E-9F92-4290-A98D-42D1FF648349.ebnf) 2.1-12.0 | ✔ |
| INSPECT 文 (INSPECT statement) `GUID-3E11AFEC-002D-4EE1-94CE-AE80AAEFB861` | HRLHLHPDF90C | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-3E11AFEC-002D-4EE1-94CE-AE80AAEFB861.ebnf) 7.0-12.0<br>[@3.0-6.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-3E11AFEC-002D-4EE1-94CE-AE80AAEFB861@3.0-6.0.ebnf) 2.1-6.0 | ✔ (known: 12) |
| INSPECT 文 (INSPECT statement) `GUID-451A097C-17EC-4933-8A14-D1DA2F8E20B7` | HRLHLHPDF90C | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-451A097C-17EC-4933-8A14-D1DA2F8E20B7.ebnf) 2.3U2-12.0<br>[@2.1-2.3](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-451A097C-17EC-4933-8A14-D1DA2F8E20B7@2.1-2.3.ebnf) 2.1-2.3U1 | ✔ |
| INSPECT 文 (INSPECT statement) `GUID-47BAA2A3-BD5A-4D13-BE12-1263327FE10F` | HRLHLHPDF90C | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-47BAA2A3-BD5A-4D13-BE12-1263327FE10F.ebnf) 7.0-12.0<br>[@3.0-6.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-47BAA2A3-BD5A-4D13-BE12-1263327FE10F@3.0-6.0.ebnf) 2.1-6.0 | ✔ (known: 26) |
| INSPECT 文 (INSPECT statement) `GUID-542ED781-3322-476D-9921-D077A49F87E9` | HRLHLHPDF90C | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-542ED781-3322-476D-9921-D077A49F87E9.ebnf) 7.0-12.0<br>[@3.0-6.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-542ED781-3322-476D-9921-D077A49F87E9@3.0-6.0.ebnf) 2.1-6.0 | ✔ (known: 4) |
| INSPECT 文 (INSPECT statement) `GUID-EF684172-FC8A-497D-A879-2D96E7C57057` | HRLHLHPDF90C | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-EF684172-FC8A-497D-A879-2D96E7C57057.ebnf) 7.0-12.0<br>[@3.0-6.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-EF684172-FC8A-497D-A879-2D96E7C57057@3.0-6.0.ebnf) 2.1-6.0 | ✔ (known: 14) |
| INVOKE 文 (INVOKE statement) `HRLHLHPDF922IMG` | HRLHLHPDF90D | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF922IMG.ebnf) 4.0-11.0<br>[@12.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF922IMG@12.0.ebnf) 11.0 12.0<br>[@3.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF922IMG@3.0.ebnf) 2.1-3.0 | ✔ (known: 8) |
| MERGE 文 (MERGE statement) `HRLHLHPDFA01IMG` | HRLHLHPDFA01 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFA01IMG.ebnf) 2.1-12.0 | ✔ |
| MOVE 文 (MOVE statement) `HRLHLHPDFA02IMG` | HRLHLHPDFA02 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFA02IMG.ebnf) 2.1-12.0 | ✔ |
| MOVE 文 (MOVE statement) `HRLHLHPDFA03IMG` | HRLHLHPDFA02 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFA03IMG.ebnf) 2.1-12.0 | ✔ |
| MULTIPLY 文 (MULTIPLY statement) `HRLHLHPDFA04IMG` | HRLHLHPDFA03 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFA04IMG.ebnf) 2.1-12.0 | ✔ |
| MULTIPLY 文 (MULTIPLY statement) `HRLHLHPDFA05IMG` | HRLHLHPDFA03 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFA05IMG.ebnf) 2.1-12.0 | ✔ |
| NEXT SENTENCE 文 (NEXT SENTENCE statement) `HRLHLHPDFA06IMG` | HRLHLHPDFA04 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFA06IMG.ebnf) 2.1-12.0 | ✔ |
| NOTE 文 (NOTE statement) `HRLHLHPDFA07IMG` | HRLHLHPDFA05 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFA07IMG.ebnf) 2.1-12.0 | ✔ (known: 5) |
| ON 文 (ON statement) `HRLHLHPDFA08IMG` | HRLHLHPDFA06 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFA08IMG.ebnf) 2.1-12.0 | ✔ (known: 5) |
| OPEN 文 (OPEN statement) `HRLHLHPDFA09IMG` | HRLHLHPDFA07 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFA09IMG.ebnf) 2.1-12.0 | ✔ |
| OPEN 文 (OPEN statement) `HRLHLHPDFA10IMG` | HRLHLHPDFA07 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFA10IMG.ebnf) 2.1-12.0 | ✔ |
| OPEN 文 (OPEN statement) `HRLHLHPDFA12IMG` | HRLHLHPDFA07 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFA12IMG.ebnf) 5.0-12.0<br>[@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFA12IMG@3.0-4.0.ebnf) 2.1-4.0 | ✔ (known: 12) |
| READ 文 (READ statement) `HRLHLHPDFB06IMG` | HRLHLHPDFB02 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFB06IMG.ebnf) 3.0-12.0<br>[@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFB06IMG@3.0-4.0.ebnf) 2.1-4.0 | ✔ (known: 2) |
| READ 文 (READ statement) `HRLHLHPDFB07IMG` | HRLHLHPDFB02 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFB07IMG.ebnf) 2.1-12.0 | ✔ |
| READ 文 (READ statement) `HRLHLHPDFB08IMG` | HRLHLHPDFB02 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFB08IMG.ebnf) 3.0-12.0<br>[@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFB08IMG@3.0-4.0.ebnf) 2.1-4.0 | ✔ (known: 1) |
| READ 文 (READ statement) `HRLHLHPDFB09IMG` | HRLHLHPDFB02 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFB09IMG.ebnf) 3.0-12.0<br>[@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFB09IMG@3.0-4.0.ebnf) 2.1-4.0 | ✔ (known: 2) |
| READ 文 (READ statement) `HRLHLHPDFB10IMG` | HRLHLHPDFB02 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFB10IMG.ebnf) 3.0-12.0<br>[@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFB10IMG@3.0-4.0.ebnf) 2.1-4.0 | ✔ (known: 2) |
| RELEASE 文 (RELEASE statement) `HRLHLHPDFB11IMG` | HRLHLHPDFB03 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFB11IMG.ebnf) 5.0-12.0<br>[@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFB11IMG@3.0-4.0.ebnf) 2.1-4.0 | ✔ |
| RETURN 文 (RETURN statement) `HRLHLHPDFB12IMG` | HRLHLHPDFB04 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFB12IMG.ebnf) 2.1-12.0 | ✔ |
| REWRITE 文 (REWRITE statement) `HRLHLHPDFC02IMG` | HRLHLHPDFB05 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC02IMG.ebnf) 5.0-12.0<br>[@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC02IMG@3.0-4.0.ebnf) 2.1-4.0 | ✔ (known: 2) |
| REWRITE 文 (REWRITE statement) `HRLHLHPDFC03IMG` | HRLHLHPDFB05 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC03IMG.ebnf) 5.0-12.0<br>[@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC03IMG@3.0-4.0.ebnf) 2.1-4.0 | ✔ |
| REWRITE 文 (REWRITE statement) `HRLHLHPDFC40IMG` | HRLHLHPDFB05 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC40IMG.ebnf) 5.0-12.0<br>[@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC40IMG@3.0-4.0.ebnf) 2.1-4.0 | ✔ |
| ROLLBACK 文 (ROLLBACK statement) `HRLHLHPDFC04IMG` | HRLHLHPDFB06 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC04IMG.ebnf) 2.1-12.0 | ✔ |
| RAISE 文 (RAISE statement) `GUID-6503CD8F-C9CD-4F5F-9E7B-BB126E480431` | HRLHLHPDFB07 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-6503CD8F-C9CD-4F5F-9E7B-BB126E480431.ebnf) 4.0-12.0<br>[@3.0-5.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-6503CD8F-C9CD-4F5F-9E7B-BB126E480431@3.0-5.0.ebnf) 2.1-5.0 | ✔ |
| SEARCH 文 (SEARCH statement) `HRLHLHPDFC05IMG` | HRLHLHPDFC01 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC05IMG.ebnf) 2.1-11.0<br>[@12.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC05IMG@12.0.ebnf) 11.0 12.0 | ✔ (known: 2) |
| SEARCH 文 (SEARCH statement) `HRLHLHPDFC06IMG` | HRLHLHPDFC01 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC06IMG.ebnf) 2.1-11.0<br>[@12.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC06IMG@12.0.ebnf) 11.0 12.0 | ✔ (known: 2) |
| SERVICE 文 (SERVICE statement) `HRLHLHPDFC07IMG` | HRLHLHPDFC02 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC07IMG.ebnf) 2.1-12.0 | ✔ (known: 16) |
| SET 文 (SET statement) `GUID-171BE3AB-372C-4165-B7A8-AA3206A9E493` | HRLHLHPDFC03 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-171BE3AB-372C-4165-B7A8-AA3206A9E493.ebnf) 7.0-12.0 | ✔ (before: flagged) |
| SET 文 (SET statement) `GUID-5A2A8882-BBCA-4B26-95F7-285F41B4B45B` | HRLHLHPDFC03 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-5A2A8882-BBCA-4B26-95F7-285F41B4B45B.ebnf) 6.0-12.0<br>[@3.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-5A2A8882-BBCA-4B26-95F7-285F41B4B45B@3.0.ebnf) 2.1-3.0<br>[@4.0-5.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-5A2A8882-BBCA-4B26-95F7-285F41B4B45B@4.0-5.0.ebnf) 4.0-5.0 | ✔ (known: 17) |
| SET 文 (SET statement) `GUID-7E83ECBD-BC3B-4548-8FCE-8B4D1B9A390A` | HRLHLHPDFC03 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-7E83ECBD-BC3B-4548-8FCE-8B4D1B9A390A.ebnf) 4.0-11.0<br>[@12.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-7E83ECBD-BC3B-4548-8FCE-8B4D1B9A390A@12.0.ebnf) 11.0 12.0<br>[@3.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-7E83ECBD-BC3B-4548-8FCE-8B4D1B9A390A@3.0.ebnf) 2.1-3.0 | ✔ (known: 2) |
| SET 文 (SET statement) `GUID-924AD690-08EE-4983-BCAD-D6DE0D989609` | HRLHLHPDFC03 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-924AD690-08EE-4983-BCAD-D6DE0D989609.ebnf) 4.0-12.0<br>[@3.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-924AD690-08EE-4983-BCAD-D6DE0D989609@3.0.ebnf) 2.1-3.0 | ✔ (known: 3) |
| SET 文 (SET statement) `GUID-C49355E8-0466-49FE-89E7-0DB7F2D64B05` | HRLHLHPDFC03 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-C49355E8-0466-49FE-89E7-0DB7F2D64B05.ebnf) 4.0-12.0<br>[@3.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-C49355E8-0466-49FE-89E7-0DB7F2D64B05@3.0.ebnf) 2.1-3.0 | ✔ (known: 1) |
| SET 文 (SET statement) `GUID-CAD90412-06A3-43D8-A188-87ADD6EBA942` | HRLHLHPDFC03 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-CAD90412-06A3-43D8-A188-87ADD6EBA942.ebnf) 4.0-12.0<br>[@3.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-CAD90412-06A3-43D8-A188-87ADD6EBA942@3.0.ebnf) 2.1-3.0 | ✔ (known: 21) |
| SET 文 (SET statement) `HRLHLHPDFC08IMG` | HRLHLHPDFC03 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC08IMG.ebnf) 2.1-12.0 | ✔ |
| SET 文 (SET statement) `HRLHLHPDFC10IMG` | HRLHLHPDFC03 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC10IMG.ebnf) 2.1-12.0 | ✔ |
| SET 文 (SET statement) `HRLHLHPDFC11IMG` | HRLHLHPDFC03 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC11IMG.ebnf) 4.0-12.0<br>[@3.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC11IMG@3.0.ebnf) 2.1-3.0 | ✔ (known: 19) |
| SET 文 (SET statement) `HRLHLHPDFC12IMG` | HRLHLHPDFC03 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC12IMG.ebnf) 2.1-12.0 | ✔ |
| SET 文 (SET statement) `HRLHLHPDFC13IMG` | HRLHLHPDFC03 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC13IMG.ebnf) 2.1-12.0 | ✔ |
| SET 文 (SET statement) `HRLHLHPDFC14IMG` | HRLHLHPDFC03 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC14IMG.ebnf) 4.0-12.0<br>[@3.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC14IMG@3.0.ebnf) 2.1-3.0 | ✔ (known: 6) |
| SET 文 (SET statement) `HRLHLHPDFC35IMG` | HRLHLHPDFC03 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC35IMG.ebnf) 4.0-12.0<br>[@3.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC35IMG@3.0.ebnf) 2.1-3.0 | ✔ (known: 4) |
| SET 文 (SET statement) `HRLHLHPDFC36IMG` | HRLHLHPDFC03 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC36IMG.ebnf) 2.1-12.0 | ✔ |
| SET 文 (SET statement) `HRLHLHPDFC37IMG` | HRLHLHPDFC03 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC37IMG.ebnf) 2.1-12.0 | ✔ |
| SET 文 (SET statement) `HRLHLHPDFC38IMG` | HRLHLHPDFC03 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC38IMG.ebnf) 2.1-12.0 | ✔ |
| SET 文 (SET statement) `HRLHLHPDFC39IMG` | HRLHLHPDFC03 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC39IMG.ebnf) 2.1-12.0 | ✔ |
| SET 文 (SET statement) `HRLHLHPDFC41IMG` | HRLHLHPDFC03 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC41IMG.ebnf) 2.1-12.0 | ✔ |
| SET 文 (SET statement) `HRLHLHPDFC42IMG` | HRLHLHPDFC03 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC42IMG.ebnf) 2.1-12.0 | ✔ |
| SET 文 (SET statement) `HRLHLHPDFC43IMG` | HRLHLHPDFC03 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC43IMG.ebnf) 2.1-12.0 | ✔ |
| SET 文 (SET statement) `HRLHLHPDFC44IMG` | HRLHLHPDFC03 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC44IMG.ebnf) 2.1-12.0 | ✔ |
| SORT 文 (SORT statement) `HRLHLHPDFC15IMG` | HRLHLHPDFC04 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC15IMG.ebnf) 4.0-12.0<br>[@3.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC15IMG@3.0.ebnf) 2.1-3.0 | ✔ |
| SORT 文 (SORT statement) `HRLHLHPDFC16IMG` | HRLHLHPDFC04 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC16IMG.ebnf) 2.1-12.0 | ✔ |
| START 文 (START statement) `HRLHLHPDFC17IMG` | HRLHLHPDFC05 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC17IMG.ebnf) 2.1-12.0 | ✔ |
| START 文 (START statement) `HRLHLHPDFC18IMG` | HRLHLHPDFC05 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC18IMG.ebnf) 2.1-12.0 | ✔ (known: 11) |
| START 文 (START statement) `HRLHLHPDFC45IMG` | HRLHLHPDFC05 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC45IMG.ebnf) 2.1-12.0 | ✔ |
| STOP 文 (STOP statement) `GUID-BA83AAC3-DE3A-4842-B38E-939A19BDB8B7` | HRLHLHPDFC06 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-BA83AAC3-DE3A-4842-B38E-939A19BDB8B7.ebnf) 3.0-12.0<br>[@2.1-2.3](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-BA83AAC3-DE3A-4842-B38E-939A19BDB8B7@2.1-2.3.ebnf) 2.1-2.3U2 | ✔ |
| STOP 文 (STOP statement) `HRLHLHPDFC19IMG` | HRLHLHPDFC06 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC19IMG.ebnf) 2.1-12.0 | ✔ |
| STOP 文 (STOP statement) `HRLHLHPDFC20IMG` | HRLHLHPDFC06 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC20IMG.ebnf) 2.1-12.0 | ✔ (known: 6) |
| STRING 文 (STRING statement) `GUID-BEC9A678-FA4A-46DF-A3C7-E8CA33509428` | HRLHLHPDFC07 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-BEC9A678-FA4A-46DF-A3C7-E8CA33509428.ebnf) 5.0-12.0<br>[@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-BEC9A678-FA4A-46DF-A3C7-E8CA33509428@3.0-4.0.ebnf) 2.1-4.0 | ✔ |
| SUBTRACT 文 (SUBTRACT statement) `HRLHLHPDFC22IMG` | HRLHLHPDFC08 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC22IMG.ebnf) 2.1-12.0 | ✔ |
| SUBTRACT 文 (SUBTRACT statement) `HRLHLHPDFC23IMG` | HRLHLHPDFC08 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC23IMG.ebnf) 2.1-12.0 | ✔ |
| SUBTRACT 文 (SUBTRACT statement) `HRLHLHPDFC24IMG` | HRLHLHPDFC08 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC24IMG.ebnf) 2.1-12.0 | ✔ |
| TRANSFORM 文 (TRANSFORM statement) `HRLHLHPDFC25IMG` | HRLHLHPDFC09 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC25IMG.ebnf) 2.1-12.0 | ✔ (known: 30) |
| UNLOCK 文 (UNLOCK statement) `HRLHLHPDFC26IMG` | HRLHLHPDFC0A | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC26IMG.ebnf) 5.0-12.0<br>[@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC26IMG@3.0-4.0.ebnf) 2.1-4.0 | ✔ |
| UNSTRING 文 (UNSTRING statement) `unstring-LR_GUID-A38A015F-2926-4531-A742-65C8AF4850D9` | HRLHLHPDFC0B | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/unstring-LR_GUID-A38A015F-2926-4531-A742-65C8AF4850D9.ebnf) 5.0-12.0<br>[@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/unstring-LR_GUID-A38A015F-2926-4531-A742-65C8AF4850D9@3.0-4.0.ebnf) 2.1-4.0 | ✔ |
| XML PARSE 文 (XML PARSE statement) `HRLHLHPDFC48IMG` | HRLHLHPDFC0F | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC48IMG.ebnf) 3.0-11.0<br>[@12.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC48IMG@12.0.ebnf) 11.0 12.0<br>[@2.1-2.3](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC48IMG@2.1-2.3.ebnf) 2.1-2.3U2 | ✔ |
| XML GENERATE 文 (XML GENERATE statement) `HRLHLHPDFC49IMG` | HRLHLHPDFC0G | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC49IMG.ebnf) 2.3-11.0<br>[@12.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC49IMG@12.0.ebnf) 11.0 12.0<br>[@2.1](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC49IMG@2.1.ebnf) 2.1<br>[@2.2-2.2U2](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC49IMG@2.2-2.2U2.ebnf) 2.2-2.2U2 | ✔ (known: 12) |
| TRY 文 (TRY statement) `GUID-56C6A560-8839-425B-8576-009A1C30B1ED` | HRLHLHPDFC0H | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-56C6A560-8839-425B-8576-009A1C30B1ED.ebnf) 2.1-12.0 | ✔ |

## `b4`

Part 1, the concepts, and part 3, the additional topics, Enterprise Developer 11.0

77 of 77 transcribed.

| Diagram | Page | Specification and versions | Strict mode |
| --- | --- | --- | --- |
| UTF-8 定数 (UTF-8 literal) `GUID-384CA591-7CE3-41AD-B6C2-E04A19A6B7B0` | GUID-03D75585-CBD6-4342-8B0D-8589A9BF2D76 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-384CA591-7CE3-41AD-B6C2-E04A19A6B7B0.ebnf) 6.0-12.0 | ✔ (before: flagged) |
| UTF-8 定数 (UTF-8 literal) `GUID-9CE96DF9-9457-4DAF-8197-B95F6B23CD82` | GUID-03D75585-CBD6-4342-8B0D-8589A9BF2D76 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-9CE96DF9-9457-4DAF-8197-B95F6B23CD82.ebnf) 6.0-12.0 | ✔ (before: flagged) |
| CONTROL 句 (RM/COBOL) (CONTROL clause (RM/COBOL)) `HRLHLHPDF509IMG` | GUID-728852C4-CBF1-45FD-A8E1-5A119743CEDE | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF509IMG.ebnf) 2.1-12.0 | ✔ (known: 12) |
| CODE-SET 句 (RM/COBOL) (CODE-SET clause (RM/COBOL)) `GUID-4D853FB7-4FA6-4243-91AB-791473982EB9` | GUID-B364669E-D08C-46EA-AD27-2EA77971B652 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-4D853FB7-4FA6-4243-91AB-791473982EB9.ebnf) 2.3-12.0 | ✔ (known: 2, before: accepted) |
| RECORD DELIMITER 句 (RM/COBOL) (RECORD DELIMITER clause (RM/COBOL)) `GUID-B06EF9E6-B4F0-49DB-A554-3AD8B315B11C` | GUID-C343BC7C-9C20-4F55-B63A-EEF2B6803818 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-B06EF9E6-B4F0-49DB-A554-3AD8B315B11C.ebnf) 2.3-12.0 | ✔ (known: 6, before: flagged) |
| 各国文字定数 (各国 statement 字 literal) `HRLHLHCLAN31IMG` | HRLHLHCLANU014F003 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHCLAN31IMG.ebnf) 2.1-12.0 | ✔ (known: 12) |
| 各国文字定数 (各国 statement 字 literal) `HRLHLHCLAN32IMG` | HRLHLHCLANU014F003 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHCLAN32IMG.ebnf) 2.1-12.0 | ✔ |
| 連結式 (連結 expression) `HRLHLHCLAN04IMG` | HRLHLHCLANU014F006 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHCLAN04IMG.ebnf) 2.1-12.0 | ✔ |
| 修飾 (qualification) `HRLHLHCLAN20IMG` | HRLHLHCLANU045F001 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHCLAN20IMG.ebnf) 2.1-8.0 10.0-11.0 | ✔ |
| 修飾 (qualification) `HRLHLHCLAN21IMG` | HRLHLHCLANU045F001 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHCLAN21IMG.ebnf) 2.1-12.0 | ✔ |
| 修飾 (qualification) `HRLHLHCLAN22IMG` | HRLHLHCLANU045F001 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHCLAN22IMG.ebnf) 2.1-12.0 | ✔ (known: 18) |
| 修飾 (qualification) `HRLHLHCLAN23IMG` | HRLHLHCLANU045F001 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHCLAN23IMG.ebnf) 2.1-12.0 | ✔ |
| 添え字付け `GUID-651DDF89-8289-4FD4-83C8-9779BD96363D` | HRLHLHCLANU045F002 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-651DDF89-8289-4FD4-83C8-9779BD96363D.ebnf) 7.0-12.0 | ✔ (before: accepted) |
| 関数一意名 (function identifier) `HRLHLHCLAN30IMG` | HRLHLHCLANU045F004 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHCLAN30IMG.ebnf) 2.1-12.0 | ✔ (known: 29) |
| 一意名 (identifier) `HRLHLHCLAN27IMG` | HRLHLHCLANU045F006 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHCLAN27IMG.ebnf) 2.1-12.0 | ✔ |
| 一意名 (identifier) `HRLHLHCLAN26IMG` | HRLHLHCLANU045F006 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHCLAN26IMG.ebnf) 2.1-8.0 10.0-11.0 | ✔ |
| 一意名 (identifier) `HRLHLHCLAN35IMG` | HRLHLHCLANU045F006 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHCLAN35IMG.ebnf) 2.1-12.0 | ✔ (known: 6) |
| 文内メソッド呼び出し (statement 内メソッド呼び出し) `HRLHLHCLAN33IMG` | HRLHLHCLANU045F009 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHCLAN33IMG.ebnf) 2.1-12.0 | ✔ |
| オブジェクト ビュー `HRLHLHCLAN34IMG` | HRLHLHCLANU045F010 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHCLAN34IMG.ebnf) 2.1-12.0 | ✔ |
| プログラム アドレス一意名 (プログラム アドレス identifier) `HRLHLHCLAN36IMG` | HRLHLHCLANU045F012 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHCLAN36IMG.ebnf) 2.1-12.0 | ✔ (known: 12) |
| N 定数 (N literal) `HRLHLHDBCS01IMG` | HRLHLHDBCS01S012 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHDBCS01IMG.ebnf) 2.1-12.0 | ✔ (known: 2) |
| USAGE 句 (DBCS) (USAGE clause (DBCS)) `HRLHLHDBCS02IMG` | HRLHLHDBCS0W | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHDBCS02IMG.ebnf) 2.1-12.0 | ✔ |
| WITH DEBUGGING MODE 句 (WITH DEBUGGING MODE clause) `HRLHLHDEBU01IMG` | HRLHLHDEBU06 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHDEBU01IMG.ebnf) 2.1-12.0 | ✔ |
| READY TRACE 文 (READY TRACE statement) `HRLHLHDEBU02IMG` | HRLHLHDEBU08 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHDEBU02IMG.ebnf) 2.1-12.0 | ✔ |
| RESET TRACE 文 (RESET TRACE statement) `HRLHLHDEBU03IMG` | HRLHLHDEBU09 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHDEBU03IMG.ebnf) 2.1-12.0 | ✔ |
| USE FOR DEBUGGING 文 (USE FOR DEBUGGING statement) `HRLHLHDEBU04IMG` | HRLHLHDEBU0A | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHDEBU04IMG.ebnf) 3.0-12.0<br>[@2.1-2.3](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHDEBU04IMG@2.1-2.3.ebnf) 2.1-2.3U2 | ✔ (known: 62) |
| ASSIGN 句 (RM/COBOL) (ASSIGN clause (RM/COBOL)) `HRLHLHDRMF01IMG` | HRLHLHDRMF01U903 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHDRMF01IMG.ebnf) 2.1-12.0 | ✔ (known: 7) |
| ORGANIZATION 句 (RM/COBOL) (ORGANIZATION clause (RM/COBOL)) `HRLHLHDRMF02IMG` | HRLHLHDRMF01U904 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHDRMF02IMG.ebnf) 2.1-12.0 | ✔ (known: 12) |
| USAGE 句 (RM/COBOL) (USAGE clause (RM/COBOL)) `GUID-BEFE7D3F-04FB-4899-A41F-D37696904801` | HRLHLHDRMF01U909 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-BEFE7D3F-04FB-4899-A41F-D37696904801.ebnf) 2.3-12.0<br>[@2.1-2.2U2](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-BEFE7D3F-04FB-4899-A41F-D37696904801@2.1-2.2U2.ebnf) 2.1-2.2U2 | ✔ (known: 40, FLAG not checked) |
| USAGE 句 (RM/COBOL) (USAGE clause (RM/COBOL)) `GUID-19C46888-347A-4429-A4BD-B6733DBC2594` | HRLHLHDRMF01U909 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-19C46888-347A-4429-A4BD-B6733DBC2594.ebnf) 2.3-12.0 | ✔ (known: 42, before: flagged) |
| ACCEPT 文 (RM/COBOL) (ACCEPT statement (RM/COBOL)) `GUID-279929B9-7449-4E76-9541-BD19DFF728A5` | HRLHLHDRMF01U915 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-279929B9-7449-4E76-9541-BD19DFF728A5.ebnf) 2.3-12.0<br>[@2.1-2.2U1](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-279929B9-7449-4E76-9541-BD19DFF728A5@2.1-2.2U1.ebnf) 2.1-2.2U1<br>[@2.2U2](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-279929B9-7449-4E76-9541-BD19DFF728A5@2.2U2.ebnf) 2.2U2 | ✔ (known: 321, FLAG not checked) |
| DISPLAY 文 (RM/COBOL) (DISPLAY statement (RM/COBOL)) `GUID-1CDEB574-FD3E-4B22-AEA8-54C7F3F14041` | HRLHLHDRMF01U916 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-1CDEB574-FD3E-4B22-AEA8-54C7F3F14041.ebnf) 2.3-12.0 | ✔ (known: 11, before: accepted) |
| DISPLAY 文 (RM/COBOL) (DISPLAY statement (RM/COBOL)) `HRLHLHDRMF07IMG` | HRLHLHDRMF01U916 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHDRMF07IMG.ebnf) 2.3-12.0<br>[@2.1-2.2U1](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHDRMF07IMG@2.1-2.2U1.ebnf) 2.1-2.2U1<br>[@2.2U2](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHDRMF07IMG@2.2U2.ebnf) 2.2U2 | ✔ (known: 184, FLAG not checked) |
| STOP RUN 文 (RM/COBOL) (STOP RUN statement (RM/COBOL)) `HRLHLHDRMF08IMG` | HRLHLHDRMF01U922 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHDRMF08IMG.ebnf) 2.1-12.0 | ✔ (known: 2) |
| 表の整列 `HRLHLHDSNI02IMG` | HRLHLHDSNI01U962 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHDSNI02IMG.ebnf) 2.1-12.0 | ✔ (known: 1) |
| USAGE 句 (DBCS) (USAGE clause (DBCS)) `HRLHLHEDBC01IMG` | HRLHLHEDBC0O | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHEDBC01IMG.ebnf) 2.1-12.0 | ✔ (known: 6) |
| クラス定義 (オブジェクト指向ネイティブ COBOL) `HRLHLHOOXT01IMG` | HRLHLHOOXT02 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHOOXT01IMG.ebnf) 3.0-12.0<br>[@2.1-2.3](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHOOXT01IMG@2.1-2.3.ebnf) 2.1-2.3U2 | ✔ (known: 6) |
| クラス拡張 (オブジェクト指向ネイティブ COBOL) `HRLHLHOOXT02IMG` | HRLHLHOOXT03 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHOOXT02IMG.ebnf) 2.1-12.0 | ✔ |
| クラス本体 (オブジェクト指向ネイティブ COBOL) `HRLHLHOOXT03IMG` | HRLHLHOOXT04 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHOOXT03IMG.ebnf) 2.1-12.0 | ✔ |
| クラス本体 (オブジェクト指向ネイティブ COBOL) `HRLHLHOOXT04IMG` | HRLHLHOOXT04 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHOOXT04IMG.ebnf) 2.1-12.0 | ✔ |
| クラス オブジェクト (オブジェクト指向ネイティブ COBOL) `HRLHLHOOXT05IMG` | HRLHLHOOXT05 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHOOXT05IMG.ebnf) 2.1-12.0 | ✔ |
| オブジェクト プログラム (オブジェクト指向ネイティブ COBOL) `HRLHLHOOXT06IMG` | HRLHLHOOXT06 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHOOXT06IMG.ebnf) 2.1-12.0 | ✔ (known: 4) |
| メソッド (オブジェクト指向ネイティブ COBOL) `HRLHLHOOXT07IMG` | HRLHLHOOXT07 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHOOXT07IMG.ebnf) 2.1-12.0 | ✔ |
| メソッド インターフェイス定義 (オブジェクト指向ネイティブ COBOL) `HRLHLHOOXT08IMG` | HRLHLHOOXT08 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHOOXT08IMG.ebnf) 2.1-12.0 | ✔ |
| メソッド インターフェイス定義 (オブジェクト指向ネイティブ COBOL) `HRLHLHOOXT09IMG` | HRLHLHOOXT08 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHOOXT09IMG.ebnf) 2.1-12.0 | ✔ |
| ファイル記述項 (報告書作成機能) (file description entry (報告書作成機能)) `HRLHLHRWRI01IMG` | HRLHLHRWRI0G | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHRWRI01IMG.ebnf) 2.1-12.0 | ✔ (known: 43) |
| REPORT 句 (報告書作成機能) (REPORT clause (報告書作成機能)) `HRLHLHRWRI02IMG` | HRLHLHRWRI0H | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHRWRI02IMG.ebnf) 2.1-12.0 | ✔ |
| 報告書節 (報告書作成機能) (報告書 section (報告書作成機能)) `HRLHLHRWRI03IMG` | HRLHLHRWRI0I | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHRWRI03IMG.ebnf) 2.1-12.0 | ✔ |
| 報告書記述項 `HRLHLHRWRI04IMG` | HRLHLHRWRI0J | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHRWRI04IMG.ebnf) 2.1-12.0 | ✔ |
| CODE 句 (CODE clause) `HRLHLHRWRI05IMG` | HRLHLHRWRI0M | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHRWRI05IMG.ebnf) 2.1-12.0 | ✔ |
| CONTROL 句 (CONTROL clause) `HRLHLHRWRI06IMG` | HRLHLHRWRI0N | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHRWRI06IMG.ebnf) 2.1-12.0 | ✔ |
| PAGE 句 (PAGE clause) `HRLHLHRWRI07IMG` | HRLHLHRWRI0O | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHRWRI07IMG.ebnf) 2.1-12.0 | ✔ |
| 報告集団記述項 (report group description entry) `HRLHLHRWRI08IMG` | HRLHLHRWRI0Q | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHRWRI08IMG.ebnf) 2.1-12.0 | ✔ |
| 報告集団記述項 (report group description entry) `HRLHLHRWRI09IMG` | HRLHLHRWRI0Q | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHRWRI09IMG.ebnf) 2.1-12.0 | ✔ |
| 報告集団記述項 (report group description entry) `HRLHLHRWRI10IMG` | HRLHLHRWRI0Q | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHRWRI10IMG.ebnf) 2.1-12.0 | ✔ (known: 6) |
| COLUMN NUMBER 句 (報告書作成機能) (COLUMN NUMBER clause (報告書作成機能)) `HRLHLHRWRI11IMG` | HRLHLHRWRI0S | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHRWRI11IMG.ebnf) 2.1-12.0 | ✔ |
| データ名 (報告書作成機能) `HRLHLHRWRI12IMG` | HRLHLHRWRI0T | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHRWRI12IMG.ebnf) 2.1-12.0 | ✔ |
| GROUP INDICATE 句 (報告書作成機能) (GROUP INDICATE clause (報告書作成機能)) `HRLHLHRWRI13IMG` | HRLHLHRWRI0U | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHRWRI13IMG.ebnf) 2.1-12.0 | ✔ |
| レベル番号 (報告書作成機能) (level number (報告書作成機能)) `HRLHLHRWRI14IMG` | HRLHLHRWRI0V | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHRWRI14IMG.ebnf) 2.1-12.0 | ✔ |
| LINE NUMBER 句 (報告書作成機能) (LINE NUMBER clause (報告書作成機能)) `HRLHLHRWRI15IMG` | HRLHLHRWRI0W | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHRWRI15IMG.ebnf) 2.1-12.0 | ✔ |
| NEXT GROUP 句 (報告書作成機能) (NEXT GROUP clause (報告書作成機能)) `HRLHLHRWRI16IMG` | HRLHLHRWRI0X | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHRWRI16IMG.ebnf) 2.1-12.0 | ✔ |
| SIGN 句 (報告書作成機能) (SIGN clause (報告書作成機能)) `HRLHLHRWRI17IMG` | HRLHLHRWRI0Y | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHRWRI17IMG.ebnf) 2.1-12.0 | ✔ |
| SOURCE 句 (報告書作成機能) (SOURCE clause (報告書作成機能)) `HRLHLHRWRI18IMG` | HRLHLHRWRI0Z | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHRWRI18IMG.ebnf) 2.1-12.0 | ✔ |
| SUM 句 (報告書作成機能) (SUM clause (報告書作成機能)) `HRLHLHRWRI19IMG` | HRLHLHRWRI10 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHRWRI19IMG.ebnf) 2.1-12.0 | ✔ |
| TYPE 句 (報告書作成機能) (TYPE clause (報告書作成機能)) `HRLHLHRWRI20IMG` | HRLHLHRWRI11 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHRWRI20IMG.ebnf) 2.1-12.0 | ✔ |
| USAGE 句 (報告書作成機能) (USAGE clause (報告書作成機能)) `HRLHLHRWRI21IMG` | HRLHLHRWRI12 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHRWRI21IMG.ebnf) 2.1-12.0 | ✔ |
| VALUE 句 (報告書作成機能) (VALUE clause (報告書作成機能)) `HRLHLHRWRI22IMG` | HRLHLHRWRI13 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHRWRI22IMG.ebnf) 2.1-12.0 | ✔ |
| 概要 (報告書作成機能) (overview (報告書作成機能)) `HRLHLHRWRI23IMG` | HRLHLHRWRI15 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHRWRI23IMG.ebnf) 2.1-12.0 | ✔ (known: 13) |
| CLOSE 文 (報告書作成機能) (CLOSE statement (報告書作成機能)) `HRLHLHRWRI24IMG` | HRLHLHRWRI16 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHRWRI24IMG.ebnf) 2.1-12.0 | ✔ |
| GENERATE 文 (報告書作成機能) (GENERATE statement (報告書作成機能)) `HRLHLHRWRI25IMG` | HRLHLHRWRI17 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHRWRI25IMG.ebnf) 2.1-12.0 | ✔ |
| INITIATE 文 (報告書作成機能) (INITIATE statement (報告書作成機能)) `HRLHLHRWRI26IMG` | HRLHLHRWRI18 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHRWRI26IMG.ebnf) 2.1-12.0 | ✔ |
| SUPPRESS 文 (報告書作成機能) (SUPPRESS statement (報告書作成機能)) `HRLHLHRWRI27IMG` | HRLHLHRWRI1A | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHRWRI27IMG.ebnf) 2.1-12.0 | ✔ |
| TERMINATE 文 (報告書作成機能) (TERMINATE statement (報告書作成機能)) `HRLHLHRWRI28IMG` | HRLHLHRWRI1B | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHRWRI28IMG.ebnf) 2.1-12.0 | ✔ |
| USE BEFORE REPORTING 文 (報告書作成機能) (USE BEFORE REPORTING statement (報告書作成機能)) `HRLHLHRWRI29IMG` | HRLHLHRWRI1C | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHRWRI29IMG.ebnf) 2.1-12.0 | ✔ |
| 区分番号 `HRLHLHSEGM01IMG` | HRLHLHSEGM01S008F001 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHSEGM01IMG.ebnf) 2.1-12.0 | ✔ (known: 4) |
| SEGMENT-LIMIT 句 (SEGMENT-LIMIT clause) `HRLHLHSEGM02IMG` | HRLHLHSEGM01S008F002 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHSEGM02IMG.ebnf) 2.1-12.0 | ✔ |
| XML 構文 - IDENTIFIED BY 句 (XML 構 statement - IDENTIFIED BY clause) `HRLHLHXMLS04IMG` | HRLHLHXMLS04 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHXMLS04IMG.ebnf) 2.1-12.0 | ✔ |

## `b6`

The second count of 11.0: images under other headings than the general format, Enterprise Developer 11.0

102 of 102 transcribed.

| Diagram | Page | Specification and versions | Strict mode |
| --- | --- | --- | --- |
| メソッド名 (COBOL 言語リファレンス) / method-specification `GUID-2D5E9319-6B7D-4304-8AF6-06B65E10C592` | GUID-09EFFEEC-D648-491E-A3A8-B657319CD49B | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-2D5E9319-6B7D-4304-8AF6-06B65E10C592.ebnf) 2.1-12.0 | ✔ (known: 1) |
| メソッド名 (COBOL 言語リファレンス) / method-header `GUID-E8D2C1D1-CB9A-4CE7-9EEC-0B5566B55588` | GUID-09EFFEEC-D648-491E-A3A8-B657319CD49B | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-E8D2C1D1-CB9A-4CE7-9EEC-0B5566B55588.ebnf) 2.3U2-11.0<br>[@12.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-E8D2C1D1-CB9A-4CE7-9EEC-0B5566B55588@12.0.ebnf) 12.0<br>[@2.1-2.2U2](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-E8D2C1D1-CB9A-4CE7-9EEC-0B5566B55588@2.1-2.2U2.ebnf) 2.1-2.2U2<br>[@2.3](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-E8D2C1D1-CB9A-4CE7-9EEC-0B5566B55588@2.3.ebnf) 2.3-2.3U1 | ✔ (known: 161) |
| ACCEPT 文 (JVM COBOL リファレンス) / accept-statement (ACCEPT statement (JVM COBOL リファレンス) / accept-statement) `GUID-195508FF-C1B8-4D12-BE95-FCEF9C31F694` | GUID-34FCA9A0-95C8-4EE8-91A5-6A5530D2E5BA | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-195508FF-C1B8-4D12-BE95-FCEF9C31F694.ebnf) 2.1-12.0 | ✔ |
| CCSID 変換テーブルをインストールするには `about:blank` | GUID-3D49EFA4-7558-435F-AD22-0FDC49447B84 | – | – not syntax |
| CCSID 変換テーブルをインストールするには `javascript:var d=document.open();d.domain='` | GUID-3D49EFA4-7558-435F-AD22-0FDC49447B84 | – | – not syntax |
| 型指定子 / type-specifier (type specifier / type-specifier) `GUID-C37C8AC1-3FA2-4752-9E87-A443D9680B14` | GUID-40C97453-A118-4A9E-B2F3-F177EC8C2764 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-C37C8AC1-3FA2-4752-9E87-A443D9680B14.ebnf) 2.1-8.0 10.0-11.0<br>[@12.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-C37C8AC1-3FA2-4752-9E87-A443D9680B14@12.0.ebnf) 12.0 | ✔ (known: 13) |
| 型指定子 / simple-type-specifier (type specifier / simple-type-specifier) `GUID-CC1F738A-466B-403C-9588-0B55F98EE16C` | GUID-40C97453-A118-4A9E-B2F3-F177EC8C2764 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-CC1F738A-466B-403C-9588-0B55F98EE16C.ebnf) 2.1-8.0 10.0-12.0 | ✔ (known: 3) |
| 型指定子 / predefined-type-specifier (type specifier / predefined-type-specifier) `GUID-9E6464A9-4A67-4E44-AB7A-7268FCF02BCF` | GUID-40C97453-A118-4A9E-B2F3-F177EC8C2764 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-9E6464A9-4A67-4E44-AB7A-7268FCF02BCF.ebnf) 2.1-8.0 10.0-12.0 | ✔ (known: 7) |
| クラス / class-specification `GUID-5D2A7FDC-7BCD-4ECE-A27F-EA18973D8374` | GUID-44DDA603-8D32-4332-8327-A612403219CC | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-5D2A7FDC-7BCD-4ECE-A27F-EA18973D8374.ebnf) 2.3-12.0<br>[@2.1-2.2U2](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-5D2A7FDC-7BCD-4ECE-A27F-EA18973D8374@2.1-2.2U2.ebnf) 2.1-2.2U2 | ✔ (known: 4) |
| クラス / class-header `GUID-FCE41781-4391-4E69-A843-9CAEAB3A368E` | GUID-44DDA603-8D32-4332-8327-A612403219CC | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-FCE41781-4391-4E69-A843-9CAEAB3A368E.ebnf) 2.3-12.0<br>[@2.1-2.2U2](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-FCE41781-4391-4E69-A843-9CAEAB3A368E@2.1-2.2U2.ebnf) 2.1-2.2U2 | ✔ (known: 7) |
| GOBACK 文 (JVM COBOL) / goback-statement (GOBACK statement (JVM COBOL) / goback-statement) `GUID-3D15DAE2-EFFC-4D22-9775-FDC8B65255C6` | GUID-4BBE92FF-366B-45A8-AF56-C87EDB079EE2 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-3D15DAE2-EFFC-4D22-9775-FDC8B65255C6.ebnf) 2.1-12.0 | ✔ |
| DISPLAY (JVM COBOL 言語リファレンス) / display-statement `GUID-0740A5E1-E861-4B1D-B305-254535DBBA7B` | GUID-56FA39DA-1E77-4FF8-B149-F7F7BE6158A6 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-0740A5E1-E861-4B1D-B305-254535DBBA7B.ebnf) 2.1-12.0 | ✔ (known: 2) |
| EVALUATE 指令 / 一般形式 1 (EVALUATE 指令 / general format 1) `GUID-7829092E-91D5-44BC-8BD2-E72D06B76B31` | GUID-6AF0F900-91C4-47B0-A8D5-43CF6CC88E40 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-7829092E-91D5-44BC-8BD2-E72D06B76B31.ebnf) 5.0-12.0 | ✔ (before: flagged) |
| EVALUATE 指令 / 一般形式 2 (EVALUATE 指令 / general format 2) `GUID-81D704E6-825B-4E53-A604-65C74166762D` | GUID-6AF0F900-91C4-47B0-A8D5-43CF6CC88E40 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-81D704E6-825B-4E53-A604-65C74166762D.ebnf) 5.0-12.0 | ✔ (before: flagged) |
| EVALUATE 指令 / 一般形式 3 (EVALUATE 指令 / general format 3) `GUID-BBD63924-59F3-4111-89BF-8BE7F8FCBEEE` | GUID-6AF0F900-91C4-47B0-A8D5-43CF6CC88E40 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-BBD63924-59F3-4111-89BF-8BE7F8FCBEEE.ebnf) 5.0-12.0 | ✔ (before: flagged) |
| CONTROL 句 (RM/COBOL) / 一般規則 (CONTROL clause (RM/COBOL) / general rules) `GUID-EE1CD0E2-524F-4D68-9186-9383BE9C0AA7` | GUID-728852C4-CBF1-45FD-A8E1-5A119743CEDE | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-EE1CD0E2-524F-4D68-9186-9383BE9C0AA7.ebnf) 2.3-12.0 | ✔ checked at run time |
| SORT 文 (JVM COBOL) / sort-statement (SORT statement (JVM COBOL) / sort-statement) `GUID-AF08148C-F045-41BF-8D30-64C2188BDDBA` | GUID-7379DB5F-DDAD-4C77-8425-28403E3AD1AB | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-AF08148C-F045-41BF-8D30-64C2188BDDBA.ebnf) 2.1-12.0 | ✔ |
| PERFORM 文 (JVM COBOL) / perform-statement (PERFORM statement (JVM COBOL) / perform-statement) `GUID-79A3B97F-AE8F-4E53-B1D5-68790F0BE8DF` | GUID-A20DC585-B6AE-47FF-9F36-E6864B6F19D2 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-79A3B97F-AE8F-4E53-B1D5-68790F0BE8DF.ebnf) 5.0-8.0 10.0-11.0 | ✔ (known: 6, before: accepted) |
| ローカル データ項目の宣言 / local-declaration `GUID-4E4ADEB5-EEAE-4FA8-9FAE-FC059BD11B76` | GUID-A3B817EE-1D63-4F67-A62C-61DE681C6719 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-4E4ADEB5-EEAE-4FA8-9FAE-FC059BD11B76.ebnf) 2.1-12.0 | ✔ |
| ローカル データ項目の宣言 / 構文： (ローカル データ項目の宣言 / 構 statement ：) `GUID-628E45F0-8C6B-444E-A771-E39B07E23EBF` | GUID-A509BE56-8BC2-4B3A-BC0A-2DBE694EE8C5 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-628E45F0-8C6B-444E-A771-E39B07E23EBF.ebnf) 6.0-11.0 | ✔ (known: 9, before: accepted) |
| JSON PARSE 文 / phrase-1 (JSON PARSE statement / phrase-1) `GUID-2EF825BF-1C22-4F8F-82ED-3A641F17379F` | GUID-B0078DBA-1185-4A09-8A60-E9C9868569B0 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-2EF825BF-1C22-4F8F-82ED-3A641F17379F.ebnf) 8.0-12.0 | ✔ (before: flagged) |
| JSON PARSE 文 / using-phrase-1 (JSON PARSE statement / using-phrase-1) `GUID-003D2E80-8466-4EE3-BC11-8119A04FF671` | GUID-B0078DBA-1185-4A09-8A60-E9C9868569B0 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-003D2E80-8466-4EE3-BC11-8119A04FF671.ebnf) 8.0-12.0 | ✔ (before: flagged) |
| EXIT 文 (JVM COBOL) / exit-statement (EXIT statement (JVM COBOL) / exit-statement) `GUID-331BF2A9-A570-432E-B453-3035AF75A24D` | GUID-C251F443-DD31-48CE-8670-705AD4AD8175 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-331BF2A9-A570-432E-B453-3035AF75A24D.ebnf) 2.1-12.0 | ✔ (known: 1) |
| MOVE 文 (JVM COBOL) / move-statement (MOVE statement (JVM COBOL) / move-statement) `GUID-CC6330AE-FE2C-4017-AFD1-33F722483202` | GUID-DDA8D174-F0E5-4495-989C-FE0E74D122C6 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-CC6330AE-FE2C-4017-AFD1-33F722483202.ebnf) 2.1-12.0 | ✔ |
| JSON GENERATE 文 / when-phrase (JSON GENERATE statement / when-phrase) `GUID-27D6C615-0638-461D-BFA2-FC746383BE0C` | GUID-EA039140-85C3-4F53-83E8-7493B3BF1AFE | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-27D6C615-0638-461D-BFA2-FC746383BE0C.ebnf) 8.0-12.0 | ✔ (before: flagged) |
| JSON GENERATE 文 / generic-suppression-phrase (JSON GENERATE statement / generic-suppression-phrase) `GUID-DEEDFECB-74EF-47FF-AAA0-8C9FE539A5B8` | GUID-EA039140-85C3-4F53-83E8-7493B3BF1AFE | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-DEEDFECB-74EF-47FF-AAA0-8C9FE539A5B8.ebnf) 8.0-12.0 | ✔ (before: flagged) |
| JSON GENERATE 文 / phrase-1 (JSON GENERATE statement / phrase-1) `GUID-6AA73D32-89B5-4ABC-8988-84A1CE84F116` | GUID-EA039140-85C3-4F53-83E8-7493B3BF1AFE | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-6AA73D32-89B5-4ABC-8988-84A1CE84F116.ebnf) 8.0-12.0 | ✔ (before: flagged) |
| SET 文 (JVM COBOL) / set-statement (SET statement (JVM COBOL) / set-statement) `GUID-EB68BB01-621D-4999-93C2-5C767A9A4F43` | GUID-F54BF74D-C134-4391-8348-1068B0C9D3B3 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-EB68BB01-621D-4999-93C2-5C767A9A4F43.ebnf) 2.3-12.0<br>[@2.1-2.2U2](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-EB68BB01-621D-4999-93C2-5C767A9A4F43@2.1-2.2U2.ebnf) 2.1-2.2U2 | ✔ (known: 133) |
| PERFORM 文 / 書き方 1 の一般規則 (PERFORM statement / format 1 の general rules) `HRLHLHPDFB05IMG` | GUID-FF194F09-5D0D-4AC3-BF72-1550018197C4 | – | – not syntax |
| PERFORM 文 / 書き方 1 および 2 の一般規則 (PERFORM statement / format 1 および 2 の general rules) `HRLHLHPDFB02IMG` | GUID-FF194F09-5D0D-4AC3-BF72-1550018197C4 | – | – not syntax |
| PERFORM 文 / 書き方 1 および 2 の一般規則 (PERFORM statement / format 1 および 2 の general rules) `HRLHLHPDFB03IMG` | GUID-FF194F09-5D0D-4AC3-BF72-1550018197C4 | – | – not syntax |
| PERFORM 文 / 書き方 1 および 2 の一般規則 (PERFORM statement / format 1 および 2 の general rules) `HRLHLHPDFB04IMG` | GUID-FF194F09-5D0D-4AC3-BF72-1550018197C4 | – | – not syntax |
| PERFORM 文 / 書き方 1 および 2 の一般規則 (PERFORM statement / format 1 および 2 の general rules) `HRLHLHPDFB01IMG` | GUID-FF194F09-5D0D-4AC3-BF72-1550018197C4 | – | – not syntax |
| プログラム名の規則 / プログラム名の規則 `HRLHLHCLAN37IMG` | HRLHLHCLANU008 | – | – not syntax |
| 数値定数 / 数値定数 (数値 literal / 数値 literal) `HRLHLHCLAN03IMG` | HRLHLHCLANU014F002 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHCLAN03IMG.ebnf) 2.1-12.0 | ✔ |
| レベル番号 / レベル番号 (level number / level number) `HRLHLHCLAN06IMG` | HRLHLHCLANU927 | – | – not syntax |
| レベル番号 / レベル番号 (level number / level number) `HRLHLHCLAN07IMG` | HRLHLHCLANU927 | – | – not syntax |
| 暗黙の FILLER 割り当ての例 / 暗黙の FILLER 割り当ての例 `HRLHLHCLAN02IMG` | HRLHLHCLANU938 | – | – not syntax |
| COMPUTATIONAL-3 または PACKED-DECIMAL 形式 / COMPUTATIONAL-3  または PACKED-DECIMAL 形式 (COMPUTATIONAL-3 または PACKED-DECIMAL 形 expression / COMPUTATIONAL-3 または PACKED-DECIMAL 形 expression) `HRLHLHCLAN10IMG` | HRLHLHCLANU942 | – | – not syntax |
| COMPUTATIONAL-3 または PACKED-DECIMAL 形式 / COMPUTATIONAL-3  または PACKED-DECIMAL 形式 (COMPUTATIONAL-3 または PACKED-DECIMAL 形 expression / COMPUTATIONAL-3 または PACKED-DECIMAL 形 expression) `HRLHLHCLAN11IMG` | HRLHLHCLANU942 | – | – not syntax |
| COMPUTATIONAL-3 または PACKED-DECIMAL 形式 / COMPUTATIONAL-3  または PACKED-DECIMAL 形式 (COMPUTATIONAL-3 または PACKED-DECIMAL 形 expression / COMPUTATIONAL-3 または PACKED-DECIMAL 形 expression) `HRLHLHCLAN12IMG` | HRLHLHCLANU942 | – | – not syntax |
| COPY 文 / 書き方 2 の一般形式 (日立の構文) (COPY statement / format 2 の general format (日立の構 statement)) `GUID-8ECCA4E9-8D3C-4F0C-A056-90D82CD7D359` | HRLHLHCOMP02 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-8ECCA4E9-8D3C-4F0C-A056-90D82CD7D359.ebnf) 5.0-12.0 | ✔ (known: 7, before: flagged) |
| COPY 文 / 書き方 3 の一般形式 (富士通の構文) (COPY statement / format 3 の general format (富士通の構 statement)) `GUID-76466D08-3D72-4B33-93C4-CD7C45D0159B` | HRLHLHCOMP02 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-76466D08-3D72-4B33-93C4-CD7C45D0159B.ebnf) 5.0-12.0 | ✔ (known: 7, before: flagged) |
| COPY 文 / 書き方 4 の一般形式 (富士通の構文) (COPY statement / format 4 の general format (富士通の構 statement)) `GUID-88A576ED-F9BF-4AA1-8DEB-A197565C68A6` | HRLHLHCOMP02 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-88A576ED-F9BF-4AA1-8DEB-A197565C68A6.ebnf) 5.0-12.0 | ✔ (known: 7, before: flagged) |
| 正書法の表現 / 正書法の表現 `HRLHLHCPRO06IMG` | HRLHLHCPRO01U066 | – | – not syntax |
| 字類条件 / 字類条件 (class condition / class condition) `GUID-30277FCB-100A-4407-9EB1-AE222EE707EB` | HRLHLHDBCS0ZU903 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-30277FCB-100A-4407-9EB1-AE222EE707EB.ebnf) 2.3U1-12.0 | ✔ (known: 1, before: flagged) |
| DATA SIZE 句 / DATA SIZE 句 (DATA SIZE clause / DATA SIZE clause) `HRLHLHDDGI01IMG` | HRLHLHDDGI01U905 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHDDGI01IMG.ebnf) 2.1-12.0 | ✔ |
| INDEX SIZE 句 / INDEX SIZE 句 (INDEX SIZE clause / INDEX SIZE clause) `HRLHLHDDGI02IMG` | HRLHLHDDGI01U906 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHDDGI02IMG.ebnf) 2.1-12.0 | ✔ |
| CALL 文 (DG I COBOL) / CALL 文 (CALL statement (DG I COBOL) / CALL statement) `HRLHLHDDGI03IMG` | HRLHLHDDGI01U914 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHDDGI03IMG.ebnf) 2.1-12.0 | ✔ |
| 特殊名段落 / 特殊名段落 (SPECIAL-NAMES paragraph / SPECIAL-NAMES paragraph) `HRLHLHDMSO01IMG` | HRLHLHDMSO01U904 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHDMSO01IMG.ebnf) 2.1-12.0 | ✔ |
| 特殊名段落 / 特殊名段落 (SPECIAL-NAMES paragraph / SPECIAL-NAMES paragraph) `HRLHLHDMSO02IMG` | HRLHLHDMSO01U904 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHDMSO02IMG.ebnf) 2.1-12.0 | ✔ |
| USAGE 句 / USAGE 句 (USAGE clause / USAGE clause) `HRLHLHDMSO03IMG` | HRLHLHDMSO01U906 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHDMSO03IMG.ebnf) 2.1-12.0 | ✔ (known: 12) |
| 位置指定 / 位置指定 (位置 phrase / 位置 phrase) `HRLHLHDMSO04IMG` | HRLHLHDMSO01U908 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHDMSO04IMG.ebnf) 2.1-12.0 | ✔ |
| ACCEPT (Microsoft COBOL V1.0 および V2.0) / ACCEPT 文 (ACCEPT (Microsoft COBOL V1.0 および V2.0) / ACCEPT statement) `HRLHLHDMSO06IMG` | HRLHLHDMSO01U909 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHDMSO06IMG.ebnf) 2.1-12.0 | ✔ (known: 6) |
| DISPLAY 文 (Microsoft COBOL) / DISPLAY 文 (DISPLAY statement (Microsoft COBOL) / DISPLAY statement) `HRLHLHDMSO07IMG` | HRLHLHDMSO01U910 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHDMSO07IMG.ebnf) 2.1-12.0 | ✔ (known: 24) |
| EXHIBIT 文 / EXHIBIT 文 (EXHIBIT statement / EXHIBIT statement) `HRLHLHDMSO08IMG` | HRLHLHDMSO01U911 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHDMSO08IMG.ebnf) 2.1-12.0 | ✔ |
| レコード ロック / レコード ロック `HRLHLHDMSO09IMG` | HRLHLHDMSO01U913 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHDMSO09IMG.ebnf) 2.1-12.0 | ✔ (known: 12) |
| OPEN LOCKING 文 / OPEN LOCKING 文 (OPEN LOCKING statement / OPEN LOCKING statement) `HRLHLHDMSO10IMG` | HRLHLHDMSO01U914 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHDMSO10IMG.ebnf) 2.1-12.0 | ✔ (known: 6) |
| READ 文 (マニュアル モード) / READ 文 (マニュアル モード) (READ statement (マニュアル モード) / READ statement (マニュアル モード)) `HRLHLHDMSO11IMG` | HRLHLHDMSO01U915 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHDMSO11IMG.ebnf) 2.1-12.0 | ✔ (known: 24) |
| START 文 / START 文 (START statement / START statement) `HRLHLHDMSO12IMG` | HRLHLHDMSO01U916 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHDMSO12IMG.ebnf) 2.1-12.0 | ✔ (known: 6) |
| デフォルトの符号表現 / デフォルトの符号表現 `GUID-120E9C49-153C-4499-A1B4-892D103C31CF` | HRLHLHDRMF01U908 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-120E9C49-153C-4499-A1B4-892D103C31CF.ebnf) 2.3-12.0<br>[@2.1-2.2U2](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-120E9C49-153C-4499-A1B4-892D103C31CF@2.1-2.2U2.ebnf) 2.1-2.2U2 | ✔ (known: 1) |
| VALUE 句 (Siemens BS2000 COBOL) / 書き方 4 (VALUE clause (Siemens BS2000 COBOL) / format 4) `HRLHLHDSNI01IMG` | HRLHLHDSNI01U936 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHDSNI01IMG.ebnf) 2.1-12.0 | ✔ (known: 12) |
| 用語集 / D `HRLHLHGLOS01IMG` | HRLHLHGLOS01 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHGLOS01IMG.ebnf) 2.3U1-12.0 | ✔ (known: 6, before: accepted) |
| 表記 / 表記 `HRLHLHNOTN01IMG` | HRLHLHNOTN | – | – not syntax |
| 表記 / 表記 `COMPUTE-Statement-Format-2_GUID-DAF10DD2-79A1-41D0-8312-6781AE172A18` | HRLHLHNOTN | – | – not syntax |
| 表記 / 表記 `nested-dialects_GUID-919F0B8D-4EB5-4D0F-AAAC-AF0137E8BE68` | HRLHLHNOTN | – | – not syntax |
| オブジェクト記憶節 / 形式 (オブジェクト記憶 section / 形 expression) `HRLHLHOOXT10IMG` | HRLHLHPDF305 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHOOXT10IMG.ebnf) 2.1-12.0 | ✔ |
| ファイル記述項の骨組み / 書き方 1 の一般形式 (レコード順編成ファイル) (file description entry skeleton / format 1 の general format (レコード順編成ファイル)) `HRLHLHPDF301IMG` | HRLHLHPDF401 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF301IMG.ebnf) 5.0-12.0<br>[@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF301IMG@3.0-4.0.ebnf) 2.1-4.0 | ✔ (known: 36) |
| ファイル記述項の骨組み / 書き方 2 の一般形式 (行順編成ファイル) (file description entry skeleton / format 2 の general format (行順編成ファイル)) `HRLHLHPDF302IMG` | HRLHLHPDF401 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF302IMG.ebnf) 5.0-12.0<br>[@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF302IMG@3.0-4.0.ebnf) 2.1-4.0 | ✔ (known: 4) |
| ファイル記述項の骨組み / 書き方 3 の一般形式 (相対ファイルおよび索引ファイル) (file description entry skeleton / format 3 の general format (相対ファイルおよび索引ファイル)) `HRLHLHPDF303IMG` | HRLHLHPDF401 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF303IMG.ebnf) 5.0-12.0<br>[@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF303IMG@3.0-4.0.ebnf) 2.1-4.0 | ✔ (known: 64) |
| ファイル記述項の骨組み / 書き方 4 の一般形式 (整列併合ファイル) (file description entry skeleton / format 4 の general format (整列併合ファイル)) `HRLHLHPDF304IMG` | HRLHLHPDF401 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF304IMG.ebnf) 2.1-12.0 | ✔ (known: 3) |
| PICTURE 句 / 外部浮動小数点データの規則 (PICTURE clause / 外部浮動小数点データの規則) `HRLHLHPDF401IMG` | HRLHLHPDF40G | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF401IMG.ebnf) 2.1-12.0 | ✔ (known: 9) |
| RECORDING MODE 句 / 書き方 3 (相対ファイルおよび索引ファイル) の一般形式 (RECORDING MODE clause / format 3 (相対ファイルおよび索引ファイル) の general format) `HRLHLHPDF407IMG` | HRLHLHPDF40J | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF407IMG.ebnf) 2.1-12.0 | ✔ |
| VALUE 句 / 定数名に関する規則 (書き方 3) (VALUE clause / literal 名に関する規則 (format 3)) `GUID-B76959B4-E1C8-4EA7-A6B3-356F01AD0826` | HRLHLHPDF40R | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-B76959B4-E1C8-4EA7-A6B3-356F01AD0826.ebnf) 5.0-11.0<br>[@12.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-B76959B4-E1C8-4EA7-A6B3-356F01AD0826@12.0.ebnf) 11.0 12.0 | ✔ (known: 4, before: accepted) |
| VALUE OF 句 / 一般形式 (すべてのファイル) (VALUE OF clause / general format (すべてのファイル)) `HRLHLHPDF417IMG` | HRLHLHPDF40S | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF417IMG.ebnf) 2.1-12.0 | ✔ |
| CONTROL 句 / 一般規則 (CONTROL clause / general rules) `GUID-895E0A58-709C-4944-BAC6-21F9AAEE2596` | HRLHLHPDF509 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-895E0A58-709C-4944-BAC6-21F9AAEE2596.ebnf) 5.0-12.0<br>[@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-895E0A58-709C-4944-BAC6-21F9AAEE2596@3.0-4.0.ebnf) 2.1-4.0 | ✔ checked at run time |
| 手続き部の概要 / 書き方 1 の一般形式 (節を含む) (procedure division, overview / format 1 の general format (section を含む)) `HRLHLHPDF601IMG` | HRLHLHPDF601 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF601IMG.ebnf) 2.1-8.0 10.0-11.0 | ✔ (known: 3) |
| 手続き部の概要 / 書き方 2 の一般形式 (節を含まない) (procedure division, overview / format 2 の general format (section を含まない)) `HRLHLHPDF602IMG` | HRLHLHPDF601 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF602IMG.ebnf) 2.1-12.0 | ✔ (known: 4) |
| 手続き部の概要 / 書き方 3 の一般形式 (インターフェイス オブジェクトまたはファクトリ) (procedure division, overview / format 3 の general format (インターフェイス オブジェクトまたはファクトリ)) `HRLHLHPDF615IMG` | HRLHLHPDF601 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF615IMG.ebnf) 2.1-12.0 | ✔ |
| 比較条件 / 比較条件 (relation condition / relation condition) `HRLHLHPDF616IMG` | HRLHLHPDF60A | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF616IMG.ebnf) 2.1-12.0 | ✔ |
| 比較条件 / 比較条件 (relation condition / relation condition) `HRLHLHPDF617IMG` | HRLHLHPDF60A | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF617IMG.ebnf) 2.1-12.0 | ✔ |
| 比較条件 / 比較条件 (relation condition / relation condition) `HRLHLHPDF618IMG` | HRLHLHPDF60A | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF618IMG.ebnf) 2.1-12.0 | ✔ |
| 比較条件 / 比較条件 (relation condition / relation condition) `HRLHLHPDF619IMG` | HRLHLHPDF60A | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF619IMG.ebnf) 2.1-12.0 | ✔ |
| 比較条件 / 比較条件 (relation condition / relation condition) `HRLHLHPDF620IMG` | HRLHLHPDF60A | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF620IMG.ebnf) 2.1-12.0 | ✔ |
| 比較条件 / 比較条件 (relation condition / relation condition) `HRLHLHPDF621IMG` | HRLHLHPDF60A | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF621IMG.ebnf) 2.1-12.0 | ✔ |
| 比較条件 / 比較条件 (relation condition / relation condition) `HRLHLHPDF622IMG` | HRLHLHPDF60A | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF622IMG.ebnf) 2.1-12.0 | ✔ |
| 比較条件 / 比較条件 (relation condition / relation condition) `HRLHLHPDF623IMG` | HRLHLHPDF60A | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF623IMG.ebnf) 2.1-12.0 | ✔ |
| 文字作用対象の比較 (比較条件) / 一般形式： (statement 字作用対象の比較 (relation condition) / general format ：) `GUID-5654E958-E5BC-40B4-BEB9-B76467EFFD34` | HRLHLHPDF60C | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-5654E958-E5BC-40B4-BEB9-B76467EFFD34.ebnf) 2.3U1-12.0<br>[@2.1-2.3](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-5654E958-E5BC-40B4-BEB9-B76467EFFD34@2.1-2.3.ebnf) 2.1-2.3 | ✔ (known: 3) |
| 略記組み合わせ比較条件 / 略記組み合わせ比較条件 (略記組み合わせ relation condition / 略記組み合わせ relation condition) `HRLHLHPDF613IMG` | HRLHLHPDF60Q | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF613IMG.ebnf) 2.1-12.0 | ✔ |
| NUMVAL / 引数 `HRLHLHPDF735IMG` | HRLHLHPDF710 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF735IMG.ebnf) 2.1-12.0 | ✔ checked at run time |
| NUMVAL / 引数 `HRLHLHPDF736IMG` | HRLHLHPDF710 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF736IMG.ebnf) 2.1-12.0 | ✔ checked at run time |
| NUMVAL-C / 引数 `HRLHLHPDF738IMG` | HRLHLHPDF711 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF738IMG.ebnf) 2.1-12.0 | ✔ checked at run time |
| NUMVAL-C / 引数 `HRLHLHPDF739IMG` | HRLHLHPDF711 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF739IMG.ebnf) 2.1-12.0 | ✔ checked at run time |
| CLOSE 文 / 書き方 1 の一般形式 (レコード順編成ファイル) (CLOSE statement / format 1 の general format (レコード順編成ファイル)) `HRLHLHPDF813IMG` | HRLHLHPDF807 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF813IMG.ebnf) 2.1-12.0 | ✔ (known: 10) |
| CLOSE 文 / 書き方 2 の一般形式 ( 行順編成ファイル、相対ファイルおよび索引ファイル) (CLOSE statement / format 2 の general format (行順編成ファイル、相対ファイルおよび索引ファイル)) `HRLHLHPDF814IMG` | HRLHLHPDF807 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF814IMG.ebnf) 2.1-12.0 | ✔ |
| COMPUTE 文 / 書き方 1 の一般形式 (算術計算) (COMPUTE statement / format 1 の general format (算術計算)) `HRLHLHPDF816IMG` | HRLHLHPDF809 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF816IMG.ebnf) 5.0-12.0<br>[@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF816IMG@3.0-4.0.ebnf) 2.1-4.0 | ✔ (known: 10) |
| COMPUTE 文 / 書き方 2 (ブール計算) (COMPUTE statement / format 2 (ブール計算)) `GUID-DAF10DD2-79A1-41D0-8312-6781AE172A18` | HRLHLHPDF809 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-DAF10DD2-79A1-41D0-8312-6781AE172A18.ebnf) 3.0-12.0<br>[@2.1-2.3](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-DAF10DD2-79A1-41D0-8312-6781AE172A18@2.1-2.3.ebnf) 2.1-2.3U2 | ✔ (known: 39) |
| SEARCH 文 / 説明： (SEARCH statement / 説明：) `HRLHLHPDFC01IMG` | HRLHLHPDFC01 | – | – not syntax |
| USE 文 / 書き方 1 の一般形式 (順編成ファイル、相対ファイル、および索引ファイル) (USE statement / format 1 の general format (順編成ファイル、相対ファイル、および索引ファイル)) `HRLHLHPDFC28IMG` | HRLHLHPDFC0C | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC28IMG.ebnf) 2.1-12.0 | ✔ |
| USE 文 / 書き方 2 の一般形式 (レコード順編成ファイル) (USE statement / format 2 の general format (レコード順編成ファイル)) `HRLHLHPDFC29IMG` | HRLHLHPDFC0C | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC29IMG.ebnf) 2.1-12.0 | ✔ (known: 16) |
| USE 文 / 書き方 3 の一般形式 (相対ファイルおよび索引ファイル) (USE statement / format 3 の general format (相対ファイルおよび索引ファイル)) `HRLHLHPDFC30IMG` | HRLHLHPDFC0C | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC30IMG.ebnf) 2.1-12.0 | ✔ (known: 16) |
| WAIT 文 / 書き方 1 の一般形式 (スレッド) (WAIT statement / format 1 の general format (スレッド)) `HRLHLHPDFC46IMG` | HRLHLHPDFC0D | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC46IMG.ebnf) 2.1-11.0<br>[@12.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC46IMG@12.0.ebnf) 11.0 12.0 | ✔ |
| WAIT 文 / 書き方 2 の一般形式 (イベント) (WAIT statement / format 2 の general format (イベント)) `HRLHLHPDFC47IMG` | HRLHLHPDFC0D | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC47IMG.ebnf) 2.1-12.0 | ✔ |
| WRITE 文 / 書き方 1 の一般形式 (レコード順編成ファイル および行順編成ファイル) (WRITE statement / format 1 の general format (レコード順編成ファイル および行順編成ファイル)) `HRLHLHPDFC31IMG` | HRLHLHPDFC0E | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC31IMG.ebnf) 2.1-12.0 | ✔ (known: 1) |
| WRITE 文 / 書き方 2 の一般形式 (レコード順編成ファイル) (WRITE statement / format 2 の general format (レコード順編成ファイル)) `HRLHLHPDFC32IMG` | HRLHLHPDFC0E | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC32IMG.ebnf) 6.0-12.0<br>[@3.0-5.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC32IMG@3.0-5.0.ebnf) 2.1-5.0 | ✔ (known: 33) |
| WRITE 文 / 書き方 3 の一般形式 (レコード順編成ファイル) (WRITE statement / format 3 の general format (レコード順編成ファイル)) `HRLHLHPDFC33IMG` | HRLHLHPDFC0E | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC33IMG.ebnf) 2.1-12.0 | ✔ (known: 11) |
| WRITE 文 / 書き方 4 の一般形式 (相対ファイルおよび索引ファイル) (WRITE statement / format 4 の general format (相対ファイルおよび索引ファイル)) `HRLHLHPDFC34IMG` | HRLHLHPDFC0E | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC34IMG.ebnf) 2.1-12.0 | ✔ |
| XML GENERATE 文 / WHEN 指定 (XML GENERATE statement / WHEN phrase) `GUID-846684AB-89AE-4ECA-81E4-73C651A98581` | HRLHLHPDFC0G | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-846684AB-89AE-4ECA-81E4-73C651A98581.ebnf) 5.0-12.0 | ✔ (before: accepted from 2.2U2) |
| XML GENERATE 文 / 汎用抑制指定 (XML GENERATE statement / 汎用抑制 phrase) `GUID-117DEEB2-AAB7-409D-8372-F2F62A8A1A1E` | HRLHLHPDFC0G | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-117DEEB2-AAB7-409D-8372-F2F62A8A1A1E.ebnf) 5.0-11.0<br>[@12.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-117DEEB2-AAB7-409D-8372-F2F62A8A1A1E@12.0.ebnf) 11.0 12.0 | ✔ (known: 9, before: accepted from 2.2U2) |
| XML 構文 - SELECT 句 / 形式 (XML 構 statement - SELECT clause / 形 expression) `HRLHLHXMLS01IMG` | HRLHLHXMLS01 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHXMLS01IMG.ebnf) 2.1-12.0 | ✔ |
| XML 構文 - XD ファイル記述 / 形式 (XML 構 statement - XD ファイル記述 / 形 expression) `HRLHLHXMLS02IMG` | HRLHLHXMLS02 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHXMLS02IMG.ebnf) 2.1-12.0 | ✔ |
| XML 構文 - COUNT IN 句 / 形式 (XML 構 statement - COUNT IN clause / 形 expression) `HRLHLHXMLS03IMG` | HRLHLHXMLS03 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHXMLS03IMG.ebnf) 2.1-12.0 | ✔ |
| XML 構文 - NAMESPACE 句 / 形式 (XML 構 statement - NAMESPACE clause / 形 expression) `HRLHLHXMLS05IMG` | HRLHLHXMLS05 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHXMLS05IMG.ebnf) 2.1-12.0 | ✔ |
| XML 構文 - PROCESSING INSTRUCTION 句 / 形式 (XML 構 statement - PROCESSING INSTRUCTION clause / 形 expression) `HRLHLHXMLS06IMG` | HRLHLHXMLS06 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHXMLS06IMG.ebnf) 2.1-12.0 | ✔ |
| XML 構文 - CLOSE 文 / 形式 (XML 構 statement - CLOSE statement / 形 expression) `HRLHLHXMLS07IMG` | HRLHLHXMLS07 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHXMLS07IMG.ebnf) 2.1-12.0 | ✔ |
| XML 構文 - DELETE 文 / 形式 (XML 構 statement - DELETE statement / 形 expression) `HRLHLHXMLS08IMG` | HRLHLHXMLS08 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHXMLS08IMG.ebnf) 2.1-12.0 | ✔ |
| XML 構文 - OPEN 文 / 形式 (XML 構 statement - OPEN statement / 形 expression) `HRLHLHXMLS09IMG` | HRLHLHXMLS09 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHXMLS09IMG.ebnf) 2.1-12.0 | ✔ |
| XML 構文 - READ 文 / 形式 (XML 構 statement - READ statement / 形 expression) `HRLHLHXMLS10IMG` | HRLHLHXMLS10 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHXMLS10IMG.ebnf) 2.1-12.0 | ✔ |
| XML 構文 - REWRITE 文 / 形式 (XML 構 statement - REWRITE statement / 形 expression) `HRLHLHXMLS11IMG` | HRLHLHXMLS11 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHXMLS11IMG.ebnf) 2.1-12.0 | ✔ |
| XML 構文 - START 文 / 形式 (XML 構 statement - START statement / 形 expression) `HRLHLHXMLS12IMG` | HRLHLHXMLS12 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHXMLS12IMG.ebnf) 2.1-12.0 | ✔ |
| XML 構文 - WRITE 文 / 形式 (XML 構 statement - WRITE statement / 形 expression) `HRLHLHXMLS13IMG` | HRLHLHXMLS13 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHXMLS13IMG.ebnf) 2.1-12.0 | ✔ |

## `jvm`

The JVM COBOL reference: images of Visual COBOL 8.0 which are the same bytes as those of 11.0, whose pages are not here; the versions before 8.0 are those whose pages (the managed COBOL reference) reference the image with the same bytes on www.amc.rocketsoftware.co.jp/manuals/VC30 to VC70/Eclipse (2026-12-18)

84 of 84 transcribed.

| Diagram | Page | Specification and versions | Strict mode |
| --- | --- | --- | --- |
| DIVIDE 文 (JVM COBOL) (DIVIDE statement (JVM COBOL)) `GUID-D3C3B626-228F-4129-87AA-EA68E59552E9` | GUID-0738D665-D65A-4F23-B59D-6CD5A7EAFAF9 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-D3C3B626-228F-4129-87AA-EA68E59552E9.ebnf) 2.1-12.0 | ✔ (FLAG not checked) |
| READ コレクション文 (JVM COBOL) (READ collection statement (JVM COBOL)) `GUID-129A6E5F-9267-4C8D-9F8D-30807018FA7D` | GUID-07B98262-D8D6-4C62-AFA3-566EF9BF2427 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-129A6E5F-9267-4C8D-9F8D-30807018FA7D.ebnf) 2.3-12.0<br>[@2.1-2.2U2](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-129A6E5F-9267-4C8D-9F8D-30807018FA7D@2.1-2.2U2.ebnf) 2.1-2.2U2 | ✔ (known: 1, FLAG not checked) |
| STRING 文 (JVM COBOL) (STRING statement (JVM COBOL)) `GUID-F9CE37EA-BB53-403D-91D7-C63A8691BAFA` | GUID-0BD5F787-E756-4D9F-9B8D-0EB57B5B8794 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-F9CE37EA-BB53-403D-91D7-C63A8691BAFA.ebnf) 2.3-12.0<br>[@2.2U1-2.2U2](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-F9CE37EA-BB53-403D-91D7-C63A8691BAFA@2.2U1-2.2U2.ebnf) 2.2U1-2.2U2 | ✔ (known: 10, before: accepted, FLAG not checked) |
| 演算子 `GUID-11E58AD1-E341-412E-9F08-DDF25034F581` | GUID-13A76989-23B6-4920-BDC4-FE949BF1BA17 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-11E58AD1-E341-412E-9F08-DDF25034F581.ebnf) 2.1-12.0 | ✔ (FLAG not checked) |
| 演算子 `GUID-1216C8E3-92B2-4447-A8FC-523E5B338F8C` | GUID-13A76989-23B6-4920-BDC4-FE949BF1BA17 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-1216C8E3-92B2-4447-A8FC-523E5B338F8C.ebnf) 2.1-12.0 | ✔ (FLAG not checked) |
| 手続き部 (procedure division) `GUID-13482D7C-3F51-4C09-BAD7-DFDC026DB2D7` | GUID-166F104C-1064-4A8D-997B-3190ED333C9F | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-13482D7C-3F51-4C09-BAD7-DFDC026DB2D7.ebnf) 2.1-12.0 | ✔ (FLAG not checked) |
| 手続き部 (procedure division) `GUID-A79BE08E-68C5-4BB6-A69C-2D74C1143007` | GUID-166F104C-1064-4A8D-997B-3190ED333C9F | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-A79BE08E-68C5-4BB6-A69C-2D74C1143007.ebnf) 2.1-12.0 | ✔ (FLAG not checked) |
| アクセス修飾子 (アクセス qualification 子) `GUID-C74EFDFF-591F-4C81-A954-72E8BBF57C8A` | GUID-1DFADC8F-4F74-46FB-96F7-D2F1BBEADDBE | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-C74EFDFF-591F-4C81-A954-72E8BBF57C8A.ebnf) 2.1-12.0 | ✔ (FLAG not checked) |
| インデクサー `GUID-C995F192-7A7E-4364-A7FF-0F6CD635CD22` | GUID-3148BD21-D07E-4C06-AE05-CE0C00CEF7FF | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-C995F192-7A7E-4364-A7FF-0F6CD635CD22.ebnf) 2.1-12.0 | ✔ (FLAG not checked) |
| インデクサー `GUID-DE841EF9-6C34-47E5-80B3-51F8D19A278F` | GUID-3148BD21-D07E-4C06-AE05-CE0C00CEF7FF | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-DE841EF9-6C34-47E5-80B3-51F8D19A278F.ebnf) 2.3-12.0<br>[@2.1-2.2U2](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-DE841EF9-6C34-47E5-80B3-51F8D19A278F@2.1-2.2U2.ebnf) 2.1-2.2U2 | ✔ (known: 1, FLAG not checked) |
| INSPECT 文 (JVM COBOL) (INSPECT statement (JVM COBOL)) `GUID-1B9CC09E-167F-4640-A71E-9256D95F2E4B` | GUID-323EADF9-1D67-4125-8849-233B2DFC2367 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-1B9CC09E-167F-4640-A71E-9256D95F2E4B.ebnf) 2.2U1-12.0 | ✔ (before: accepted, FLAG not checked) |
| INSPECT 文 (JVM COBOL) (INSPECT statement (JVM COBOL)) `GUID-33597538-8F44-40C4-AD3C-8AB52AD1E2CD` | GUID-323EADF9-1D67-4125-8849-233B2DFC2367 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-33597538-8F44-40C4-AD3C-8AB52AD1E2CD.ebnf) 2.2U1-12.0 | ✔ (known: 15, before: accepted, FLAG not checked) |
| INSPECT 文 (JVM COBOL) (INSPECT statement (JVM COBOL)) `GUID-4651A6A5-99DE-4374-8859-A277AEF4577C` | GUID-323EADF9-1D67-4125-8849-233B2DFC2367 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-4651A6A5-99DE-4374-8859-A277AEF4577C.ebnf) 2.2U1-12.0 | ✔ (before: accepted, FLAG not checked) |
| INSPECT 文 (JVM COBOL) (INSPECT statement (JVM COBOL)) `GUID-826CC815-249A-47F3-9E3F-8687B3B0C44D` | GUID-323EADF9-1D67-4125-8849-233B2DFC2367 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-826CC815-249A-47F3-9E3F-8687B3B0C44D.ebnf) 2.2U1-12.0 | ✔ (before: accepted, FLAG not checked) |
| INSPECT 文 (JVM COBOL) (INSPECT statement (JVM COBOL)) `GUID-8869DDAB-EAE5-413A-907F-7C7B925B5C41` | GUID-323EADF9-1D67-4125-8849-233B2DFC2367 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-8869DDAB-EAE5-413A-907F-7C7B925B5C41.ebnf) 2.2U1-12.0 | ✔ (before: accepted, FLAG not checked) |
| 型 `GUID-AB3FF1CF-7C6A-47C9-9BD8-CCB9EF6B3B0A` | GUID-3717375E-66F3-4900-A925-69ABB9023891 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-AB3FF1CF-7C6A-47C9-9BD8-CCB9EF6B3B0A.ebnf) 2.3-12.0<br>[@2.1-2.2U2](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-AB3FF1CF-7C6A-47C9-9BD8-CCB9EF6B3B0A@2.1-2.2U2.ebnf) 2.1-2.2U2 | ✔ (FLAG not checked) |
| アセンブリ属性段落 (アセンブリ属性 paragraph) `GUID-7F66976D-2CEB-4584-9165-640D1EFE2DA7` | GUID-50C2AD29-83A0-44B2-8D48-86BCB6023D77 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-7F66976D-2CEB-4584-9165-640D1EFE2DA7.ebnf) 2.1-12.0 | ✔ (FLAG not checked) |
| REWRITE コレクション文 (JVM COBOL) (REWRITE collection statement (JVM COBOL)) `GUID-7FC564F6-DD7E-4D36-9A3C-B6E0174BE469` | GUID-54161CCB-2E3A-48D4-95BB-CDFB4E93930D | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-7FC564F6-DD7E-4D36-9A3C-B6E0174BE469.ebnf) 2.3-12.0<br>[@2.1-2.2U2](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-7FC564F6-DD7E-4D36-9A3C-B6E0174BE469@2.1-2.2U2.ebnf) 2.1-2.2U2 | ✔ (known: 6, FLAG not checked) |
| TRY 文 (JVM COBOL) (TRY statement (JVM COBOL)) `GUID-A29D74AC-6851-4133-ACCA-12DE6DE42414` | GUID-58D3B8D2-4415-4D18-A916-8D617296820B | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-A29D74AC-6851-4133-ACCA-12DE6DE42414.ebnf) 2.1-12.0 | ✔ (FLAG not checked) |
| 文 (statement) `GUID-37768407-623E-4FD9-A466-8D69480826D7` | GUID-5F4A8464-4619-4ADF-829B-23E23CFBF3C4 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-37768407-623E-4FD9-A466-8D69480826D7.ebnf) 2.1-12.0 | ✔ (FLAG not checked) |
| 属性 `GUID-0C9AF9FA-84E6-467B-8336-FED89B855246` | GUID-61E69698-713C-4147-B5CC-504498636F94 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-0C9AF9FA-84E6-467B-8336-FED89B855246.ebnf) 2.3-12.0 | ✔ (before: flagged, FLAG not checked) |
| 属性 `GUID-CA13B7CA-EF29-4B5B-8F14-365C7731B50F` | GUID-61E69698-713C-4147-B5CC-504498636F94 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-CA13B7CA-EF29-4B5B-8F14-365C7731B50F.ebnf) 2.3-12.0 | ✔ (before: flagged, FLAG not checked) |
| メソッドのシグネチャ `GUID-39FA2022-6091-4704-BF68-02E1D91BABCD` | GUID-6B8BB4BF-3BC5-40FD-99FD-C62763AB7DCB | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-39FA2022-6091-4704-BF68-02E1D91BABCD.ebnf) 2.2U1-11.0<br>[@12.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-39FA2022-6091-4704-BF68-02E1D91BABCD@12.0.ebnf) 12.0 | ✔ (known: 23, before: flagged, FLAG not checked) |
| UNSTRING 文 (JVM COBOL) (UNSTRING statement (JVM COBOL)) `GUID-09861D8F-C782-4269-AC06-6F9E2D523E00` | GUID-71383C0A-B453-475E-8301-2297DB24B9CB | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-09861D8F-C782-4269-AC06-6F9E2D523E00.ebnf) 2.2U1-12.0 | ✔ (before: accepted, FLAG not checked) |
| IF 文 (JVM COBOL) (IF statement (JVM COBOL)) `GUID-59F456BD-787C-49C8-B7C4-4140B925B043` | GUID-7FEC0DD3-982F-45ED-B0D8-73E4946EC6DF | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-59F456BD-787C-49C8-B7C4-4140B925B043.ebnf) 2.1-12.0 | ✔ (known: 5, FLAG not checked) |
| 属性 `GUID-B4ED2598-FF11-4333-840E-20B240C98DEA` | GUID-88EDFF44-A357-4193-85F8-B31C09C44D47 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-B4ED2598-FF11-4333-840E-20B240C98DEA.ebnf) 2.1-12.0 | ✔ (FLAG not checked) |
| RAISE 文 (JVM COBOL) (RAISE statement (JVM COBOL)) `GUID-4CEDEAB2-A979-47FE-B4BE-A153ECED6C78` | GUID-9208FB08-A7E3-40B1-B036-85C9FE03C24A | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-4CEDEAB2-A979-47FE-B4BE-A153ECED6C78.ebnf) 2.1-3.0 5.0-12.0 | ✔ (FLAG not checked) |
| インターフェイス `GUID-2936B490-C36E-4F99-9C95-A7A7B034AE5F` | GUID-922E9AB7-DD7B-4BF7-A26D-D66F0F86F679 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-2936B490-C36E-4F99-9C95-A7A7B034AE5F.ebnf) 2.1-12.0 | ✔ (FLAG not checked) |
| インターフェイス `GUID-CC160DE6-8556-4310-BF8C-373F40024209` | GUID-922E9AB7-DD7B-4BF7-A26D-D66F0F86F679 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-CC160DE6-8556-4310-BF8C-373F40024209.ebnf) 2.1-12.0 | ✔ (FLAG not checked) |
| インターフェイス `GUID-DB2BF052-107F-4BA0-AF02-65AF6B7E99C8` | GUID-922E9AB7-DD7B-4BF7-A26D-D66F0F86F679 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-DB2BF052-107F-4BA0-AF02-65AF6B7E99C8.ebnf) 2.1-12.0 | ✔ (FLAG not checked) |
| INVOKE 文 (JVM COBOL) (INVOKE statement (JVM COBOL)) `GUID-7313A3DF-55E7-4836-A729-F3E4F6896E45` | GUID-9720A165-00D4-4141-AA09-6ABF4803BA13 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-7313A3DF-55E7-4836-A729-F3E4F6896E45.ebnf) 2.1-12.0 | ✔ (FLAG not checked) |
| CONTINUE 文 (JVM COBOL) (CONTINUE statement (JVM COBOL)) `GUID-AA6C5B10-316D-45E2-989B-C4ECE107DACF` | GUID-9D95497D-7AC0-4A32-9FFE-40B8D4A5497A | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-AA6C5B10-316D-45E2-989B-C4ECE107DACF.ebnf) 2.1-12.0 | ✔ (FLAG not checked) |
| WRITE コレクション文 (JVM COBOL) (WRITE collection statement (JVM COBOL)) `GUID-C13D0E12-EAD9-44C3-855A-F9F4ABBE20FC` | GUID-9F37A708-BB26-43A8-9255-1DD7966D1519 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-C13D0E12-EAD9-44C3-855A-F9F4ABBE20FC.ebnf) 2.3-12.0<br>[@2.1-2.2U2](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-C13D0E12-EAD9-44C3-855A-F9F4ABBE20FC@2.1-2.2U2.ebnf) 2.1-2.2U2 | ✔ (known: 8, FLAG not checked) |
| 反復子 `GUID-B1058764-C7CA-461D-A723-5D6D8FCF9C1F` | GUID-A1AEE158-6631-4BB8-BDF5-2D4A8F1BEFCD | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-B1058764-C7CA-461D-A723-5D6D8FCF9C1F.ebnf) 2.1-12.0 | ✔ (FLAG not checked) |
| 反復子 `GUID-CCCCC604-AFD0-41C3-BC47-ECB709723CFA` | GUID-A1AEE158-6631-4BB8-BDF5-2D4A8F1BEFCD | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-CCCCC604-AFD0-41C3-BC47-ECB709723CFA.ebnf) 2.3-11.0<br>[@12.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-CCCCC604-AFD0-41C3-BC47-ECB709723CFA@12.0.ebnf) 12.0<br>[@2.1-2.2U2](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-CCCCC604-AFD0-41C3-BC47-ECB709723CFA@2.1-2.2U2.ebnf) 2.1-2.2U2 | ✔ (known: 14, FLAG not checked) |
| コンストラクター `GUID-123C80FB-2D90-42AA-AA00-E7EE5B532CB8` | GUID-A70711D9-32FD-4C3E-A7FC-84676903700E | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-123C80FB-2D90-42AA-AA00-E7EE5B532CB8.ebnf) 2.3-12.0<br>[@2.1-2.2U2](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-123C80FB-2D90-42AA-AA00-E7EE5B532CB8@2.1-2.2U2.ebnf) 2.1-2.2U2 | ✔ (FLAG not checked) |
| コンストラクター `GUID-12D6F9E9-4B11-4BD8-A6EF-F99049009BBA` | GUID-A70711D9-32FD-4C3E-A7FC-84676903700E | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-12D6F9E9-4B11-4BD8-A6EF-F99049009BBA.ebnf) 2.3-12.0<br>[@2.1-2.2U2](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-12D6F9E9-4B11-4BD8-A6EF-F99049009BBA@2.1-2.2U2.ebnf) 2.1-2.2U2 | ✔ (known: 4, FLAG not checked) |
| フィールド `GUID-54329B52-3484-462F-902F-178FA0B80367` | GUID-AD6B1202-D992-430A-A712-9E1C53796710 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-54329B52-3484-462F-902F-178FA0B80367.ebnf) 2.1-12.0 | ✔ (FLAG not checked) |
| フィールド `GUID-718D1097-B3FD-4178-8197-8CCED1D2F27E` | GUID-AD6B1202-D992-430A-A712-9E1C53796710 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-718D1097-B3FD-4178-8197-8CCED1D2F27E.ebnf) 2.3-11.0<br>[@12.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-718D1097-B3FD-4178-8197-8CCED1D2F27E@12.0.ebnf) 12.0<br>[@2.1-2.2U2](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-718D1097-B3FD-4178-8197-8CCED1D2F27E@2.1-2.2U2.ebnf) 2.1-2.2U2 | ✔ (known: 30, FLAG not checked) |
| フィールド `GUID-DFCD0020-35BF-4FAF-83E7-507150680859` | GUID-AD6B1202-D992-430A-A712-9E1C53796710 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-DFCD0020-35BF-4FAF-83E7-507150680859.ebnf) 2.3-12.0<br>[@2.1-2.2U2](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-DFCD0020-35BF-4FAF-83E7-507150680859@2.1-2.2U2.ebnf) 2.1-2.2U2 | ✔ (known: 1, FLAG not checked) |
| MULTIPLY 文 (JVM COBOL) (MULTIPLY statement (JVM COBOL)) `GUID-F78E46E0-D9E0-4D1D-B22B-1C03C765BFDD` | GUID-B0FE6647-455F-4B4C-A9CD-31043531B0C8 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-F78E46E0-D9E0-4D1D-B22B-1C03C765BFDD.ebnf) 2.1-12.0 | ✔ (FLAG not checked) |
| SUBTRACT 文 (JVM COBOL) (SUBTRACT statement (JVM COBOL)) `GUID-744EA489-2028-4843-B824-C6F625684F2F` | GUID-B4434EFD-C102-4A2A-87B3-AD6CA8125489 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-744EA489-2028-4843-B824-C6F625684F2F.ebnf) 2.1-12.0 | ✔ (FLAG not checked) |
| EVALUATE 文 (JVM COBOL) (EVALUATE statement (JVM COBOL)) `GUID-11257470-2B70-4CF0-A450-A107431A2BD7` | GUID-B4D2D6E9-E7FC-4342-BB8B-8CFBA428797D | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-11257470-2B70-4CF0-A450-A107431A2BD7.ebnf) 2.1-12.0 | ✔ (FLAG not checked) |
| COMPUTE 文 (JVM COBOL) (COMPUTE statement (JVM COBOL)) `GUID-AC747432-0BC8-49BE-8DC9-1043A672C23D` | GUID-BB02BBDC-833B-452E-84EB-FAC6A53C387A | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-AC747432-0BC8-49BE-8DC9-1043A672C23D.ebnf) 2.1-12.0 | ✔ (FLAG not checked) |
| COMPUTE 文 (JVM COBOL) (COMPUTE statement (JVM COBOL)) `GUID-C88F0B8F-AFE4-4AEE-AAD7-998F6D43F10F` | GUID-BB02BBDC-833B-452E-84EB-FAC6A53C387A | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-C88F0B8F-AFE4-4AEE-AAD7-998F6D43F10F.ebnf) 2.1-12.0 | ✔ (FLAG not checked) |
| 型メンバー `GUID-B6315C0C-610E-4A95-8AC3-EEDB260E268A` | GUID-C0C67E1E-91A9-4997-B691-2A943203E0D4 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-B6315C0C-610E-4A95-8AC3-EEDB260E268A.ebnf) 2.1-12.0 | ✔ (FLAG not checked) |
| ValueType `GUID-2F64F727-FC4E-4814-965B-AF9A498DEED3` | GUID-C5989ABA-9A4B-4B3B-A795-7D06C52A5BDA | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-2F64F727-FC4E-4814-965B-AF9A498DEED3.ebnf) 2.1-12.0 | ✔ (FLAG not checked) |
| ValueType `GUID-DD6E037E-3BA0-451D-B607-2BA19919315C` | GUID-C5989ABA-9A4B-4B3B-A795-7D06C52A5BDA | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-DD6E037E-3BA0-451D-B607-2BA19919315C.ebnf) 2.1-12.0 | ✔ (FLAG not checked) |
| 制約段落 (制約 paragraph) `GUID-EF801D78-D8FA-43CB-8B1E-D9B2DFE5D5EA` | GUID-C9A2889E-8B67-43C7-8B24-161FDE589F9A | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-EF801D78-D8FA-43CB-8B1E-D9B2DFE5D5EA.ebnf) 2.1-12.0 | ✔ (FLAG not checked) |
| 式 (expression) `GUID-05E825F2-86C7-428A-88D1-94C8DBC7F8AD` | GUID-CF8F85BD-C0EF-4A90-AEDD-A99D60AE3F16 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-05E825F2-86C7-428A-88D1-94C8DBC7F8AD.ebnf) 3.0-12.0 | ✔ (before: accepted, FLAG not checked) |
| 式 (expression) `GUID-0B8BD1F7-6B7C-4509-8F2A-1E03D2D2C6CF` | GUID-CF8F85BD-C0EF-4A90-AEDD-A99D60AE3F16 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-0B8BD1F7-6B7C-4509-8F2A-1E03D2D2C6CF.ebnf) 3.0-11.0<br>[@12.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-0B8BD1F7-6B7C-4509-8F2A-1E03D2D2C6CF@12.0.ebnf) 12.0 | ✔ (known: 8, before: accepted, FLAG not checked) |
| 式 (expression) `GUID-0DF76551-1D44-4B61-BFCE-9616564F77A8` | GUID-CF8F85BD-C0EF-4A90-AEDD-A99D60AE3F16 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-0DF76551-1D44-4B61-BFCE-9616564F77A8.ebnf) 3.0-12.0 | ✔ (before: flagged, FLAG not checked) |
| 式 (expression) `GUID-1178AD23-034B-41A7-8AC5-ABEEB83BC946` | GUID-CF8F85BD-C0EF-4A90-AEDD-A99D60AE3F16 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-1178AD23-034B-41A7-8AC5-ABEEB83BC946.ebnf) 3.0-12.0 | ✔ (before: accepted, FLAG not checked) |
| 式 (expression) `GUID-23BEDA32-A46D-4E09-9292-B5A3CCCD8FB2` | GUID-CF8F85BD-C0EF-4A90-AEDD-A99D60AE3F16 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-23BEDA32-A46D-4E09-9292-B5A3CCCD8FB2.ebnf) 3.0-12.0 | ✔ (before: accepted, FLAG not checked) |
| 式 (expression) `GUID-2F7146F0-ADD0-44A1-9DC2-02770CB6722E` | GUID-CF8F85BD-C0EF-4A90-AEDD-A99D60AE3F16 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-2F7146F0-ADD0-44A1-9DC2-02770CB6722E.ebnf) 2.1-12.0 | ✔ (FLAG not checked) |
| 式 (expression) `GUID-3EC44C91-7A88-4E77-B9AF-92B40DE01604` | GUID-CF8F85BD-C0EF-4A90-AEDD-A99D60AE3F16 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-3EC44C91-7A88-4E77-B9AF-92B40DE01604.ebnf) 8.0-12.0 | ✔ (known: 6, before: flagged, FLAG not checked) |
| 式 (expression) `GUID-461206A0-9DD5-4B65-97E3-AB85A218F770` | GUID-CF8F85BD-C0EF-4A90-AEDD-A99D60AE3F16 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-461206A0-9DD5-4B65-97E3-AB85A218F770.ebnf) 2.1-12.0 | ✔ (FLAG not checked) |
| 式 (expression) `GUID-566C33AF-0D9D-4A51-9373-7779C6F0EA61` | GUID-CF8F85BD-C0EF-4A90-AEDD-A99D60AE3F16 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-566C33AF-0D9D-4A51-9373-7779C6F0EA61.ebnf) 2.1-12.0 | ✔ (FLAG not checked) |
| 式 (expression) `GUID-59636E7F-5B06-4FA1-9B90-31C2A27E6587` | GUID-CF8F85BD-C0EF-4A90-AEDD-A99D60AE3F16 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-59636E7F-5B06-4FA1-9B90-31C2A27E6587.ebnf) 3.0-12.0 | ✔ (before: accepted, FLAG not checked) |
| 式 (expression) `GUID-6175E0CB-B14E-4A2D-9602-3A1AD9546BE7` | GUID-CF8F85BD-C0EF-4A90-AEDD-A99D60AE3F16 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-6175E0CB-B14E-4A2D-9602-3A1AD9546BE7.ebnf) 3.0-12.0 | ✔ (before: accepted, FLAG not checked) |
| 式 (expression) `GUID-727B842B-E1A1-4210-BC15-D98163B814AD` | GUID-CF8F85BD-C0EF-4A90-AEDD-A99D60AE3F16 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-727B842B-E1A1-4210-BC15-D98163B814AD.ebnf) 2.3-12.0<br>[@2.1-2.2U2](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-727B842B-E1A1-4210-BC15-D98163B814AD@2.1-2.2U2.ebnf) 2.1-2.2U2 | ✔ (known: 9, FLAG not checked) |
| 式 (expression) `GUID-8A3CA9A1-3A38-42F4-9EA9-81129B956D5E` | GUID-CF8F85BD-C0EF-4A90-AEDD-A99D60AE3F16 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-8A3CA9A1-3A38-42F4-9EA9-81129B956D5E.ebnf) 3.0-11.0<br>[@12.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-8A3CA9A1-3A38-42F4-9EA9-81129B956D5E@12.0.ebnf) 12.0 | ✔ (before: flagged, FLAG not checked) |
| 式 (expression) `GUID-9B718B40-2336-4ED1-AC97-C2165B2562F4` | GUID-CF8F85BD-C0EF-4A90-AEDD-A99D60AE3F16 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-9B718B40-2336-4ED1-AC97-C2165B2562F4.ebnf) 3.0-12.0 | ✔ (before: flagged, FLAG not checked) |
| 式 (expression) `GUID-9DC35258-8915-49FF-A749-703A1350E671` | GUID-CF8F85BD-C0EF-4A90-AEDD-A99D60AE3F16 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-9DC35258-8915-49FF-A749-703A1350E671.ebnf) 3.0-11.0<br>[@12.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-9DC35258-8915-49FF-A749-703A1350E671@12.0.ebnf) 12.0 | ✔ (known: 4, before: accepted, FLAG not checked) |
| 式 (expression) `GUID-A0E3FF58-F372-4588-8B12-A3A8E8FE303E` | GUID-CF8F85BD-C0EF-4A90-AEDD-A99D60AE3F16 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-A0E3FF58-F372-4588-8B12-A3A8E8FE303E.ebnf) 3.0-12.0 | ✔ (before: accepted, FLAG not checked) |
| 式 (expression) `GUID-A3F68AA4-DFC3-4C53-9A0A-3C8AC738C66D` | GUID-CF8F85BD-C0EF-4A90-AEDD-A99D60AE3F16 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-A3F68AA4-DFC3-4C53-9A0A-3C8AC738C66D.ebnf) 5.0-12.0 | ✔ (before: flagged, FLAG not checked) |
| 式 (expression) `GUID-A564417D-F9CC-48E1-8613-AAC360267733` | GUID-CF8F85BD-C0EF-4A90-AEDD-A99D60AE3F16 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-A564417D-F9CC-48E1-8613-AAC360267733.ebnf) 2.1-12.0 | ✔ (known: 10, FLAG not checked) |
| 式 (expression) `GUID-BC58F069-A6EB-4CE5-9CCE-78228FE26CD8` | GUID-CF8F85BD-C0EF-4A90-AEDD-A99D60AE3F16 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-BC58F069-A6EB-4CE5-9CCE-78228FE26CD8.ebnf) 5.0-12.0 | ✔ (before: flagged, FLAG not checked) |
| 式 (expression) `GUID-D757EF4D-28E0-462E-B50C-298B37CB82BD` | GUID-CF8F85BD-C0EF-4A90-AEDD-A99D60AE3F16 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-D757EF4D-28E0-462E-B50C-298B37CB82BD.ebnf) 2.3-12.0<br>[@2.1-2.2U2](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-D757EF4D-28E0-462E-B50C-298B37CB82BD@2.1-2.2U2.ebnf) 2.1-2.2U2 | ✔ (known: 2, FLAG not checked) |
| 式 (expression) `GUID-D98D505C-991D-45B9-B6A9-A76EB1928223` | GUID-CF8F85BD-C0EF-4A90-AEDD-A99D60AE3F16 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-D98D505C-991D-45B9-B6A9-A76EB1928223.ebnf) 3.0-12.0 | ✔ (before: flagged, FLAG not checked) |
| 式 (expression) `GUID-E2C30DB8-39A6-4BBC-9B04-C9AFCA7D00BB` | GUID-CF8F85BD-C0EF-4A90-AEDD-A99D60AE3F16 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-E2C30DB8-39A6-4BBC-9B04-C9AFCA7D00BB.ebnf) 3.0-12.0 | ✔ (before: accepted, FLAG not checked) |
| 式 (expression) `GUID-F5B0C316-E4CD-4260-A297-3D8FB802F387` | GUID-CF8F85BD-C0EF-4A90-AEDD-A99D60AE3F16 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-F5B0C316-E4CD-4260-A297-3D8FB802F387.ebnf) 3.0-11.0<br>[@12.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-F5B0C316-E4CD-4260-A297-3D8FB802F387@12.0.ebnf) 12.0 | ✔ (before: flagged, FLAG not checked) |
| 式 (expression) `GUID-FB81E549-CC80-44F0-BF40-678F0370FEF2` | GUID-CF8F85BD-C0EF-4A90-AEDD-A99D60AE3F16 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-FB81E549-CC80-44F0-BF40-678F0370FEF2.ebnf) 2.1-12.0 | ✔ (FLAG not checked) |
| DELETE コレクション文 (JVM COBOL) (DELETE collection statement (JVM COBOL)) `GUID-81641E74-444C-47FA-9E2E-C41FAFF56644` | GUID-D45B9275-4555-47FD-801D-7F8BC6999D66 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-81641E74-444C-47FA-9E2E-C41FAFF56644.ebnf) 2.3-12.0<br>[@2.1-2.2U2](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-81641E74-444C-47FA-9E2E-C41FAFF56644@2.1-2.2U2.ebnf) 2.1-2.2U2 | ✔ (known: 3, FLAG not checked) |
| デリゲートおよびイベント `GUID-3C4C384E-7623-42A9-B6ED-00C186A12570` | GUID-DA75663F-6357-4064-8112-C87E7457DE51 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-3C4C384E-7623-42A9-B6ED-00C186A12570.ebnf) 2.3-12.0<br>[@2.1-2.2U2](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-3C4C384E-7623-42A9-B6ED-00C186A12570@2.1-2.2U2.ebnf) 2.1-2.2U2 | ✔ (known: 1, FLAG not checked) |
| デリゲートおよびイベント `GUID-E65B76A3-2337-432B-AC21-F34D530302C2` | GUID-DA75663F-6357-4064-8112-C87E7457DE51 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-E65B76A3-2337-432B-AC21-F34D530302C2.ebnf) 2.1-12.0 | ✔ (FLAG not checked) |
| プロパティ `GUID-09582974-899A-4995-9FC8-B6EF614F7868` | GUID-DC9A6B61-D2A4-40B2-9716-E8616EA59B41 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-09582974-899A-4995-9FC8-B6EF614F7868.ebnf) 2.1-12.0 | ✔ (FLAG not checked) |
| プロパティ `GUID-CECE5B23-01FA-48F6-9711-FDBE9B6197B7` | GUID-DC9A6B61-D2A4-40B2-9716-E8616EA59B41 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-CECE5B23-01FA-48F6-9711-FDBE9B6197B7.ebnf) 2.1-12.0 | ✔ (FLAG not checked) |
| ADD 文 (JVM COBOL) (ADD statement (JVM COBOL)) `GUID-44434CA3-005B-4CFE-9BEA-46B709424D58` | GUID-E8FEFA36-F6BB-4F22-B306-0ABCA13A599F | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-44434CA3-005B-4CFE-9BEA-46B709424D58.ebnf) 2.1-12.0 | ✔ (FLAG not checked) |
| ジェネリック USING 指定 (ジェネリック USING phrase) `GUID-2A8A67B5-4CB1-40C1-8450-4D7D153E6434` | GUID-EE7AAA74-2400-4672-9A31-A850FA03DDBE | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-2A8A67B5-4CB1-40C1-8450-4D7D153E6434.ebnf) 2.1-12.0 | ✔ (FLAG not checked) |
| 列挙 `GUID-133F7EF0-9A25-4CB5-B7D5-51E0C52B748A` | GUID-F371F594-0BB2-45B9-8003-A61555819AB6 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-133F7EF0-9A25-4CB5-B7D5-51E0C52B748A.ebnf) 2.1-11.0<br>[@12.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-133F7EF0-9A25-4CB5-B7D5-51E0C52B748A@12.0.ebnf) 12.0 | ✔ (known: 23, FLAG not checked) |
| 列挙 `GUID-93C595A6-788A-4C5F-B242-5CC2C4E2A9B5` | GUID-F371F594-0BB2-45B9-8003-A61555819AB6 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-93C595A6-788A-4C5F-B242-5CC2C4E2A9B5.ebnf) 2.1-11.0<br>[@12.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-93C595A6-788A-4C5F-B242-5CC2C4E2A9B5@12.0.ebnf) 12.0 | ✔ (FLAG not checked) |
| 列挙 `GUID-9E570BF6-3B61-4C13-B26A-412BC3B87E7B` | GUID-F371F594-0BB2-45B9-8003-A61555819AB6 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-9E570BF6-3B61-4C13-B26A-412BC3B87E7B.ebnf) 2.1-12.0 | ✔ (FLAG not checked) |
| SYNC 文 (JVM COBOL) (SYNC statement (JVM COBOL)) `GUID-58631C6D-1382-472C-82D7-2DEAC332E8C3` | GUID-F5105610-7139-4328-90C4-7B9B32AB69DA | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-58631C6D-1382-472C-82D7-2DEAC332E8C3.ebnf) 2.1-12.0 | ✔ (FLAG not checked) |

## `old` (older versions only)

The images which only Visual COBOL and Enterprise Developer 2.1 to 10.0 have (not counted in the 628 of 11.0); of 2.1 to 2.3 Update 2 only those of families which no later version has

351 of 351 transcribed.

| Diagram | Page | Specification and versions | Strict mode |
| --- | --- | --- | --- |
| Micro Focus Enterprise Developer 3.0 for Eclipse `GUID-19CC88E4-67AE-48DF-A71E-253E62547329` | GUID-8D6B7358-AC35-4DAF-A445-607D8D97EBB2 | – | – not syntax |
| Micro Focus Enterprise Developer 3.0 for Eclipse `GUID-2D21FB94-EC6D-4F84-A764-D38653FC41A1` | GUID-8D6B7358-AC35-4DAF-A445-607D8D97EBB2 | – | – not syntax |
| Micro Focus Enterprise Developer 3.0 for Eclipse `GUID-CAFE286C-81F9-4AD9-9108-29370855BDC5` | GUID-8D6B7358-AC35-4DAF-A445-607D8D97EBB2 | – | – not syntax |
| Micro Focus Enterprise Developer 3.0 for Eclipse `GUID-87464E9A-6886-499D-B377-BEEBDEEEB53` | GUID-8D6B7358-AC35-4DAF-A445-607D8D97EBB2 | – | – not syntax |
| Micro Focus Enterprise Developer 3.0 for Eclipse `GUID-8B519B50-6FC2-4C97-9136-8F5725554` | GUID-8D6B7358-AC35-4DAF-A445-607D8D97EBB2 | – | – not syntax |
| Micro Focus Enterprise Developer 3.0 for Eclipse `GUID-7B84A85A-414C-4206-BC94-DEC1118FAA` | GUID-8D6B7358-AC35-4DAF-A445-607D8D97EBB2 | – | – not syntax |
| Micro Focus Enterprise Developer 3.0 for Eclipse `GUID-2A1DCA71-8D43-4BD0-9AB1-AAA857B3A2C` | GUID-8D6B7358-AC35-4DAF-A445-607D8D97EBB2 | – | – not syntax |
| PERFORM (実行) 文 (PERFORM (実行) statement) `lrpdfb13` | GUID-FF194F09-5D0D-4AC3-BF72-1550018197C4 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/lrpdfb13.ebnf) 2.1-3.0 | ✔ (known: 6) |
| PERFORM (実行) 文 (PERFORM (実行) statement) `lrpdfb14` | GUID-FF194F09-5D0D-4AC3-BF72-1550018197C4 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/lrpdfb14.ebnf) 2.1-3.0 | ✔ (known: 7) |
| PERFORM (実行) 文 (PERFORM (実行) statement) `lrpdfb15` | GUID-FF194F09-5D0D-4AC3-BF72-1550018197C4 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/lrpdfb15.ebnf) 2.1-3.0 | ✔ (known: 9) |
| PERFORM (実行) 文 (PERFORM (実行) statement) `lrpdfb16` | GUID-FF194F09-5D0D-4AC3-BF72-1550018197C4 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/lrpdfb16.ebnf) 2.1-3.0 | ✔ (known: 17) |
| PERFORM (実行) 文 (PERFORM (実行) statement) `lrpdfb18` | GUID-FF194F09-5D0D-4AC3-BF72-1550018197C4 | [@3.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-4FAFD785-B048-4A2D-A722-19B8B10AD7EE@3.0.ebnf) 2.1-3.0 | ✔ |
| PERFORM (実行) 文 (PERFORM (実行) statement) `lrpdfb02` | GUID-FF194F09-5D0D-4AC3-BF72-1550018197C4 | – | – not syntax |
| PERFORM (実行) 文 (PERFORM (実行) statement) `lrpdfb03` | GUID-FF194F09-5D0D-4AC3-BF72-1550018197C4 | – | – not syntax |
| PERFORM (実行) 文 (PERFORM (実行) statement) `lrpdfb04` | GUID-FF194F09-5D0D-4AC3-BF72-1550018197C4 | – | – not syntax |
| PERFORM (実行) 文 (PERFORM (実行) statement) `lrpdfb01` | GUID-FF194F09-5D0D-4AC3-BF72-1550018197C4 | – | – not syntax |
| PERFORM (実行) 文 (PERFORM (実行) statement) `lrpdfb05` | GUID-FF194F09-5D0D-4AC3-BF72-1550018197C4 | – | – not syntax |
| コンパイルにより生成されるファイル タイプ `HHBUCHLINK01IMG` | HHBUCHCOMP03 | – | – not syntax |
| DG `blankbtn` | HRCDRHCDIR2O | – | – image not to be had |
| 添字付け `HRLHLHCLAN24IMG` | HRLHLHCLANU045F002 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHCLAN24IMG.ebnf) 2.1-6.0 | ✔ |
| COPY 文 (COPY statement) `lrcomp02` | HRLHLHCOMP02 | [@3.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHCOMP02IMG@3.0.ebnf) 2.1-3.0 | ✔ |
| REPLACE 文 (REPLACE statement) `lrcomp13` | HRLHLHCOMP03 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHCOMP13IMG.ebnf) 2.1-12.0 | ✔ |
| REPLACE 文 (REPLACE statement) `lrcomp14` | HRLHLHCOMP03 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHCOMP14IMG.ebnf) 2.1-12.0 | ✔ |
| BASIS 文 (BASIS statement) `lrcomp01` | HRLHLHCOMP0D | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHCOMP01IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ (known: 24) |
| DELETE 文 - BASIS 制御 (DELETE statement - BASIS 制御) `lrcomp03` | HRLHLHCOMP0E | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHCOMP03IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ (known: 48) |
| INSERT 文 - BASIS 制御 (INSERT statement - BASIS 制御) `lrcomp12` | HRLHLHCOMP0F | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHCOMP12IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ (known: 33) |
| -INC 文 (-INC statement) `lrcomp10` | HRLHLHCOMP0H | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHCOMP10IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ (known: 8) |
| ++INCLUDE 文 (++INCLUDE statement) `lrcomp11` | HRLHLHCOMP0I | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHCOMP11IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ (known: 11) |
| $DISPLAY 文 ($DISPLAY statement) `lrcomp04` | HRLHLHCOMP0K | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHCOMP04IMG.ebnf) 2.1-12.0 | ✔ |
| $ELSE 文 ($ELSE statement) `lrcomp06` | HRLHLHCOMP0L | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHCOMP06IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| $END 文 ($END statement) `lrcomp07` | HRLHLHCOMP0M | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHCOMP07IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| $IF 文 ($IF statement) `lrcomp08` | HRLHLHCOMP0N | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHCOMP08IMG.ebnf) 2.1-12.0 | ✔ |
| $IF 文 ($IF statement) `lrcomp09` | HRLHLHCOMP0N | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHCOMP09IMG.ebnf) 2.1-12.0 | ✔ |
| EJECT 文 (EJECT statement) `lrcomp05` | HRLHLHCOMP0P | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHCOMP05IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| SKIP1 文、SKIP2 文、および SKIP3 文 (SKIP1 statement 、SKIP2 statement 、および SKIP3 statement) `lrcomp15` | HRLHLHCOMP0Q | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHCOMP15IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| TITLE 文 (TITLE statement) `lrcomp16` | HRLHLHCOMP0R | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHCOMP16IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
|  `lrcpro06` | HRLHLHCPRO01 | – | – not syntax |
| 表記 `GUID-919F0B8D-4EB5-4D0F-AAAC-AF0137E8BE68` | HRLHLHNOTN | – | – not syntax |
| 翻訳群 (compilation group) `lrpdf111` | HRLHLHPDF101 | [@3.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-2E962680-1B04-479D-9509-82295C9EFFF4@3.0.ebnf) 2.1-3.0 | ✔ (known: 1) |
| 翻訳群 (compilation group) `lrpdf112` | HRLHLHPDF101 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDZ112IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| 翻訳群 (compilation group) `lrpdf117` | HRLHLHPDF101 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDZ117IMG.ebnf) 2.1-3.0 5.0-11.0 | ✔ |
| 翻訳群 (compilation group) `lrpdf119` | HRLHLHPDF101 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDZ119IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| 翻訳群 (compilation group) `lrpdf113` | HRLHLHPDF101 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDZ113IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ (known: 12) |
| 翻訳群 (compilation group) `lrpdf118` | HRLHLHPDF101 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDZ118IMG.ebnf) 2.1-3.0 5.0-11.0 | ✔ |
| 翻訳群 (compilation group) `lrpdf114` | HRLHLHPDF101 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDZ114IMG.ebnf) 2.1-3.0 5.0-11.0 | ✔ (known: 24) |
| 翻訳群 (compilation group) `lrpdf115` | HRLHLHPDF101 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDZ115IMG.ebnf) 2.1-3.0 5.0-11.0 | ✔ (known: 2) |
| 翻訳群 (compilation group) `lrpdf116` | HRLHLHPDF101 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDZ116IMG.ebnf) 2.1-3.0 5.0-11.0 | ✔ |
| 終了見出し `lrpdf110` | HRLHLHPDF102 | [@3.0](../../../crates/cobaltite-parser/tests/diagrams/mf/ENDMARKERID2010IMG@3.0.ebnf) 2.1-3.0 | ✔ (known: 5) |
| 構成節 (構成 section) `lrpdf201` | HRLHLHPDF202 | [@3.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-D063F048-2CC6-4F06-BEFE-25492E76F30E@3.0.ebnf) 2.1-3.0 | ✔ |
| 翻訳用計算機段落 (SOURCE-COMPUTER paragraph) `lrpdf202` | HRLHLHPDF203 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF202IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| 実行用計算機段落 (実行用計算機 paragraph) `lrpdf203` | HRLHLHPDF204 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF203IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ (known: 11) |
| 特殊名段落 (SPECIAL-NAMES paragraph) `lrpdf204` | HRLHLHPDF205 | [@3.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-E680C92B-2CBF-4411-9F72-FC9D4307D7F8@3.0.ebnf) 2.1-3.0 | ✔ |
| リポジトリ段落 (REPOSITORY paragraph) `HRLHLHPDF216IMG` | HRLHLHPDF206 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-56416943-AF54-4F46-BEC2-1DD2C107D787.ebnf) 2.1-12.0<br>[spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-6528D8C4-88D9-487C-B869-589962AA42B7.ebnf) 2.1-12.0<br>[spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-70DC1648-9BFA-4C1A-83F7-51C016295093.ebnf) 2.1-12.0<br>[@3.0-7.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-958C77DD-6861-430C-811B-3D876931B8C0@3.0-7.0.ebnf) 2.1-7.0<br>[@3.0-7.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-988723B4-20EB-4FAB-BB8A-C905096689D3@3.0-7.0.ebnf) 2.1-7.0<br>[spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-AA41CC19-4E55-46AC-9BD4-115C2548F271.ebnf) 2.1-12.0<br>[spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-BCF10108-9F8F-4AB3-9319-A4DAF8B5C90E.ebnf) 2.1-11.0<br>[@3.0-7.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-C15CCEE4-CCD8-4F5F-8CDD-AFB5344AC4F3@3.0-7.0.ebnf) 2.1-7.0<br>[spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-D8CE0A3D-AC3E-4FDC-9A8A-0E444597CB3D.ebnf) 2.1-12.0 | ✔ |
| ファイル管理段落 (FILE-CONTROL paragraph) `lrpdf205` | HRLHLHPDF208 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF205IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| ファイル管理記述項 (file control entry) `lrpdf206` | HRLHLHPDF209 | [@3.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF206IMG@3.0.ebnf) 2.1-3.0 | ✔ (known: 38) |
| ファイル管理記述項 (file control entry) `lrpdf207` | HRLHLHPDF209 | [@3.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-C7FFE7AA-B02D-4BF4-8540-01D3A24A9A58@3.0.ebnf) 2.1-3.0 | ✔ (known: 8) |
| ファイル管理記述項 (file control entry) `lrpdf208` | HRLHLHPDF209 | [@3.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF208IMG@3.0.ebnf) 2.1-3.0 | ✔ (known: 41) |
| ファイル管理記述項 (file control entry) `lrpdf209` | HRLHLHPDF209 | [@3.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-7691A938-367F-4C32-BBA3-3F6D499895E6@3.0.ebnf) 2.1-3.0 | ✔ (known: 49) |
| ファイル管理記述項 (file control entry) `lrpdf210` | HRLHLHPDF209 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF210IMG.ebnf) 2.1-12.0 | ✔ (known: 18) |
| 入出力管理段落 (I-O-CONTROL paragraph) `lrpdf211` | HRLHLHPDF20A | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF211IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ (known: 59) |
| 一般記述 `lrcpro03` | HRLHLHPDF301 | [@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF330IMG@3.0-4.0.ebnf) 2.1-4.0 | ✔ (known: 3) |
| 作業場所節 (作業場所 section) `lrpdf305` | HRLHLHPDF303 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF305IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| スレッド局所記憶節 (スレッド局所記憶 section) `lrpdf325` | HRLHLHPDF304 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF325IMG.ebnf) 2.1-12.0 | ✔ |
| オブジェクト記憶節 (オブジェクト記憶 section) `lrooxt10` | HRLHLHPDF305 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHOOXT10IMG.ebnf) 2.1-12.0 | ✔ |
| 局所記憶節 (局所記憶 section) `lrpdf306` | HRLHLHPDF306 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF306IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| 画面節 (screen section) `lrpdf500` | HRLHLHPDF308 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF500IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| ファイル記述項の全体的な骨組み (file description entry, the whole skeleton) `lrpdf301` | HRLHLHPDF401 | [@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF301IMG@3.0-4.0.ebnf) 2.1-4.0 | ✔ (known: 13) |
| ファイル記述項の全体的な骨組み (file description entry, the whole skeleton) `lrpdf302` | HRLHLHPDF401 | [@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF302IMG@3.0-4.0.ebnf) 2.1-4.0 | ✔ (known: 1) |
| ファイル記述項の全体的な骨組み (file description entry, the whole skeleton) `lrpdf303` | HRLHLHPDF401 | [@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF303IMG@3.0-4.0.ebnf) 2.1-4.0 | ✔ (known: 31) |
| ファイル記述項の全体的な骨組み (file description entry, the whole skeleton) `lrpdf304` | HRLHLHPDF401 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF304IMG.ebnf) 2.1-12.0 | ✔ (known: 3) |
| データ記述項の骨組み (data description entry skeleton) `HRLHLHPDF309IMG` | HRLHLHPDF402 | [@2.1-5.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-EF1A710F-B44B-4EDD-9D2C-D6C8EE608CDF@2.1-5.0.ebnf) 2.1-5.0 | ✔ |
| BLANK WHEN ZERO 句 (BLANK WHEN ZERO clause) `lrpdf311` | HRLHLHPDF404 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF311IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| BLOCK CONTAINS 句 (BLOCK CONTAINS clause) `lrpdf312` | HRLHLHPDF405 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF312IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| CODE-SET 句 (CODE-SET clause) `lrpdf313` | HRLHLHPDF406 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF313IMG.ebnf) 2.1-3.0 5.0-11.0 | ✔ |
| DATA RECORDS 句 (DATA RECORDS clause) `lrpdf314` | HRLHLHPDF407 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF314IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| データ名および FILLER 句 (データ名および FILLER clause) `lrpdf315` | HRLHLHPDF408 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF315IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| EXTERNAL 句 (EXTERNAL clause) `lrpdf316` | HRLHLHPDF409 | [@3.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF316IMG@3.0.ebnf) 2.1-3.0 | ✔ |
| GLOBAL 句 (GLOBAL clause) `lrpdf317` | HRLHLHPDF40A | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF317IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| JUSTIFIED 句 (JUSTIFIED clause) `lrpdf318` | HRLHLHPDF40B | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF318IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| LABEL RECORDS 句 (LABEL RECORDS clause) `lrpdf319` | HRLHLHPDF40C | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF319IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| レベル番号 (level number) `lrpdf320` | HRLHLHPDF40D | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF320IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| LINAGE 句 (LINAGE clause) `lrpdf321` | HRLHLHPDF40E | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF321IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| PICTURE 句 (PICTURE clause) `lrpdf324` | HRLHLHPDF40G | [@3.0-5.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-9DDB723C-1BD1-4398-B20F-C01120D41F39@3.0-5.0.ebnf) 2.1-5.0 | ✔ |
| PICTURE 句 (PICTURE clause) `lrpdf401` | HRLHLHPDF40G | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF401IMG.ebnf) 2.1-12.0 | ✔ (known: 9) |
| PROPERTY 句 (PROPERTY clause) `lrpdf419` | HRLHLHPDF40H | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF419IMG.ebnf) 2.1-12.0 | ✔ |
| RECORD 句 (RECORD clause) `lrpdf402` | HRLHLHPDF40I | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF402IMG.ebnf) 2.1-12.0 | ✔ |
| RECORD 句 (RECORD clause) `lrpdf403` | HRLHLHPDF40I | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF403IMG.ebnf) 2.1-12.0 | ✔ |
| RECORD 句 (RECORD clause) `lrpdf404` | HRLHLHPDF40I | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF404IMG.ebnf) 2.1-12.0 | ✔ |
| RECORDING MODE 句 (RECORDING MODE clause) `lrpdf405` | HRLHLHPDF40J | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF405IMG.ebnf) 2.1-12.0 | ✔ |
| RECORDING MODE 句 (RECORDING MODE clause) `lrpdf406` | HRLHLHPDF40J | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF406IMG.ebnf) 2.1-12.0 | ✔ |
| RECORDING MODE 句 (RECORDING MODE clause) `lrpdf407` | HRLHLHPDF40J | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF407IMG.ebnf) 2.1-12.0 | ✔ |
| REDEFINES 句 (REDEFINES clause) `lrpdf408` | HRLHLHPDF40K | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF408IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ (known: 1) |
| RENAMES 句 (RENAMES clause) `lrpdf409` | HRLHLHPDF40L | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF409IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| SIGN 句 (SIGN clause) `lrpdf410` | HRLHLHPDF40M | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF410IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| SYNCHRONIZED 句 (SYNCHRONIZED clause) `lrpdf411` | HRLHLHPDF40N | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF411IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| TYPEDEF 句 (TYPEDEF clause) `lrpdf412` | HRLHLHPDF40P | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF412IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| USAGE 句 (USAGE clause) `lrpdf413` | HRLHLHPDF40Q | [@3.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-2A637728-1E7B-4C7F-8292-EC3D462A569B@3.0.ebnf) 2.1-3.0 | ✔ (known: 2) |
| VALUE 句 (VALUE clause) `lrpdf414` | HRLHLHPDF40R | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF414IMG.ebnf) 2.1-11.0 | ✔ |
| VALUE 句 (VALUE clause) `lrpdf415` | HRLHLHPDF40R | [@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF415IMG@3.0-4.0.ebnf) 2.1-4.0 | ✔ |
| VALUE 句 (VALUE clause) `lrpdf416` | HRLHLHPDF40R | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-A32EF5B3-30F3-49D5-98E1-87FCF2BC0B41.ebnf) 2.1-12.0 | ✔ |
| VALUE 句 (VALUE clause) `lrpdf420` | HRLHLHPDF40R | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF420IMG.ebnf) 2.1-12.0 | ✔ |
| VALUE OF 句 (VALUE OF clause) `lrpdf417` | HRLHLHPDF40S | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF417IMG.ebnf) 2.1-12.0 | ✔ |
| VALUE OF 句 (VALUE OF clause) `lrpdf418` | HRLHLHPDF40S | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/lrpdf418.ebnf) 2.1-4.0 | ✔ |
| GROUP-USAGE (集団用途) 句 (GROUP-USAGE (集団用途) clause) `HRLHLHPDF422IMG` | HRLHLHPDF40V | [@3.0-5.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-B59C563A-10BC-42B3-B3F4-8D770C5C3617@3.0-5.0.ebnf) 2.1-5.0 | ✔ |
| 画面節の概要 (screen section の overview) `lrpdf501` | HRLHLHPDF501 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF501IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| AUTO 句 (AUTO clause) `lrpdf502` | HRLHLHPDF502 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF502IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| BACKGROUND-COLOR 句 (BACKGROUND-COLOR clause) `lrpdf503` | HRLHLHPDF503 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF503IMG.ebnf) 2.1-3.0 5.0-11.0 | ✔ |
| BELL 句 (BELL clause) `lrpdf504` | HRLHLHPDF504 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF504IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| BLANK 句 (BLANK clause) `lrpdf505` | HRLHLHPDF505 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF505IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| BLANK WHEN ZERO 句 - 画面節内 (BLANK WHEN ZERO clause - screen section 内) `lrpdf506` | HRLHLHPDF506 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF506IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| BLINK 句 (BLINK clause) `lrpdf507` | HRLHLHPDF507 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF507IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| COLUMN 句 (COLUMN clause) `lrpdf508` | HRLHLHPDF508 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF508IMG.ebnf) 2.1-12.0 | ✔ |
| CONTROL 句 (CONTROL clause) `lrpdf509` | HRLHLHPDF509 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/lrpdf509.ebnf) 2.1-4.0 | ✔ |
| CONTROL 句 (CONTROL clause) `lrpdf510` | HRLHLHPDF509 | [@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-895E0A58-709C-4944-BAC6-21F9AAEE2596@3.0-4.0.ebnf) 2.1-4.0 | ✔ checked at run time |
| ERASE 句 (ERASE clause) `lrpdf511` | HRLHLHPDF50A | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF511IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| FOREGROUND-COLOR 句 (FOREGROUND-COLOR clause) `lrpdf512` | HRLHLHPDF50B | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF512IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| FROM 句 (FROM clause) `lrpdf513` | HRLHLHPDF50C | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF513IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| FULL 句 (FULL clause) `lrpdf514` | HRLHLHPDF50D | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF514IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| GRID 句 (GRID clause) `lrpdf515` | HRLHLHPDF50E | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF515IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| HIGHLIGHT 句 (HIGHLIGHT clause) `lrpdf516` | HRLHLHPDF50F | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF516IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| JUSTIFIED 句 - 画面節内 (JUSTIFIED clause - screen section 内) `lrpdf517` | HRLHLHPDF50G | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF517IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| LEFTLINE 句 (LEFTLINE clause) `lrpdf518` | HRLHLHPDF50H | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF518IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| LINE 句 (LINE clause) `lrpdf519` | HRLHLHPDF50I | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF519IMG.ebnf) 2.1-12.0 | ✔ |
| LOWLIGHT 句 (LOWLIGHT clause) `lrpdf520` | HRLHLHPDF50J | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF520IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| OCCURS 句 - 画面節内 (OCCURS clause - screen section 内) `lrpdf521` | HRLHLHPDF50K | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF521IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| OVERLINE 句 (OVERLINE clause) `lrpdf522` | HRLHLHPDF50L | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF522IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| PICTURE 句 - 画面節内 (PICTURE clause - screen section 内) `lrpdf523` | HRLHLHPDF50M | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF523IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| PROMPT 句 (PROMPT clause) `lrpdf524` | HRLHLHPDF50N | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF524IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| REQUIRED 句 (REQUIRED clause) `lrpdf525` | HRLHLHPDF50O | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF525IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| REVERSE-VIDEO 句 (REVERSE-VIDEO clause) `lrpdf526` | HRLHLHPDF50P | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF526IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| SECURE 句 (SECURE clause) `lrpdf527` | HRLHLHPDF50Q | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF527IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| SIGN 句 - 画面節内 (SIGN clause - screen section 内) `lrpdf528` | HRLHLHPDF50R | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF528IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| SIZE 句 (SIZE clause) `lrpdf529` | HRLHLHPDF50S | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF529IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| TO 句 (TO clause) `lrpdf530` | HRLHLHPDF50T | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF530IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| UNDERLINE 句 (UNDERLINE clause) `lrpdf531` | HRLHLHPDF50U | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF531IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| USAGE 句 - 画面節内 (USAGE clause - screen section 内) `lrpdf532` | HRLHLHPDF50V | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF532IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| USING 句 (USING clause) `lrpdf533` | HRLHLHPDF50W | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF533IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| VALUE 句 - 画面節内 (VALUE clause - screen section 内) `lrpdf534` | HRLHLHPDF50X | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF534IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| ZERO-FILL 句 (ZERO-FILL clause) `lrpdf535` | HRLHLHPDF50Y | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF535IMG.ebnf) 2.1-3.0 5.0-12.0 | ✔ |
| 一般説明 `lrpdf601` | HRLHLHPDF601 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF601IMG.ebnf) 2.1-8.0 10.0-11.0 | ✔ (known: 3) |
| 一般説明 `lrpdf602` | HRLHLHPDF601 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF602IMG.ebnf) 2.1-12.0 | ✔ (known: 4) |
| 一般説明 `lrpdf615` | HRLHLHPDF601 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF615IMG.ebnf) 2.1-12.0 | ✔ |
| USAGE PROCEDURE-POINTER を用いたデータ項目を含む比較 (比較条件) (USAGE PROCEDURE-POINTER を用いたデータ項目を含む比較 (relation condition)) `HRLHLHPDF607IMG` | HRLHLHPDF60F | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF607IMG.ebnf) 5.0-11.0 | ✔ (known: 9, before: accepted) |
| ABS 関数 (ABS function) `lrpdf701` | HRLHLHPDF701 | [@3.0-5.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF701IMG@3.0-5.0.ebnf) 2.1-5.0 | ✔ (known: 2) |
| ACOS 関数 (ACOS function) `lrpdf702` | HRLHLHPDF702 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF702IMG.ebnf) 2.1-12.0 | ✔ |
| ANNUITY 関数 (ANNUITY function) `lrpdf703` | HRLHLHPDF703 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF703IMG.ebnf) 2.1-12.0 | ✔ |
| ASIN 関数 (ASIN function) `lrpdf704` | HRLHLHPDF704 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF704IMG.ebnf) 2.1-12.0 | ✔ |
| ATAN 関数 (ATAN function) `lrpdf705` | HRLHLHPDF705 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF705IMG.ebnf) 2.1-12.0 | ✔ |
| CHAR 関数 (CHAR function) `lrpdf706` | HRLHLHPDF706 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF706IMG.ebnf) 2.1-12.0 | ✔ |
| CHAR-NATIONAL 関数 (CHAR-NATIONAL function) `lrpdf707` | HRLHLHPDF707 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF707IMG.ebnf) 2.1-12.0 | ✔ |
| COS 関数 (COS function) `lrpdf708` | HRLHLHPDF708 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF708IMG.ebnf) 2.1-12.0 | ✔ |
| CURRENT-DATE 関数 (CURRENT-DATE function) `lrpdf709` | HRLHLHPDF709 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF709IMG.ebnf) 2.1-12.0 | ✔ |
| DATE-OF-INTEGER 関数 (DATE-OF-INTEGER function) `lrpdf710` | HRLHLHPDF70A | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF710IMG.ebnf) 2.1-12.0 | ✔ |
| DAY-OF-INTEGER 関数 (DAY-OF-INTEGER function) `lrpdf711` | HRLHLHPDF70C | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF711IMG.ebnf) 2.1-12.0 | ✔ |
| DISPLAY-OF 関数 (DISPLAY-OF function) `lrpdf712` | HRLHLHPDF70E | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF712IMG.ebnf) 2.1-12.0 | ✔ |
| E 関数 (E function) `lrpdf713` | HRLHLHPDF70F | [@3.0-5.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF713IMG@3.0-5.0.ebnf) 2.1-5.0 | ✔ (known: 2) |
| EXP 関数 (EXP function) `lrpdf714` | HRLHLHPDF70G | [@3.0-5.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF714IMG@3.0-5.0.ebnf) 2.1-5.0 | ✔ (known: 2) |
| EXP10 関数 (EXP10 function) `lrpdf715` | HRLHLHPDF70H | [@3.0-5.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF715IMG@3.0-5.0.ebnf) 2.1-5.0 | ✔ (known: 2) |
| FACTORIAL 関数 (FACTORIAL function) `lrpdf716` | HRLHLHPDF70I | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF716IMG.ebnf) 2.1-12.0 | ✔ |
| FRACTION-PART 関数 (FRACTION-PART function) `lrpdf717` | HRLHLHPDF70J | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF717IMG.ebnf) 2.1-12.0 | ✔ |
| INTEGER 関数 (INTEGER function) `lrpdf718` | HRLHLHPDF70K | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF718IMG.ebnf) 2.1-12.0 | ✔ |
| INTEGER-OF-DATE 関数 (INTEGER-OF-DATE function) `lrpdf719` | HRLHLHPDF70L | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF719IMG.ebnf) 2.1-12.0 | ✔ |
| INTEGER-OF-DAY 関数 (INTEGER-OF-DAY function) `lrpdf720` | HRLHLHPDF70M | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF720IMG.ebnf) 2.1-12.0 | ✔ |
| INTEGER-PART 関数 (INTEGER-PART function) `lrpdf721` | HRLHLHPDF70N | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF721IMG.ebnf) 2.1-12.0 | ✔ |
| LENGTH 関数 (LENGTH function) `lrpdf722` | HRLHLHPDF70O | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF722IMG.ebnf) 2.1-12.0 | ✔ |
| LENGTH-AN 関数 (LENGTH-AN function) `lrpdf723` | HRLHLHPDF70P | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF723IMG.ebnf) 2.1-12.0 | ✔ |
| LOG 関数 (LOG function) `lrpdf724` | HRLHLHPDF70Q | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF724IMG.ebnf) 2.1-12.0 | ✔ |
| LOG10 関数 (LOG10 function) `lrpdf725` | HRLHLHPDF70R | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF725IMG.ebnf) 2.1-12.0 | ✔ |
| LOWER-CASE 関数 (LOWER-CASE function) `lrpdf726` | HRLHLHPDF70S | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF726IMG.ebnf) 2.1-12.0 | ✔ |
| MAX 関数 (MAX function) `lrpdf727` | HRLHLHPDF70T | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF727IMG.ebnf) 2.1-12.0 | ✔ |
| MEAN 関数 (MEAN function) `lrpdf728` | HRLHLHPDF70U | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF728IMG.ebnf) 2.1-12.0 | ✔ |
| MEDIAN 関数 (MEDIAN function) `lrpdf729` | HRLHLHPDF70V | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF729IMG.ebnf) 2.1-12.0 | ✔ |
| MIDRANGE 関数 (MIDRANGE function) `lrpdf730` | HRLHLHPDF70W | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF730IMG.ebnf) 2.1-12.0 | ✔ |
| MIN 関数 (MIN function) `lrpdf731` | HRLHLHPDF70X | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF731IMG.ebnf) 2.1-12.0 | ✔ |
| MOD 関数 (MOD function) `lrpdf732` | HRLHLHPDF70Y | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF732IMG.ebnf) 2.1-12.0 | ✔ |
| NATIONAL-OF 関数 (NATIONAL-OF function) `lrpdf733` | HRLHLHPDF70Z | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF733IMG.ebnf) 2.1-12.0 | ✔ |
| NUMVAL 関数 (NUMVAL function) `lrpdf734` | HRLHLHPDF710 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF734IMG.ebnf) 2.1-12.0 | ✔ |
| NUMVAL 関数 (NUMVAL function) `lrpdf735` | HRLHLHPDF710 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF735IMG.ebnf) 2.1-12.0 | ✔ checked at run time |
| NUMVAL 関数 (NUMVAL function) `lrpdf736` | HRLHLHPDF710 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF736IMG.ebnf) 2.1-12.0 | ✔ checked at run time |
| NUMVAL-C 関数 (NUMVAL-C function) `lrpdf737` | HRLHLHPDF711 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF737IMG.ebnf) 2.1-12.0 | ✔ |
| NUMVAL-C 関数 (NUMVAL-C function) `lrpdf738` | HRLHLHPDF711 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF738IMG.ebnf) 2.1-12.0 | ✔ checked at run time |
| NUMVAL-C 関数 (NUMVAL-C function) `lrpdf739` | HRLHLHPDF711 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF739IMG.ebnf) 2.1-12.0 | ✔ checked at run time |
| ORD 関数 (ORD function) `lrpdf740` | HRLHLHPDF712 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF740IMG.ebnf) 2.1-12.0 | ✔ |
| ORD-MAX 関数 (ORD-MAX function) `lrpdf741` | HRLHLHPDF713 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF741IMG.ebnf) 2.1-12.0 | ✔ |
| ORD-MIN 関数 (ORD-MIN function) `lrpdf742` | HRLHLHPDF714 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF742IMG.ebnf) 2.1-12.0 | ✔ |
| PI 関数 (PI function) `lrpdf743` | HRLHLHPDF715 | [@3.0-5.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF743IMG@3.0-5.0.ebnf) 2.1-5.0 | ✔ (known: 2) |
| PRESENT-VALUE 関数 (PRESENT-VALUE function) `lrpdf744` | HRLHLHPDF716 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF744IMG.ebnf) 2.1-12.0 | ✔ |
| RANDOM 関数 (RANDOM function) `lrpdf745` | HRLHLHPDF717 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF745IMG.ebnf) 2.1-12.0 | ✔ |
| RANGE 関数 (RANGE function) `lrpdf746` | HRLHLHPDF718 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF746IMG.ebnf) 2.1-12.0 | ✔ |
| REM 関数 (REM function) `lrpdf747` | HRLHLHPDF719 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF747IMG.ebnf) 2.1-12.0 | ✔ |
| REVERSE 関数 (REVERSE function) `lrpdf748` | HRLHLHPDF71A | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF748IMG.ebnf) 2.1-12.0 | ✔ |
| SIGN 関数 (SIGN function) `lrpdf749` | HRLHLHPDF71B | [@3.0-5.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF749IMG@3.0-5.0.ebnf) 2.1-5.0 | ✔ (known: 2) |
| SIN 関数 (SIN function) `lrpdf750` | HRLHLHPDF71C | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF750IMG.ebnf) 2.1-12.0 | ✔ |
| SQRT 関数 (SQRT function) `lrpdf751` | HRLHLHPDF71D | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF751IMG.ebnf) 2.1-12.0 | ✔ |
| STANDARD-DEVIATION 関数 (STANDARD-DEVIATION function) `lrpdf752` | HRLHLHPDF71E | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF752IMG.ebnf) 2.1-12.0 | ✔ |
| SUM 関数 (SUM function) `lrpdf753` | HRLHLHPDF71F | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF753IMG.ebnf) 2.1-12.0 | ✔ |
| TAN 関数 (TAN function) `lrpdf754` | HRLHLHPDF71G | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF754IMG.ebnf) 2.1-12.0 | ✔ |
| UPPER-CASE 関数 (UPPER-CASE function) `lrpdf755` | HRLHLHPDF71H | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF755IMG.ebnf) 2.1-12.0 | ✔ |
| VARIANCE 関数 (VARIANCE function) `lrpdf756` | HRLHLHPDF71I | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF756IMG.ebnf) 2.1-12.0 | ✔ |
| WHEN-COMPILED 関数 (WHEN-COMPILED function) `lrpdf757` | HRLHLHPDF71J | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF757IMG.ebnf) 2.1-12.0 | ✔ |
| ACCEPT 文 (ACCEPT statement) `lrpdf801` | HRLHLHPDF801 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF801IMG.ebnf) 2.1-12.0 | ✔ |
| ACCEPT 文 (ACCEPT statement) `lrpdf802` | HRLHLHPDF801 | [@3.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-2C833D31-5AAD-4EFB-B312-A20A2627200E@3.0.ebnf) 2.1-3.0 | ✔ |
| ACCEPT 文 (ACCEPT statement) `lrpdf803` | HRLHLHPDF801 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF803IMG.ebnf) 2.1-12.0 | ✔ |
| ACCEPT 文 (ACCEPT statement) `lrpdf804` | HRLHLHPDF801 | [@3.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF804IMG@3.0.ebnf) 2.1-3.0 | ✔ (known: 6) |
| ACCEPT 文 (ACCEPT statement) `lrpdf805` | HRLHLHPDF801 | [@3.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF805IMG@3.0.ebnf) 2.1-3.0 | ✔ (known: 6) |
| ADD 文 (ADD statement) `lrpdf806` | HRLHLHPDF802 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF806IMG.ebnf) 2.1-12.0 | ✔ |
| ADD 文 (ADD statement) `lrpdf807` | HRLHLHPDF802 | [@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF807IMG@3.0-4.0.ebnf) 2.1-4.0 | ✔ (known: 37) |
| ADD 文 (ADD statement) `lrpdf808` | HRLHLHPDF802 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF808IMG.ebnf) 2.1-12.0 | ✔ |
| ALTER 文 (ALTER statement) `lrpdf809` | HRLHLHPDF803 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF809IMG.ebnf) 2.1-12.0 | ✔ |
| CALL 文 (CALL statement) `lrpdf810` | HRLHLHPDF804 | [@3.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-53ED6D97-6A04-4518-98A4-86DE85FCDC2E@3.0.ebnf) 2.1-3.0 | ✔ (known: 45) |
| CALL 文 (CALL statement) `lrpdf829` | HRLHLHPDF804 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/lrpdf829.ebnf) 2.1-3.0 | ✔ (known: 26) |
| CANCEL 文 (CANCEL statement) `lrpdf811` | HRLHLHPDF805 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF811IMG.ebnf) 2.1-12.0 | ✔ |
| CHAIN 文 (CHAIN statement) `lrpdf812` | HRLHLHPDF806 | [@3.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-0A73140E-019E-4E5E-9D7E-3D9B2A90AF34@3.0.ebnf) 2.1-3.0 | ✔ |
| CLOSE 文 (CLOSE statement) `lrpdf813` | HRLHLHPDF807 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF813IMG.ebnf) 2.1-12.0 | ✔ (known: 10) |
| CLOSE 文 (CLOSE statement) `lrpdf814` | HRLHLHPDF807 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF814IMG.ebnf) 2.1-12.0 | ✔ |
| COMMIT 文 (COMMIT statement) `lrpdf815` | HRLHLHPDF808 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF815IMG.ebnf) 2.1-12.0 | ✔ |
| COMPUTE 文 (COMPUTE statement) `lrpdf816` | HRLHLHPDF809 | [@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF816IMG@3.0-4.0.ebnf) 2.1-4.0 | ✔ |
| CONTINUE 文 (CONTINUE statement) `lrpdf817` | HRLHLHPDF80A | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF817IMG.ebnf) 2.1-12.0 | ✔ |
|  `lrpdf818` | HRLHLHPDF80B | [@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF818IMG@3.0-4.0.ebnf) 2.1-4.0 | ✔ (known: 1) |
| DELETE FILE 文 (DELETE FILE statement) `lrpdf819` | HRLHLHPDF80C | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF819IMG.ebnf) 2.1-12.0 | ✔ |
| DISPLAY 文 (DISPLAY statement) `lrpdf820` | HRLHLHPDF80D | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-E9E78C9E-A3AD-423E-8300-92F573A95356.ebnf) 2.1-12.0 | ✔ |
| DISPLAY 文 (DISPLAY statement) `lrpdf821` | HRLHLHPDF80D | [@3.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF821IMG@3.0.ebnf) 2.1-3.0 | ✔ (known: 6) |
| DISPLAY 文 (DISPLAY statement) `lrpdf822` | HRLHLHPDF80D | [@3.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF822IMG@3.0.ebnf) 2.1-3.0 | ✔ (known: 18) |
| DIVIDE 文 (DIVIDE statement) `lrpdf823` | HRLHLHPDF80E | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF823IMG.ebnf) 2.1-12.0 | ✔ |
| DIVIDE 文 (DIVIDE statement) `lrpdf824` | HRLHLHPDF80E | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF824IMG.ebnf) 2.1-12.0 | ✔ |
| DIVIDE 文 (DIVIDE statement) `lrpdf825` | HRLHLHPDF80E | [@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF825IMG@3.0-4.0.ebnf) 2.1-4.0 | ✔ (known: 2) |
| DIVIDE 文 (DIVIDE statement) `lrpdf826` | HRLHLHPDF80E | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF826IMG.ebnf) 2.1-12.0 | ✔ |
| DIVIDE 文 (DIVIDE statement) `lrpdf827` | HRLHLHPDF80E | [@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF827IMG@3.0-4.0.ebnf) 2.1-4.0 | ✔ (known: 2) |
| ENTER 文 (ENTER statement) `lrpdf828` | HRLHLHPDF901 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF828IMG.ebnf) 2.1-12.0 | ✔ |
| ENTRY 文 (ENTRY statement) `lrpdf901` | HRLHLHPDF902 | [@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF901IMG@3.0-4.0.ebnf) 2.1-4.0 | ✔ |
| ENTRY 文 (ENTRY statement) `lrpdf902` | HRLHLHPDF902 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF902IMG.ebnf) 2.1-11.0 | ✔ |
| EVALUATE 文 (EVALUATE statement) `lrpdf903` | HRLHLHPDF903 | [@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF903IMG@3.0-4.0.ebnf) 2.1-4.0 | ✔ (known: 4) |
| EXAMINE 文 (EXAMINE statement) `lrpdf904` | HRLHLHPDF904 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF904IMG.ebnf) 2.1-12.0 | ✔ (known: 20) |
| EXAMINE 文 (EXAMINE statement) `lrpdf905` | HRLHLHPDF904 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF905IMG.ebnf) 2.1-12.0 | ✔ (known: 20) |
| EXEC(UTE) 文 (EXEC(UTE) statement) `lrpdf924` | HRLHLHPDF905 | [@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF924IMG@3.0-4.0.ebnf) 2.1-4.0 | ✔ (known: 12) |
| EXEC(UTE) 文 (EXEC(UTE) statement) `lrpdf906` | HRLHLHPDF905 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF906IMG.ebnf) 2.1-12.0 | ✔ |
| EXHIBIT 文 (EXHIBIT statement) `lrpdf907` | HRLHLHPDF906 | [@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF12907IMG@3.0-4.0.ebnf) 2.1-4.0 | ✔ |
| EXIT 文 (EXIT statement) `lrpdf908` | HRLHLHPDF907 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF908IMG.ebnf) 2.1-12.0 | ✔ |
| EXIT 文 (EXIT statement) `lrpdf909` | HRLHLHPDF907 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF909IMG.ebnf) 2.1-12.0 | ✔ |
| EXIT 文 (EXIT statement) `lrpdf910` | HRLHLHPDF907 | [@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF907IMG@3.0-4.0.ebnf) 2.1-4.0 | ✔ (known: 2) |
| EXIT 文 (EXIT statement) `lrpdf911` | HRLHLHPDF907 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF911IMG.ebnf) 2.1-12.0 | ✔ |
| EXIT 文 (EXIT statement) `lrpdf921` | HRLHLHPDF907 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF921IMG.ebnf) 2.1-12.0 | ✔ |
| EXIT 文 (EXIT statement) `lrpdf923` | HRLHLHPDF907 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF923IMG.ebnf) 2.1-12.0 | ✔ |
| GOBACK 文 (GOBACK statement) `lrpdf912` | HRLHLHPDF908 | [@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF912IMG@3.0-4.0.ebnf) 2.1-4.0 | ✔ |
| GO TO 文 (GO TO statement) `lrpdf913` | HRLHLHPDF909 | [@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF913IMG@3.0-4.0.ebnf) 2.1-4.0 | ✔ (known: 1) |
| GO TO 文 (GO TO statement) `lrpdf914` | HRLHLHPDF909 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF914IMG.ebnf) 2.1-12.0 | ✔ |
| IF 文 (IF statement) `lrpdf915` | HRLHLHPDF90A | [@3.0-5.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-49AC93D0-D118-4AEB-9DB4-7B56C4CE0A4A@3.0-5.0.ebnf) 2.1-5.0 | ✔ (known: 2) |
| INSPECT (文字列検査) 文 (INSPECT (string check) statement) `HRLHLHPDF917IMG` | HRLHLHPDF90C | [@3.0-6.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-EF684172-FC8A-497D-A879-2D96E7C57057@3.0-6.0.ebnf) 2.1-6.0 | ✔ |
| INSPECT (文字列検査) 文 (INSPECT (string check) statement) `HRLHLHPDF918IMG` | HRLHLHPDF90C | [@3.0-6.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-3E11AFEC-002D-4EE1-94CE-AE80AAEFB861@3.0-6.0.ebnf) 2.1-6.0 | ✔ |
| INSPECT (文字列検査) 文 (INSPECT (string check) statement) `HRLHLHPDF919IMG` | HRLHLHPDF90C | [@3.0-6.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-47BAA2A3-BD5A-4D13-BE12-1263327FE10F@3.0-6.0.ebnf) 2.1-6.0 | ✔ |
| INSPECT (文字列検査) 文 (INSPECT (string check) statement) `HRLHLHPDF920IMG` | HRLHLHPDF90C | [@3.0-6.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-542ED781-3322-476D-9921-D077A49F87E9@3.0-6.0.ebnf) 2.1-6.0 | ✔ |
| INVOKE 文 (INVOKE statement) `lrpdf922` | HRLHLHPDF90D | [@3.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF922IMG@3.0.ebnf) 2.1-3.0 | ✔ (known: 3) |
| MERGE 文 (MERGE statement) `lrpdfa01` | HRLHLHPDFA01 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFA01IMG.ebnf) 2.1-12.0 | ✔ |
| MOVE 文 (MOVE statement) `lrpdfa02` | HRLHLHPDFA02 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFA02IMG.ebnf) 2.1-12.0 | ✔ |
| MOVE 文 (MOVE statement) `lrpdfa03` | HRLHLHPDFA02 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFA03IMG.ebnf) 2.1-12.0 | ✔ |
| MULTIPLY 文 (MULTIPLY statement) `lrpdfa04` | HRLHLHPDFA03 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFA04IMG.ebnf) 2.1-12.0 | ✔ |
| MULTIPLY 文 (MULTIPLY statement) `lrpdfa05` | HRLHLHPDFA03 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFA05IMG.ebnf) 2.1-12.0 | ✔ |
| NEXT SENTENCE 文 (NEXT SENTENCE statement) `lrpdfa06` | HRLHLHPDFA04 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFA06IMG.ebnf) 2.1-12.0 | ✔ |
| NOTE 文 (NOTE statement) `lrpdfa07` | HRLHLHPDFA05 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFA07IMG.ebnf) 2.1-12.0 | ✔ (known: 5) |
| ON 文 (ON statement) `lrpdfa08` | HRLHLHPDFA06 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFA08IMG.ebnf) 2.1-12.0 | ✔ (known: 5) |
| OPEN 文 (OPEN statement) `lrpdfa09` | HRLHLHPDFA07 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFA09IMG.ebnf) 2.1-12.0 | ✔ |
| OPEN 文 (OPEN statement) `lrpdfa10` | HRLHLHPDFA07 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFA10IMG.ebnf) 2.1-12.0 | ✔ |
| OPEN 文 (OPEN statement) `lrpdfa11` | HRLHLHPDFA07 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/lrpdfa11.ebnf) 2.1-4.0 | ✔ |
| OPEN 文 (OPEN statement) `lrpdfa12` | HRLHLHPDFA07 | [@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFA12IMG@3.0-4.0.ebnf) 2.1-4.0 | ✔ (known: 12) |
| RAISE 文 (RAISE statement) `lrpdfb17` | HRLHLHPDFB02 | [@3.0-5.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-6503CD8F-C9CD-4F5F-9E7B-BB126E480431@3.0-5.0.ebnf) 2.1-5.0 | ✔ |
| READ 文 (READ statement) `lrpdfb06` | HRLHLHPDFB03 | [@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFB06IMG@3.0-4.0.ebnf) 2.1-4.0 | ✔ |
| READ 文 (READ statement) `lrpdfb07` | HRLHLHPDFB03 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFB07IMG.ebnf) 2.1-12.0 | ✔ |
| READ 文 (READ statement) `lrpdfb08` | HRLHLHPDFB03 | [@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFB08IMG@3.0-4.0.ebnf) 2.1-4.0 | ✔ |
| READ 文 (READ statement) `lrpdfb09` | HRLHLHPDFB03 | [@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFB09IMG@3.0-4.0.ebnf) 2.1-4.0 | ✔ |
| READ 文 (READ statement) `lrpdfb10` | HRLHLHPDFB03 | [@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFB10IMG@3.0-4.0.ebnf) 2.1-4.0 | ✔ |
| RELEASE 文 (RELEASE statement) `lrpdfb11` | HRLHLHPDFB04 | [@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFB11IMG@3.0-4.0.ebnf) 2.1-4.0 | ✔ |
| RETURN 文 (RETURN statement) `lrpdfb12` | HRLHLHPDFB05 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFB12IMG.ebnf) 2.1-12.0 | ✔ |
| ROLLBACK 文 (ROLLBACK statement) `lrpdfc04` | HRLHLHPDFB06 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC04IMG.ebnf) 2.1-12.0 | ✔ |
| REWRITE 文 (REWRITE statement) `lrpdfc40` | HRLHLHPDFB07 | [@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC40IMG@3.0-4.0.ebnf) 2.1-4.0 | ✔ |
| REWRITE 文 (REWRITE statement) `lrpdfc02` | HRLHLHPDFB07 | [@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC02IMG@3.0-4.0.ebnf) 2.1-4.0 | ✔ (known: 1) |
| REWRITE 文 (REWRITE statement) `lrpdfc03` | HRLHLHPDFB07 | [@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC03IMG@3.0-4.0.ebnf) 2.1-4.0 | ✔ |
| SET 文 (SET statement) `lrpdfc08` | HRLHLHPDFC03 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC08IMG.ebnf) 2.1-12.0 | ✔ |
| SET 文 (SET statement) `lrpdfc09` | HRLHLHPDFC03 | [@3.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-5A2A8882-BBCA-4B26-95F7-285F41B4B45B@3.0.ebnf) 2.1-3.0 | ✔ (known: 9) |
| SET 文 (SET statement) `lrpdfc10` | HRLHLHPDFC03 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC10IMG.ebnf) 2.1-12.0 | ✔ |
| SET 文 (SET statement) `lrpdfc11` | HRLHLHPDFC03 | [@3.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC11IMG@3.0.ebnf) 2.1-3.0 | ✔ (known: 9) |
| SET 文 (SET statement) `lrpdfc12` | HRLHLHPDFC03 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC12IMG.ebnf) 2.1-12.0 | ✔ |
| SET 文 (SET statement) `lrpdfc13` | HRLHLHPDFC03 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC13IMG.ebnf) 2.1-12.0 | ✔ |
| SET 文 (SET statement) `lrpdfc14` | HRLHLHPDFC03 | [@3.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC14IMG@3.0.ebnf) 2.1-3.0 | ✔ (known: 4) |
| SET 文 (SET statement) `lrpdfc35` | HRLHLHPDFC03 | [@3.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC35IMG@3.0.ebnf) 2.1-3.0 | ✔ (known: 4) |
| SET 文 (SET statement) `lrpdfc36` | HRLHLHPDFC03 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC36IMG.ebnf) 2.1-12.0 | ✔ |
| SET 文 (SET statement) `lrpdfc37` | HRLHLHPDFC03 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC37IMG.ebnf) 2.1-12.0 | ✔ |
| SET 文 (SET statement) `lrpdfc38` | HRLHLHPDFC03 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC38IMG.ebnf) 2.1-12.0 | ✔ |
| SET 文 (SET statement) `lrpdfc39` | HRLHLHPDFC03 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC39IMG.ebnf) 2.1-12.0 | ✔ |
| SET 文 (SET statement) `lrpdfc44` | HRLHLHPDFC03 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC44IMG.ebnf) 2.1-12.0 | ✔ |
| SET 文 (SET statement) `lrpdfc41` | HRLHLHPDFC03 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC41IMG.ebnf) 2.1-12.0 | ✔ |
| SET 文 (SET statement) `lrpdfc42` | HRLHLHPDFC03 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC42IMG.ebnf) 2.1-12.0 | ✔ |
| SET 文 (SET statement) `lrpdfc43` | HRLHLHPDFC03 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC43IMG.ebnf) 2.1-12.0 | ✔ |
| SET 文 (SET statement) `lrpdfc50` | HRLHLHPDFC03 | [@3.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-C49355E8-0466-49FE-89E7-0DB7F2D64B05@3.0.ebnf) 2.1-3.0 | ✔ |
| SET 文 (SET statement) `lrpdfc51` | HRLHLHPDFC03 | [@3.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-924AD690-08EE-4983-BCAD-D6DE0D989609@3.0.ebnf) 2.1-3.0 | ✔ |
| SET 文 (SET statement) `lrpdfc52` | HRLHLHPDFC03 | [@3.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-7E83ECBD-BC3B-4548-8FCE-8B4D1B9A390A@3.0.ebnf) 2.1-3.0 | ✔ |
| SET 文 (SET statement) `lrpdfc53` | HRLHLHPDFC03 | [@3.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-CAD90412-06A3-43D8-A188-87ADD6EBA942@3.0.ebnf) 2.1-3.0 | ✔ (known: 7) |
| SORT 文 (SORT statement) `lrpdfc15` | HRLHLHPDFC04 | [@3.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC15IMG@3.0.ebnf) 2.1-3.0 | ✔ |
| SORT 文 (SORT statement) `lrpdfc16` | HRLHLHPDFC04 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC16IMG.ebnf) 2.1-12.0 | ✔ |
| START 文 (START statement) `lrpdfc17` | HRLHLHPDFC05 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC17IMG.ebnf) 2.1-12.0 | ✔ |
| START 文 (START statement) `lrpdfc18` | HRLHLHPDFC05 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC18IMG.ebnf) 2.1-12.0 | ✔ (known: 11) |
| START 文 (START statement) `lrpdfc45` | HRLHLHPDFC05 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC45IMG.ebnf) 2.1-12.0 | ✔ |
| STOP 文 (STOP statement) `lrpdfc19` | HRLHLHPDFC06 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC19IMG.ebnf) 2.1-12.0 | ✔ |
| STOP 文 (STOP statement) `lrpdfc20` | HRLHLHPDFC06 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC20IMG.ebnf) 2.1-12.0 | ✔ (known: 6) |
| STRING 文 (STRING statement) `lrpdfc21` | HRLHLHPDFC07 | [@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-BEC9A678-FA4A-46DF-A3C7-E8CA33509428@3.0-4.0.ebnf) 2.1-4.0 | ✔ |
| SUBTRACT 文 (SUBTRACT statement) `lrpdfc22` | HRLHLHPDFC08 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC22IMG.ebnf) 2.1-12.0 | ✔ |
| SUBTRACT 文 (SUBTRACT statement) `lrpdfc23` | HRLHLHPDFC08 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC23IMG.ebnf) 2.1-12.0 | ✔ |
| SUBTRACT 文 (SUBTRACT statement) `lrpdfc24` | HRLHLHPDFC08 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC24IMG.ebnf) 2.1-12.0 | ✔ |
| UNLOCK 文 (UNLOCK statement) `lrpdfc26` | HRLHLHPDFC0A | [@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC26IMG@3.0-4.0.ebnf) 2.1-4.0 | ✔ |
| UNSTRING 文 (UNSTRING statement) `lrpdfc27` | HRLHLHPDFC0B | [@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/unstring-LR_GUID-A38A015F-2926-4531-A742-65C8AF4850D9@3.0-4.0.ebnf) 2.1-4.0 | ✔ |
| USE 文 (USE statement) `lrpdfc28` | HRLHLHPDFC0C | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC28IMG.ebnf) 2.1-12.0 | ✔ |
| USE 文 (USE statement) `lrpdfc29` | HRLHLHPDFC0C | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC29IMG.ebnf) 2.1-12.0 | ✔ (known: 16) |
| USE 文 (USE statement) `lrpdfc30` | HRLHLHPDFC0C | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC30IMG.ebnf) 2.1-12.0 | ✔ (known: 16) |
| WRITE 文 (WRITE statement) `lrpdfc31` | HRLHLHPDFC0E | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC31IMG.ebnf) 2.1-12.0 | ✔ (known: 1) |
| WRITE 文 (WRITE statement) `lrpdfc32` | HRLHLHPDFC0E | [@3.0-5.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC32IMG@3.0-5.0.ebnf) 2.1-5.0 | ✔ (known: 12) |
| WRITE 文 (WRITE statement) `lrpdfc33` | HRLHLHPDFC0E | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC33IMG.ebnf) 2.1-12.0 | ✔ (known: 11) |
| WRITE 文 (WRITE statement) `lrpdfc34` | HRLHLHPDFC0E | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC34IMG.ebnf) 2.1-12.0 | ✔ |
| XML PARSE 文 (XML PARSE statement) `lrpdfc48` | HRLHLHPDFC0F | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/lrpdfc48.ebnf) 2.1-4.0 | ✔ |
| 見出し部 - 一般説明 (identification division - 一般説明) `lrpdf104` | HRLHLHPDFX01 | [@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-B2F1DD02-CA55-4E54-A65D-7F85D03B6F2B@3.0-4.0.ebnf) 2.1-4.0 | ✔ (known: 2) |
| プログラム名段落 (PROGRAM-ID paragraph) `lrpdf105` | HRLHLHPDFX02 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFX05IMG.ebnf) 2.1-12.0 | ✔ |
| プログラム名段落 (PROGRAM-ID paragraph) `lrpdf106` | HRLHLHPDFX02 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFX06IMG.ebnf) 2.1-11.0 | ✔ |
| プログラム名段落 (PROGRAM-ID paragraph) `lrpdf108` | HRLHLHPDFX02 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFX08IMG.ebnf) 2.1-12.0 | ✔ |
| プログラム名段落 (PROGRAM-ID paragraph) `lrpdf120` | HRLHLHPDFX02 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFX20IMG.ebnf) 2.1-12.0 | ✔ |
| クラス名段落 (クラス名 paragraph) `lrpdfx03` | HRLHLHPDFX03 | [@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/CLASSIDID2010IMG@3.0-4.0.ebnf) 2.1-4.0 | ✔ |
| ファクトリ段落 (ファクトリ paragraph) `lrpdfx12` | HRLHLHPDFX04 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFX12IMG.ebnf) 2.1-12.0 | ✔ (known: 1) |
| メソッド名段落 (METHOD-ID paragraph) `lrpdf109` | HRLHLHPDFX06 | [@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-AFDE1C5D-DCFC-4210-A4D1-31C53A3474BD@3.0-4.0.ebnf) 2.1-4.0 | ✔ |
| 翻訳日付段落 (DATE-COMPILED paragraph) `lrpdf107` | HRLHLHPDFX09 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFX07IMG.ebnf) 2.1-12.0 | ✔ |
| PERFORM 文 (PERFORM statement) `GUID-F6C97724-2D0B-4454-8F19-46F633863CE4` | GUID-A20DC585-B6AE-47FF-9F36-E6864B6F19D2 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-F6C97724-2D0B-4454-8F19-46F633863CE4.ebnf) 2.1-4.0 | ✔ (known: 51) |
| PERFORM 文 (PERFORM statement) `GUID-C3B69CFA-4940-40E8-8039-834A2B767AAA` | GUID-FF194F09-5D0D-4AC3-BF72-1550018197C4 | [@4.0-5.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-1C3D56C7-59CB-41A6-9335-69B1A7C964D0@4.0-5.0.ebnf) 4.0-5.0 | ✔ |
| PERFORM 文 (PERFORM statement) `GUID-D82F2E72-B87A-4636-BE3C-C3514DF6114E` | GUID-FF194F09-5D0D-4AC3-BF72-1550018197C4 | [@4.0-5.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-77BEC52C-017B-4C27-BAFB-F13709B9ACD3@4.0-5.0.ebnf) 4.0-5.0 | ✔ (known: 24) |
| ファイル管理記述項 (file control entry) `HRLHLHPDF206IMG` | HRLHLHPDF209 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF206IMG.ebnf) 6.0-12.0<br>[@3.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF206IMG@3.0.ebnf) 2.1-3.0<br>[@4.0-5.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF206IMG@4.0-5.0.ebnf) 4.0-5.0 | ✔ (known: 80) |
| ファイル管理記述項 (file control entry) `HRLHLHPDF208IMG` | HRLHLHPDF209 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF208IMG.ebnf) 6.0-12.0<br>[@3.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF208IMG@3.0.ebnf) 2.1-3.0<br>[@4.0-5.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF208IMG@4.0-5.0.ebnf) 4.0-5.0 | ✔ (known: 96) |
| ファイル管理記述項 (file control entry) `HRLHLHPDF209IMG` | HRLHLHPDF209 | [@4.0-5.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-7691A938-367F-4C32-BBA3-3F6D499895E6@4.0-5.0.ebnf) 4.0-5.0 | ✔ (known: 53) |
| ファイル管理記述項 (file control entry) `HRLHLHPDF210IMG` | HRLHLHPDF209 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF210IMG.ebnf) 2.1-12.0 | ✔ (known: 18) |
| PICTURE 句 (PICTURE clause) `HRLHLHPDF324IMG` | HRLHLHPDF40G | [@3.0-5.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-9DDB723C-1BD1-4398-B20F-C01120D41F39@3.0-5.0.ebnf) 2.1-5.0 | ✔ |
| USAGE 句 (USAGE clause) `GUID-BA7A2ACD-9D9A-41D5-8D26-8BF8A762BF75` | HRLHLHPDF40Q | [@4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-2A637728-1E7B-4C7F-8292-EC3D462A569B@4.0.ebnf) 4.0 | ✔ (known: 10) |
| SET 文 (SET statement) `HRLHLHPDFC09IMG` | HRLHLHPDFC03 | [@4.0-5.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-5A2A8882-BBCA-4B26-95F7-285F41B4B45B@4.0-5.0.ebnf) 4.0-5.0 | ✔ (known: 4) |
| SET 文 (SET statement) `HRLHLHPDFC55IMG` | HRLHLHPDFC03 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDFC55IMG.ebnf) 4.0-6.0 | ✔ (before: accepted) |
| ファイル管理記述項 (file control entry) `HRLHLHPDF206IMG` | HRLHLHPDF209 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF206IMG.ebnf) 6.0-12.0<br>[@3.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF206IMG@3.0.ebnf) 2.1-3.0<br>[@4.0-5.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF206IMG@4.0-5.0.ebnf) 4.0-5.0 | – image not to be had |
| ファイル管理記述項 (file control entry) `HRLHLHPDF208IMG` | HRLHLHPDF209 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF208IMG.ebnf) 6.0-12.0<br>[@3.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF208IMG@3.0.ebnf) 2.1-3.0<br>[@4.0-5.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF208IMG@4.0-5.0.ebnf) 4.0-5.0 | – image not to be had |
| ファイル管理記述項 (file control entry) `HRLHLHPDF209IMG` | HRLHLHPDF209 | [@4.0-5.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-7691A938-367F-4C32-BBA3-3F6D499895E6@4.0-5.0.ebnf) 4.0-5.0 | – image not to be had |
| ファイル管理記述項 (file control entry) `HRLHLHPDF210IMG` | HRLHLHPDF209 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF210IMG.ebnf) 2.1-12.0 | – image not to be had |
| 概要 (overview) `GUID-CDE1F36E-63BA-4DC2-BACC-0E5B3E0EA264` | HRLHLHPDF301 | [@5.0-7.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF330IMG@5.0-7.0.ebnf) 5.0-7.0 | ✔ (known: 19) |
| ファイル記述項の骨組み (file description entry skeleton) `HRLHLHPDF301IMG` | HRLHLHPDF401 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF301IMG.ebnf) 5.0-12.0<br>[@3.0-4.0](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF301IMG@3.0-4.0.ebnf) 2.1-4.0 | ✔ (known: 36) |
| IF 文 (IF statement) `lrpdf915` | HRLHLHPDF90A | [@3.0-5.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-49AC93D0-D118-4AEB-9DB4-7B56C4CE0A4A@3.0-5.0.ebnf) 2.1-5.0 | – image not to be had |
| RAISE 文 (RAISE statement) `lrpdfb17` | HRLHLHPDFB02 | [@3.0-5.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-6503CD8F-C9CD-4F5F-9E7B-BB126E480431@3.0-5.0.ebnf) 2.1-5.0 | – image not to be had |
| UNSTRING 文 (UNSTRING statement) `GUID-A38A015F-2926-4531-A742-65C8AF4850D9` | HRLHLHPDFC0B | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/unstring-LR_GUID-A38A015F-2926-4531-A742-65C8AF4850D9.ebnf) 5.0-12.0 | ✔ |
| DISPLAY (ACUCOBOL-GT ウィンドウ構文) (DISPLAY (ACUCOBOL-GT ウィンドウ構 statement)) `BKUIUIWNSY01IMG` | BKUIUIWNSYS003F003 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/BKUIUIWNSY01IMG.ebnf) 2.2U1-11.0 | ✔ (before: accepted) |
| DISPLAY (ACUCOBOL-GT ウィンドウ構文) (DISPLAY (ACUCOBOL-GT ウィンドウ構 statement)) `BKUIUIWNSY02IMG` | BKUIUIWNSYS003F003 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/BKUIUIWNSY02IMG.ebnf) 2.2U1-11.0 | ✔ (before: accepted) |
| DISPLAY (ACUCOBOL-GT ウィンドウ構文) (DISPLAY (ACUCOBOL-GT ウィンドウ構 statement)) `BKUIUIWNSY03IMG` | BKUIUIWNSYS003F003 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/BKUIUIWNSY03IMG.ebnf) 2.2U1-11.0 | ✔ (before: accepted) |
| CCSID 変換テーブルをインストールするには `about:blank` | GUID-3D49EFA4-7558-435F-AD22-0FDC49447B84 | – | – image not to be had |
| CCSID 変換テーブルをインストールするには `javascript:var d=document.open();d.domain='` | GUID-3D49EFA4-7558-435F-AD22-0FDC49447B84 | – | – image not to be had |
| 実行式 (実行 expression) `GUID-507DB86F-6B40-48CF-93F9-C3DE678C880F` | GUID-7241BE36-7E23-4830-8327-4D1C837911A0 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-507DB86F-6B40-48CF-93F9-C3DE678C880F.ebnf) 9.0 11.0 12.0 | ✔ (before: flagged) |
| 実行式 (実行 expression) `GUID-D8820FEE-516E-44C4-B4D1-DDBD3D9E369A` | GUID-7241BE36-7E23-4830-8327-4D1C837911A0 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-D8820FEE-516E-44C4-B4D1-DDBD3D9E369A.ebnf) 9.0 11.0 12.0 | ✔ (before: flagged) |
| CONTENT-OF `GUID-1DA1E20E-DD2B-4F2A-9E98-70F407B13D7F` | GUID-75E60AA5-0E77-41BC-BC16-553D58AFAB26 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-1DA1E20E-DD2B-4F2A-9E98-70F407B13D7F.ebnf) 9.0 11.0 12.0 | ✔ (before: flagged) |
| PERFORM 文 (JVM COBOL) (PERFORM statement (JVM COBOL)) `GUID-0A827FF0-2AF0-49C4-94FF-2F4F5A6BC94B` | GUID-A20DC585-B6AE-47FF-9F36-E6864B6F19D2 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-0A827FF0-2AF0-49C4-94FF-2F4F5A6BC94B.ebnf) 9.0 12.0 | ✔ (known: 15, before: accepted) |
| 利用者定義関数の構成 (利用者定義 function の構成) `GUID-B6ABC36A-2731-49BB-B371-4393DFD6DB61` | GUID-B07F0C41-9DED-413E-9589-C8491167AB4E | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-B6ABC36A-2731-49BB-B371-4393DFD6DB61.ebnf) 9.0 11.0 12.0 | ✔ (known: 8, before: accepted) |
| PERFORM 文 (COBOL) (PERFORM statement (COBOL)) `GUID-BDFEB990-447D-4E03-B93A-CE5A1A5923FB` | GUID-FF194F09-5D0D-4AC3-BF72-1550018197C4 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-BDFEB990-447D-4E03-B93A-CE5A1A5923FB.ebnf) 9.0 11.0 12.0 | ✔ (known: 9, before: flagged) |
| 修飾 (qualification) `GUID-BAC342D0-673B-4775-BD5D-1BE9DB681975` | HRLHLHCLANU045F001 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-BAC342D0-673B-4775-BD5D-1BE9DB681975.ebnf) 9.0 11.0 12.0 | ✔ (before: accepted) |
| 修飾 (qualification) `GUID-CC7AE3C9-9CBB-40FB-A43E-F68A84CAC505` | HRLHLHCLANU045F001 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-CC7AE3C9-9CBB-40FB-A43E-F68A84CAC505.ebnf) 9.0<br>[@12.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-CC7AE3C9-9CBB-40FB-A43E-F68A84CAC505@12.0.ebnf) 12.0 | ✔ (known: 6, before: flagged) |
| 一意名 (identifier) `GUID-9065B63C-5B3F-4924-97BC-BD3DC32F258E` | HRLHLHCLANU045F006 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-9065B63C-5B3F-4924-97BC-BD3DC32F258E.ebnf) 9.0 11.0 12.0 | ✔ (known: 1, before: accepted) |
| 手続き部の概要 (procedure division, overview) `GUID-B01D26E1-C27D-4DA0-AA34-A666EA83B0F0` | HRLHLHPDF601 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-B01D26E1-C27D-4DA0-AA34-A666EA83B0F0.ebnf) 9.0 11.0 12.0 | ✔ (known: 12, before: accepted) |
| 手続き部の概要 (procedure division, overview) `GUID-C79668E3-B8AE-4CCC-B5E1-4065D18B81BB` | HRLHLHPDF601 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-C79668E3-B8AE-4CCC-B5E1-4065D18B81BB.ebnf) 9.0 11.0 12.0 | ✔ (before: flagged) |
| CALL 文 (COBOL) (CALL statement (COBOL)) `GUID-8D42DDC0-8997-4F3B-9538-7FF5D4E040F0` | HRLHLHPDF804 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-8D42DDC0-8997-4F3B-9538-7FF5D4E040F0.ebnf) 9.0<br>[@12.0](../../../crates/cobaltite-parser/tests/diagrams/mf/GUID-8D42DDC0-8997-4F3B-9538-7FF5D4E040F0@12.0.ebnf) 11.0 12.0 | ✔ (known: 76, before: accepted) |
| Micro Focus Visual COBOL 4.0 for Eclipse `GUID-A461C9A2-AB73-498F-9EC3-7C07C77680D3` | GUID-8D6B7358-AC35-4DAF-A445-607D8D97EBB2 | – | – not syntax |
| ユーザー キー リストおよび Adis キー リストの両方でのキーの定義 `GUID-1BC55C38-70C5-4673-A6BA-8496B90FCEF5` | BKCICIADISS053 | – | – image not to be had |
| プリンター順編成ファイル構造 `HRFLRHFILE02IMG` | HRFLRHFILE02 | – | – not syntax |
| 固定長形式のレコード順編成ファイル (固定長形 expression のレコード順編成ファイル) `HRFLRHFILE03IMG` | HRFLRHFILE03 | – | – not syntax |
| 固定長形式の相対ファイル (固定長形 expression の相対ファイル) `HRFLRHFILE04IMG` | HRFLRHFILE04 | – | – not syntax |
| 可変長形式のレコード順編成ファイル (可変長形 expression のレコード順編成ファイル) `HRFLRHFILE05IMG` | HRFLRHFILE07 | – | – not syntax |
| 可変長形式の相対構造 (可変長形 expression の相対構造) `HRFLRHFILE06IMG` | HRFLRHFILE08 | – | – not syntax |
| Micro Focus Documentation `mf-toc.html` | idx | – | – not syntax |
| XML 構文 - COUNT IN 句 / 形式 (XML 構 statement - COUNT IN clause / 形 expression) `lhxmls03` | HRLHLHXMLS03 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHXMLS03IMG.ebnf) 2.1-12.0 | ✔ |
| XML 構文 - IDENTIFIED BY 句 (XML 構 statement - IDENTIFIED BY clause) `lhxmls04` | HRLHLHXMLS04 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHXMLS04IMG.ebnf) 2.1-12.0 | ✔ |
| XML 構文 - NAMESPACE 句 / 形式 (XML 構 statement - NAMESPACE clause / 形 expression) `lhxmls05` | HRLHLHXMLS05 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHXMLS05IMG.ebnf) 2.1-12.0 | ✔ |
| XML 構文 - PROCESSING INSTRUCTION 句 / 形式 (XML 構 statement - PROCESSING INSTRUCTION clause / 形 expression) `lhxmls06` | HRLHLHXMLS06 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHXMLS06IMG.ebnf) 2.1-12.0 | ✔ |
| XML 構文 - CLOSE 文 / 形式 (XML 構 statement - CLOSE statement / 形 expression) `lhxmls07` | HRLHLHXMLS07 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHXMLS07IMG.ebnf) 2.1-12.0 | ✔ |
| XML 構文 - DELETE 文 / 形式 (XML 構 statement - DELETE statement / 形 expression) `lhxmls08` | HRLHLHXMLS08 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHXMLS08IMG.ebnf) 2.1-12.0 | ✔ |
| XML 構文 - READ 文 / 形式 (XML 構 statement - READ statement / 形 expression) `lhxmls10` | HRLHLHXMLS10 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHXMLS10IMG.ebnf) 2.1-12.0 | ✔ |
| XML 構文 - REWRITE 文 / 形式 (XML 構 statement - REWRITE statement / 形 expression) `lhxmls11` | HRLHLHXMLS11 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHXMLS11IMG.ebnf) 2.1-12.0 | ✔ |
| XML 構文 - START 文 / 形式 (XML 構 statement - START statement / 形 expression) `lhxmls12` | HRLHLHXMLS12 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHXMLS12IMG.ebnf) 2.1-12.0 | ✔ |
| $IF 文 ($IF statement) `lrcomp23` | HRLHLHCOMP0N | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHCOMP23IMG.ebnf) 2.1-12.0 | ✔ |
| $DISPLAY 文 ($DISPLAY statement) `lrcomp24` | HRLHLHCOMP0K | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHCOMP24IMG.ebnf) 2.1-12.0 | ✔ |
| VALUE OF LABEL 句 (RM/COBOL) (VALUE OF LABEL clause (RM/COBOL)) `HRLHLHDRMF03IMG` | HRLHLHDRMF01U906 | [spec](../../../crates/cobaltite-parser/tests/diagrams/mf/HRLHLHDRMF03IMG.ebnf) 2.1-2.2U2 | ✔ (known: 2, FLAG not checked) |

Made by the test `syntax_diagram_overview_is_current` of `crates/cobaltite-parser/tests/diagrams.rs`; do not edit it by hand: `COBALTITE_WRITE_OVERVIEW=1 cargo test -p cobaltite-parser --test diagrams syntax_diagram_overview`.
