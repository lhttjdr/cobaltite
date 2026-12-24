# Syntax diagrams: OpenESQL

65 of 65 diagrams of the newest version are transcribed, in 87 specifications (`crates/cobaltite-parser/tests/diagrams/openesql/`). Versions: 2.1, 2.2, 2.3, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0.

The column "Strict mode": ✔ checked by the test; `known:` the number of sentences which the grammar does otherwise on purpose, each with its reason in the spec; `before:` what the levels before the first version of the diagram do with its syntax; ✘ not transcribed; – no syntax to check. The versions are those of each specification file.

Parts:

- `enterprise-developer`: OpenESQL, the statements of 埋め込み SQL 文 which Enterprise Developer has and Visual COBOL 11.0 does not (Visual COBOL 12.0 has its English pages) (3/3)
- `others`: OpenESQL, the statements of 埋め込み SQL 文 (HRDBRHESQL25) of Visual COBOL 11.0 whose pages are not HRDBRHESQL pages (12/12)
- `statements`: OpenESQL, the embedded SQL statements of Visual COBOL 11.0 (HRDBRHESQL pages), railroad diagrams drawn as text (50/50)

## `enterprise-developer`

OpenESQL, the statements of 埋め込み SQL 文 which Enterprise Developer has and Visual COBOL 11.0 does not (Visual COBOL 12.0 has its English pages)

3 of 3 transcribed.

| Diagram | Page | Specification and versions | Strict mode |
| --- | --- | --- | --- |
| CALL, format 2 `HRDBRHESQL04b` | HRDBRHESQL04 | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL04b.ebnf) 7.0-10.0 12.0 | ✔ (known: 1) |
| ALLOCATE CURSOR `GUID-9AF327F1-C887-4456-A51B-1D8A29DCAB41a` | GUID-9AF327F1-C887-4456-A51B-1D8A29DCAB41 | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/GUID-9AF327F1-C887-4456-A51B-1D8A29DCAB41a.ebnf) 2.1-12.0 | ✔ (known: 1) |
| ASSOCIATE LOCATORS `GUID-CD58633C-DE16-46AC-8134-CF747A1AC6A0a` | GUID-CD58633C-DE16-46AC-8134-CF747A1AC6A0 | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/GUID-CD58633C-DE16-46AC-8134-CF747A1AC6A0a.ebnf) 2.1-12.0 | ✔ (known: 5) |

## `others`

OpenESQL, the statements of 埋め込み SQL 文 (HRDBRHESQL25) of Visual COBOL 11.0 whose pages are not HRDBRHESQL pages

12 of 12 transcribed.

| Diagram | Page | Specification and versions | Strict mode |
| --- | --- | --- | --- |
| SAVEPOINT `GUID-39A10776-1CF9-498F-8FD0-200901420695a` | GUID-39A10776-1CF9-498F-8FD0-200901420695 | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/GUID-39A10776-1CF9-498F-8FD0-200901420695a.ebnf) 4.0-12.0<br>[@2.2-3.0](../../../crates/cobaltite-parser/tests/diagrams/openesql/GUID-39A10776-1CF9-498F-8FD0-200901420695a@2.2-3.0.ebnf) 2.2-3.0 | ✔ |
| SAVE TRANSACTION `GUID-39A10776-1CF9-498F-8FD0-200901420695b` | GUID-39A10776-1CF9-498F-8FD0-200901420695 | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/GUID-39A10776-1CF9-498F-8FD0-200901420695b.ebnf) 4.0-12.0<br>[@2.2-3.0](../../../crates/cobaltite-parser/tests/diagrams/openesql/GUID-39A10776-1CF9-498F-8FD0-200901420695b@2.2-3.0.ebnf) 2.2-3.0 | ✔ |
| RELEASE [TO] SAVEPOINT `GUID-39A10776-1CF9-498F-8FD0-200901420695c` | GUID-39A10776-1CF9-498F-8FD0-200901420695 | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/GUID-39A10776-1CF9-498F-8FD0-200901420695c.ebnf) 4.0-12.0 | ✔ |
| RESET CONNECTION `GUID-441E95BE-12A2-4563-8E3A-7474D97ED878a` | GUID-441E95BE-12A2-4563-8E3A-7474D97ED878 | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/GUID-441E95BE-12A2-4563-8E3A-7474D97ED878a.ebnf) 2.1-12.0 | ✔ |
| GET DIAGNOSTICS `GUID-4A30C0B6-8820-4221-96E0-53A4B0EA6858a` | GUID-4A30C0B6-8820-4221-96E0-53A4B0EA6858 | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/GUID-4A30C0B6-8820-4221-96E0-53A4B0EA6858a.ebnf) 3.0-12.0<br>[@2.2-2.3](../../../crates/cobaltite-parser/tests/diagrams/openesql/GUID-4A30C0B6-8820-4221-96E0-53A4B0EA6858a@2.2-2.3.ebnf) 2.2-2.3 | ✔ |
| DECLARE STATEMENT `GUID-55F0285A-D7F9-4903-886C-9C3CE3437E41a` | GUID-55F0285A-D7F9-4903-886C-9C3CE3437E41 | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/GUID-55F0285A-D7F9-4903-886C-9C3CE3437E41a.ebnf) 2.3-12.0 | ✔ |
| INTO `GUID-863B35D5-44A9-4E69-BA6B-692BC43028F0a` | GUID-863B35D5-44A9-4E69-BA6B-692BC43028F0 | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/GUID-863B35D5-44A9-4E69-BA6B-692BC43028F0a.ebnf) 2.3-12.0 | ✔ |
| SET host_variable `GUID-AA126AF6-2606-4761-BB75-556E77930D79a` | GUID-AA126AF6-2606-4761-BB75-556E77930D79 | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/GUID-AA126AF6-2606-4761-BB75-556E77930D79a.ebnf) 4.0-12.0<br>[@3.0](../../../crates/cobaltite-parser/tests/diagrams/openesql/GUID-AA126AF6-2606-4761-BB75-556E77930D79a@3.0.ebnf) 3.0 | ✔ |
| GET NEXT RESULT SET `GUID-B5756FC8-94C3-4853-AE01-E970C5D90AB4a` | GUID-B5756FC8-94C3-4853-AE01-E970C5D90AB4 | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/GUID-B5756FC8-94C3-4853-AE01-E970C5D90AB4a.ebnf) 4.0-12.0<br>[@2.1-3.0](../../../crates/cobaltite-parser/tests/diagrams/openesql/GUID-B5756FC8-94C3-4853-AE01-E970C5D90AB4a@2.1-3.0.ebnf) 2.1-3.0 | ✔ |
| SYNCPOINT `GUID-D663F827-68E1-4293-962E-4A5ADD8CFDCCa` | GUID-D663F827-68E1-4293-962E-4A5ADD8CFDCC | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/GUID-D663F827-68E1-4293-962E-4A5ADD8CFDCCa.ebnf) 2.1-12.0 | ✔ |
| PERSIST `BKDBDBESQLS027a` | BKDBDBESQLS027 | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/BKDBDBESQLS027a.ebnf) 4.0-12.0<br>[@2.1-3.0](../../../crates/cobaltite-parser/tests/diagrams/openesql/BKDBDBESQLS027a@2.1-3.0.ebnf) 2.1-3.0 | ✔ |
| SET ERRORMAP `GUID-C41FBEED-1A2A-44FE-88FE-AFED7944B7EEa` | GUID-C41FBEED-1A2A-44FE-88FE-AFED7944B7EE | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/GUID-C41FBEED-1A2A-44FE-88FE-AFED7944B7EEa.ebnf) 7.0-12.0 | ✔ |

## `statements`

OpenESQL, the embedded SQL statements of Visual COBOL 11.0 (HRDBRHESQL pages), railroad diagrams drawn as text

50 of 50 transcribed.

| Diagram | Page | Specification and versions | Strict mode |
| --- | --- | --- | --- |
| BEGIN DECLARE SECTION `HRDBRHESQL02a` | HRDBRHESQL02 | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL02a.ebnf) 2.1-12.0 | ✔ |
| BEGIN TRAN `HRDBRHESQL03a` | HRDBRHESQL03 | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL03a.ebnf) 2.1-12.0 | ✔ |
| BEGIN TRAN `HRDBRHESQL03b` | HRDBRHESQL03 | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL03b.ebnf) 2.1-12.0 | ✔ |
| CALL `HRDBRHESQL04a` | HRDBRHESQL04 | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL04a.ebnf) 2.1-12.0 | ✔ |
| CLOSE `HRDBRHESQL05a` | HRDBRHESQL05 | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL05a.ebnf) 4.0-12.0<br>[@2.1-3.0](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL05a@2.1-3.0.ebnf) 2.1-3.0<br>[@7.0-10.0,12.0](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL05a@7.0-10.0,12.0.ebnf) 7.0-10.0 12.0 | ✔ (known: 1) |
| COMMIT `HRDBRHESQL06a` | HRDBRHESQL06 | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL06a.ebnf) 4.0-12.0<br>[@2.1-3.0](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL06a@2.1-3.0.ebnf) 2.1-3.0 | ✔ |
| CONNECT `HRDBRHESQL07a` | HRDBRHESQL07 | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL07a.ebnf) 2.1-12.0 | ✔ |
| CONNECT `HRDBRHESQL07b` | HRDBRHESQL07 | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL07b.ebnf) 2.1-12.0 | ✔ |
| CONNECT `HRDBRHESQL07c` | HRDBRHESQL07 | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL07c.ebnf) 2.1-12.0 | ✔ |
| CONNECT `HRDBRHESQL07d` | HRDBRHESQL07 | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL07d.ebnf) 2.1-12.0 | ✔ |
| CONNECT `HRDBRHESQL07e` | HRDBRHESQL07 | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL07e.ebnf) 2.1-12.0 | ✔ |
| CONNECT `HRDBRHESQL07f` | HRDBRHESQL07 | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL07f.ebnf) 2.1-12.0 | ✔ |
| DECLARE CURSOR `HRDBRHESQL08a` | HRDBRHESQL08 | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL08a.ebnf) 3.0-12.0<br>[@2.1-3.0,11.0](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL08a@2.1-3.0,11.0.ebnf) 2.1-3.0 11.0<br>[@7.0-10.0,12.0](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL08a@7.0-10.0,12.0.ebnf) 7.0-10.0 12.0 | ✔ (known: 2) |
| DECLARE CURSOR `HRDBRHESQL08b` | HRDBRHESQL08 | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL08b.ebnf) 3.0-12.0 | ✔ |
| DECLARE DATABASE `HRDBRHESQL09a` | HRDBRHESQL09 | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL09a.ebnf) 2.1-12.0 | ✔ |
| DELETE (位置指定) (DELETE (位置 phrase)) `HRDBRHESQL0Aa` | HRDBRHESQL0A | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL0Aa.ebnf) 4.0-12.0<br>[@2.1-3.0](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL0Aa@2.1-3.0.ebnf) 2.1-3.0 | ✔ |
| DELETE (検索) `HRDBRHESQL0Ba` | HRDBRHESQL0B | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL0Ba.ebnf) 4.0-12.0<br>[@2.1-3.0](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL0Ba@2.1-3.0.ebnf) 2.1-3.0 | ✔ |
| DESCRIBE `HRDBRHESQL0Ca` | HRDBRHESQL0C | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL0Ca.ebnf) 2.1-12.0 | ✔ |
| DESCRIBE `HRDBRHESQL0Cb` | HRDBRHESQL0C | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL0Cb.ebnf) 3.0-12.0 | ✔ |
| DISCONNECT `HRDBRHESQL0Da` | HRDBRHESQL0D | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL0Da.ebnf) 2.1-12.0 | ✔ |
| END DECLARE SECTION `HRDBRHESQL0Ea` | HRDBRHESQL0E | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL0Ea.ebnf) 2.1-12.0 | ✔ |
| EXECSP `HRDBRHESQL0Fa` | HRDBRHESQL0F | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL0Fa.ebnf) 2.1-12.0 | ✔ |
| EXECUTE `HRDBRHESQL0Ga` | HRDBRHESQL0G | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL0Ga.ebnf) 2.1-12.0 | ✔ |
| EXECUTE IMMEDIATE `HRDBRHESQL0Ha` | HRDBRHESQL0H | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL0Ha.ebnf) 2.1-12.0 | ✔ |
| FETCH `HRDBRHESQL0Ia` | HRDBRHESQL0I | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL0Ia.ebnf) 4.0-12.0<br>[@2.1-2.3](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL0Ia@2.1-2.3.ebnf) 2.1-2.3<br>[@3.0](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL0Ia@3.0.ebnf) 3.0 | ✔ |
| INCLUDE `HRDBRHESQL0Ja` | HRDBRHESQL0J | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL0Ja.ebnf) 2.1-12.0 | ✔ |
| INSERT `HRDBRHESQL0Ka` | HRDBRHESQL0K | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL0Ka.ebnf) 2.1-12.0 | ✔ |
| OPEN `HRDBRHESQL0La` | HRDBRHESQL0L | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL0La.ebnf) 2.1-12.0 | ✔ |
| PREPARE `HRDBRHESQL0Ma` | HRDBRHESQL0M | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL0Ma.ebnf) 2.1-12.0 | ✔ |
| QUERY ODBC `HRDBRHESQL0Na` | HRDBRHESQL0N | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL0Na.ebnf) 2.1-12.0 | ✔ |
| QUERY ODBC `HRDBRHESQL0Nb` | HRDBRHESQL0N | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL0Nb.ebnf) 2.1-12.0 | ✔ |
| QUERY ODBC `HRDBRHESQL0Nc` | HRDBRHESQL0N | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL0Nc.ebnf) 2.1-12.0 | ✔ |
| QUERY ODBC - 列クエリ (the columns of its result set, no syntax) `HRDBRHESQL0O` | HRDBRHESQL0O | – | – not syntax |
| QUERY ODBC - データ タイプ クエリ (the columns of its result set, no syntax) `HRDBRHESQL0P` | HRDBRHESQL0P | – | – not syntax |
| QUERY ODBC - テーブル クエリ (the columns of its result set, no syntax) `HRDBRHESQL0Q` | HRDBRHESQL0Q | – | – not syntax |
| ROLLBACK `HRDBRHESQL0Ra` | HRDBRHESQL0R | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL0Ra.ebnf) 4.0-12.0<br>[@2.1-2.3](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL0Ra@2.1-2.3.ebnf) 2.1-2.3<br>[@3.0](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL0Ra@3.0.ebnf) 3.0 | ✔ |
| SELECT DISTINCT (DECLARE CURSOR を使用) `HRDBRHESQL0Sa` | HRDBRHESQL0S | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL0Sa.ebnf) 2.1-12.0 | ✔ |
| SELECT INTO `HRDBRHESQL0Ta` | HRDBRHESQL0T | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL0Ta.ebnf) 2.1-12.0 | ✔ (known: 4) |
| SET AUTOCOMMIT `HRDBRHESQL0Ua` | HRDBRHESQL0U | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL0Ua.ebnf) 2.1-12.0 | ✔ |
| SET CONCURRENCY `HRDBRHESQL0Va` | HRDBRHESQL0V | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL0Va.ebnf) 2.1-12.0 | ✔ |
| SET CONNECTION `HRDBRHESQL0Wa` | HRDBRHESQL0W | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL0Wa.ebnf) 2.1-12.0 | ✔ |
| SET OPTION `HRDBRHESQL0Xa` | HRDBRHESQL0X | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL0Xa.ebnf) 3.0-12.0<br>[@2.1-2.3](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL0Xa@2.1-2.3.ebnf) 2.1-2.3 | ✔ |
| SET SCROLLOPTION `HRDBRHESQL0Ya` | HRDBRHESQL0Y | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL0Ya.ebnf) 2.1-12.0 | ✔ |
| SET TRANSACTION ISOLATION `HRDBRHESQL0Za` | HRDBRHESQL0Z | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL0Za.ebnf) 2.1-12.0 | ✔ |
| UPDATE (位置指定) (UPDATE (位置 phrase)) `HRDBRHESQL10a` | HRDBRHESQL10 | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL10a.ebnf) 2.1-12.0 | ✔ |
| UPDATE (検索) `HRDBRHESQL11a` | HRDBRHESQL11 | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL11a.ebnf) 2.1-12.0 | ✔ |
| WHENEVER `HRDBRHESQL12a` | HRDBRHESQL12 | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL12a.ebnf) 2.1-12.0 | ✔ |
| GET HDBC `HRDBRHESQL26a` | HRDBRHESQL26 | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL26a.ebnf) 2.1-12.0 | ✔ |
| GET HENV `HRDBRHESQL27a` | HRDBRHESQL27 | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL27a.ebnf) 2.1-12.0 | ✔ |
| BIND CONNECTION `HRDBRHESQL33a` | HRDBRHESQL33 | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL33a.ebnf) 3.0-12.0<br>[@2.1-2.3,7.0-8.0](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL33a@2.1-2.3,7.0-8.0.ebnf) 2.1-2.3 7.0-8.0 | ✔ (known: 4) |
| GET CONNECTION `HRDBRHESQL3Da` | HRDBRHESQL3D | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL3Da.ebnf) 3.0-12.0<br>[@2.1-2.3,7.0-8.0](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL3Da@2.1-2.3,7.0-8.0.ebnf) 2.1-2.3 7.0-8.0 | ✔ (known: 2) |
| UNBIND CONNECTION `HRDBRHESQL3Ya` | HRDBRHESQL3Y | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL3Ya.ebnf) 3.0-12.0<br>[@2.1-2.3,7.0-8.0](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL3Ya@2.1-2.3,7.0-8.0.ebnf) 2.1-2.3 7.0-8.0 | ✔ (known: 3) |
| SET TRACELEVEL `HRDBRHESQL43a` | HRDBRHESQL43 | [spec](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL43a.ebnf) 6.0-12.0<br>[@2.1-6.0](../../../crates/cobaltite-parser/tests/diagrams/openesql/HRDBRHESQL43a@2.1-6.0.ebnf) 2.1-6.0 | ✔ |

Made by the test `syntax_diagram_overview_is_current` of `crates/cobaltite-parser/tests/diagrams.rs`; do not edit it by hand: `COBALTITE_WRITE_OVERVIEW=1 cargo test -p cobaltite-parser --test diagrams syntax_diagram_overview`.
