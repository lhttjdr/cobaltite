# Board (updated 2027-01-01 12:00)

Entered from docs/todo.md on 2026-12-21: 53 tasks. Priority: AI-for-COBOL goal, then Micro Focus and Pro*COBOL, then the rest.

## Goals

Generated from the task files (estimate_h, progress, actual_min). Ids: T0055–T0099 are created by the other session (根目录Agents文件), T0100 and up by the PM (agreed 2026-12-21 23:50).

| Goal | Tasks | % by estimated hours | Actual h | Remaining h | Expected finish | Note |
| --- | --- | --- | --- | --- | --- | --- |
| High priority | 839/913 merged, 10 active, 15 blocked | 88% of 2029.7 h | 748.3 | 251.6 h | see 进度 | 0 without estimate |
| Medium priority | 169/322 merged, 0 active, 6 blocked | 37% of 601.2 h | 120.3 | 376.0 h | see 进度 | 4 without estimate |
| Low priority | 24/83 merged, 0 active, 5 blocked | 18% of 137.6 h | 8.8 | 112.4 h | see 进度 | 25 without estimate |

## Tasks

| Id | Title | Owner | Priority | State | Progress | Depends |
| --- | --- | --- | --- | --- | --- | --- |
| [T1273](tasks/T1273-record-area-undefined-bytes.md) | WRITE and REWRITE of a record shorter than the area: undefined bytes behind it go into the file without a word |  | high | running | 15% | T1217, T1125 |
| [T1338](tasks/T1338-mf-function-argument-places.md) | MF user functions: arguments from LINKAGE, FILE SECTION, EXTERNAL and GLOBAL items, and groups as parameters and arguments | runtime-engineer | high | running | 30 (study and design of four loops)% | T1144, T1406 |
| [T1340](tasks/T1340-mf-local-storage-without-value.md) | Micro Focus: an item of LOCAL-STORAGE without VALUE is shown as blanks without a word | internal-designer | high | running | 0% | T1228 |
| [T1350](tasks/T1350-mf-index-of-each-activation.md) | Micro Focus: the index of a table in LOCAL-STORAGE or LINKAGE is shared by the activations of a recursive program | internal-designer | high | running | 0% |  |
| [T1351](tasks/T1351-mf-alter-of-each-activation.md) | Micro Focus: ALTER of an outer activation is seen in the inner one of a recursive program | internal-designer | high | running | 0% |  |
| [T1379](tasks/T1379-openesql-null-without-indicator-compiled.md) | OpenESQL: FETCH of a NULL without an indicator: run goes on, a compiled program stops with 'not supported in a compiled program' | procobol-engineer | high | running | 65   # code, tests and docs written; not compiled yet% |  |
| [T1406](tasks/T1406-one-storage-one-answer.md) | One storage, one answer: SAME AREA of Micro Focus and an EXTERNAL record described again are the same storage for every caller | runtime-engineer | high | running | 0% |  |
| [T1407](tasks/T1407-speed-in-the-task.md) | Tool: speed is measured in the task, by instruction counts, not first in the delivery | - | high | running | 0% |  |
| [T1408](tasks/T1408-cases-md-shorter.md) | Docs: cases.md as about 120 questions grouped by dimension | - | high | running | 0% |  |
| [T1328](tasks/T1328-set-address-returning-and-method-parameter.md) | SET ADDRESS OF an item whose storage is a RETURNING item or a parameter of a method | runtime-engineer | high | review | 85   # S1 code submitted; review and unit test left% | T1140 |
| [T0955](tasks/T0955-points-settled-by-examples.md) | Pro*COBOL and OpenESQL - points which the vendors' examples settle or narrow | procobol-engineer | high | blocked | 20% | T0951, T0911 |
| [T1139](tasks/T1139-storage-given-away.md) | Lint and graph follow storage given away (CALL, PERFORM, INVOKE, ADDRESS OF) exactly | runtime-engineer | high | blocked | 32% | T1017, T1268 |
| [T1181](tasks/T1181-hitachi-rest.md) | Hitachi execution: 9 slices after T1251 (arithmetic, lines, COMP, CALL, BY VALUE, line sequential, ACCEPT/DATE, SORT/MERGE, strings) |  | high | blocked | 5% | T0614, T1251 |
| [T1184](tasks/T1184-kept-address-read.md) | IBM: a kept address stops at the READ which leaves bytes undefined; a recursive caller shows them in silence |  | high | blocked | 100% | T1125, T1232 |
| [T1262](tasks/T1262-dat001-behind-table.md) | check tells DAT001 falsely for a table whose bytes an item behind it shows after the count changes (ODOSLIDE, IBM) |  | high | blocked | 58% | T1187 |
| [T1272](tasks/T1272-trunc-acu-implicit-moves.md) | TRUNC"ACU" and HOST-NUMMOVE do not reach the implicit moves of INITIALIZE REPLACING, UNSTRING INTO, PERFORM VARYING FROM, ACCEPT FROM DATE |  | high | blocked | 45% | T1254 |
| [T1314](tasks/T1314-yes-rows-without-a-test.md) | Case rows which say yes for a way that no test drives | - | high | blocked | 85% | T1304 |
| [T1317](tasks/T1317-mf-record-contains-constant.md) | Micro Focus: RECORD CONTAINS with a level 78 constant gives the file variable length | runtime-engineer | high | blocked | 80% |  |
| [T1320](tasks/T1320-mf-constants-in-other-clauses.md) | Micro Focus: a constant-name refused in LINAGE, report numbers, BY VALUE SIZE and section numbers | - | high | blocked | 0% | T1317 |
| [T1321](tasks/T1321-ibm-recursive-linkage-address.md) | IBM RECURSIVE program keeps a LINKAGE address at its next CALL | - | high | blocked | 0% | T1135 |
| [T1332](tasks/T1332-windows-run-in-parts.md) | The Windows run on GitHub gets through: tests shared out over several jobs | - | high | blocked | 0% |  |
| [T1374](tasks/T1374-mf-same-file-twice-unix.md) | Micro Focus on UNIX: one file open under two SELECTs, URR048 (page mgrunt) | - | high | blocked | 0% | T1282 |
| [T1390](tasks/T1390-mf-procedure-division-on-line.md) | Micro Focus: PROCEDURE DIVISION behind PROGRAM-ID (or REPLACE behind AUTHOR) on one line: the program runs, does nothing and says nothing | runtime-engineer | high | blocked | 0% | T1323, T1306 |
| [T1395](tasks/T1395-graph-id-of-program-with-missing-books.md) | Graph: the id of a program changes when a COPY and then an INCLUDE between two programs are missing (program:PROGRAM/PB) |  | high | blocked | 0% | T1306, T1390 |
| [T1397](tasks/T1397-mf-section-as-function-order.md) | Micro Focus: a section used as a function which changes an item beside it gives a value by the order, without a word | - | high | blocked | 0% | T1339 |
| [T0466](tasks/T0466-cobol2002-national.md) | COBOL2002 national space, EUC PIC N, DYNAMIC LENGTH execution | runtime-engineer | high | todo | 0% | claims: |
| [T0874](tasks/T0874-docs-reorganised.md) | Docs reorganised - user docs apart from design and evidence, long pages split, the long paragraphs broken up | docs-writer | high | todo | 0% | T0717, T0718, T0873 |
| [T1048](tasks/T1048-mf-user-functions-c.md) | Micro Focus user functions, part c: prototypes, functions in other sources, AS in REPOSITORY, OPTIONAL and OMITTED | runtime-engineer | high | todo | 0% | T1352 |
| [T1185](tasks/T1185-short-record-one-length.md) | IBM: the rest after a shorter record of a file with one length is undefined too |  | high | todo | 0% | T1184 |
| [T1186](tasks/T1186-area-after-failed-read.md) | The record area after a failed READ (IBM, Micro Focus) |  | high | todo | 0% | T1184, T1197 |
| [T1198](tasks/T1198-mf-screen-places.md) | Micro Focus screens: a field behind the last line, CURSOR in no field, $SET RM and XOPEN |  | high | todo | 0% | T1197 |
| [T1207](tasks/T1207-mqi-known-bytes.md) | MQI: only the bytes a CALL names must be known |  | high | merge-queue | 100% | T1141 |
| [T1228](tasks/T1228-marks-lost.md) | Marks of undefined bytes are lost: CANCEL forgets all of them; RETURNING after ON EXCEPTION or ACCEPT ... FROM ENVIRONMENT (Micro Focus) |  | high | merge-queue | 100% | T0048 |
| [T1232](tasks/T1232-java-call-reach.md) | Java: a CALL uses the bytes of its arguments, and the rest of the record only as far as the program called reaches | java-engineer | high | merge-queue | 100% | T0048 |
| [T1263](tasks/T1263-return-several-lengths.md) | RETURN from an SD with several record lengths gives undefined bytes (892739616, status 0): IBM, Micro Focus with HOSTFD |  | high | todo | 0% | T1228,T1230 |
| [T1282](tasks/T1282-mf-retrylock-by-statement.md) | RETRYLOCK by statement (cut out of T1195) |  | high | merge-queue | 100% | T1195 |
| [T1285](tasks/T1285-graph-read-file-flags-128.md) | Graph: CBL_READ_FILE with the literal flags 128 does not write the buffer |  | high | merge-queue | 100% | T1269, T1236 |
| [T1288](tasks/T1288-uar-exact-functions-39-digits.md) | Exact functions over 39 digits (UAR012 follow-up D9) | runtime-engineer | high | todo | 0% | T1155 |
| [T1292](tasks/T1292-mf-function-id-evaluate-receivers.md) | MF user functions: EVALUATE and MOVE/arithmetic receivers (T1144 slices 5+6) | - | high | todo | 0% | T1144 |
| [T1293](tasks/T1293-mf-function-id-evaluate-points.md) | MF user functions: EVALUATE subject frequency and matching WHEN objects (row 287 point) | - | high | todo | 0% | T1144 |
| [T1294](tasks/T1294-mf-function-id-java.md) | MF user functions in Java: recursion and function calls | - | high | todo | 0% | T1352 |
| [T1295](tasks/T1295-java-longer-parameter-area.md) | Java: a longer parameter of a called program (Area beyond its storage, beyond_parameter words) | - | high | todo | 0% | T1232 |
| [T1297](tasks/T1297-pm-service.md) | PM service like Jira: screens and API (tools/pm) | general-purpose (design) | high | doing | 75% |  |
| [T1306](tasks/T1306-graph-sql-include.md) | Graph: EXEC SQL INCLUDE makes no Copybook node and no COPIES edge | runtime-engineer | high | merge-queue | 100% | T1213, T1178, T1316 |
| [T1312](tasks/T1312-java-checks-defects.md) | Java: defects found by the checks probe of T1125 (wrong results without a word) | - | high | todo | 0% | T1125 |
| [T1313](tasks/T1313-find-copybooks-inclusions.md) | find copybooks and find copies lose inclusions | - | high | todo | 0% | T1306 |
| [T1324](tasks/T1324-java-replace-writes-statement-twice.md) | Java refuses a statement which REPLACE writes twice | - | high | todo | 0% | T1316 |
| [T1325](tasks/T1325-java-mf-method-address-of-own-item.md) | Java: the class of a Micro Focus method which uses the address of an item of its own does not compile | - | high | todo | 0% | T1140 |
| [T1330](tasks/T1330-java-display-lost-on-full-device.md) | Java loses DISPLAY output on a full device without a word and ends with the program's own status | - | high | todo | 0% | T1279 |
| [T1339](tasks/T1339-mf-function-computes-only-beside.md) | MF user functions: a function which only computes, beside operands, receivers and other functions | runtime-engineer | high | merge-queue | 100% | T1144 |
| [T1341](tasks/T1341-mf-function-part-of-parameter.md) | MF user functions: P (1:N), a longer redefinition and an unchecked table on a parameter; two parameters with one storage | - | high | todo | 0% | T1144 |
| [T1342](tasks/T1342-mf-function-with-sort-test-coverage.md) | MF user functions: in a program with SORT, in DECLARATIVES, in cobaltite test and with coverage | - | high | todo | 0% | T1144 |
| [T1343](tasks/T1343-mf-function-any-length.md) | MF user functions: a parameter with ANY LENGTH | - | high | todo | 0% | T1144 |
| [T1344](tasks/T1344-mf-function-local-storage.md) | MF user functions: a function with a LOCAL-STORAGE SECTION, not recursive | - | high | todo | 0% | T1144, T1340 |
| [T1345](tasks/T1345-mf-function-in-string-inspect-write.md) | MF user functions: as sender in STRING, UNSTRING, INSPECT and WRITE, REWRITE, RELEASE FROM | - | high | todo | 0% | T1144 |
| [T1346](tasks/T1346-mf-function-receiver-afterwards.md) | MF user functions: the receiver takes its value and place after the function; ON SIZE ERROR | - | high | todo | 0% | T1144, T1339 |
| [T1347](tasks/T1347-mf-function-graph-lint.md) | MF user functions: call edges, data flow, find callers and lint | - | high | todo | 0% | T1144, T1268 |
| [T1348](tasks/T1348-mf-function-in-argument.md) | MF user functions: functions in arguments, from left to right | - | high | todo | 0% | T1144, T1339 |
| [T1349](tasks/T1349-mf-function-in-subscript.md) | MF user functions: in a subscript, a reference modifier and an argument of an intrinsic function | - | high | todo | 0% | T1144 |
| [T1352](tasks/T1352-mf-function-recursion.md) | MF user functions: recursion, in run and compiled programs | - | high | todo | 0% | T1339, T1344, T1350, T1351 |
| [T1353](tasks/T1353-mf-function-part-and-by-value.md) | MF user functions: a part as argument, more arguments than parameters, BY VALUE | - | high | todo | 0% | T1144, T1338 |
| [T1354](tasks/T1354-mf-function-files-external.md) | MF user functions: files and EXTERNAL items in a function | - | high | todo | 0% | T1144, T1339 |
| [T1366](tasks/T1366-mf-move-object-reference.md) | Micro Focus: MOVE of an object reference | - | high | todo | 0% | T1309 |
| [T1368](tasks/T1368-mf-moves-unstring-screen-to.md) | Micro Focus: UNSTRING INTO and screen TO move with the rules of MOVE (HOST-NUMMOVE and the like) | - | high | todo | 0% | T1272 |
| [T1383](tasks/T1383-mf-methods-address-as-programs.md) | Micro Focus methods: SET ADDRESS OF and redefined parameters follow the rules of programs (S2 of T1328) | - | high | todo | 0% | T1328, T1135 |
| [T1391](tasks/T1391-mf-chain-using-longer-redefinition.md) | Micro Focus: CHAIN USING into a numeric parameter that a longer record redefines writes the value over the whole longer record | runtime-engineer | high | merge-queue | 0% | T1369 |
| [T1393](tasks/T1393-names-of-programs-by-case-in-search.md) | Micro Focus CASE: find, export, SCP003, SCP004 and the search of the language server still take names of programs in any letters |  | high | planned | 0% | T1150, T1286 |
| [T1398](tasks/T1398-openesql-null-select-into-and-call.md) | OpenESQL: a NULL without an indicator in SELECT INTO and CALL is refused in all three ways with misleading words | - | high | planned | 0% | T1379 |
| [T1399](tasks/T1399-mf-section-as-function-operands.md) | Micro Focus 9.0: a section used as a function beside items it changes: order in one expression and in MOVE | - | high | planned | 0% | T1339, T1397 |
| [T1400](tasks/T1400-mf-section-as-function-until-search.md) | Micro Focus 9.0: sections used as functions in UNTIL, SEARCH and EVALUATE | - | high | planned | 0% | T1397 |
| [T1402](tasks/T1402-mf-9-0-runs-without-rules.md) | Micro Focus 9.0 (and 8.0, 10.0): run, compile, java and layout work without --rules MF | runtime-engineer | high | merge-queue | 0% |  |
| [T1403](tasks/T1403-guide-from-2-3-to-9-0.md) | Guide: a program of Micro Focus 2.3 Update 2 moves to 9.0: what is different | - | high | planned | 0% | T1402 |
| [T1404](tasks/T1404-mf-9-0-reserved-words-and-assign.md) | Micro Focus 9.0: new reserved words as names, and ASSIGN TO a word declared nowhere | - | high | planned | 0% | T1402 |
| [T1405](tasks/T1405-mf-9-0-smaller-gaps.md) | Micro Focus 9.0: ARITH, UUID4, CONTENT-OF, DECLARE with typedef and OCCURS, a comma without a space, CBL_STRING_CONVERT, CBL_GET_ERROR_INFO, reasons for bare refusals | - | high | planned | 0% | T1402 |
| [T0001](tasks/done/T0001-docs-resolved-to-docs.md) | Move resolved todo.md content into the docs | docs-writer | high | merged | 100% |  |
| [T0006](tasks/done/T0006-pcw-classlib-run.md) | Execute the 76 Personal COBOL 1.1 class library sources | runtime-engineer | high | merged | 60% |  |
| [T0023](tasks/done/T0023-calls-null-argument.md) | CALL ... USING NULL without BY VALUE: which dialects, what is passed | procobol-engineer | high | merged | 100% |  |
| [T0032](tasks/done/T0032-mf-adis-checks.md) | Micro Focus screen: remaining checks against Adis | runtime-engineer | high | merged | 100% |  |
| [T0033](tasks/done/T0033-mf-manuals-download.md) | Finish the old Micro Focus manuals download; search them for run-time rules | manual-researcher | high | merged | 100% |  |
| [T0036](tasks/done/T0036-mf-syntax-coverage-cells.md) | MF: Syntax ✔ from the coverage of the diagram specs | grammar-engineer | high | merged | 100% | T0037 |
| [T0037](tasks/done/T0037-mf-2x-partial.md) | MF Enterprise Developer 2.1–2.3: make the strict-mode specs full | grammar-engineer | high | merged | 50% |  |
| [T0048](tasks/done/T0048-ibm-record-area-rest.md) | IBM: rest of the record area through pointers, and after a failed READ | runtime-engineer | high | merged | 90% |  |
| [T0054](tasks/done/T0054-cics-gaps-research.md) | CICS ED 11.0 gaps: behaviour pages for SYSID, RBA/XRBA, TOKEN, SET of SEND MAP, container conversion | manual-researcher | high | merged | 100% |  |
| [T0058](tasks/done/T0058-cics-sysid-rba.md) | CICS: SYSIDERR for systems not described; WRITE with RBA/XRBA | runtime-engineer | high | merged | 100% | T0054 |
| [T0059](tasks/done/T0059-cics-token.md) | CICS: TOKEN of READNEXT/READPREV and the rls flag | runtime-engineer | high | merged | 100% | T0058 |
| [T0060](tasks/done/T0060-cics-function-shipping.md) | CICS: function shipping to described systems (SYSID listed) | runtime-engineer | high | merged | 100% | T0059 |
| [T0061](tasks/done/T0061-cics-container-conversion.md) | CICS: container data conversion, the parts that need no tables | runtime-engineer | high | merged | 100% | T0059 |
| [T0063](tasks/done/T0063-openesql-odbc.md) | OpenESQL: run EXEC SQL against databases through ODBC | manual-researcher | high | merged | 100% |  |
| [T0066](tasks/done/T0066-opentp1.md) | OpenTP1 of Hitachi: execute its CALL services | manual-researcher | high | merged | 100% |  |
| [T0068](tasks/done/T0068-tsql.md) | T-SQL: an interpreter for the procedures COBOL calls through OpenESQL | manual-researcher | high | merged | 100% | T0063 |
| [T0069](tasks/done/T0069-procobol-comp5-format.md) | Pro*COBOL options COMP5 and FORMAT: accept or refuse | manual-researcher | high | merged | 100% |  |
| [T0070](tasks/done/T0070-mf-cobsql.md) | Micro Focus COBSQL: outside precompilers (Pro*COBOL) run by the compiler | manual-researcher | high | merged | 100% |  |
| [T0071](tasks/done/T0071-cics-ims-implementations.md) | CICS and IMS: implementations, translator options, what differs (research) | manual-researcher | high | merged | 100% |  |
| [T0072](tasks/done/T0072-mq-opentp1-mcs-implementations.md) | IBM MQ, OpenTP1 and the communication module: dialects, implementations, data (research) | manual-researcher | high | merged | 100% |  |
| [T0100](tasks/done/T0100-cics-rr-pdf.md) | reference/ibm: CICS TS 5.3 Recovery and Restart Guide (SC34-7424-00) cited by T0058 | manual-researcher | high | merged | 100% |  |
| [T0101](tasks/done/T0101-mf-2x-jvm-families.md) | MF 2.1–2.3: the remaining 18 JVM families (2.x images differ from 3.0, or other/no image) | grammar-engineer | high | merged | 100% | T0037 |
| [T0102](tasks/done/T0102-mf-2x-lr-families.md) | MF 2.1–2.3: 55 Language Reference families without 2.x versions; re-check 80 before: lines; read lrpdf605/307/607, lrfrnt01 | grammar-engineer | high | merged | 100% | T0036, T0165, T0167 |
| [T0103](tasks/done/T0103-mf-2x-partial-open.md) | MF 2.1–2.3: grammar marks for the 16 syntaxes in PARTIAL_OPEN (485 checks) | grammar-engineer | high | merged | 100% | T0102 |
| [T0104](tasks/done/T0104-mf-2x-wayback-store.md) | reference/: store the Wayback ED 2.1 images and the managed ED21–ED23 pages used by T0037 | manual-researcher | high | merged | 100% | T0100, T0106 |
| [T0106](tasks/done/T0106-reference-registration.md) | reference/: README rows and SHA256SUMS lines for the PDFs saved by this round's research tasks | manual-researcher | high | merged | 100% |  |
| [T0107](tasks/done/T0107-ibm-rest-of-area-research.md) | IBM: what the rest of the record area holds after READ (and after a READ of a shorter record) — research | manual-researcher | high | merged | 100% |  |
| [T0109](tasks/done/T0109-procobol-method4-byte-order.md) | Pro*COBOL method 4: INTEGER (3) buffers and indicators read in the run rules' byte order | procobol-engineer | high | merged | 100% |  |
| [T0111](tasks/done/T0111-nist-copybooks-licence-research.md) | Licence of the NIST COBOL 85 suite data and of the built-in copybooks (research) | manual-researcher | high | merged | 100% |  |
| [T0112](tasks/done/T0112-nist-data-fetched-at-test-time.md) | Tests: fetch the two NIST programs of cobaltite-cobol at test time instead of shipping them | grammar-engineer | high | merged | 100% |  |
| [T0113](tasks/done/T0113-ai-loop-reparse-measurement.md) | Measure the AI edit loop at real size: is reparsing the bottleneck? (red-green tree decision; includes C6 memory) | grammar-engineer | high | merged | 100% |  |
| [T0114](tasks/done/T0114-mq-export.md) | MQ step 1: recognize MQI CALLs (CALL 'MQxxx' with CMQV copybooks) in CFG/DFD export | runtime-engineer | high | merged | 70% |  |
| [T0119](tasks/done/T0119-cics-translator-options.md) | CICS translator options as directives: CBL XOPTS(...) and CICSECM(...) | runtime-engineer | high | merged | 100% |  |
| [T0120](tasks/done/T0120-cics-dli-ebcdic.md) | CICS and DL/I under CHARSET\"EBCDIC\" (set by DIALECT\"ENTCOBOL\"): check EBCDIC support, then lift or keep the refusal | runtime-engineer | high | merged | 100% | T0119, T0171, T0174 |
| [T0121](tasks/done/T0121-evidence-t0071-t0072.md) | evidence.md: the \"Searched without result\" records of T0071 and T0072 | docs-writer | high | merged | 100% |  |
| [T0122](tasks/done/T0122-cobsql-implementation.md) | MF COBSQL (a): rules parsing (own NAME=value splitter) and Settings::apply, 9 option tests | procobol-engineer | high | merged | 100% | T0070, T0123, T0119, T0167, T0169 |
| [T0123](tasks/done/T0123-procobol-format-ireclen.md) | Pro*COBOL FORMAT and IRECLEN as decided; COMP5 refused | procobol-engineer | high | merged | 100% | T0069 |
| [T0125](tasks/done/T0125-docs-toc-openers.md) | Docs phase 1a/c/d — docs/README.md table of contents, root README link, uniform openers | docs-writer | high | merged | 100% |  |
| [T0126](tasks/done/T0126-docs-design-diagrams.md) | Docs phase 1b — four design diagrams as SVG | docs-writer | high | merged | 100% |  |
| [T0127](tasks/done/T0127-docs-phase2-plan.md) | Docs phase 2 — split big docs, chapter folders, path rewrite (to be split) | docs-writer | high | merged | 40% | T0125, T0126, T0069, T0060, T0061, T0106, T0107 |
| [T0129](tasks/done/T0129-ibm-rest-of-area-wider.md) | IBM rest of the record area after a short READ: wider search (languages, DFSMS, internet) | manual-researcher | high | merged | 100% |  |
| [T0130](tasks/done/T0130-mq-licence-open-points.md) | IBM MQ developer licence: open points, wider search | manual-researcher | high | merged | 100% |  |
| [T0131](tasks/done/T0131-openesql-open-points.md) | OpenESQL open points: WITH NO PROMPT, INIT vs DB, DIALECT NONE prefixes | manual-researcher | high | merged | 100% |  |
| [T0132](tasks/done/T0132-koopa-nc215a-sample-fetch.md) | Koopa grammar test sample All.NC215A.sample out of the repo, read from the NIST suite at test time | grammar-engineer | high | merged | 100% |  |
| [T0137](tasks/done/T0137-mq-call-pages.md) | IBM MQ manual pages of the MQI calls and MQOD — fetch, store, record parameters and directions | manual-researcher | high | merged | 100% |  |
| [T0139](tasks/done/T0139-procobol-multibyte-columns.md) | Pro*COBOL: how columns, IRECLEN and ORECLEN count multibyte characters | manual-researcher | high | merged | 100% |  |
| [T0144](tasks/done/T0144-openesql-odbc-run.md) | OpenESQL: run EXEC SQL through ODBC (CONNECT forms, SQLSTATE to SQLCODE, binding, kind) | procobol-engineer | high | merged | 100% | T0131 |
| [T0145](tasks/done/T0145-graph-reaches-cubic.md) | Graph: REACHES grows with the cube of program size (30k lines: 509 s, 12.3 GB for two programs) | runtime-engineer | high | merged | 100% | T0113 |
| [T0146](tasks/done/T0146-grammars-built-twice.md) | check/lint --project build the grammars twice (cmd_semantic and each thread's Session::default) | grammar-engineer | high | merged | 100% | T0113, T0123 |
| [T0148](tasks/done/T0148-lsp-edit-latency.md) | LSP: latency per edit (parse reuse, semantic model, diagnostics, completion) at 3k/10k/30k lines | runtime-engineer | high | merged | 100% | T0158 |
| [T0154](tasks/done/T0154-euc-halfwidth-kana-columns.md) | EUC half-width katakana in fixed-format source: columns in bytes or characters (Micro Focus, Pro*COBOL) | manual-researcher | high | merged | 100% |  |
| [T0156](tasks/done/T0156-reaches-output-format.md) | Proposal to shrink the REACHES output of the graph (design only) | runtime-engineer | high | merged | 100% | T0145 |
| [T0157](tasks/done/T0157-euc-kana-count-bytes.md) | EUC half-width katakana counts bytes (drop the T0123 refusal; check the MF fixed-format reader) | procobol-engineer | high | merged | 100% | T0123, T0154 |
| [T0158](tasks/done/T0158-lsp-program-of.md) | LSP: index::program_of walks parents instead of searching the tree (quadratic) | runtime-engineer | high | merged | 100% | T0148 |
| [T0162](tasks/done/T0162-cobsql-prescan.md) | MF COBSQL (b): pre-scan that sets sql=oracle in the CLI and Project::settings_for | procobol-engineer | high | merged | 100% | T0122 |
| [T0163](tasks/done/T0163-cobsql-refusals-lint.md) | MF COBSQL (c): semantics refusals and lint SQL007 (CSQL-I-003) | procobol-engineer | high | merged | 87% | T0185, T0162 |
| [T0164](tasks/done/T0164-level-control-skips-reaches.md) | graph --level control skips computing REACHES (no format change) | runtime-engineer | high | merged | 100% | T0145 |
| [T0165](tasks/done/T0165-mf-strict-coverage.md) | MF Strict mode cells: measure the ~770 known MF:nn flagged lines; ✔ only if pinned | grammar-engineer | high | merged | 100% | T0036 |
| [T0166](tasks/done/T0166-graph-format-10-definitions.md) | Graph format 10: shared Definitions vertices replace REACHES fan-out (option C) | runtime-engineer | high | merged | 100% | T0164 |
| [T0167](tasks/done/T0167-mf-basis-inc-include.md) | MF: BASIS/DELETE/INSERT under PREPROCESS(BASIS), -INC under LIBRARIAN, ++INCLUDE under PANVALET (the 70 real gaps of T0036) | grammar-engineer | high | merged | 100% | T0165 |
| [T0168](tasks/done/T0168-format-lsp-byte-columns.md) | Formatter and LSP count source columns like the reader (bytes of --encoding where the dialect says so) | runtime-engineer | high | merged | 100% | T0157 |
| [T0169](tasks/done/T0169-straddle-unknown-bytes.md) | Source columns: refuse a character across 6-8 / 72-73 outside EXEC SQL and characters of unknown byte count (MF/IBM/GC); tests for variable format, copybook, SQL INCLUDE | runtime-engineer | high | merged | 100% | T0157 |
| [T0170](tasks/done/T0170-statement-text-hyphen.md) | Graph follow-ups: statement text G- 1, Definitions id collisions across programs, stability wording, test gaps | runtime-engineer | high | merged | 100% | T0166 |
| [T0171](tasks/done/T0171-eib-single-field-call-arg.md) | CICS: a single EIB field passed by CALL is refused although its read is already checked by name | runtime-engineer | high | merged | 100% | T0119 |
| [T0172](tasks/done/T0172-utf8-byte-columns-mf-ibm.md) | MF/IBM/GC with UTF-8 sources: are columns bytes? (today Koopa widths, a line crossing 72 in bytes runs silently) | manual-researcher | high | merged | 100% | T0169 |
| [T0174](tasks/done/T0174-eib-to-external-and-invoke.md) | CICS: EIB (or a part) passed to a routine outside the run or to an INVOKEd method is not checked | runtime-engineer | high | merged | 100% | T0171 |
| [T0175](tasks/done/T0175-utf8-byte-columns-impl.md) | UTF-8 sources in MF/IBM/GC: count columns in bytes (implementation of T0172) | runtime-engineer | high | merged | 100% | T0169 |
| [T0176](tasks/done/T0176-procobol-line-rules-include.md) | Pro*COBOL line rules are never applied to copybooks and EXEC SQL INCLUDE members | procobol-engineer | high | merged | 100% | T0175 |
| [T0178](tasks/done/T0178-procobol-include-inside-copy.md) | Pro*COBOL: EXEC SQL INCLUDE inside a COBOL COPY member is expanded by Cobaltite, though Pro*COBOL never sees it | procobol-engineer | high | merged | 100% | T0176 |
| [T0179](tasks/done/T0179-calls-description-ebcdic.md) | CHARSET"EBCDIC": described programs (calls description, given::give) copy ASCII bytes — refuse or convert | runtime-engineer | high | merged | 100% | T0120 |
| [T0180](tasks/done/T0180-ebcdic-link-described.md) | CHARSET"EBCDIC": lift the CICS LINK/XCTL refusal to described programs now that given converts; fix stale HRRTRHRTCF05 sentence | runtime-engineer | high | merged | 100% | T0179 |
| [T0182](tasks/done/T0182-mf-dollar-set-placement.md) | MF $SET placement: reader accepts `# Board (updated 2027-01-01 12:00)

Entered from docs/todo.md on 2026-12-21: 53 tasks. Priority: AI-for-COBOL goal, then Micro Focus and Pro*COBOL, then the rest.

 after column 7 in fixed format; an indented `$SET` in free format is silently dropped by the parser | grammar-engineer | high | merged | 100% | T0177, T0163 |
| [T0185](tasks/done/T0185-cobsql-comp-host-variables.md) | COBSQL: what happens to COMP/COMP-4 host variables (COMP→COMP-5) — research, then refuse exactly those or implement | manual-researcher | high | merged | 100% |  |
| [T0186](tasks/done/T0186-cobsql-comp-refusal.md) | COBSQL: narrow COBSQL_NOT_YET to programs with COMP/COMP-4/BINARY items or byte use of SQLCA/ORACA/SQLDA; run the rest as plain Pro*COBOL | procobol-engineer | high | merged | 100% | T0185, T0163 |
| [T0187](tasks/done/T0187-project-sql-oracle-version.md) | Project file: sql = \"oracle:19\" (with a version) is not accepted, unlike --sql oracle:<version> | procobol-engineer | high | merged | 100% |  |
| [T0188](tasks/done/T0188-undefined-cics-sql-send-check.md) | Undefined bytes - check data sent by EXEC CICS / DLI / EXEC SQL before forgetting | runtime-engineer | high | merged | 100% | T0183, T0184 |
| [T0189](tasks/done/T0189-feedback-procobol-mbcs-tab-host-whenever.md) | Feedback: Pro*COBOL multibyte/tab in EXEC SQL lines, ambiguous host name, WHENEVER DO PERFORM undefined section | manual-researcher | high | merged | 100% |  |
| [T0190](tasks/done/T0190-feedback-mf-dbcs-strictness.md) | Feedback: MF DBCS strictness (PIC N VALUE alnum, MOVE to shorter alnum, comparisons) | manual-researcher | high | merged | 100% |  |
| [T0191](tasks/done/T0191-feedback-mf-comp5-hex-value.md) | Feedback: VALUE h'8AE9' on PIC 9(4) COMP-5 (MF) | manual-researcher | high | merged | 100% |  |
| [T0192](tasks/done/T0192-mf-comp5-value-storage-limit.md) | MF COMP-5/COMP-X VALUE limited by storage, not picture (feedback item 3) | runtime-engineer | high | merged | 100% | T0191 |
| [T0193](tasks/done/T0193-mf-dbcs-nodbspace-messages.md) | MF DBCS - NODBSPACE padding executes, clearer refusals (feedback item 2) | runtime-engineer | high | merged | 100% | T0190 |
| [T0194](tasks/done/T0194-procobol-feedback-mbcs-comments-host-copy.md) | Pro*COBOL feedback - multibyte/tab refusals only where grounded; COPY items not host candidates | procobol-engineer | high | merged | 100% | T0189 |
| [T0195](tasks/done/T0195-mf-production-directives-support.md) | MF directive set - support status and gaps | manual-researcher | high | merged | 100% |  |
| [T0196](tasks/done/T0196-mf-hostarithmetic-native-fp.md) | MF: accept HOSTARITHMETIC and NATIVE-FLOATING-POINT | runtime-engineer | high | merged | 100% | T0195 |
| [T0197](tasks/done/T0197-mf-tab-length-detect.md) | MF: format detection never picks tab length 4 | grammar-engineer | high | merged | 100% | T0195 |
| [T0198](tasks/done/T0198-audit-mf-directives-1.md) | Audit refused directives - Micro Focus part 1 | manual-researcher | high | merged | 100% |  |
| [T0199](tasks/done/T0199-audit-mf-directives-2.md) | Audit refused directives - Micro Focus part 2 | manual-researcher | high | merged | 100% |  |
| [T0200](tasks/done/T0200-audit-ibm-gc-esql-directives.md) | Audit refused directives - IBM, CICS, OpenESQL, GnuCOBOL, others | manual-researcher | high | merged | 100% |  |
| [T0201](tasks/done/T0201-audit-procobol-cobsql-options.md) | Audit refused directives - Pro*COBOL and COBSQL options | manual-researcher | high | merged | 100% |  |
| [T0202](tasks/done/T0202-procobol-options-batch-b1.md) | Pro*COBOL options batch B1 - accept listing/output/check options, default-only values, reasons+pages for every refusal | procobol-engineer | high | merged | 100% | T0201 |
| [T0203](tasks/done/T0203-procobol-cwh-sql99-prefetch-research.md) | Research - CWH_SQL99 (WITH HOLD on ROLLBACK), PREFETCH 10000-65535, options in both P(cobsql) and --precompiler-option | manual-researcher | high | merged | 100% |  |
| [T0204](tasks/done/T0204-mf-directives-batch-options.md) | MF directives batch 1 - options.rs-only fixes from audits T0198/T0199 | runtime-engineer | high | merged | 100% | T0198, T0199 |
| [T0205](tasks/done/T0205-mf-directives-runtime-refusals.md) | MF directives batch 2 - refuse at run time instead of up front | runtime-engineer | high | merged | 100% | T0204 |
| [T0207](tasks/done/T0207-mf-nchar2-research.md) | Research - MF NCHAR"2", which operations need the SBCS->DBCS table, and the table itself | manual-researcher | high | merged | 100% |  |
| [T0208](tasks/done/T0208-mf-sourcetabstop-everywhere.md) | MF SOURCETABSTOP everywhere - column split with n, project/GUI/LSP tab settings not silently ignored | grammar-engineer | high | merged | 100% | T0197 |
| [T0209](tasks/done/T0209-mf-size-error-without-on-size-error.md) | Research - MF result of a size error without ON SIZE ERROR (NOHOSTARITHMETIC default, HOSTARITHMETIC uncovered cases) | manual-researcher | high | merged | 100% |  |
| [T0210](tasks/done/T0210-mf-nchar2-accept.md) | MF NCHAR"2" accepted; refuse only the operations that need the undocumented SBCS->DBCS table | runtime-engineer | high | merged | 65% | T0207 |
| [T0211](tasks/done/T0211-mf-size-error-refuse-undefined.md) | MF size error without ON SIZE ERROR - keep the 3 documented cases, refuse the rest at run time | runtime-engineer | high | merged | 100% | T0209, T0196, T0192 |
| [T0212](tasks/done/T0212-mf-nchar2-runtime-move.md) | MF NCHAR"2" phase 2 - run-time converting MOVE (spaces, DBCS pairs), remaining NCHAR cases | runtime-engineer | high | merged | 100% | T0210 |
| [T0214](tasks/done/T0214-procobol-options-followups.md) | Pro*COBOL options follow-ups of T0202 (PLAN_RUN test, PREFETCH occurrences, COBSQL range, abbreviations) | procobol-engineer | high | merged | 100% | T0202 |
| [T0215](tasks/done/T0215-mf-tab-after-multibyte-columns.md) | MF tab stops counted in bytes after multibyte characters (with_tab_stops) | grammar-engineer | high | merged | 100% |  |
| [T0216](tasks/done/T0216-mf-directives-runtime-b2.md) | MF run-time directives B2: COMP without value (overflow), NOKEYCHECK, SWITCH-TYPE"2", STICKY-LINKAGE"2 | runtime-engineer | high | merged | 100% | T0205, T0211 |
| [T0217](tasks/done/T0217-mf-directives-b3-late-initial.md) | MF directives B3: RWHARDPAGE, DIRECTIVES-IN-COMMENTS, SPZERO, DBSPACE"MIXED", late no-op Initial directives | runtime-engineer | high | merged | 100% | T0205, T0216 |
| [T0219](tasks/done/T0219-project-settings-cache.md) | Cache rules and cobol.dir per project (indexer cost per file), invalidated on change | runtime-engineer | high | merged | 100% | T0208 |
| [T0220](tasks/done/T0220-not-on-size-error-alone-research.md) | Research - NOT ON SIZE ERROR without ON SIZE ERROR: which rule applies (COBOL 85, MF, IBM, NIST) | manual-researcher | high | merged | 100% |  |
| [T0221](tasks/done/T0221-whenever-missing-section-message.md) | Pro*COBOL WHENEVER DO PERFORM of a missing section - message with pages, no deferral option | procobol-engineer | high | merged | 100% |  |
| [T0225](tasks/done/T0225-ibm-not-on-size-error-alone-research.md) | Research - IBM NOT ON SIZE ERROR alone at a size error (LR p.296 "truncation" vs NIST/ANSI keep); third-party sources and errata | manual-researcher | high | merged | 100% |  |
| [T0226](tasks/done/T0226-mf-directives-in-comments.md) | MF DIRECTIVES-IN-COMMENTS (HRCDRHCDIR2S): directives in comment lines in source preprocessing | grammar-engineer | high | merged | 100% | T0217 |
| [T0227](tasks/done/T0227-mf-spzero.md) | MF SPZERO (HRCDRHCDIR64): research which operations it covers and per-program setting, then implement or refuse | manual-researcher | high | merged | 100% | T0217 |
| [T0228](tasks/done/T0228-mf-dbspace-mixed.md) | MF DBSPACE"MIXED" (HRCDRHCDIR2J): SPACE comparisons in interp, LLVM and Java | runtime-engineer | high | merged | 100% | T0217 |
| [T0232](tasks/done/T0232-mf-spzero-runtime.md) | MF SPZERO at run time - spaces as 0 in numeric DISPLAY items for statements compiled under it; refuse the uncovered cases | runtime-engineer | high | merged | 100% | T0227 |
| [T0238](tasks/done/T0238-mf-3-2j-research.md) | what Cobaltite knows of 3.2 (MFLEVEL 10), what manuals exist, what is missing | manual-researcher | high | merged | 100% |  |
| [T0239](tasks/done/T0239-mf32-nchar-grammar.md) | MF 3.2 NCHAR extension in the grammar: JAPANESE class condition from level 10; INITIALIZE REPLACING NCHAR/JAPANESE | grammar-engineer | high | merged | 100% |  |
| [T0240](tasks/done/T0240-mf-3-2-version.md) | MF:3.2 as a version: the 3.2 (MPE5.0) word table plus TYPEDEF, and 3.2 defaults (MF(10), lock mode 2) | grammar-engineer | high | merged | 100% | T0238 |
| [T0241](tasks/done/T0241-solaris-settings.md) | Solaris/SPARC settings for MF 3.2J programs: big-endian native binary (COMP-5, POINTER), platform unix; documented and tested | runtime-engineer | high | merged | 100% |  |
| [T0242](tasks/done/T0242-platform-line-endings-cobopt.md) | LINE SEQUENTIAL line endings and COBOPT follow the configured platform, not the host machine | runtime-engineer | high | merged | 100% | T0241 |
| [T0243](tasks/done/T0243-mf-3-2-file-name-mapping.md) | MF 3.2 file-name mapping: MappingVersion::of(\"3.2\") falls back to Object COBOL 4.1's mapping | runtime-engineer | high | merged | 100% | T0240 |
| [T0244](tasks/done/T0244-cs23j-directives-audit.md) | Directive profile audit (details kept locally) | manual-researcher | high | merged | 100% |  |
| [T0245](tasks/done/T0245-cs23j-procobol-audit.md) | Pro*COBOL option profile audit (details kept locally) | procobol-engineer | high | merged | 100% |  |
| [T0246](tasks/done/T0246-mf-p64-rtncode-size-8.md) | MF P64: execute RTNCODE-SIZE\"8\" and allow P64 runs | runtime-engineer | high | merged | 100% | T0242 |
| [T0247](tasks/done/T0247-mf-directive-files-encoding.md) | MF directive files: source encoding, rejected cobol.dir directives, single-quoted parameters | runtime-engineer | high | merged | 100% | T0242 |
| [T0248](tasks/done/T0248-procobol-include-option.md) | Pro*COBOL INCLUDE= option: search list for EXEC SQL INCLUDE | procobol-engineer | high | merged | 100% |  |
| [T0249](tasks/done/T0249-procobol-nls-session-and-bytes.md) | Pro*COBOL: NLS session from the description, SQLERRMC in bytes, no silent change of JA16SJIS values | procobol-engineer | high | merged | 100% |  |
| [T0250](tasks/done/T0250-procobol-sqlcheck-semantics.md) | Pro*COBOL SQLCHECK=SEMANTICS name checks, PL/SQL under SYNTAX, option value checks | procobol-engineer | high | merged | 100% | T0248 |
| [T0251](tasks/done/T0251-procobol-raw-bytes-equal-charsets.md) | Pro*COBOL raw bytes (a): vendor/oracle byte API and connection encoding | procobol-engineer | high | merged | 100% | T0249 |
| [T0252](tasks/done/T0252-procobol-raw-bytes-runtime.md) | Pro*COBOL raw bytes (b): Rust runtime connects in NLS_LANG's character set and carries bytes | procobol-engineer | high | merged | 100% | T0251 |
| [T0253](tasks/done/T0253-oracle-free-ja16sjis-tests.md) | JA16SJIS Oracle Free container for tests, and byte-preservation tests | procobol-engineer | high | merged | 100% |  |
| [T0254](tasks/done/T0254-mf-directive-apostrophe-quotes.md) | Micro Focus directives - parameters in apostrophes as well as quotation marks? | manual-researcher | high | merged | 100% |  |
| [T0255](tasks/done/T0255-mf-cobol-dir-rejected-skip-old-levels.md) | MF: skip a cobol.dir directive the compiler rejects, at levels up to ED 2.x / SE 4.0 | runtime-engineer | high | merged | 100% | T0246, T0247 |
| [T0256](tasks/done/T0256-mf-sort-return-size.md) | MF SORT-RETURN as S9(4) COMP (HRLHLHCLANU020), independent of RTNCODE-SIZE | runtime-engineer | high | merged | 100% | T0246 |
| [T0257](tasks/done/T0257-lossy-decoding-audit.md) | Audit: bytes decoded with silent U+FFFD replacement (sources, copybooks, runtime names) | runtime-engineer | high | merged | 100% |  |
| [T0258](tasks/done/T0258-checked-decoding-core.md) | Checked decoding in cobaltite-core (decode_checked_with, decode_strict_with, read_source_file_checked) | grammar-engineer | high | merged | 100% |  |
| [T0259](tasks/done/T0259-invalid-bytes-diagnostics.md) | Report invalid source/copybook bytes (parser, backend, format, grammar files) | grammar-engineer | high | merged | 100% | T0258 |
| [T0260](tasks/done/T0260-project-encoding-per-copybook.md) | Project: [[override]] encoding for copybooks by their own path; warn when --encoding meets a project encoding | runtime-engineer | high | merged | 100% | T0259 |
| [T0261](tasks/done/T0261-names-in-source-encoding.md) | Names in the source encoding (F): IR records the encoding; strict name helper; IR name sites | runtime-engineer | high | merged | 100% | T0258 |
| [T0262](tasks/done/T0262-description-names-and-raw.md) | CICS/DLI names strict, BMS 71-byte cut bug, mapset encoding, SQL RAW/ROWID as bytes; cobsql $SET lines | procobol-engineer | high | merged | 100% | T0258, T0252 |
| [T0263](tasks/done/T0263-lsp-encoding-mismatch.md) | LSP: report editor text vs project encoding mismatch and U+FFFD in open documents; semantics currency size refusal | grammar-engineer | high | merged | 100% | T0259 |
| [T0264](tasks/done/T0264-names-encoding-interp.md) | Names in the source encoding (G): interpreter, runtime, MCS | runtime-engineer | high | merged | 100% | T0261 |
| [T0265](tasks/done/T0265-names-encoding-native.md) | Names in the source encoding (H+I): LLVM emit and native runtime | runtime-engineer | high | merged | 100% | T0261 |
| [T0266](tasks/done/T0266-names-encoding-java.md) | Names in the source encoding (J): Java translation and runtime | java-engineer | high | merged | 100% | T0261 |
| [T0267](tasks/done/T0267-mcs-names-encoding.md) | Names in the source encoding (MCS): queue and terminal names in cobaltite-mcs and native | runtime-engineer | high | merged | 100% | T0264, T0265 |
| [T0268](tasks/done/T0268-java-names-followup.md) | Names in the source encoding (Java follow-up): class-library names, dd_ set by the program, interpreter cross-checks | java-engineer | high | merged | 100% | T0264, T0266 |
| [T0269](tasks/done/T0269-lowering-defects-audit.md) | Audit: COPY REPLACING partial words, section-start statements, MOVE/EVALUATE subject forms, LINKAGE without caller | runtime-engineer | high | merged | 100% |  |
| [T0270](tasks/done/T0270-sjis-two-code-literals-audit.md) | Audit: Shift_JIS codes with two encodings in source literals (X'8790' vs X'81E0') through decode, IR, interp, native, Java, SQL text | runtime-engineer | high | merged | 100% |  |
| [T0271](tasks/done/T0271-sql-byte-values.md) | Pro*COBOL: carry CHAR text as bytes (byte-valued Bind/Cell) instead of private-use escapes | procobol-engineer | high | merged | 100% | T0252 |
| [T0273](tasks/done/T0273-source-literals-keep-bytes.md) | Shift_JIS literals with two-code characters keep the source bytes (instead of refusing) | runtime-engineer | high | merged | 100% | T0274 |
| [T0274](tasks/done/T0274-sjis-two-code-silent-paths.md) | Shift_JIS two-code characters: refuse EXEC SQL text that would change; DO CALL literal and ENTRY MAPNAME through strict bytes; X'8790' tests | procobol-engineer | high | merged | 100% | T0252, T0264 |
| [T0275](tasks/done/T0275-literal-bytes-reader.md) | T0273 S1: reader records the codes of two-code characters by position (core/parser) | grammar-engineer | high | merged | 100% | batch 212 |
| [T0276](tasks/done/T0276-literal-bytes-ir.md) | T0273 S2: IR bytes_of uses the recorded codes; interpreter tests | runtime-engineer | high | merged | 100% | T0275 |
| [T0277](tasks/done/T0277-literal-bytes-backends.md) | T0273 S3: native and Java tests, docs | java-engineer | high | merged | 100% | T0276 |
| [T0278](tasks/done/T0278-literal-bytes-format.md) | T0273 S4: formatter puts the recorded codes back | grammar-engineer | high | merged | 100% | T0275 |
| [T0279](tasks/done/T0279-literal-bytes-sql.md) | T0273 S5: EXEC SQL text with the recorded codes to Oracle | procobol-engineer | high | merged | 100% | T0290 |
| [T0280](tasks/done/T0280-literal-bytes-json.md) | T0273 S6: optional hex bytes field in CFG/DFD JSON | runtime-engineer | high | merged | 100% | T0276 |
| [T0281](tasks/done/T0281-two-code-replacing-names.md) | T0273 S7: two-code characters in REPLACE/REPLACING matching and user-defined names (research first) | grammar-engineer | high | merged | 100% | T0276 |
| [T0282](tasks/done/T0282-procobol-pic-n-nvarchar2.md) | Pro*COBOL: bind PIC N host variables as NVARCHAR2 in NLS_NCHAR (national BindKind) | procobol-engineer | high | merged | 100% | T0288 |
| [T0283](tasks/done/T0283-member-bom-encoding.md) | Copybook encoding: a member's own byte order mark sets its encoding (GUID-8D8BB85B); LSP warns on COBALTITE_ENCODING mismatch | grammar-engineer | high | merged | 100% | T0260, T0275 |
| [T0285](tasks/done/T0285-component-names-callback-bytes.md) | Names follow-up: component signal/socket/method names strict (interp components.rs); Callback getMessage returns the program's bytes; two-code env keys Java vs interp | runtime-engineer | high | merged | 100% | T0268 |
| [T0286](tasks/done/T0286-cics-texts-java-raw.md) | Encoding direction: CICS texts put into program items (ASSIGN PROGRAM, description cics.input, commarea) in the source encoding; Java RAW/ROWID strict | runtime-engineer | high | merged | 100% | T0262 |
| [T0287](tasks/done/T0287-sql-bytes-s1.md) | T0271 S1: Chars type and byte-valued Database boundary (bridge keeps it green) | procobol-engineer | high | merged | 100% |  |
| [T0288](tasks/done/T0288-sql-bytes-s2a.md) | T0271 S2a: send side in bytes | procobol-engineer | high | merged | 100% | T0287 |
| [T0289](tasks/done/T0289-sql-bytes-s2b.md) | T0271 S2b: receive side in bytes, escapes removed, docs | procobol-engineer | high | merged | 100% | T0288 |
| [T0290](tasks/done/T0290-sql-bytes-s3.md) | T0271 S3: SQL text as Chars with Codes | procobol-engineer | high | merged | 100% | T0288 |
| [T0291](tasks/done/T0291-sql-bytes-s4a.md) | T0271 S4a: Java mirror and cross-checks | java-engineer | high | merged | 100% | T0289, T0290 |
| [T0292](tasks/done/T0292-sql-bytes-s4b.md) | T0271 S4b: JDBC byte access measured (getCHAR/setCHAR), implement or refuse | java-engineer | high | merged | 100% | T0291, T0253 |
| [T0293](tasks/done/T0293-sql-bytes-s5.md) | T0271 S5: end-to-end JA16SJIS suite and docs | procobol-engineer | high | merged | 100% | T0292, T0314 |
| [T0295](tasks/done/T0295-description-texts-source-encoding.md) | Rest of the description texts in the source encoding (accept, parm, calls, environment, WEB EXTRACT) | runtime-engineer | high | merged | 100% | T0286 |
| [T0298](tasks/done/T0298-bom-followups.md) | Byte order mark follow-ups: copybook read errors, compile/java tests, thread state | runtime-engineer | high | merged | 100% | T0283 |
| [T0299](tasks/done/T0299-java-description-texts.md) | Java: parm and parameters of the description in the source encoding | java-engineer | high | merged | 100% | T0311, T0313 (merge t0313 tip 053d252ab) |
| [T0300](tasks/done/T0300-sqlgls-codes.md) | SQLGLS returns the statement text with its own codes | procobol-engineer | high | merged | 100% | T0279, T0291 |
| [T0301](tasks/done/T0301-sql-source-encoding-not-nls.md) | EXEC SQL text when the source encoding is not the NLS_LANG set | procobol-engineer | high | merged | 100% | T0279, T0291 |
| [T0302](tasks/done/T0302-dli-screen-texts-encoding.md) | DL/I segment texts and typed screen keys of the description in the source encoding | runtime-engineer | high | merged | 100% | T0295 |
| [T0304](tasks/done/T0304-java-messages-data-names.md) | Java: non-ASCII data and class names in messages (argument, RETURNING, BY VALUE names; class names) | java-engineer | high | merged | 100% | T0294 |
| [T0305](tasks/done/T0305-encoding-explicit-everywhere.md) | Encoding passed explicitly: no thread-based Options default, editor text honours [[override]], encoded_length refuses unknown labels | runtime-engineer | high | merged | 100% | T0298 |
| [T0306](tasks/done/T0306-java-names-other-generators.md) | Java: non-ASCII data-names in messages of the other generator files (pointers, calls, strings, unknown, undefined, unit, functions, areas, stored, files) | java-engineer | high | merged | 100% | T0304 |
| [T0308](tasks/done/T0308-core-unknown-label.md) | core: encode_with, encoder_bytes, decode_bytes_with refuse an unknown encoding label instead of UTF-8 | runtime-engineer | high | merged | 100% | T0305 |
| [T0311](tasks/done/T0311-class-names-source-encoding.md) | className / description / display give the class file name in the source encoding (interp, native, then Java) | runtime-engineer | high | merged | 100% | T0306 |
| [T0312](tasks/done/T0312-java-external-longer-record.md) | Java: EXTERNAL record declared longer -> refusal not ExceptionInInitializerError; tests for the untested T0306 message sites | java-engineer | high | merged | 100% | T0306 |
| [T0313](tasks/done/T0313-yen-sign-encode.md) | Shift_JIS/EUC-JP encode of U+00A5, U+203E, U+2212: Rust core and Java disagree; refusal label spelling | runtime-engineer | high | merged | 100% | T0311 (shares the bytesForPeople/text_in_encoding helpers) |
| [T0314](tasks/done/T0314-sql-bytes-s4c-fetch.md) | T0271 S4c: Java fetches stored bytes (getBytes/getCHAR) at the set of the database; same-charset statement text codes | java-engineer | high | merged | 100% | T0292 (review), T0299, T0300 (all edit CobolSql.java) |
| [T0315](tasks/done/T0315-orastxtc-codes.md) | ORACA ORASTXTC holds the statement bytes (as SQLGLS), not the first 70 characters | procobol-engineer | high | merged | 100% | T0300 (LastStatement codes) |
| [T0319](tasks/done/T0319-orasfnmc-codes.md) | ORACA ORASFNMC (file name) in the source encoding bytes, cut before a character | procobol-engineer | high | merged | 100% | T0315 |
| [T0323](tasks/done/T0323-java-send-raw-bytes.md) | Java bytes at Oracle: send raw bytes where the driver keeps them, refuse where it converts (JA16SJIS); empty JAVA_NOT_YET of oracle_sjis | java-engineer | high | merged | 100% | T0282, T0293 |
| [T0324](tasks/done/T0324-picn-receive-national.md) | PIC N receive side: INTO/FETCH/RETURNING in the national character set (no silent replacement character) | procobol-engineer | high | merged | 100% | T0282, T0314, T0323 |
| [T0327](tasks/done/T0327-rust-table-elements-bytes.md) | Rust: PL/SQL host-table elements set by a block at an exact database come as characters (X'FF' -> U+FFFD silently) | procobol-engineer | high | merged | 100% | T0282, T0314 |
| [T0328](tasks/done/T0328-ja16sjis-roundtrip-table.md) | JA16SJIS round trip of the characters where CP932 and Oracle's JA16SJIS may differ (wave dash, 815F, 817C, 8191/8192/81CA, gaiji F040-F9FC, invalid bytes) | procobol-engineer | high | merged | 100% | T0323 |
| [T0332](tasks/done/T0332-picn-cursor-variables.md) | Pro*COBOL: cursor variables (SQL-CURSOR) fetched into PIC N where NLS_LANG lacks database characters | procobol-engineer | high | merged | 100% | T0324 |
| [T0334](tasks/done/T0334-java-raw-char-route.md) | Java at JA16SJIS: find a pure-JDBC route to the stored bytes of CHAR data (truncated lead byte X'4182'/X'82' silently changed today) | procobol-engineer | high | merged | 100% | T0328, T0332 |
| [T0335](tasks/done/T0335-nls-trailing-lead-byte.md) | Rust nls.rs: make the trailing lead byte and X'8220' exact from the measured server behaviour (byte dropped; one U+FFFD) | procobol-engineer | high | merged | 100% | T0328 |
| [T0337](tasks/done/T0337-java-ja16sjis-raw-fetch.md) | Java at non-keeping charsets: fetch CHAR bytes exactly via server-side UTL_RAW.CAST_TO_RAW (query wrapping, DUMP pieces > 2000 bytes) | procobol-engineer | high | merged | 100% | T0334, T0332 |
| [T0338](tasks/done/T0338-graph-duplicate-program-ids.md) | Graph export: two programs with one PROGRAM-ID in a project get program:NAME@path ids, as graph-export.md#ids says (today they collide) | runtime-engineer | high | merged | 100% | T0002 |
| [T0342](tasks/done/T0342-host-text-trailing-blanks.md) | Pro*COBOL host_text: strip trailing blanks before decoding (PICX=VARCHAR2, 14-25), so a character cut before padding (X'82A08220..') becomes exact | procobol-engineer | high | merged | 100% | T0335, T0337 |
| [T0343](tasks/done/T0343-docs-split-run.md) | Docs phase 2: run tools/docs-split in a quiet window, fix tests, add the table-of-contents test | docs-writer | high | merged | 100% | T0127 |
| [T0344](tasks/done/T0344-java-refcursor-date-text.md) | Java: DATE and BINARY_* from a cursor variable into character hosts differ silently from Rust (no defines on ref cursors) — refuse or define | java-engineer | high | merged | 100% | T0332, T0337 |
| [T0346](tasks/done/T0346-mf-pic-u-research.md) | Micro Focus PIC U: what the MF manuals say (grammar accepts it for MF>=21, DISPLAY-PICU directive), versus T0333's IBM-only refusal | manual-researcher | high | merged | 100% |  |
| [T0348](tasks/done/T0348-drill-name-scan-time.md) | analyze --program: measure the cost of the project-wide name scan (T0338) and keep drill fast (cache names per file hash) | runtime-engineer | high | merged | 100% | T0338 |
| [T0349](tasks/done/T0349-mf-pic-u-refusal.md) | Micro Focus PIC U (MF>=21): correct the IBM-only refusal and docs; refuse with the MF pages until executed (T0336 design) | runtime-engineer | high | merged | 100% | T0346 |
| [T0350](tasks/done/T0350-java-sjis-other-paths.md) | Java at JA16SJIS: send texts as RAW via CAST_TO_VARCHAR2; ORA-17056 refusal; (rest split to T0353) | java-engineer | high | merged | 100% | T0337, T0344 |
| [T0351](tasks/done/T0351-mf-u-functions-level.md) | Micro Focus U functions: available from level 18 (ED 2.2 Update 2) for alphanumeric arguments, not 5.0/level 20 | runtime-engineer | high | merged | 100% | T0349 |
| [T0352](tasks/done/T0352-picx-charf-binds.md) | Pro*COBOL: scalar PIC X binds follow PICX (default CHARF keeps trailing blanks), Rust and Java | procobol-engineer | high | merged | 100% | T0350 T0342 |
| [T0353](tasks/done/T0353-java-sjis-returning-out-long.md) | Java at JA16SJIS: exact bytes for RETURNING INTO, OUT binds, block host tables, LONG and cursor variables; refuse where not exact | java-engineer | high | merged | 100% | T0350, T0352 |
| [T0354](tasks/done/T0354-box-stop-not-terminate.md) | box.sh: stop the Spot box instead of terminating it, so tools, Oracle containers and target dirs survive | general-purpose | high | merged | 100% | none |
| [T0356](tasks/done/T0356-unspecified-behaviour-policy.md) | Policy for behaviour no manual settles: refuse (ERR) / accept as measured (WARN) / accept unguaranteed (WARN); design and inventory | runtime-engineer | high | merged | 100% | none |
| [T0357](tasks/done/T0357-java-sjis-dbms-sql.md) | Java at JA16SJIS: LONG columns and cursor-variable CHAR columns as exact bytes via DBMS_SQL (TO_CURSOR_NUMBER, COLUMN_VALUE_LONG) returned as RAW | java-engineer | high | merged | 100% | T0353 |
| [T0358](tasks/done/T0358-java-sjis-block-tables.md) | Java at JA16SJIS: host tables of texts in PL/SQL blocks as exact bytes (hex texts through the block wrapper) | java-engineer | high | merged | 100% | T0353 |
| [T0359](tasks/done/T0359-ub-registry.md) | UB module: module, registry, resolver, config, check/run JSON, generated Unspecified.java | runtime-engineer | high | merged | 100% | T0356 |
| [T0373](tasks/done/T0373-ub-diagnostic-codes.md) | UB module: refusals carry their point code into check/run JSON (IR error code field, runtime failure.id) | runtime-engineer | high | merged | 100% | T0359 |
| [T0374](tasks/done/T0374-mf-xml-version-rule.md) | MF XML/JSON behaviour that differs by version (GUID-EA039140): a rule, not a UB point (was UXJ026) | runtime-engineer | high | merged | 100% | T0364 |
| [T0377](tasks/done/T0377-ub-assumed-rules-refused.md) | UB: the 14 open/assumed run rules refused by default, tests and harnesses get explicit overrides | runtime-engineer | high | merged | 90% | T0360, T0375 |
| [T0382](tasks/done/T0382-merge-test-faster.md) | Merge test faster: measure where full-merge3.sh spends its time and cut the serial tail | general-purpose | high | merged | 100% | batch 237 finished (needs its timings and a free box) |
| [T0383](tasks/done/T0383-oracle-sjis-parallel.md) | oracle_sjis: run the per-program loop of two_codes_of_one_character_in_ja16sjis in parallel | procobol-engineer | high | merged | 100% | T0358 (also edits apps/cobaltite-cli/tests/oracle_sjis.rs) |
| [T0384](tasks/done/T0384-run-charf-block-refuse-before.md) | run: refuse a CHARF host table in a PL/SQL block before the block runs (now after, sql.rs:4226) | manual-researcher | high | merged | 100% | T0358 (merged in batch 238; adds blocktable-charf) |
| [T0385](tasks/done/T0385-mf-23j-manuals-nchar.md) | Research: the Japanese 2.3J-11.0 manuals on amc.rocketsoftware.co.jp/support/manuals.asp (index never used): NCHAR table of MOVE, NCHAR\"1\", and what 2.3J states | manual-researcher | high | merged | 100% |  |
| [T0386](tasks/done/T0386-mf-ja-editions-coverage.md) | Audit: every Japanese MF edition on amc.rocketsoftware.co.jp/support/manuals.asp against reference/ and against what the diagrams, directives and rules cite | manual-researcher | high | merged | 100% |  |
| [T0387](tasks/done/T0387-charf-bind-host-bytes.md) | Pro*COBOL run: bind a CHARF PIC X host table/variable in a PL/SQL block as CHAR of the item's bytes (not CHAR(2000)); over-long block values = unspecified point (refuse / measured) | procobol-engineer | high | merged | 100% | T0384 research (merged with this batch or cited from its branch a9ab80704) |
| [T0388](tasks/done/T0388-docs-t0384-t0385.md) | Docs: evidence and dialect notes from T0384 (CHARF bind in PL/SQL blocks) and T0385 (Japanese MF editions: NCHAR table, NCHAR\"1\", DBSPACE\"MIXED\" from 2.3 U1, 2.3 NODBCS default) | docs-writer | high | merged | 100% | batch 240 (merged) |
| [T0389](tasks/done/T0389-mf-23-update-versions.md) | MF versions 2.3U1 and 2.3U2 (MF:2.3U1, MF:2.3U2) with what differs: DBSPACE\"MIXED\" only from 2.3 U1; NODBCS default in 2.3 | runtime-engineer | high | merged | 100% |  |
| [T0390](tasks/done/T0390-nchar-quoted-literal-by-version.md) | MF NCHAR: quoted DBCS literal is an NCHAR literal up to 2.3 U2 (version difference) | runtime-engineer | high | merged | 100% | none (docs text after T0343: put it under "Docs to apply" in Result) |
| [T0392](tasks/done/T0392-mf-23-updates-diagram-versions.md) | MF diagrams: 2.3U1/2.3U2 as versions, settle their differs rows | grammar-engineer | high | merged | 100% | T0389, T0386 merged |
| [T0395](tasks/done/T0395-mf-directives-23-text.md) | MF directives: read 2.3 / 2.3U1 / 2.3U2 text changes of cited pages (first part) | manual-researcher | high | merged | 100% | T0386 (branched from it) |
| [T0396](tasks/done/T0396-mf-directives-rest-text.md) | MF directives: read text changes of the remaining cited pages (4.0->5.0, 5.0->6.0) | manual-researcher | high | merged | 100% | T0395 |
| [T0398](tasks/done/T0398-mf-23-set-and-reasons.md) | MF 2.3: DBSPACE $SET placement by version, refusal reasons by version | runtime-engineer | high | merged | 100% | T0389, T0395 merged |
| [T0399](tasks/done/T0399-mf-23-defaults.md) | MF 2.3: directive defaults by version (PRESERVECASE, FASTINIT, SOURCE-ENCODING) | runtime-engineer | high | merged | 100% | T0398 (same file) |
| [T0400](tasks/done/T0400-mf-23-values.md) | MF 2.3: directive values by version (refuse values the 2.3 pages lack) | runtime-engineer | high | merged | 100% | T0399 (same file) |
| [T0401](tasks/done/T0401-mf-23-dialect-sets.md) | MF 2.x: DIALECT directive sets by version; COB370 vs COBOL370 as unspecified point | runtime-engineer | high | merged | 100% | T0400 (same file) |
| [T0402](tasks/done/T0402-second-oracle-container.md) | EC2: a second set of Oracle containers, so task runs and merge tests do not share one lock | procobol-engineer | high | merged | 100% | none (box needed to test; next round) |
| [T0404](tasks/done/T0404-mf-23-update-grammar-marks.md) | MF grammar: marks by product for 2.3U1/2.3U2 (OPERATOR-ID B-NOT/B-LEFT/B-RIGHT, 78 VALUE TRUE/FALSE, DBCS class tests, $REGION) | grammar-engineer | high | merged | 100% | T0392 merged (same spec files) |
| [T0405](tasks/done/T0405-procobol-tab-and-ambiguous-host.md) | Pro*COBOL: tab in EXEC SQL lines; same-named host variables without DECLARE_SECTION | manual-researcher | high | merged | 100% | none |
| [T0406](tasks/done/T0406-mf-paren-operand-string-numeric.md) | MF 2.3J: parenthesized alphanumeric operand in a condition; STRING INTO a numeric display item | manual-researcher | high | merged | 100% | none |
| [T0407](tasks/done/T0407-diag-line-after-copy.md) | Diagnostic line/column after COPY expansion points at the wrong source line | runtime-engineer | high | merged | 100% | none |
| [T0408](tasks/done/T0408-procobol-tab-unspecified-point.md) | Pro*COBOL: tab in an EXEC SQL line as a registered unspecified point (unguaranteed: compiler tab stops) | grammar-engineer | high | merged | 100% | batch 242 merged (Unspecified.java regenerated there) |
| [T0409](tasks/done/T0409-mf-23u2-directive-set-audit.md) | Audit: a typical MF 2.3U2 (UNIX) directive set — what Cobaltite does with each directive and value | runtime-engineer | high | merged | 100% | none |
| [T0410](tasks/done/T0410-paren-operand-string-receiver.md) | Parenthesized non-numeric operand and STRING INTO non-alphanumeric: page-citing refusals, registered points, dialect rule for STRING | runtime-engineer | high | merged | 100% | T0407 (condition positions in the same reader), batch 242 (Unspecified.java) |
| [T0411](tasks/done/T0411-mixed-line-endings.md) | Core: a lone LF in a CRLF file is not its own line (sticky line endings) — wrong line numbers, maybe merged comment lines | runtime-engineer | high | merged | 100% | none |
| [T0412](tasks/done/T0412-violations-compiler-messages.md) | Research: what MF 2.3 / Pro*COBOL do with the rule violations behind the 7 failures (message severity, extensions, dialect rules) | manual-researcher | high | merged | 100% | none |
| [T0413](tasks/done/T0413-float-uar001.md) | MF: COMP-1/COMP-2 arithmetic and comparison as registered unspecified point UAR001 | runtime-engineer | high | merged | 100% | none |
| [T0414](tasks/done/T0414-bwz-currency.md) | MF: NOBWZSTAR silently ignored on PIC *; currency symbol default takes backslash and yen | runtime-engineer | high | merged | 100% | none |
| [T0415](tasks/done/T0415-dialect-version-config.md) | Project setup: dialect = "MF:2.3U2" in cobaltite.toml, and --dialect MF:<version> without --rules | runtime-engineer | high | merged | 100% | none |
| [T0416](tasks/done/T0416-idxformat-extfh.md) | MF: IDXFORMAT"3" refused without indexed files; extfh.cfg / $EXTFH not read and nothing says so | runtime-engineer | high | merged | 100% | T0401 (options.rs) |
| [T0417](tasks/done/T0417-mf-copybook-relative.md) | MF: copybook next to the program not found when the program is given by a relative path | runtime-engineer | high | merged | 100% | none |
| [T0418](tasks/done/T0418-evaluate-paren-structural.md) | EVALUATE subject/WHEN object in parentheses; condition-reader structural refusals as internal errors | runtime-engineer | high | merged | 100% | T0410 (same reader; start from its tip once ready) |
| [T0419](tasks/done/T0419-mf-cobcpy-copypath.md) | MF copybook search: COBCPY / COPYPATH as explicit settings, full search order (HHBUCHCOMP0D) | runtime-engineer | high | merged | 100% | T0417 (same util::find / copybook search; start from its tip once reviewed) |
| [T0421](tasks/done/T0421-evaluate-paren-docs.md) | Docs for T0418: cobc EVALUATE measurement and test names | docs-writer | high | merged | 100% | T0418, T0413 |
| [T0423](tasks/done/T0423-relation-with-condition-name.md) | IF A = FLAG-88 / WHEN = FLAG-88 silently runs as IF FLAG-88 | runtime-engineer | high | merged | 100% | T0418 |
| [T0424](tasks/done/T0424-browser-research-sweep.md) | Re-search recent 'not found' conclusions with a real browser (Google/Bing/DDG via Playwright) | manual-researcher | high | merged | 100% | updated: 2026-12-25 03:48 |
| [T0427](tasks/done/T0427-abbrev-relation-carry-over.md) | After `A = 1 OR F-ON`, the subject and operator still carry into a later `AND = 3` | runtime-engineer | high | merged | 100% | T0423 |
| [T0428](tasks/done/T0428-dbcs-quoted-literal-alnum.md) | MF 16-18: a quoted literal of DBCS characters only (no N/G) is alphanumeric, not NCHAR (AMC white paper 6.1-2) | runtime-engineer | high | merged | 100% | claims: national/DBCS literal classification (semantics/ir), tests, docs/execution/national-dbcs.md (en/zh/ja) |
| [T0431](tasks/done/T0431-dbcs-literal-followups.md) | Quoted DBCS literal: LENGTH/BYTE-LENGTH at MF <=15; operand flag for the 6.1 note | runtime-engineer | high | merged | 100% | T0428, T0443 |
| [T0433](tasks/done/T0433-mf23-diagrams.md) | MF 2.3, 2.3U1, 2.3U2 syntax diagrams: finish the transcription | grammar-engineer | high | merged | 100% |  |
| [T0434](tasks/done/T0434-mf21-22-diagrams.md) | MF 2.1, 2.2, 2.2U1, 2.2U2 syntax diagrams: finish the transcription | grammar-engineer | high | merged | 100% | T0433 |
| [T0435](tasks/done/T0435-old-manuals-browser.md) | Browser search (Playwright) for the missing language references | manual-researcher | high | merged | 100% |  |
| [T0436](tasks/done/T0436-graph-export-storage-unknown.md) | Graph/indexer JSON: withhold offsets and lengths at versions whose storage rules are not known | runtime-engineer | high | merged | 100% | T0425 |
| [T0437](tasks/done/T0437-manuals-found-tables.md) | Version tables and notes for the manuals T0435 found | docs-writer | high | merged | 100% | batch 248 |
| [T0441](tasks/done/T0441-mf-ne-wire-diagrams.md) | Wire NE3.0 (MF:11) and NE4.0 (MF:12) into diagrams.rs VERSIONS and close the level 11/12 grammar gaps (split c of T0438) | grammar-engineer | high | merged | 100% | T0438, T0440 |
| [T0443](tasks/done/T0443-nchar-item-length.md) | MF: FUNCTION LENGTH of an NCHAR item and of NCHAR/DBCS literals at level <=15 - characters, bytes or refuse | manual-researcher | high | merged | 100% |  |
| [T0445](tasks/done/T0445-procobol-varchar-length-byte-order.md) | Pro*COBOL: byte order of the length fields of EXEC SQL VAR ... IS VARCHAR, VARRAW, LONG VARCHAR, LONG VARRAW | procobol-engineer | high | merged | 100% | T0380 |
| [T0446](tasks/done/T0446-lint-sql-group.md) | Lint rule of group SQL (SQL0nn, lint.sql.<name>, source Oracle) from todo Pro*COBOL item 41 | procobol-engineer | high | merged | 100% |  |
| [T0463](tasks/done/T0463-mf-lowering-refusals.md) | MF syntax: refusals at lowering (BINARY(n), level 78 NEXT/START OF/LENGTH OF, COPY PREFIXING ADDRESS); ELSE/WHEN OTHER without statements; THEN for THAN | grammar-engineer | high | merged | 100% | claims: crates/cobaltite-ir (lowering refusals listed; not operands.rs until T0480 merges), grammar for ELSE/WHEN OTHER/THEN-THAN, tests, docs |
| [T0473](tasks/done/T0473-sqlerrd1.md) | Pro*COBOL: SQLERRD(1) open item | procobol-engineer | high | merged | 100% | T0445 (same description/ir sql files) |
| [T0483](tasks/done/T0483-mf-basis-research.md) | MF BASIS: research what the manuals define (T0464-a1) | manual-researcher | high | merged | 100% | claims: docs/evidence, task Result |
| [T0484](tasks/done/T0484-mf-basis-implement.md) | MF BASIS in preprocessing (T0464-a2) | grammar-engineer | high | merged | 100% | T0483, T0480 |
| [T0485](tasks/done/T0485-mf-syntax-refused-3-8-16.md) | MF syntax refused at 3.0-8.0 and level 16, in Cobol.kg (T0464-c) | grammar-engineer | high | merged | 100% | T0463 |
| [T0486](tasks/done/T0486-mf-ed21-images-marks.md) | Fetch 19 missing English ED 2.1 images; drop MF<16..18 marks they disprove (T0464-d) | grammar-engineer | high | merged | 100% | commits: 010047024 776513d2b |
| [T0487](tasks/done/T0487-mf-strict-16-18.md) | MF strict gaps at levels 16-18 (T0464-e) | grammar-engineer | high | merged | 100% | T0485, T0486 |
| [T0488](tasks/done/T0488-mf-2x-out-of-partial.md) | MF diagrams: take 2.x out of partial (T0464-f) | grammar-engineer | high | merged | 100% | T0487 |
| [T0489](tasks/done/T0489-mf-strict-19-22-native.md) | MF strict gaps at 19-22, native statements (T0464-g) | grammar-engineer | high | merged | 100% | T0488 |
| [T0490](tasks/done/T0490-mf-strict-19-22-managed.md) | MF strict gaps at 19-22, managed syntax (T0464-h) | grammar-engineer | high | merged | 100% | T0489 |
| [T0491](tasks/done/T0491-mf-se40sp1-gif-census.md) | Server Express 4.0 SP1 GIF byte census (T0464-i) | manual-researcher | high | merged | 100% | claims: tools/mf-manuals, reference/micro-focus SE 4.0 SP1 |
| [T0495](tasks/done/T0495-mf23-file-mapping-check.md) | MF 2.3 (levels 16-18) file-name mapping checked against the VC 2.3 U2 ja pages (dd_ only, ';' path lists on UNIX?) | manual-researcher | high | merged | 100% | claims: research first (task Result, docs/evidence); code later in crates/cobaltite-runtime/src/files.rs after T0243 |
| [T0498](tasks/done/T0498-openesql-part2-split.md) | OpenESQL part 2: split the rest into tasks | pm | high | merged | 100% | T0144 |
| [T0499](tasks/done/T0499-mf-file-mapping-23-code.md) | MF file-name mapping fixes from T0495 (path lists, COBCONFIG_, COBDATA, $x), Rust and Java | runtime-engineer | high | merged | 100% | T0243 |
| [T0500](tasks/done/T0500-ansi-dynamic-length-byte-order.md) | ANSI dynamic SQL DATA length field in machine byte order (TYPE 9/15/94/95); SQLADR COMP refusal as USQ053 | procobol-engineer | high | merged | 100% | T0445 |
| [T0501](tasks/done/T0501-raw-fetch-into-varraw.md) | RAW column fetched into VAR RAW/VARRAW host variable gives hex text, not bytes (real database) | procobol-engineer | high | merged | 100% | T0445 |
| [T0503](tasks/done/T0503-mf32-cobconfig-tuners.md) | MF 3.2 cobconfig: its own tuner list (Vol 2 ch 26) instead of 11.0's | runtime-engineer | high | merged | 100% | T0243, T0499 |
| [T0504](tasks/done/T0504-mf-file-mapping-points.md) | MF file-name mapping: manual-silent refusals as registered points (policy plumbing in files.rs) | runtime-engineer | high | merged | 100% | T0243, T0499 |
| [T0505](tasks/done/T0505-mf-prototype-data-no-section.md) | MF: prototype or method with data but without the header of its section | grammar-engineer | high | merged | 100% | T0463 |
| [T0506](tasks/done/T0506-db-path-text-bind-cut.md) | plsql=database: text bind over 8191 chars silently cut when NLS_LANG differs from the database set | procobol-engineer | high | merged | 100% | T0455 |
| [T0507](tasks/done/T0507-mf-alphastart-range.md) | MF ALPHASTART: accept every number the page allows (now only 0 and 1) | runtime-engineer | high | merged | 100% | T0463, T0496 |
| [T0509](tasks/done/T0509-openesql-dirty-flag-fixes.md) | OpenESQL: no-row UPDATE/DELETE marks connection dirty; side-effect SELECT; CONNECT RESET with uncommitted; small open items | runtime-engineer | high | merged | 100% | T0144 |
| [T0510](tasks/done/T0510-openesql-dynamic-sql.md) | OpenESQL through ODBC: dynamic SQL (PREPARE, EXECUTE, EXECUTE IMMEDIATE, DESCRIBE) | runtime-engineer | high | merged | 100% | T0509 |
| [T0511](tasks/done/T0511-openesql-cursors-connections.md) | OpenESQL through ODBC: scrollable cursors, CURRENT OF, SET CONNECTION, statement prefixes | runtime-engineer | high | merged | 100% | T0510 |
| [T0512](tasks/done/T0512-openesql-host-tables-types.md) | OpenESQL through ODBC: host tables, binary columns, COMP-1/2 as SQL_DOUBLE, texts cut with SQLWARN1 | runtime-engineer | high | merged | 100% | T0511 |
| [T0513](tasks/done/T0513-openesql-procedures-init.md) | OpenESQL through ODBC: stored procedures (CALL), INIT auto-connect | runtime-engineer | high | merged | 100% | T0512 |
| [T0516](tasks/done/T0516-returning-raw-varraw.md) | RETURNING a RAW column into a VARRAW host variable arrives as hex text | procobol-engineer | high | merged | 100% | T0501 |
| [T0517](tasks/done/T0517-varraw-group-bytes.md) | A VARRAW / LONG VARRAW group (length + data) cannot take bytes | procobol-engineer | high | merged | 100% | T0516 (same branch, after it) |
| [T0518](tasks/done/T0518-raw-length-mismatch.md) | RAW longer or shorter than a fixed VAR RAW item or the VARRAW data: what Oracle does | procobol-engineer | high | merged | 100% | T0501 |
| [T0519](tasks/done/T0519-ansi-descriptor-raw-fetch.md) | FETCH INTO an ANSI descriptor item of TYPE 23/15 (RAW/VARRAW) probably gives hex, not bytes | procobol-engineer | high | merged | 100% | T0516 (same branch, after it) |
| [T0520](tasks/done/T0520-flaky-samecharset-table.md) | One-off: samecharset-table-interpreter (compiled) ran instead of being refused | procobol-engineer | high | merged | 100% | T0455 |
| [T0521](tasks/done/T0521-openesql-change-messages.md) | OpenESQL: misleading change messages (FOR UPDATE locks; MySQL DDL implicit commit) | procobol-engineer | high | merged | 100% | T0509 |
| [T0522](tasks/done/T0522-statements-after-release.md) | Statements after COMMIT/ROLLBACK RELEASE run instead of failing | procobol-engineer | high | merged | 100% | T0508 |
| [T0523](tasks/done/T0523-lob-open-rw-unlocked.md) | OPEN READ WRITE of a LOB whose row is not locked succeeds with the answers (Oracle: ORA-22292) | procobol-engineer | high | merged | 100% | T0508 |
| [T0524](tasks/done/T0524-lob-copy-nothing-db.md) | LOB COPY/LOAD of nothing: database path skips, answers pad; databases.md wording | procobol-engineer | high | merged | 100% | T0508 |
| [T0525](tasks/done/T0525-raw-hex-remaining-paths.md) | RAW still arrives as hex: GET DESCRIPTOR without DATA, Java DBMS_SQL route, SQLDA SELDVTYP 23 | procobol-engineer | high | merged | 100% | T0519 |
| [T0526](tasks/done/T0526-var-raw-in-plsql-block.md) | VAR RAW host variable in a PL/SQL block is refused (valid code) | procobol-engineer | high | merged | 100% | T0533 T0535 T0541 |
| [T0527](tasks/done/T0527-mf32-open-key-check.md) | MF 3.2: OPEN checks keys (status 39) although 3.2 does so only with isam_open_key_check=TRUE | runtime-engineer | high | merged | 100% | T0503 |
| [T0529](tasks/done/T0529-openesql-describe-odbc.md) | OpenESQL through ODBC: DESCRIBE, PREPARE INTO, USING/INTO DESCRIPTOR (SQLDA from ODBC types) | procobol-engineer | high | merged | 100% | T0510 |
| [T0530](tasks/done/T0530-core-keywords-in-scope.md) | cobaltite-core: keywords in scope skip later Scoped rules of the same short name; %not inner match taken as furthest match in errors | grammar-engineer | high | merged | 100% | T0485 |
| [T0531](tasks/done/T0531-mf-rewrite-literal-example-conflict.md) | MF 2.1-2.2U2: REWRITE collection FROM a literal: the example allows it, the picture does not (GUID-54161CCB) | manual-researcher | high | merged | 100% | T0485 |
| [T0532](tasks/done/T0532-sqlerrd5-parse-offset.md) | Pro*COBOL: SQLERRD(5) (parse error offset) is never set; programs read a stale value | procobol-engineer | high | merged | 100% | T0473 |
| [T0533](tasks/done/T0533-dpi1019-unclear-refusal.md) | plsql=database: incoming text over 8191 chars ends with an unclear 'Oracle client failed: DPI-1019' refusal | procobol-engineer | high | merged | 100% | T0506 |
| [T0535](tasks/done/T0535-mixed-set-tables-national-cut.md) | plsql=database, mixed sets: VARCHAR2 host-table elements and national binds are not checked for a silent cut | procobol-engineer | high | merged | 100% | T0506 |
| [T0536](tasks/done/T0536-mf-rewrite-literal-from-2-1.md) | MF grammar: REWRITE collection FROM a literal from 2.1 (T0531 ruling) | grammar-engineer | high | merged | 100% | T0485 |
| [T0538](tasks/done/T0538-cursors-survive-release.md) | Pro*COBOL: cursors and prepared statements survive RELEASE and a new CONNECT | procobol-engineer | high | merged | 100% | T0522 |
| [T0539](tasks/done/T0539-openesql-current-of-behavior.md) | OpenESQL through ODBC: WHERE CURRENT OF, and cursors that scroll through BEHAVIOR (concurrency to the driver) | runtime-engineer | high | merged | 100% | T0511 |
| [T0540](tasks/done/T0540-openesql-statement-prefixes.md) | OpenESQL: statement prefixes are not parsed | grammar-engineer | high | merged | 100% | T0511 |
| [T0541](tasks/done/T0541-varraw-rest-zero-filled.md) | After a short RAW, the rest of a VARRAW's data is set to zero bytes, which no page states | procobol-engineer | high | merged | 100% | T0518 |
| [T0544](tasks/done/T0544-indicator-minus-2.md) | Pro*COBOL: indicator -2 (length too large for the indicator) not done; host variable written before the 'does not fit' stop | procobol-engineer | high | merged | 100% | T0518 |
| [T0545](tasks/done/T0545-openesql-scroll-option-choice.md) | OpenESQL: a cursor declared SCROLL (or DYNAMIC) is refused when the driver lacks that option, though OpenESQL may pick any supported option | runtime-engineer | high | merged | 100% | T0539 T0541 T0543 T0512 |
| [T0546](tasks/done/T0546-openesql-describe-select-list.md) | OpenESQL: DESCRIBE SELECT LIST FOR and DESCRIBE BIND VARIABLES FOR are refused at lowering (valid MF code) | runtime-engineer | high | merged | 100% | T0529 |
| [T0548](tasks/done/T0548-keywords-in-scope-by-rule.md) | Core: keywords in scope keyed by rule, with the grammar fixes it needs | grammar-engineer | high | merged | 100% | T0530 T0505 T0536 |
| [T0549](tasks/done/T0549-typedef-level-77.md) | Research: TYPEDEF at level 77 (manual example sample.cpy vs syntax rule HRLHLHPDF40P) | manual-researcher | high | merged | 100% | updated: 2026-12-25 17:44 |
| [T0550](tasks/done/T0550-typedef-level-77.md) | MF: accept TYPEDEF at level 77 (elementary), as level 01 | runtime-engineer | high | merged | 100% | T0505 |
| [T0551](tasks/done/T0551-size-text-bind-to-value.md) | Pro*COBOL: size a text bind to its value, so texts over 8191 characters run instead of being refused | procobol-engineer | high | merged | 100% | T0533 T0535 |
| [T0552](tasks/done/T0552-closed-cursor-statements.md) | Pro*COBOL: one consistent rule for statements on a closed cursor (made-up ORA-01001, CLOSE gives 0) | procobol-engineer | high | merged | 100% | T0538 |
| [T0554](tasks/done/T0554-openesql-mysql-commit-new-paths.md) | OpenESQL: does the MySQL implicit-commit check cover T0511's SET CONNECTION and scrolling-cursor paths? | procobol-engineer | high | merged | 100% | claims: crates/cobaltite-description OpenESQL ODBC paths (to_odbc.rs, odbc.rs), Java equivalent |
| [T0556](tasks/done/T0556-open-after-unknown-mark.md) | Pro*COBOL: a file OPEN ends with 'storage not known' after a USQ035/USQ076 mark the program never reads | runtime-engineer | high | merged | 100% | T0532 |
| [T0558](tasks/done/T0558-connect-at-using-procobol.md) | Pro*COBOL CONNECT ... AT db USING :s refused as OpenESQL syntax | procobol-engineer | high | merged | 100% | T0552 |
| [T0559](tasks/done/T0559-open-open-cursor-ansi.md) | OPEN of an already open cursor under MODE=ANSI: SQL-02117 per Precompilers 1.8 Table 6-4 | procobol-engineer | high | merged | 100% | T0552 |
| [T0561](tasks/done/T0561-indicator-minus-2-descriptors.md) | Indicator -2 for ANSI descriptor REF INDICATOR and Method 4 SQLDA indicators | procobol-engineer | high | merged | 100% | T0541 |
| [T0564](tasks/done/T0564-names-elsewhere-words.md) | Words a dialect does not reserve but the grammar treats as keywords (names_elsewhere.tsv), MF first | grammar-engineer | high | merged | 100% | T0548 |
| [T0569](tasks/done/T0569-host-table-element-bind-size.md) | Host-table elements in a PL/SQL block still bound as VARCHAR2(8000): an element over 8000 characters can hit the unclear DPI-1019 | procobol-engineer | high | merged | 100% | T0551 T0571 |
| [T0570](tasks/done/T0570-plsql-interp-text-bind-size.md) | PL/SQL interpreter text_bind does not follow the T0551 bind sizes: values of 24573-32767 bytes differ from the database path | procobol-engineer | high | merged | 100% | T0551 T0571 |
| [T0571](tasks/done/T0571-inout-varchar-declared-length.md) | Bind a PIC X (PICX=VARCHAR2) of a PL/SQL block or CALL by its declared length (Pro*COBOL 10.2 4-8, 4-23); a VARCHAR stays sized by its length field (4-21, 6-2, 6-8) | procobol-engineer | high | merged | 100% | T0551 |
| [T0574](tasks/done/T0574-ansi14-close-on-commit.md) | MODE=ANSI14 without CLOSE_ON_COMMIT: pages disagree whether COMMIT/ROLLBACK closes all explicit cursors (3-10, 3-12, 14-11 vs Table 14-1) | manual-researcher | high | merged | 100% | T0559 |
| [T0575](tasks/done/T0575-usq080-ansi14-close-on-commit.md) | USQ080: MODE=ANSI14/ISO14 without CLOSE_ON_COMMIT, whether COMMIT/ROLLBACK closes all explicit cursors (pages disagree) - refuse by default | procobol-engineer | high | merged | 100% | T0559 T0574 |
| [T0576](tasks/done/T0576-openesql-fetch-tables-sqlerrd3.md) | OpenESQL FETCH into host tables: SQLERRD(3) is cumulative in sql.rs answered (HRDBRHESQL0I: rows of this FETCH only); then enable FETCH into tables | runtime-engineer | high | merged | 100% | T0512 T0559 |
| [T0577](tasks/done/T0577-openesql-call-no-connection.md) | OpenESQL SQL{CALL P(:NAMES)} with kind=postgresql and no connection ends Ok(0) with no -19701 and no refusal | runtime-engineer | high | merged | 100% | T0512 T0576 |
| [T0578](tasks/done/T0578-retire-todo-md.md) | Delete docs/todo.md: every open item becomes a ledger task, conclusions go to the docs, doc links fixed | docs-writer | high | merged | 100% | claims: docs/todo.md, docs/zh/todo.md, docs/ja/todo.md, AGENTS.md, README*.md, docs/** links to todo.md, tools/docs-split |
| [T0579](tasks/done/T0579-todo-refs-in-code.md) | Replace the ~1500 docs/todo.md references in code, tests and diagram specs by ledger task ids | grammar-engineer | high | merged | 100% | T0578 |
| [T0580](tasks/done/T0580-openesql-host-tables-rest.md) | OpenESQL host tables in EXECUTE, OPEN and CALL; VARBINARY; hex COMP-1/2 parameter test | runtime-engineer | high | merged | 100% | T0512 T0576 |
| [T0582](tasks/done/T0582-oracle-connect-flaky.md) | Make the intermittent SQLCODE -1012 in the cli Oracle suite diagnosable and fix its cause | procobol-engineer | high | merged | 100% | claims: apps/cobaltite-cli/tests (oracle test programs' CONNECT checks), tools/oracle-test.sh logging |
| [T0588](tasks/done/T0588-mq-graph-export.md) | CFG/DFD export of the remaining MQ calls and MQOD fields | runtime-engineer | high | merged | 100% | started: 2026-12-26 00:20 |
| [T0589](tasks/done/T0589-opentp1-impl.md) | OpenTP1: implement the split proposed in T0066 | runtime-engineer | high | merged | 100% | claims: OpenTP1 runtime (see T0066 Result) |
| [T0592](tasks/done/T0592-mf-dialect-rm-bs2000.md) | MF DIALECT\"RM\" and DIALECT\"BS2000\": find what the manuals define, then support or refuse with pages | manual-researcher | high | merged | 100% | started: 2026-12-25 23:46 |
| [T0594](tasks/done/T0594-mf-dialect-rm-versions.md) | DIALECT"RM" per version (R1) | runtime-engineer | high | merged | 100% | T0592 |
| [T0595](tasks/done/T0595-mf-callconv-1024.md) | Call convention 1024: RETURNING as first parameter (R2) | runtime-engineer | high | merged | 100% | T0594 |
| [T0596](tasks/done/T0596-mf-rm-binary-storage.md) | RM binary storage, BINARY(n), SYNC (R3) | runtime-engineer | high | merged | 100% | T0594 |
| [T0597](tasks/done/T0597-mf-comp-unpacked-printer.md) | COMP"UNPACKED" decision and ASSIGN-PRINTER"" (R4) | manual-researcher | high | merged | 100% | T0592 |
| [T0598](tasks/done/T0598-mf-rm-files.md) | RM status codes, locks and clauses under DIALECT\"RM\" (R5, split b) | runtime-engineer | high | merged | 100% | T0693 T0672 |
| [T0599](tasks/done/T0599-mf-rm-syntax.md) | RM syntax and semantics under DIALECT"RM" (R6) | grammar-engineer | high | merged | 100% | T0594 |
| [T0601](tasks/done/T0601-openesql-for-cap-scope.md) | OpenESQL FOR cap: scope beyond FETCH/INSERT, SELECT INTO test, ODBC no-row warnings | procobol-engineer | high | merged | 100% | T0576 T0580 |
| [T0602](tasks/done/T0602-mq-graph-followups.md) | MQ graph: MQOD fields from ObjectRecPtr on; option structures of the 7 added calls | runtime-engineer | high | merged | 100% | T0588 |
| [T0603](tasks/done/T0603-mf-comp-unpacked-storage.md) | COMP"UNPACKED" storage (RM bytes 00h-09h, sign 0Ch/0Dh) | runtime-engineer | high | merged | 100% | T0594 T0597 |
| [T0604](tasks/done/T0604-mf-assign-printer-empty.md) | ASSIGN-PRINTER() / "" : printer file named after the SELECT name | runtime-engineer | high | merged | 100% | T0594 T0597 T0603 |
| [T0605](tasks/done/T0605-oracle-shared-cursor-binds.md) | Shared Oracle cursor: same statement text with different bind lengths in run and Java | procobol-engineer | high | merged | 100% | T0551 |
| [T0606](tasks/done/T0606-dialect-foldcopyname-kept.md) | DIALECT list without FOLDCOPYNAME drops an earlier FOLDCOPYNAME (ACU, RM) | grammar-engineer | high | merged | 100% | T0594 T0564 |
| [T0607](tasks/done/T0607-opentp1-spp-mainloop.md) | OpenTP1: SPP service programs and MAINLOOP | runtime-engineer | high | merged | 100% | T0589 |
| [T0608](tasks/done/T0608-opentp1-mcf-tcpip.md) | OpenTP1: MCF on TCP/IP | runtime-engineer | high | merged | 100% | T0607 |
| [T0609](tasks/done/T0609-opentp1-dam-tam.md) | OpenTP1: DAM/TAM | runtime-engineer | high | merged | 100% | T0589 |
| [T0610](tasks/done/T0610-opentp1-xatmi-tx.md) | OpenTP1: XATMI/TX | runtime-engineer | high | merged | 100% | T0589 |
| [T0611](tasks/done/T0611-opentp1-jnl-ujput.md) | OpenTP1: JNL UJPUT (where user journals go: decide) | runtime-engineer | high | merged | 100% | T0589 |
| [T0614](tasks/done/T0614-hitachi-execution-rules.md) | HITACHI execution rules (cobaltite run refuses HITACHI programs as a whole, HITACHI-run.toml) | runtime-engineer | high | merged | 95% | T0589 T0607 T0608 T0609 T0610 T0611 |
| [T0616](tasks/done/T0616-openesql-level49-varbinary-rowid.md) | OpenESQL binary host variables: level-49 VARBINARY, ROWID, non-ASCII bytes under Shift_JIS, LONG-VARBINARY levels and dialect, NULL before length | procobol-engineer | high | merged | 100% | T0580 |
| [T0618](tasks/done/T0618-opentp1-manual-b0.md) | OpenTP1 manuals T0589 rests on (3000-3-D51-A0, D54-A0, D50-D0, D55-B0) into reference/; what changed in D55-B0 | manual-researcher | high | merged | 100% | claims: reference/ (Hitachi OpenTP1), docs/evidence |
| [T0619](tasks/done/T0619-mf-managed-words-native.md) | MF: words of managed COBOL (NEW, DECIMAL, CREATE, RAISE, AWAIT, END-TRY, END-SYNC) as data names in native programs | grammar-engineer | high | merged | 100% | T0564 |
| [T0621](tasks/done/T0621-mf-with-phrases-not-in-mf.md) | MF DISPLAY/ACCEPT WITH: BOLD, BLINKING, UNDERLINED, COLOR, SCROLL taken as phrases though MF lacks them | grammar-engineer | high | merged | 100% | T0564 |
| [T0622](tasks/done/T0622-oracle-insert-table-alias.md) | Pro*COBOL static SQL: INSERT INTO t alias (cols) VALUES refused as not understood | procobol-engineer | high | merged | 100% | T0605 |
| [T0623](tasks/done/T0623-java-clob-concat-sjis-1489.md) | Java, JA16SJIS client and database: INSERT INTO t VALUES (:1 || n) into a CLOB gives ORA-01489, run stores the row | procobol-engineer | high | merged | 100% | T0605 |
| [T0624](tasks/done/T0624-openesql-set-option-diagnostics.md) | OpenESQL through ODBC: execute SET OPTION (LOGINTIME before CONNECT), SET :h = CURRENT CONNECTION/DATABASE, GET DIAGNOSTICS, SET TRACELEVEL, GET HENV, BIND CONNECTION | runtime-engineer | high | merged | 100% | T0577 |
| [T0626](tasks/done/T0626-java-plsql-bind-size-silent-cut.md) | Java: SQL inside a PL/SQL block with a short VARCHAR2 bind cuts text to 4000 bytes silently (RPAD) or gives ORA-01489; run gives the longer text | procobol-engineer | high | merged | 100% | T0623 |
| [T0627](tasks/done/T0627-oracle-insert-set-by-name.md) | Pro*COBOL: INSERT ... SET and BY NAME / BY POSITION (insert_set_clause, by_name_position_clause of SQL Language Reference 26) | procobol-engineer | high | merged | 100% | T0622 |
| [T0628](tasks/done/T0628-opentp1-shared-files.md) | OpenTP1: files shared by the processes of a run (write-through of indexed and relative files, record locks between processes) | runtime-engineer | high | merged | 100% | T0607 |
| [T0629](tasks/done/T0629-mf-dialect-defaults-research.md) | DIALECT\"MF\": does it reset earlier COPYSEARCH, TRUNCINC, INC-FORMAT, NOPANVALET-INCLUDES-IN-COMMENTS (not named in its list) | manual-researcher | high | merged | 100% | T0606 |
| [T0631](tasks/done/T0631-graph-merge-update-from-columns.md) | Graph: columns of MERGE (aliases) and of OpenESQL UPDATE ... FROM are wrong or missing | procobol-engineer | high | merged | 100% | T0622 |
| [T0632](tasks/done/T0632-method4-indicator-width.md) | Pro*COBOL Method 4: SELDI/BNDDI indicators are read and written as 4 bytes, Oracle's samples declare PIC S9(4) COMP | manual-researcher (step 1), procobol-engineer (step 2) | high | merged | 100% | T0561, T0622, T0623, T0571 |
| [T0633](tasks/done/T0633-graph-openesql-update-from.md) | OpenESQL UPDATE ... FROM: the grammar skips the FROM in SET, so its tables and columns have no edge in the graph | grammar-engineer | high | merged | 100% | T0631, T0624 |
| [T0634](tasks/done/T0634-varchar-short-length-field-output.md) | Pro*COBOL: a VARCHAR whose length field is short gets a longer value of a PL/SQL block whole; no guide read says what Oracle does | manual-researcher, then procobol-engineer | high | merged | 100% | T0571 |
| [T0635](tasks/done/T0635-graph-insert-all-and-false-columns.md) | Graph: INSERT ALL / FIRST has no edge to its target tables; SYSTIMESTAMP and PL/SQL variables become columns read | procobol-engineer | high | merged | 100% | T0631 |
| [T0636](tasks/done/T0636-mf-dialect-keeps-other-directives.md) | Micro Focus: DIALECT\"MF\" / \"ROCKET\" drops COPYSEARCH, TRUNCINC, INC-FORMAT, NOPANVALET-INCLUDES-IN-COMMENTS, though its list does not set them | grammar-engineer | high | merged | 100% | T0606, T0620, T0629 |
| [T0637](tasks/done/T0637-openesql-remaining-options.md) | OpenESQL: the remaining options of SET OPTION, ROW_NUMBER and COLUMN_NUMBER of GET DIAGNOSTICS; inventory rows of USQ081 to USQ090 | procobol-engineer | high | merged | 100% | T0624 |
| [T0638](tasks/done/T0638-mf-assign-to-printer-unix-lpt1.md) | Micro Focus on UNIX: ASSIGN TO PRINTER without a name is refused; the manual writes it to LPT1 (dd_LPT1) | runtime-engineer | high | merged | 100% | T0604 |
| [T0639](tasks/done/T0639-mf-other-dialects-whole-lists.md) | Micro Focus: OSVS, DOSVS, VSC2x, COBOL37x, ENTCOBOL, MVS, OS390, BS2000, ISO2002 do not reset FLAGSTD, PROGID-COMMENT (six: COMS85), which their lists name | runtime-engineer | high | merged | 100% | T0636 |
| [T0640](tasks/done/T0640-mf-printer-pipe-and-printer-n.md) | Micro Focus on UNIX: dd_LPT1=\">lp\" (pipe to a printer or command) is refused at OPEN; ASSIGN TO PRINTER-1 without a name (LPT2) unsupported | runtime-engineer | high | merged | 100% | T0638 |
| [T0641](tasks/done/T0641-mf-two-files-one-path-open.md) | Micro Focus: two files of one run unit open at once on the same path overwrite each other silently | manual-researcher, then runtime-engineer | high | merged | 100% | T0638, T0607 |
| [T0643](tasks/done/T0643-ansi-descriptor-indicator-comp5.md) | Pro*COBOL ANSI descriptors: an INDICATOR host variable of PIC S9(4) COMP-5 is refused | manual-researcher, then procobol-engineer | high | merged | 100% | T0561 |
| [T0645](tasks/done/T0645-method4-fetch-sqlwarn1.md) | Pro*COBOL Method 4: a FETCH that cuts a text sets no SQLWARN1, and gives no sign without an indicator | procobol-engineer | high | merged | 100% | T0632 |
| [T0647](tasks/done/T0647-sql-number-into-comp5-range.md) | Pro*COBOL, Micro Focus rules: an SQL number of 10000 to 32767 into PIC S9(4) COMP-5 is refused, though the item holds it | procobol-engineer | high | merged | 100% | T0643 |
| [T0648](tasks/done/T0648-sql-number-into-comp-trunc.md) | Pro*COBOL, Micro Focus rules with TRUNC\"ANSI\" (the default): an SQL number of 10000 to 32767 into PIC S9(4) COMP is refused | procobol-engineer | high | merged | 100% | T0647 |
| [T0649](tasks/done/T0649-java-comp-digits-overflow.md) | Java - arithmetic on COMP holding more than its PICTURE | procobol-engineer | high | merged | 100% | T0648 |
| [T0650](tasks/done/T0650-java-comp-beyond-picture-without-sql.md) | Java - COMP filled beyond its PICTURE without SQL gives a wrong number | java-engineer | high | merged | 100% | T0649 |
| [T0651](tasks/done/T0651-mf-input-twice-exclusive.md) | Micro Focus - two OPEN INPUT of one path with LOCKING IS EXCLUSIVE | manual-researcher | high | merged | 100% | T0641 |
| [T0652](tasks/done/T0652-graph-with-interval-tests.md) | Graph SQL - tests for WITH in HAVING and CONNECT BY, and a real column INTERVAL | grammar-engineer | high | merged | 100% | T0633 |
| [T0653](tasks/done/T0653-description-numbers-lose-digits.md) | Description answers above 9223372036854775807 lose digits; message names the group instead of its length field | procobol-engineer | high | merged | 100% | T0649 |
| [T0655](tasks/done/T0655-unsigned-16-byte-binary-top-bit.md) | run - a 16-byte unsigned BINARY with the top bit set is read as a negative number | runtime-engineer | high | merged | 100% | T0650 |
| [T0656](tasks/done/T0656-host-tables-of-raw-in-blocks.md) | Pro*COBOL - host tables of RAW in a PL/SQL block are refused (valid code) | procobol-engineer | high | merged | 100% | T0526 |
| [T0657](tasks/done/T0657-mf-program-prototypes-callconv.md) | Micro Focus - program prototypes (IS PROTOTYPE), for call conventions | manual-researcher | high | merged | 100% | T0595 |
| [T0658](tasks/done/T0658-dataflow-giving-item-1024.md) | Data flow - the RETURNING item of a CALL with convention 1024 is also read by the called program | runtime-engineer | high | merged | 100% | T0595 |
| [T0659](tasks/done/T0659-block-bind-size-item-or-32767.md) | Pro*COBOL - size of OUT and IN OUT binds in a block, the item's or 32767 (text and RAW) | procobol-engineer | high | merged | 100% | T0526 |
| [T0660](tasks/done/T0660-mf-compx-comp5-38-digits.md) | Micro Focus - COMP-X and COMP-5 of 19 to 38 digits or X(9) to X(16) have no layout (valid code) | runtime-engineer | high | merged | 100% | T0655 |
| [T0661](tasks/done/T0661-mf-call-giving-nonnumeric.md) | Micro Focus - CALL ... GIVING/RETURNING of a nonnumeric item with convention 0 is refused | runtime-engineer | high | merged | 100% | T0595 |
| [T0662](tasks/done/T0662-java-empty-varchar-in-of-block.md) | Java - an empty VARCHAR given IN to a PL/SQL block comes back NULL | procobol-engineer | high | merged | 100% | T0526 |
| [T0663](tasks/done/T0663-routines-ignore-returning.md) | Micro Focus - run-time routines ignore RETURNING/GIVING of their CALL silently | runtime-engineer | high | merged | 100% | T0661 |
| [T0665](tasks/done/T0665-mask-passwords-other-sql.md) | Mask passwords in SQL other than CONNECT (CREATE or ALTER USER ... IDENTIFIED BY, database links) | procobol-engineer | high | merged | 0% | T0513 |
| [T0666](tasks/done/T0666-mf-shared-record-store-locks.md) | Micro Focus - one record store per path for indexed files (split piece 2; holds the research for T0666 to T0676) | runtime-engineer | high | merged | 100% | T0667 |
| [T0667](tasks/done/T0667-mf-lock-mode-sharing-sequential.md) | Micro Focus - LOCK MODE, SHARING, OPEN WITH LOCK, READ lock phrases for a file opened once (split piece 1) | runtime-engineer | high | merged | 100% | T0628 |
| [T0668](tasks/done/T0668-mf-set-arithmetic-levels.md) | Micro Focus - $SET ARITHMETIC refused at every level whose manual forbids it | runtime-engineer | high | merged | 100% | T0660 |
| [T0669](tasks/done/T0669-binary-sizes-follow-up.md) | Binary sizes - rule file sizes kept under P64, large CICS literals, SQL host variables over 8 bytes | runtime-engineer | high | merged | 100% | T0660 |
| [T0670](tasks/done/T0670-opentp1-files-two-runs.md) | OpenTP1 - two separate runs on the same DAM or TAM files | runtime-engineer | high | merged | 100% | T0609 |
| [T0672](tasks/done/T0672-mf-record-locks.md) | Micro Focus - record locks per opening, relative and indexed files, in run (split piece 3) | runtime-engineer | high | merged | 100% | T0666 |
| [T0673](tasks/done/T0673-mf-record-locks-java-native.md) | Micro Focus - record locks in Java and compiled programs (split piece 4) | runtime-engineer | high | merged | 100% | T0672 |
| [T0674](tasks/done/T0674-mf-shared-sequential-files.md) | Micro Focus - shared record sequential and line sequential files (split piece 5) | runtime-engineer | high | merged | 100% | T0672 |
| [T0675](tasks/done/T0675-opentp1-processes-record-locks.md) | Micro Focus - OpenTP1 processes on the same store and record locks (split piece 6) | runtime-engineer | high | merged | 100% | T0672, T0844 |
| [T0676](tasks/done/T0676-mf-files-two-runs.md) | Micro Focus - two separate cobaltite runs that update one relative or indexed file lose updates silently | runtime-engineer | high | merged | 100% | T0628 |
| [T0677](tasks/done/T0677-mf-prototypes-run-past.md) | Micro Focus - call prototypes (IS EXTERNAL): run a source that holds them (piece A) | runtime-engineer | high | merged | 100% | T0595, T0661 |
| [T0678](tasks/done/T0678-mf-prototypes-checks.md) | Micro Focus - checks of CALL literal against its prototype (piece B) | runtime-engineer | high | merged | 100% | T0677 |
| [T0679](tasks/done/T0679-mf-prototypes-derived-phrases.md) | Micro Focus - phrases a CALL takes from its prototype (piece C) | runtime-engineer | high | merged | 100% | T0678 |
| [T0681](tasks/done/T0681-mf-prototypes-1024.md) | Micro Focus - call convention 1024 through a prototype (piece E) | runtime-engineer | high | merged | 100% | T0679 |
| [T0682](tasks/done/T0682-mf-prototype-directive-and-iso.md) | Micro Focus - directive PROTOTYPE and IS PROTOTYPE with CALL ... AS (pieces F and G) | runtime-engineer | high | merged | 100% | T0679 |
| [T0683](tasks/done/T0683-mf-cblproto-cpy.md) | Micro Focus - cblproto.cpy (piece H) | grammar-engineer | high | merged | 100% | T0679 |
| [T0685](tasks/done/T0685-postgresql-calls-follow-up.md) | OpenESQL - calls of PostgreSQL routines, points left from T0513 | procobol-engineer | high | merged | 100% | T0513 |
| [T0686](tasks/done/T0686-only-given-host-tables-null.md) | Pro*COBOL - elements of a host table that a block only gives values: Oracle gives NULL, our PL/SQL interpreter and the description answers keep them | procobol-engineer | high | merged | 100% | T0656 |
| [T0687](tasks/done/T0687-rm-file-formats-research.md) | Micro Focus - file formats of RM/COBOL (FILETYPE"21", IDXFORMAT"21"), research | manual-researcher | high | merged | 100% |  |
| [T0688](tasks/done/T0688-rules-as-data-design.md) | Rules as data - design and inventory | runtime-engineer | high | merged | 100% |  |
| [T0689](tasks/done/T0689-rules-as-data-dialect-lists.md) | Rules as data - the DIALECT lists of Micro Focus into rule files | runtime-engineer | high | merged | 100% | T0688 |
| [T0690](tasks/done/T0690-rules-as-data-directives.md) | Rules as data - the directives and their versions into rule files; options.rs split by vendor | runtime-engineer | high | merged | 100% | T0689, T0697 |
| [T0691](tasks/done/T0691-rules-as-data-no-dialect-names.md) | Rules as data - questions for the dialect's name outside the rules become rules | runtime-engineer | high | merged | 100% | T0688, T0853 |
| [T0692](tasks/done/T0692-mf-entcobol-four-directives.md) | Micro Focus - DIALECT"ENTCOBOL", "VSC23", "COBOL370", "OS390": the directives which keep them refused (COBFSTATCONV, HOSTFD, INDD, OUTDD), research | manual-researcher | high | merged | 100% | T0688 |
| [T0693](tasks/done/T0693-mf-filetype-21-accepted.md) | Micro Focus - FILETYPE"21" accepted; only indexed files of RM format are refused, at OPEN (split a) | runtime-engineer | high | merged | 100% | T0690 |
| [T0694](tasks/done/T0694-mf-interop-rm-sequential.md) | Micro Focus - INTEROP=RM for fixed and line sequential files (split c) | runtime-engineer | high | merged | 100% | T0693 |
| [T0695](tasks/done/T0695-mf-idxformat-21-own-format.md) | Micro Focus - indexed files of IDXFORMAT"21" in our own format, with a warning (split d) | runtime-engineer | high | merged | 100% | T0693 |
| [T0697](tasks/done/T0697-rules-as-data-names.md) | Rules as data - new names of the Micro Focus versions (step 2) | runtime-engineer | high | merged | 100% | T0689 |
| [T0698](tasks/done/T0698-rules-as-data-user-overlays.md) | Rules as data - overlays by user files, rules --why, unlisted patches (step 13) | runtime-engineer | high | merged | 100% | T0690, T0853 |
| [T0701](tasks/done/T0701-claude-code-setup.md) | Improve the repo's Claude Code setup (agents, rules, skills, hooks) by the Claude Code docs | pm | high | merged | 100% |  |
| [T0703](tasks/done/T0703-windows-tests-green.md) | Windows - 105 failing tests of the GitHub run; find the defects of the product among them, make the run green | runtime-engineer | high | merged | 100% |  |
| [T0704](tasks/done/T0704-mf-hostnum-2.md) | Micro Focus - HOSTNUMMOVE"2" and HOSTNUMCOMPARE"2" as the form without a value | runtime-engineer | high | merged | 100% | T0689, T0690 |
| [T0705](tasks/done/T0705-mf-coms85-dialects.md) | Micro Focus - COMS85 of a dialect is accepted, refused at the communication syntax | runtime-engineer | high | merged | 100% | T0689, T0690 |
| [T0706](tasks/done/T0706-mf-cobfstatconv.md) | Micro Focus - COBFSTATCONV accepted, refused at the start of the run if the variable or CONVERTSTATUS is set | runtime-engineer | high | merged | 100% | T0689, T0690 |
| [T0707](tasks/done/T0707-mf-hostfd.md) | Micro Focus - HOSTFD: record areas of files that are not open | runtime-engineer | high | merged | 100% | T0689, T0690 |
| [T0708](tasks/done/T0708-mf-indd.md) | Micro Focus - INDD: ACCEPT from the external file | runtime-engineer | high | merged | 100% | T0710 |
| [T0709](tasks/done/T0709-mf-outdd.md) | Micro Focus - OUTDD: DISPLAY, EXHIBIT and TRACE to the external file | runtime-engineer | high | merged | 100% | T0708 |
| [T0710](tasks/done/T0710-mf-entcobol-dialects.md) | Micro Focus - DIALECT ENTCOBOL and the other mainframe dialects run (VSC23, VSC24, COBOL370 to 372, OS390) | runtime-engineer | high | merged | 100% | T0704, T0705, T0706, T0707, T0853 |
| [T0711](tasks/done/T0711-procobol-argument-direction.md) | Pro*COBOL Java - ask the data dictionary for the direction of an argument where compiling the block does not tell | procobol-engineer | high | merged | 100% | T0686 |
| [T0712](tasks/done/T0712-test-json-accepted-points.md) | cobaltite test --json tells the points accepted while running | runtime-engineer | high | merged | 100% | T0663 |
| [T0713](tasks/done/T0713-mf-set-library-reference.md) | Micro Focus - SET of a class library object into a reference typed for a library class or Base: misleading refusal | runtime-engineer | high | merged | 100% | T0684 |
| [T0715](tasks/done/T0715-mf-prototype-returning-size.md) | Micro Focus - RETURNING of a binary item of another size than the prototype, which RELAXED allows | runtime-engineer | high | merged | 100% | T0679 |
| [T0716](tasks/done/T0716-mf-byvalue-unsigned-literals.md) | Micro Focus - literals 128 to 255 BY VALUE for an unsigned byte (32768 on for two bytes) are refused | runtime-engineer | high | merged | 100% | T0679 |
| [T0724](tasks/done/T0724-follow-ups-of-done-tasks.md) | Pass over finished tasks: every follow-up named in a report has a task or is settled | docs-writer | high | merged | 100% |  |
| [T0730](tasks/done/T0730-mf-combined-settings-program.md) | Micro Focus and Pro*COBOL - one program set run from end to end under many settings at once | runtime-engineer | high | merged | 100% | T0676 |
| [T0732](tasks/done/T0732-reference-backup.md) | Backup of reference/: 2.7 GB of manuals exist only on this disk | pm | high | merged | 100% |  |
| [T0736](tasks/done/T0736-mf-prototype-dbcs-part-length.md) | Micro Focus - a part of a DBCS item given to a prototype with a fixed length counts characters as bytes | runtime-engineer | high | merged | 100% | T0678 |
| [T0737](tasks/done/T0737-java-charf-host-tables.md) | Java - host tables of CHARF (the default PICX) and CHARF scalars set by a PL/SQL block | java-engineer | high | merged | 100% | T0686 |
| [T0739](tasks/done/T0739-openesql-odbc-rest.md) | OpenESQL through ODBC - WHERE CURRENT OF and CALL in dynamic SQL, DESCRIBE CURSOR, other FETCH forms, BEHAVIOR=UNOPTIMIZED, SQLCODE for a missing table | procobol-engineer | high | merged | 100% | T0685, T1164 |
| [T0743](tasks/done/T0743-openesql-postgresql-dates-back.md) | OpenESQL - DATE, TIME and TIMESTAMP that come back from a PostgreSQL routine are refused as a defect of Cobaltite | procobol-engineer | high | merged | 100% | T0685 |
| [T0744](tasks/done/T0744-mf-assign-printer-names.md) | Micro Focus - ASSIGN-PRINTER"filename" and several names after ASSIGN TO PRINTER | runtime-engineer | high | merged | 100% |  |
| [T0745](tasks/done/T0745-java-object-in-linkage-group.md) | Java - an object reference in a LINKAGE group filled by the description gives Java that javac refuses | runtime-engineer | high | merged | 100% | T0684 |
| [T0746](tasks/done/T0746-procobol-config-file.md) | Pro*COBOL - read the configuration file (CONFIG=) and the system configuration file | procobol-engineer | high | merged | 100% |  |
| [T0752](tasks/done/T0752-java-text-tables-in.md) | Pro*COBOL Java - a text table that a block only reads can come back from the JDBC driver with other characters (AL32UTF8) | procobol-engineer | high | merged | 100% | T0686 |
| [T0753](tasks/done/T0753-openesql-number-into-text-message.md) | OpenESQL - a number that a PostgreSQL routine returns into a PIC X host variable is refused with a message about a description that is not in use | procobol-engineer | high | merged | 100% | T0743 |
| [T0754](tasks/done/T0754-graph-assign-external-word.md) | Graph - the file name of ASSIGN TO EXTERNAL word is not known, so programs that share a file are not joined | runtime-engineer | high | merged | 100% | T0730 |
| [T0755](tasks/done/T0755-mf-assign-several-names.md) | Micro Focus - ASSIGN TO 'a' 'b' without PRINTER, a qualified name after PRINTER, PRINT-EXT("") | runtime-engineer | high | merged | 100% | T0744 |
| [T0756](tasks/done/T0756-mf-prototype-pic-n.md) | Micro Focus - PIC N parameters in the check of a CALL against its prototype (refused as UCA034, PIC G is taken) | runtime-engineer | high | merged | 100% | T0736 |
| [T0757](tasks/done/T0757-given-values-count.md) | Pro*COBOL - valid PL/SQL blocks with ":LO..:HI" or ":A-:B" are refused with a misleading message (bound) | procobol-engineer | high | merged | 100% | T0752 |
| [T0758](tasks/done/T0758-java-long-sql-literals.md) | Pro*COBOL Java - an EXEC SQL statement longer than 65535 bytes of UTF-8 makes a Java literal that does not compile | runtime-engineer | high | merged | 100% | T0725 |
| [T0759](tasks/done/T0759-mf-assign-undeclared-word.md) | Micro Focus - ASSIGN TO an undeclared word without ASSIGN"EXTERNAL" is a data item that the program sets, but run opens a file of the name of the word | runtime-engineer | high | merged | 100% | T0754 |
| [T0760](tasks/done/T0760-mf-copy-folder-and-extension.md) | Micro Focus - COPY "SUB/BOOK.cpy" (folder and extension in the text-name) seems not to be found | grammar-engineer | high | merged | 100% | T0703 |
| [T0761](tasks/done/T0761-mf-copy-name-upper-case.md) | Micro Focus - HRLHLHCOMP02 says a text-name is always converted to upper case; it is looked for as written (HRCDRHCDIR3G) | grammar-engineer | high | merged | 100% | T0703 |
| [T0762](tasks/done/T0762-mf-assign-device-with-name.md) | Micro Focus - ASSIGN TO DISK, KEYBOARD or DISPLAY followed by a name is refused, though the keyword is then ignored | runtime-engineer | high | merged | 100% | T0755 |
| [T0763](tasks/done/T0763-missing-manuals-browser.md) | Missing manuals, searched again with a browser | manual-researcher | high | merged | 100% |  |
| [T0764](tasks/done/T0764-rewrite-deleted-record-panic.md) | A sequential REWRITE or DELETE of a record that another description of the file deleted after the READ crashes run; Java is wrong too | runtime-engineer | high | merged | 100% | T0666 |
| [T0765](tasks/done/T0765-java-charf-half-character-compare.md) | Pro*COBOL Java - a read-only CHARF that ends in half a character is a VARCHAR2 in the block, so PL/SQL does not compare it blank-padded as run does | procobol-engineer | high | merged | 100% | T0757 |
| [T0766](tasks/done/T0766-hyphen-before-parenthesis.md) | SQL: a hyphen right before a parenthesis, :A-(:B) | procobol-engineer | high | merged | 100% | T0757 |
| [T0767](tasks/done/T0767-java-charf-long-blank-padding.md) | Java: CHARF over 4000 bytes compared in a statement that builds a longer text | procobol-engineer | high | merged | 100% | T0765 |
| [T0768](tasks/done/T0768-copybook-user-guide.md) | User guide - how copybooks are found and how to set it (letters, folders, extensions) | docs-writer | high | merged | 100% | T0703, T0760, T0761 |
| [T0769](tasks/done/T0769-hyphen-parenthesis-cobol.md) | COBOL - A-(B + 1) without a colon before it is refused with "A- is not defined | procobol-engineer | high | merged | 100% | T0766 |
| [T0773](tasks/done/T0773-mf-visual-cobol-13.md) | Micro Focus - Visual COBOL and Enterprise Developer 13.0: fetch the documentation, compare with 12.0, plan the level | manual-researcher | high | merged | 100% | T0763 |
| [T0774](tasks/done/T0774-mf-usage-bit-level-14.md) | Micro Focus - USAGE BIT and boolean data at level 14, part 1: layout, strict mode, check (parts 2 to 4: T0788 to T0790) | runtime-engineer | high | merged | 100% | T0762, T0763 |
| [T0775](tasks/done/T0775-options-show-their-source.md) | Pro*COBOL - show which options are in force and where each comes from (pcbcfg.cfg, CONFIG=, project, command line, EXEC ORACLE) | procobol-engineer | high | merged | 100% | T0746 |
| [T0777](tasks/done/T0777-batch-283.md) | Batch 283 - merge, full test, push | merge-tester | high | merged | 100% |  |
| [T0781](tasks/done/T0781-mf-dialect-noapost.md) | Micro Focus - DIALECT"MF" before Server Express 4.0 sets NOAPOST, which run refuses as not supported | runtime-engineer | high | merged | 100% | T0777 |
| [T0782](tasks/done/T0782-procobol-comp5-option.md) | Pro*COBOL - the line COMP-5= of the pcbcfg.cfg that Oracle ships on Windows is refused, so with ORACLE_HOME set every program stops | procobol-engineer | high | merged | 100% | T0746 |
| [T0784](tasks/done/T0784-java-null-element-handler-rest.md) | Pro*COBOL - Java's refusal of a NULL element beside a handler, and FETCH without INTO - rest of the review of T0752/T0769 | procobol-engineer | high | merged | 100% | T0752, T0769 |
| [T0785](tasks/done/T0785-batch-284.md) | Batch 284 - full test of 44211597d (file locks, Pro*COBOL tables in blocks) and what is ready with it | merge-tester | high | merged | 100% | T0667, T0752, T0781, T0774, T0786, T0792, T0782, T0775, T0672, T0767, T0784 |
| [T0786](tasks/done/T0786-mf-level-directives.md) | Micro Focus - run refuses the directives MF"n", MFLEVEL"n" and LANGLEVEL"n" except LANGLEVEL"24 | runtime-engineer | high | merged | 100% | T0781 |
| [T0788](tasks/done/T0788-mf-bit-values.md) | Micro Focus - USAGE BIT at level 14, part 2: VALUE, MOVE, comparison, INITIALIZE, DISPLAY in run | runtime-engineer | high | merged | 100% | T0774 |
| [T0789](tasks/done/T0789-mf-bit-expressions.md) | Micro Focus - USAGE BIT at level 14, part 3: boolean expressions, COMPUTE, EVALUATE, INSPECT, functions | java-engineer | high | merged | 100% | T0788 |
| [T0793](tasks/done/T0793-windows-hard-links-one-file.md) | Micro Focus - on Windows two hard links to one file are taken as two files, so locks do not count and updates can be lost | runtime-engineer | high | merged | 100% | T0672 |
| [T0794](tasks/done/T0794-relative-key-after-lock-narrower.md) | Micro Focus - UFI037 (RELATIVE KEY after 9/068) asks only where the item is used, not at the READ | runtime-engineer | high | merged | 100% | T0672 |
| [T0796](tasks/done/T0796-perform-type-mainframe-ends.md) | Micro Focus - PERFORM-TYPE with a mainframe type: the end of a section and of its last paragraph are different places from 5.0 on, refused today at every level | runtime-engineer | high | merged | 100% | T0396 |
| [T0800](tasks/done/T0800-mf-old-conditional-directives.md) | Micro Focus strict mode - >>IF and >>EVALUATE are flagged below level 20 although the books of levels 11 and 12 document them; REPOSITORY UPDATE, PICTURE SYMBOL, THREAD-LOCAL | grammar-engineer | high | merged | 100% | T0487, T0491 |
| [T0803](tasks/done/T0803-mf-read-previous.md) | Micro Focus - READ PREVIOUS is valid code, but run, Java and compiled programs refuse it | runtime-engineer | high | merged | 100% | T0672, T0793 |
| [T0805](tasks/done/T0805-sql-lateral-apply-natural.md) | Pro*COBOL - LATERAL, CROSS/OUTER APPLY and NATURAL JOIN after an alias with a host variable are valid Oracle SQL, but the program is refused as not understood | procobol-engineer | high | merged | 100% | T0785 |
| [T0806](tasks/done/T0806-mf-level-12-diagrams.md) | Micro Focus - syntax diagrams of Net Express 5.1 WP1 and Server Express 4.0 SP2 / 5.1 WP2 which differ from the specs (CALL, USAGE, PERFORM, SET, CLASS-ID, SELECT XML, DISPLAY WINDOW) | grammar-engineer | high | merged | 100% | T0488, T0791, T0802 |
| [T0807](tasks/done/T0807-sql-match-recognize-with.md) | Pro*COBOL - MATCH_RECOGNIZE and a query in parentheses that starts with WITH, with host variables, refuse the program (also EXTERNAL, ANALYTIC VIEW, JOIN TO ONE, GRAPH_TABLE) | procobol-engineer | high | merged | 100% | T0805 |
| [T0810](tasks/done/T0810-sql-pattern-bind-lint-with.md) | Pro*COBOL - "?" in a PATTERN of dynamic SQL is counted as a bind variable; lint.sql.host-length checks the wrong query of a cursor FOR WITH | procobol-engineer | high | merged | 100% | T0807 |
| [T0811](tasks/done/T0811-graph-ids-as-type.md) | Graph - ids of overloaded methods lose the type of a parameter written with AS ("?" and "?~2" instead of the types) | grammar-engineer | high | merged | 100% | T0488, T0806 |
| [T0812](tasks/done/T0812-sqlcheck-scope-lint-schema.md) | Pro*COBOL - SQLCHECK=SEMANTICS looks up a qualifier in the whole statement, not by scope (false report); lint.sql.host-length asks the schema for the owner of SCOTT.EMP | procobol-engineer | high | merged | 100% | T0810 |
| [T0814](tasks/done/T0814-mf-method-modifiers.md) | Micro Focus - EXTENSION, STATIC, ABSTRACT, OVERRIDE, FINAL, SYNC and access modifiers of METHOD-ID are ignored when the program runs | runtime-engineer | high | merged | 100% | T0785 |
| [T0816](tasks/done/T0816-dbspace-level-8.md) | Micro Focus - DBSPACE at level 8 - the help of Microsoft COBOL 5.0 gives NODBSPACE, the code takes DBSPACE | runtime-engineer | high | merged | 100% | T0813 |
| [T0817](tasks/done/T0817-check-reports-run-refusals.md) | AI loop - "check" reports what run, compile and java refuse before the run (it lowers nothing today, so an agent learns it only by running) | runtime-engineer | high | merged | 100% | T0814 |
| [T0818](tasks/done/T0818-sql-null-predicate-expression.md) | Pro*COBOL - an expression with a host variable before IS [NOT] NULL (:SP || 'X' IS NOT NULL) is refused as not understood | procobol-engineer | high | merged | 100% | T0805 |
| [T0821](tasks/done/T0821-mf-strict-measure-products.md) | Micro Focus strict mode - measure 2.1, 2.2U2, 2.3, 2.3U1, 3.0, 6.0, 8.0 and 10.0 by themselves; PROPERTY with AS under NOPRESERVECASE | grammar-engineer | high | merged | 100% | T0490 |
| [T0822](tasks/done/T0822-check-for-speed.md) | AI loop - "check --for" on a project of 64 programs takes 50 s (run) and 146 s (run, compile, java) against 2 s of plain check | runtime-engineer | high | merged | 100% | T0817 |
| [T0823](tasks/done/T0823-plsql-clob-to-varchar2.md) | PL/SQL interpreter - a CLOB assigned to a VARCHAR2 gives a false PLS-00382 | procobol-engineer | high | merged | 100% |  |
| [T0824](tasks/done/T0824-block-value-blank-padded-picx-varchar2.md) | Pro*COBOL - a blank-padded value of a block for a shorter PIC X with PICX=VARCHAR2 is refused after the block | procobol-engineer | high | merged | 100% |  |
| [T0827](tasks/done/T0827-check-with-data-other-source.md) | check says "ITEM is not defined" for an item a class gets by WITH DATA from another source, run accepts it | runtime-engineer | high | merged | 100% | T0822 |
| [T0828](tasks/done/T0828-backend-with-data.md) | analyze (indexer), the language server and the desktop application take WITH DATA from the other sources | runtime-engineer | high | merged | 100% | T0827 |
| [T0829](tasks/done/T0829-java-windows-close-30-many-runs.md) | Java on Windows - CLOSE gives status 30 when several runs start at once on one relative file | runtime-engineer | high | merged | 100% |  |
| [T0830](tasks/done/T0830-failed-close-tells-lost-records.md) | A CLOSE which cannot save the file loses the records written since OPEN without a word when the program has FILE STATUS and does not check it | runtime-engineer | high | merged | 100% | T0829 |
| [T0831](tasks/done/T0831-java-save-at-the-end.md) | Java - exit code when a file left open cannot be saved at the end, and status 34 for a full disk at CLOSE, as run and compile | runtime-engineer | high | merged | 100% | T0830 |
| [T0832](tasks/done/T0832-batch-287.md) | Merge batch 287 | merge-tester | high | merged | 100% |  |
| [T0834](tasks/done/T0834-sequential-close-full-disk.md) | A sequential file whose buffered records cannot be written at CLOSE (full disk, status 34) loses them without the warning of T0830 | runtime-engineer | high | merged | 100% | T0831 |
| [T0835](tasks/done/T0835-java-unit-test-open-files.md) | test --java - files left open are not closed after a run-time error in a case, and a file which cannot be saved after STOP RUN gives a wrong message | runtime-engineer | high | merged | 100% | T0834 |
| [T0836](tasks/done/T0836-mf-full-disk-status.md) | Micro Focus - file status for a full disk: 9/007 or 34, by version and organization | runtime-engineer | high | merged | 100% | T0834 |
| [T0837](tasks/done/T0837-mf-writethru-effect.md) | Micro Focus - WRITETHRU=ON (file handler) and the directive WRITETHROUGH are accepted without effect | runtime-engineer | high | merged | 100% | T0834 |
| [T0839](tasks/done/T0839-with-data-speed.md) | WITH DATA - check and analyze parse only the sources that can have the class, once for all threads (200 classes - 5 s without, 30 to 133 s with) | runtime-engineer | high | merged | 100% | T0828 |
| [T0841](tasks/done/T0841-sqlca-uses-by-storage.md) | Embedded SQL - uses of SQLERRD, SQLERRM, the ORACA, and of SQLSTATE outside Pro*COBOL, are found by name only (88-levels, items below, REDEFINES are missed) | procobol-engineer | high | merged | 100% | T0824 |
| [T0843](tasks/done/T0843-two-runs-slow-machine.md) | two_runs does not depend on the speed of the machine (GitHub's Windows runner stops the run which holds a file) | runtime-engineer | high | merged | 100% | T0835 |
| [T0844](tasks/done/T0844-mf-record-locks-between-runs.md) | Micro Focus - locks for records between two runs (processes), for record sequential, relative and indexed files | runtime-engineer | high | merged | 100% | T0674 |
| [T0845](tasks/done/T0845-cobol-dir-cobdir-list.md) | Micro Focus - cobol.dir and cobopt are left out in silence when COBDIR is a list of folders | runtime-engineer | high | merged | 100% |  |
| [T0846](tasks/done/T0846-unknown-bytes-only-own-items.md) | A statement stops for bytes which are not known only if one of its own items holds them (EXEC CICS, DLI, INVOKE, screens, MCS, XML, JSON) | procobol-engineer | high | merged | 100% |  |
| [T0847](tasks/done/T0847-directive-files-other-places.md) | Micro Focus - directive files missed in silence - cobol.dir and cobopt in COBDIR itself (older products), COBOPT as a path, directives.mf | runtime-engineer | high | merged | 100% | T0845 |
| [T0848](tasks/done/T0848-batch-288.md) | Batch 288 (22 tasks) - merge, full test, push | merge-tester | high | merged | 100% | T0846, T0847, T0674, T0838, T0839, T0833 |
| [T0849](tasks/done/T0849-mf-bit-operator-names-before-12.md) | Micro Focus - B-AND, B-OR, B-XOR, B-EXOR, B-NOT as data names before level 12 | grammar-engineer | high | merged | 0% | T0963 |
| [T0850](tasks/done/T0850-mf-directives-mf-file.md) | Micro Focus - directives.mf (from 9.0 on) is executed, not refused; `set` lines of cobopt and COBOPT are told or done | grammar-engineer | high | merged | 100% | T0847 |
| [T0851](tasks/done/T0851-plsql-to-date-late-points.md) | PL/SQL interpreter - TO_DATE with several blanks before a number is refused though valid; tests and guide for the new TO_DATE/TO_CHAR refusals | procobol-engineer | high | merged | 100% |  |
| [T0853](tasks/done/T0853-rules-as-data-since-and-lists.md) | Rules as data - `since` in the rule files; lists of DIALECT, ACU, RM, NORM and MS as data | runtime-engineer | high | merged | 100% | T0690 |
| [T0854](tasks/done/T0854-mf-copydir-directive.md) | Micro Focus - COPYDIR (new in 11.0) | grammar-engineer | high | merged | 100% | T0690, T0850, T0853 |
| [T0855](tasks/done/T0855-graph-tells-copybook-problems.md) | Graph JSON tells why a copybook was not found or was refused | runtime-engineer | high | merged | 100% | T0850 |
| [T0858](tasks/done/T0858-mf-exit-program-giving-qualified.md) | Micro Focus - EXIT PROGRAM GIVING of a qualified name (FB OF FR) does not parse | grammar-engineer | high | merged | 100% | T0707 |
| [T0859](tasks/done/T0859-mf-shared-input-misses-other-run.md) | Micro Focus - a second SELECT of one keyed file can miss the changes of another run and read old records | runtime-engineer | high | merged | 100% | T0844 |
| [T0862](tasks/done/T0862-opentp1-event-mhp.md) | OpenTP1 - event MHPs of MCF (ERREVT3 and others) are not modelled | runtime-engineer | high | merged | 100% | T0608 |
| [T0863](tasks/done/T0863-precheck-before-review.md) | Our own checks before a review - clippy, exhaustive matches, refusals without a test, docs in three languages | general-purpose | high | merged | 100% |  |
| [T0864](tasks/done/T0864-oracle-database-per-suite.md) | Oracle tests - a database (PDB) per test suite, then one shared Oracle service | procobol-engineer | high | merged | 100% | T0842 |
| [T0865](tasks/done/T0865-mf-level78-prec.md) | Micro Focus - LEVEL78-PREC (new in 11.0), precedence of operators in level 78 values | runtime-engineer | high | merged | 100% | T0853 |
| [T0866](tasks/done/T0866-mf-giving-reference-modified.md) | Micro Focus - GIVING of a reference-modified item (GOBACK, EXIT PROGRAM, STOP RUN) is refused; GIVING ZERO has a wrong message | grammar-engineer | high | merged | 100% | T0858 |
| [T0867](tasks/done/T0867-dataflow-returning-convention-0.md) | Data flow - the RETURNING item of a Micro Focus CALL with the standard convention is also read by the called program; PASSES edge for it | runtime-engineer | high | merged | 100% | T0658 |
| [T0868](tasks/done/T0868-mf-exit-status-usage-and-size.md) | Micro Focus - status of the run from GIVING of GOBACK, STOP RUN: usage of the item and RTNCODE-SIZE | runtime-engineer | high | merged | 100% | T0866 |
| [T0869](tasks/done/T0869-audit-calls.md) | Audit of finished work - CALL, parameters and return values | runtime-engineer | high | merged | 100% |  |
| [T0870](tasks/done/T0870-audit-procobol-host-variables.md) | Audit of finished work - host variables, indicators, arrays and SQLCA of Pro*COBOL | procobol-engineer | high | merged | 100% |  |
| [T0871](tasks/done/T0871-audit-dataflow.md) | Audit of finished work - data flow and graph for the indexer | runtime-engineer | high | merged | 100% |  |
| [T0873](tasks/done/T0873-design-archive.md) | Detailed design of finished work archived in design/, and a test that keeps the case tables true | docs-writer | high | merged | 100% |  |
| [T0875](tasks/done/T0875-flaky-two-files-one-path.md) | Test two_files_on_one_path_refused_ufi024 (Java) fails now and then | runtime-engineer | high | merged | 100% | T0859, T0670 |
| [T0876](tasks/done/T0876-foreign-or-unreadable-side-file.md) | Keyed files - a foreign or unreadable side file is deleted or taken as none | runtime-engineer | high | merged | 100% | T0859, T0670 |
| [T0877](tasks/done/T0877-policy-of-the-statement-file.md) | A point reached while running takes the policy of its own file, not of the first program | runtime-engineer | high | merged | 100% | T0698 |
| [T0878](tasks/done/T0878-graph-files-and-perform.md) | Data flow - files (READ, keys, FILE STATUS, records of one FD) and what a PERFORM evaluates later | runtime-engineer | high | merged | 100% | T0871 |
| [T0879](tasks/done/T0879-graph-sql-and-calls.md) | Data flow - Pro*COBOL blocks and CALL, GLOBAL and EXTERNAL across calls, INVOKE, SET ADDRESS OF, Db2 FINAL TABLE | procobol-engineer | high | merged | 100% | T0867, T0878 |
| [T0880](tasks/done/T0880-graph-places-and-index-names.md) | Data flow - overlap by place, group writes, INITIALIZE, index-names, screens, DEPENDING ON | runtime-engineer | high | merged | 100% | T0878 |
| [T0881](tasks/done/T0881-graph-cics-and-reports.md) | Data flow - CICS options and HANDLE CONDITION, Report Writer GENERATE | runtime-engineer | high | merged | 100% | T0878 |
| [T0882](tasks/done/T0882-java-exit-status.md) | Java - the exit status of a called program and of STOP RUN is lost | java-engineer | high | merged | 100% |  |
| [T0883](tasks/done/T0883-java-arguments-by-reference.md) | Java - arguments are copied in and out instead of sharing storage | java-engineer | high | merged | 100% | T0882 |
| [T0884](tasks/done/T0884-native-goback-giving.md) | Compiled programs - GOBACK GIVING of an item which is not COMP-5; GIVING T(I) with an I the callee changes | grammar-engineer | high | merged | 100% | T0866 |
| [T0885](tasks/done/T0885-call-valid-code-refused.md) | CALL - valid code refused: parameters in WORKING-STORAGE, COMMON programs, PROGRAM-ID AS, ADDRESS OF, OMITTED, ENTRY | runtime-engineer | high | merged | 100% | T0869 |
| [T0886](tasks/done/T0886-call-unsettled-and-forms.md) | CALL - same name twice, parameter that redefines another, RETURN-CODE of a contained program; ENTRY USING, CHAIN, SET TO FALSE | runtime-engineer | high | merged | 100% | T0885 |
| [T0887](tasks/done/T0887-three-ways-compared.md) | Every test program runs in run, compiled and Java, and all that can be seen is compared | runtime-engineer | high | merged | 100% |  |
| [T0888](tasks/done/T0888-data-flow-against-the-run.md) | The data flow graph is checked against what a run really reads and writes | runtime-engineer | high | merged | 100% |  |
| [T0889](tasks/done/T0889-every-form-has-a-case.md) | Every form of a syntax diagram has a row in the case tables | docs-writer | high | merged | 100% | T0873 |
| [T0891](tasks/done/T0891-audit-move-arithmetic.md) | Audit of finished work - MOVE, arithmetic, numeric formats, ROUNDED, SIZE ERROR, editing | runtime-engineer | high | merged | 100% |  |
| [T0892](tasks/done/T0892-audit-strings-functions.md) | Audit of finished work - STRING, UNSTRING, INSPECT, reference modification, intrinsic functions | runtime-engineer | high | merged | 100% |  |
| [T0893](tasks/done/T0893-audit-tables-sort.md) | Audit of finished work - Tables, OCCURS DEPENDING ON, SEARCH, SORT and MERGE | runtime-engineer | high | merged | 100% |  |
| [T0894](tasks/done/T0894-audit-files.md) | Audit of finished work - Files of one run: status, declaratives, record lengths, line sequential, keys | runtime-engineer | high | merged | 100% |  |
| [T0895](tasks/done/T0895-audit-copy-replace.md) | Audit of finished work - COPY, REPLACE, conditional compilation, source formats | runtime-engineer | high | merged | 100% |  |
| [T0896](tasks/done/T0896-audit-mf-directives.md) | Audit of finished work - Micro Focus directives | runtime-engineer | high | merged | 100% |  |
| [T0897](tasks/done/T0897-audit-procobol-statements.md) | Audit of finished work - Pro*COBOL: cursors, errors, options, dynamic SQL, arrays | procobol-engineer | high | merged | 100% |  |
| [T0899](tasks/done/T0899-audit-control-flow.md) | Audit of finished work - Conditions and control flow: IF, EVALUATE, PERFORM, 88, GO TO, sections | runtime-engineer | high | merged | 100% |  |
| [T0901](tasks/done/T0901-audit-opentp1-openesql.md) | Audit of finished work - OpenTP1 and OpenESQL | procobol-engineer | high | merged | 100% |  |
| [T0903](tasks/done/T0903-audit-format-lint.md) | Audit of finished work - Formatter keeps the meaning; lint and check without false hits | grammar-engineer | high | merged | 100% |  |
| [T0905](tasks/done/T0905-analyze-output-deletes-folder.md) | analyze -o deletes the whole folder it is given, sources included; an upper layer is taken as a base | runtime-engineer | high | merged | 100% |  |
| [T0906](tasks/done/T0906-procobol-create-procedure-alter-session.md) | Pro*COBOL - static CREATE PROCEDURE is created invalid; ALTER SESSION ends cursors; misleading message for a long value | procobol-engineer | high | merged | 100% | T0659 |
| [T0907](tasks/done/T0907-plsql-interpreter-with-connect.md) | PL/SQL interpreter with a database - failed blocks, territory, time zones, DDL, procedures of the database | procobol-engineer | high | merged | 100% | T0659, T0906 |
| [T0908](tasks/done/T0908-picx-varchar2-last-bytes.md) | Pro*COBOL - PIC X(32767) with PICX=VARCHAR2 gives ORA-06502 for its last bytes | procobol-engineer | high | merged | 100% | T0659, T0906 |
| [T0909](tasks/done/T0909-undefined-taken-as-known.md) | Values the pages call undefined which we give without a word (HOSTFD, SQLERRD(3), INTO targets), and two hard links to one file | docs-writer | high | merged | 100% | T0873, T0670 |
| [T0910](tasks/done/T0910-opentp1-two-runs-rest.md) | OpenTP1 - four small points left from the review of two runs on one file | procobol-engineer | high | merged | 100% | T0670, T0675 |
| [T0911](tasks/done/T0911-procobol-sqlca-row-errors.md) | Pro*COBOL - SQLCA warnings and errors in a row of a host table | procobol-engineer | high | merged | 100% | T0870 |
| [T0912](tasks/done/T0912-procobol-host-values.md) | Pro*COBOL - values in host variables: NULL, floating point, STRING, JUSTIFIED, conversions | procobol-engineer | high | merged | 100% | T0870, T0911 |
| [T0913](tasks/done/T0913-procobol-bind-forms.md) | Pro*COBOL - groups, indicators and FOR in statements; forms accepted or refused wrongly | procobol-engineer | high | merged | 100% | T0870, T0912 |
| [T0914](tasks/done/T0914-call-argument-way-into-sub.md) | Data flow - the way of an argument into a program that sets it on one path and then adds to it; DAT002 lost with RETURN-CODE | runtime-engineer | high | merged | 100% | T0867, T0878 |
| [T0915](tasks/done/T0915-mf-numeric-wrong-results.md) | Micro Focus - size error with NOTRUNC, COMP-X to PIC X, comparison of binary and packed items with text, 38 digits | runtime-engineer | high | merged | 100% | T0891 |
| [T0916](tasks/done/T0916-mf-move-literals-edited.md) | Micro Focus - VALUE of edited items, MOVE ALL, de-editing and MOVE of text to a number, index names | runtime-engineer | high | merged | 100% | T0915 |
| [T0917](tasks/done/T0917-audit-data-program-structure.md) | Audit of finished work - data description entries and the structure of programs | runtime-engineer | high | merged | 100% | T0889 |
| [T0919](tasks/done/T0919-mf-keys-of-indexed-file.md) | Micro Focus - OPEN of an indexed file whose keys differ gives 00 instead of 39 | runtime-engineer | high | merged | 100% | T0894, T0859, T0875 |
| [T0920](tasks/done/T0920-java-files-wrong-results.md) | Java - files: RECORD VARYING, READ INTO of numbers and groups, SAME RECORD AREA, WRITE FROM a number | runtime-engineer | high | merged | 100% | T0894 |
| [T0921](tasks/done/T0921-mf-files-use-advancing-open.md) | Micro Focus - USE ON INPUT/OUTPUT/I-O/EXTEND, WRITE ADVANCING of line sequential files, status of OPEN OUTPUT of a folder, compiled RELATIVE KEY without VALUE | runtime-engineer | high | merged | 100% | T0894, T0920 |
| [T0922](tasks/done/T0922-mf-files-refused-forms.md) | Micro Focus - OPEN REVERSED, DELETE FILE, START WITH SIZE, split keys, SUPPRESS, LINE ADVANCING FILE, ASSIGN TO DISK | runtime-engineer | high | merged | 100% | T0894, T0919, T0921 |
| [T0923](tasks/done/T0923-graph-return-of-performed.md) | Graph - what follows a PERFORM is lost if the performed paragraph ends with a PERFORM | runtime-engineer | high | merged | 100% | T0888, T0878 |
| [T0924](tasks/done/T0924-graph-special-registers.md) | Graph - special registers, CD items and parameters nowhere told | runtime-engineer | high | merged | 100% | T0880, T1059 |
| [T0926](tasks/done/T0926-commands-overwrite-files.md) | Commands that write over files of the user - java, export, probe, coverage, format, desktop | runtime-engineer | high | merged | 100% | T0905 |
| [T0927](tasks/done/T0927-mf-control-flow-wrong-results.md) | Micro Focus - recursive PERFORM, NOT in abbreviated conditions, SET TO TRUE with JUSTIFIED, class of a zero-length group, OLDNEXTSENTENCE in Java | runtime-engineer | high | merged | 100% | T0899 |
| [T0928](tasks/done/T0928-mf-class-conditions-refused.md) | Micro Focus - NUMERIC of binary and packed items, class conditions in WHEN, SET TO FALSE, 88 of BLANK WHEN ZERO; EXIT SECTION and GO TO without a name in Java | runtime-engineer | high | merged | 100% | T0927, T0915 |
| [T0929](tasks/done/T0929-mf-perform-type-section-end.md) | Micro Focus - PERFORM-TYPE: the end of a section by release (2.1 to 4.0 against 5.0 and later), and the types without a row | runtime-engineer | high | merged | 100% | T0927 |
| [T0931](tasks/done/T0931-pool-shared-builds.md) | Pool - tasks share compiled code, new image with the tools and a warm cache | ec2-runner | high | merged | 100% |  |
| [T0933](tasks/done/T0933-procobol-statements-wrong-results.md) | Pro*COBOL statements - silent wrong results found by the audit | procobol-engineer | high | merged | 100% | T0897 |
| [T0934](tasks/done/T0934-procobol-statements-refused-accepted.md) | Pro*COBOL statements - valid code refused, invalid code accepted | procobol-engineer | high | merged | 100% | T0897, T0933 |
| [T0936](tasks/done/T0936-returning-reference-modified.md) | CALL - a part of an item after RETURNING or GIVING is refused though no page forbids it | runtime-engineer | high | merged | 100% | T0884 |
| [T0937](tasks/done/T0937-char-host-tables-over-2000.md) | Pro*COBOL - host tables bound as CHAR over 2000 characters come short where the sets differ | procobol-engineer | high | merged | 100% | T0906 |
| [T0938](tasks/done/T0938-windows-two-red-tests.md) | Windows - two red tests on GitHub (last digit of SIN and others, a path in a literal) | runtime-engineer | high | merged | 100% |  |
| [T0939](tasks/done/T0939-compiled-sqlca-not-known.md) | Compiled programs stop at a failing statement if they look anywhere at a field of the SQLCA that is not known | docs-writer | high | merged | 100% | T0909, T0911 |
| [T0940](tasks/done/T0940-compiled-defects-of-t0887.md) | Compiled programs differ from run: panic of CALL ON EXCEPTION, recursion, NULL argument, EXTERNAL file, EXEC without description | runtime-engineer | high | merged | 100% | T0887 |
| [T0941](tasks/done/T0941-java-start-and-checks.md) | Java starts or goes on where run refuses: parameters of the first program, RETURNING, number checks, EXITPROGRAM, BY VALUE, USE FOR DEBUGGING | runtime-engineer | high | merged | 100% | T0887 |
| [T0942](tasks/done/T0942-java-other-values.md) | Java gives other values than run: national items, COMPUTE and DIVIDE, INIT-BY-TYPE, record too short, rest of the record area | runtime-engineer | high | merged | 100% | T0887 |
| [T0945](tasks/done/T0945-mf-numeric-more.md) | Micro Focus numbers - unused half byte not zero, BINARY-LONG to PIC X, false remark of check, rows accepted without a registered point | runtime-engineer | high | merged | 100% | T0915 |
| [T0947](tasks/done/T0947-mf-file-status-more.md) | Micro Focus files - OPEN I-O of a read-only file, of a missing folder, a part record at the end, REWRITE of a line by a shorter one; GnuCOBOL READ INTO with decimals | runtime-engineer | high | merged | 100% | T0920, T0921 |
| [T0948](tasks/done/T0948-ibm-read-into-types.md) | IBM - READ INTO of a record without VARYING follows the MOVE rules of the record's type | runtime-engineer | high | merged | 97% | T0920 |
| [T0950](tasks/done/T0950-examples-micro-focus.md) | Unsettled points read again in the vendor's examples - Micro Focus | manual-researcher | high | merged | 100% |  |
| [T0951](tasks/done/T0951-examples-procobol.md) | Unsettled points read again in the vendor's examples - Pro*COBOL and SQL | manual-researcher | high | merged | 100% |  |
| [T0952](tasks/done/T0952-pipe-left-open.md) | Pipes - a pipe left open at the end of a run loses its point UFI020 without a word | runtime-engineer | high | merged | 100% | T0877 |
| [T0953](tasks/done/T0953-crashes-found-by-three-ways.md) | Crashes found by comparing the three ways - Java translation, stack overflow, compiled CALL with ON EXCEPTION | runtime-engineer | high | merged | 100% | T0887 |
| [T0954](tasks/done/T0954-open-of-prepared-dml.md) | Pro*COBOL - OPEN of a cursor of a prepared INSERT, UPDATE or DELETE is refused, but it is valid and executes the statement | procobol-engineer | high | merged | 100% | T0933 |
| [T0956](tasks/done/T0956-start-of-cobaltite.md) | Start of cobaltite - each run or check costs about 1 s of CPU before the program begins | grammar-engineer | high | merged | 100% |  |
| [T0957](tasks/done/T0957-ready-trace-alone.md) | Micro Focus - READY TRACE. alone on a line is dropped without a word under TRACE | runtime-engineer | high | merged | 100% | T0709 |
| [T0958](tasks/done/T0958-organization-record-sequential.md) | Micro Focus - ORGANIZATION RECORD SEQUENTIAL is refused | runtime-engineer | high | merged | 100% | T0709 |
| [T0959](tasks/done/T0959-graph-handler-paths.md) | Graph - paths of XML PARSE procedures and HANDLE CONDITION are missing | runtime-engineer | high | merged | 100% | T0923 |
| [T0960](tasks/done/T0960-java-position-of-errors.md) | Java - the message of a run-time error names another statement than run | runtime-engineer | high | merged | 100% | T0887 |
| [T0961](tasks/done/T0961-run-position-after-class-library.md) | run - an error after a method called by the class library has the wrong position | runtime-engineer | high | merged | 100% | T0887 |
| [T0962](tasks/done/T0962-mf-json-null.md) | Micro Focus - INDICATING and JSON NULL of JSON GENERATE and PARSE are refused | runtime-engineer | high | merged | 100% | T0889 |
| [T0963](tasks/done/T0963-mf-bitwise.md) | Micro Focus - B-AND, B-OR, B-XOR, B-NOT in COMPUTE are refused | runtime-engineer | high | merged | 100% |  |
| [T0964](tasks/done/T0964-mf-points-settled-by-examples.md) | Micro Focus - registered points which vendor examples settle or narrow | grammar-engineer | high | merged | 100% | T1163 |
| [T0965](tasks/done/T0965-mf-valid-forms-refused.md) | Micro Focus - valid literals and operators which are refused | grammar-engineer | high | merged | 100% |  |
| [T0966](tasks/done/T0966-mf-function-id.md) | Micro Focus - user functions, FUNCTION-ID, are refused | runtime-engineer | high | merged | 100% | T0913 |
| [T0967](tasks/done/T0967-mf-directives-wrong-results.md) | Micro Focus directives - wrong results without a message: RETURN-CODE by reference, INIT-BY-TYPE, CASE, KEYCHECK | runtime-engineer | high | merged | 100% | T0896 |
| [T0968](tasks/done/T0968-mf-directives-valid-refused.md) | Micro Focus directives - valid code refused, and three wrong messages | grammar-engineer | high | merged | 100% | T0896 |
| [T0969](tasks/done/T0969-windows-tests-red.md) | Windows - 10 tests fail in the GitHub run of batch 291 | runtime-engineer | high | merged | 100% |  |
| [T0970](tasks/done/T0970-openesql-sql-type-forms.md) | OpenESQL - SQL TYPE IS CHAR, CHAR-VARYING, LONG-VARCHAR, DATE, TIME, TIMESTAMP and the -RECORD forms are refused | docs-writer | high | merged | 100% |  |
| [T0971](tasks/done/T0971-procobol-forms-of-examples.md) | Pro*COBOL - forms which the guide shows and we refuse: PREPARE FROM without colon or quotes, GRANT ON DIRECTORY, DESCRIBE BIND lengths | docs-writer | high | merged | 100% | T0954 |
| [T0972](tasks/done/T0972-openesql-forms-of-examples.md) | OpenESQL - forms which the examples show and we refuse: FOR READ ONLY of a prepared cursor, INCLUDE sqlca in lower case, CALL f INTO | docs-writer | high | merged | 100% |  |
| [T0973](tasks/done/T0973-start-rule-files.md) | Start of cobaltite - rule files of all dialects and linking are most of what is left | grammar-engineer | high | merged | 100% | T0956 |
| [T0974](tasks/done/T0974-json-name-with-hash.md) | Micro Focus JSON and XML: a data name with # is written and read with the #, silently | runtime-engineer | high | merged | 100% |  |
| [T0975](tasks/done/T0975-formatter-changes-meaning.md) | Formatter: member names after ::, text of EXEC blocks, x"00" in literals and text behind x"1A" are kept | runtime-engineer | high | merged | 100% | T0903 |
| [T0976](tasks/done/T0976-lint-wrong-findings.md) | Lint: wrong findings of SQL005, DAT003 and the other rows of the audit | runtime-engineer | high | merged | 100% | T0903, T0975 |
| [T0977](tasks/done/T0977-graph-pointer-of-qualifier.md) | Graph and check: the pointer before :: (P1::F1) counts as read | runtime-engineer | high | merged | 100% | T0959 |
| [T0978](tasks/done/T0978-graph-fdclear.md) | Graph: WRITE clears the record area with FDCLEAR | runtime-engineer | high | merged | 100% | T0977 |
| [T0979](tasks/done/T0979-tables-silent-results.md) | Tables: SEARCH before the first paragraph in Java, INITIALIZE of a group with OCCURS DEPENDING ON | runtime-engineer | high | merged | 100% | T0893 |
| [T0980](tasks/done/T0980-tables-valid-refused.md) | Tables and SORT: valid forms refused or stopped | runtime-engineer | high | merged | 100% | T0979 |
| [T0981](tasks/done/T0981-graph-object-data.md) | Graph: object data written in one method and read in another | runtime-engineer | high | merged | 100% | T0879 |
| [T0983](tasks/done/T0983-cics-handle-abend-reset.md) | CICS: HANDLE ABEND RESET after CANCEL reactivates the exit | runtime-engineer | high | merged | 100% |  |
| [T0984](tasks/done/T0984-mf-value-of-file-id.md) | Micro Focus: VALUE OF FILE-ID with a literal in ASSIGN is ignored, the wrong file is written | runtime-engineer | high | merged | 100% | T0979 |
| [T0985](tasks/done/T0985-mf-p64-default.md) | Micro Focus: P64 is the default on 64-bit UNIX, docs and run take NOP64 | manual-researcher | high | merged | 100% |  |
| [T0987](tasks/done/T0987-mf-p64-implement.md) | Micro Focus: with platform unix P64 is the default (pointers and RETURN-CODE of 8 bytes) | runtime-engineer | high | merged | 100% | T0985, T0967, T0968 |
| [T0988](tasks/done/T0988-mf-valid-statements.md) | Micro Focus - valid statements of vendor examples which are refused | runtime-engineer | high | merged | 100% | T0989, T0965, T0708, T0957, T0984, T0916, T0884 |
| [T0989](tasks/done/T0989-mf-json-after-odo.md) | Micro Focus - JSON with items after OCCURS DEPENDING ON | runtime-engineer | high | merged | 100% | T0974 |
| [T0990](tasks/done/T0990-mf-suppress-when-all.md) | Micro Focus - SUPPRESS WHEN ALL | runtime-engineer | high | merged | 100% | T0921 |
| [T0991](tasks/done/T0991-mf-accept-time-out.md) | Micro Focus - ACCEPT with TIME-OUT AFTER | runtime-engineer | high | merged | 100% |  |
| [T0992](tasks/done/T0992-mf-names-with-hash-inside.md) | Micro Focus - data names with # inside or a digit after it | runtime-engineer | high | merged | 100% | T0974 |
| [T0993](tasks/done/T0993-mf-directives-registered-again.md) | Micro Focus - FP-ROUNDING and DE-EDIT 1; case table of five directives | runtime-engineer | high | merged | 100% | T0968 |
| [T0994](tasks/done/T0994-java-directive-messages.md) | Java - a stop by division by zero or a subscript has the message of run | java-engineer | high | merged | 100% | T0968 |
| [T0996](tasks/done/T0996-reader-panics-on-null-line.md) | A line with only x"00" in column 1 makes the reader panic | runtime-engineer | high | merged | 100% |  |
| [T0997](tasks/done/T0997-mf-case-default-unix.md) | Micro Focus - CASE is the default on UNIX | runtime-engineer | high | merged | 100% | T0967, T0987, T0886 |
| [T0998](tasks/done/T0998-mf-binary-sequential.md) | Micro Focus - ORGANIZATION BINARY SEQUENTIAL is refused; RECORD DELIMITER is ignored | runtime-engineer | high | merged | 100% | T0958, T0921 |
| [T0999](tasks/done/T0999-graph-passes-on-warnings.md) | Graph - the warnings which check gives about reading the source are missing in manifest.json | runtime-engineer | high | merged | 100% | T0996 |
| [T1001](tasks/done/T1001-mf-native-ebcdic.md) | Micro Focus - NATIVE EBCDIC alone: comparisons and sort keys in the order of EBCDIC | runtime-engineer | high | merged | 100% | T0993 |
| [T1002](tasks/done/T1002-mf-identifierlen-30.md) | Micro Focus - IDENTIFIERLEN 30: longer names are cut | grammar-engineer | high | merged | 100% | T0993 |
| [T1003](tasks/done/T1003-mf-move-from-floating.md) | Micro Focus - MOVE of a floating item to a fixed-point one cuts 8.7 to 8.6 | runtime-engineer | high | merged | 100% | T0993 |
| [T1004](tasks/done/T1004-mf-value-zero-edited.md) | Micro Focus - VALUE ZERO of an edited item and of its level 88: IF is false after SET | runtime-engineer | high | merged | 100% | T0916 |
| [T1006](tasks/done/T1006-mf-binlit-acusync-current-date.md) | Micro Focus - BINLIT NUMERIC, ACUSYNC and the forms of CURRENT-DATE: the page gives the result, we refuse | runtime-engineer | high | merged | 100% | T0967, T0968 |
| [T1007](tasks/done/T1007-procobol-ref-data-address.md) | Pro*COBOL - REF DATA of a parameter is not kept as an address | procobol-engineer | high | merged | 100% | T0883, T0933 |
| [T1009](tasks/done/T1009-mf-cbl-alloc-mem.md) | Micro Focus - CBL_ALLOC_MEM and CBL_FREE_MEM | runtime-engineer | high | merged | 100% | T0988 |
| [T1010](tasks/done/T1010-graph-five-silent-losses.md) | Graph - five reads and writes lost without unknown (EXECUTE USING, ADDRESS OF as receiver, called again, two parameters with one storage) | runtime-engineer | high | merged | 100% | T0879 |
| [T1011](tasks/done/T1011-java-global-linkage-address.md) | Java - panic and wrong value with a GLOBAL item of LINKAGE and SET ADDRESS | java-engineer | high | merged | 100% | T0883 |
| [T1012](tasks/done/T1012-odo-in-table-element-overflow.md) | IBM: a table element with OCCURS DEPENDING ON whose object is in the same element crashes | runtime-engineer | high | merged | 100% |  |
| [T1014](tasks/done/T1014-occurs-count-below-minimum.md) | OCCURS DEPENDING ON: a count below the minimum runs without a word | runtime-engineer | high | merged | 100% | T0979 |
| [T1015](tasks/done/T1015-extfh-idxformat-wins.md) | Server Express 4.0: IDXFORMAT in extfh.cfg wins over the directive | runtime-engineer | high | merged | 100% | T0695 |
| [T1016](tasks/done/T1016-guide-samples-test-passes-empty.md) | The test samples_of_the_guide passes without testing anything when its folder is not set | procobol-engineer | high | merged | 100% | T0933 |
| [T1017](tasks/done/T1017-mf-refmod-behind-linkage-item.md) | Micro Focus: reference modification behind the end of a LINKAGE item, inside its memory, is refused | runtime-engineer | high | merged | 100% | T1009 |
| [T1019](tasks/done/T1019-inherits-class-name-digits.md) | analyze: a class name with digits is cut in INHERITS FROM, uses of inherited data are lost | runtime-engineer | high | merged | 100% | T0981 |
| [T1020](tasks/done/T1020-mf-library-routines-told.md) | Micro Focus library routines we do not have: refused before the run, told by check and lint | runtime-engineer | high | merged | 100% |  |
| [T1021](tasks/done/T1021-mf-library-logic-case.md) | Micro Focus library: CBL_TOUPPER, CBL_TOLOWER and the logic routines | runtime-engineer | high | merged | 100% | T1020 |
| [T1022](tasks/done/T1022-mf-library-byte-files.md) | Micro Focus library: byte-stream files | runtime-engineer | high | merged | 100% | T1020 |
| [T1023](tasks/done/T1023-mf-library-file-system.md) | Micro Focus library: files and folders | runtime-engineer | high | merged | 100% | T1020 |
| [T1024](tasks/done/T1024-procobol-execute-other-connection.md) | Pro*COBOL: EXECUTE of a prepared INSERT, UPDATE or DELETE at another connection than its PREPARE | docs-writer | high | merged | 100% | T0933 |
| [T1025](tasks/done/T1025-mf-returning-part-invoke-length.md) | Micro Focus: INVOKE ... RETURNING of a part, and a part whose length is known only at run time | runtime-engineer | high | merged | 100% | T0936 |
| [T1026](tasks/done/T1026-graph-property-uses.md) | Graph: uses through SELF::N, a subscripted object, and the statements of GETTER and SETTER | runtime-engineer | high | merged | 100% | T1019 |
| [T1027](tasks/done/T1027-oo-getter-check-java-with-data.md) | Micro Focus classes: check refuses PROPERTY-VALUE in a GETTER, Java refuses a WITH DATA class which run accepts | java-engineer | high | merged | 100% | T1019 |
| [T1028](tasks/done/T1028-procobol-current-of-array-fetch.md) | Pro*COBOL: FETCH of two or more rows with a cursor used by CURRENT OF | docs-writer | high | merged | 100% | T0909 |
| [T1030](tasks/done/T1030-java-overlapping-records-at-address.md) | Java: STRING and MOVE between records which overlap at an address | java-engineer | high | merged | 100% | T1011 |
| [T1031](tasks/done/T1031-graph-count-item-of-markup.md) | Graph: JSON and XML statements read the count item of a variable table | runtime-engineer | high | merged | 100% | T0989 |
| [T1032](tasks/done/T1032-oo-static-item-by-class.md) | Micro Focus: C::N, a STATIC item named by its class, is not defined for check and has no uses | runtime-engineer | high | merged | 100% | T1026 |
| [T1033](tasks/done/T1033-oo-setter-and-member-operands.md) | Micro Focus: a SETTER after a GETTER with its own PROCEDURE DIVISION, and x(1)::y(2) in some statements, do not parse | grammar-engineer | high | merged | 100% | T0965 |
| [T1034](tasks/done/T1034-java-external-numeric-without-value.md) | Java: DISPLAY of a numeric EXTERNAL item without a value stops (IBM) | java-engineer | high | merged | 100% | T0953 |
| [T1036](tasks/done/T1036-for-n-current-of.md) | Pro*COBOL: FOR :n UPDATE or DELETE ... WHERE CURRENT OF | procobol-engineer | high | merged | 100% | T1028 |
| [T1037](tasks/done/T1037-windows-run-292.md) | Windows - 5 tests fail in the GitHub run of batch 292 which batch 293 does not correct | runtime-engineer | high | merged | 100% |  |
| [T1038](tasks/done/T1038-oo-type-static-item.md) | Micro Focus classes: run refuses TYPE C::N and C::T(2) | runtime-engineer | high | merged | 100% | T1032 |
| [T1039](tasks/done/T1039-release-cursor-yes.md) | Pro*COBOL: RELEASE_CURSOR=YES needs a new PREPARE before each EXECUTE, and we ignore it | procobol-engineer | high | merged | 100% | T1024 |
| [T1040](tasks/done/T1040-current-of-per-context.md) | Pro*COBOL: the ROWID for CURRENT OF is not kept per runtime context | procobol-engineer | high | merged | 100% | T1028 |
| [T1041](tasks/done/T1041-java-record-without-address.md) | Java, IBM: a record without an address passed to a program that does not use its parameter goes on, run ends | java-engineer | high | merged | 100% | T0940 |
| [T1042](tasks/done/T1042-library-set-entry-ebcdic.md) | Micro Focus library: check and lint do not tell SET TO ENTRY of a routine, a number under CHARSET EBCDIC is not recognised | runtime-engineer | high | merged | 100% | T1020 |
| [T1043](tasks/done/T1043-static-in-object.md) | Micro Focus classes: STATIC on an item of the OBJECT paragraph is ignored without a word, each object has its own | runtime-engineer | high | merged | 100% | T1038 |
| [T1044](tasks/done/T1044-java-extfh-cfg-entries.md) | Java: IDXFORMAT and KEYCHECK of extfh.cfg are ignored without a message | runtime-engineer | high | merged | 100% | T1015 |
| [T1045](tasks/done/T1045-overlap-points.md) | Overlapping storage in STRING, UNSTRING, INSPECT, INITIALIZE and IBM MOVE: both vendors call the result undefined, run gives one without a word | runtime-engineer | high | merged | 100% | T1030, T1046 |
| [T1046](tasks/done/T1046-string-subscripts-once.md) | STRING and UNSTRING: subscripts and reference modification are taken once at the start (IBM), run and compiled take them late | runtime-engineer | high | merged | 100% |  |
| [T1049](tasks/done/T1049-tables-sort-open-rows.md) | Tables and SORT: the rows still marked defect after T0980 | runtime-engineer | high | merged | 100% | T0980 |
| [T1051](tasks/done/T1051-openesql-cursors-after-disconnect.md) | OpenESQL with the answers of a description: cursors stay open after DISCONNECT, CONNECT RESET and COMMIT RELEASE, FETCH gives rows with SQLCODE 0 | procobol-engineer | high | merged | 100% |  |
| [T1052](tasks/done/T1052-opentp1-tx-calls-forbidden.md) | OpenTP1: TX calls that table 4-2 forbids return TX-OK in an MHP, a service and a main program | runtime-engineer | high | merged | 100% |  |
| [T1053](tasks/done/T1053-openesql-valid-refused.md) | OpenESQL: forms whose result the page gives are refused: second OPEN, FETCH of an unopened cursor, NULL without an indicator, EXECUTE IMMEDIATE returning rows | procobol-engineer | high | merged | 100% | T1051 |
| [T1054](tasks/done/T1054-mf-inspect-subscripts.md) | INSPECT - subscripts once and before, TRAILING, functions | runtime-engineer | high | merged | 100% | T0892, T1046 |
| [T1055](tasks/done/T1055-mf-strings-valid-refused.md) | Strings and functions - valid forms refused or wrong | runtime-engineer | high | merged | 100% | T0892 |
| [T1056](tasks/done/T1056-mf-strings-invalid-accepted.md) | Strings and functions - invalid forms accepted | runtime-engineer | high | merged | 100% | T0892 |
| [T1057](tasks/done/T1057-mf-hash-name-digit.md) | MF - a NAME literal such as #1st in JSON and XML | runtime-engineer | high | merged | 100% | T0974 |
| [T1059](tasks/done/T1059-graph-return-code-of-call.md) | Data flow - a CALL sets RETURN-CODE | runtime-engineer | high | merged | 100% | T1021 |
| [T1060](tasks/done/T1060-exec-after-tab-columns.md) | Pro*COBOL blocks behind a tab missed in IBM and GnuCOBOL | runtime-engineer | high | merged | 100% | T0957 |
| [T1061](tasks/done/T1061-mf-data-wrong-results.md) | Data descriptions - silent wrong results | runtime-engineer | high | merged | 100% | T0917 |
| [T1062](tasks/done/T1062-mf-data-valid-refused.md) | Data descriptions - valid forms refused | runtime-engineer | high | merged | 100% | T0917 |
| [T1063](tasks/done/T1063-mf-data-invalid-accepted.md) | Data descriptions - forbidden forms executed | runtime-engineer | high | merged | 100% | T0917, T1157 |
| [T1065](tasks/done/T1065-external-start-bytes.md) | Start bytes of EXTERNAL records are a point | grammar-engineer | high | merged | 100% | T1034 |
| [T1066](tasks/done/T1066-mf-conditional-compilation-wrong.md) | Conditional compilation - silent wrong results | grammar-engineer | high | merged | 100% | T0895, T0996 |
| [T1067](tasks/done/T1067-mf-replace-wrong.md) | REPLACE and COPY REPLACING - silent wrong results | grammar-engineer | high | merged | 100% | T0895, T0996 |
| [T1068](tasks/done/T1068-mf-source-invalid-accepted.md) | COPY, REPLACE and directives - invalid code accepted, check silent | grammar-engineer | high | merged | 100% | T0895 |
| [T1069](tasks/done/T1069-mf-occurs-unbounded.md) | MF - OCCURS UNBOUNDED | runtime-engineer | high | merged | 100% | T1049 |
| [T1072](tasks/done/T1072-fdclear-invalid-key.md) | Micro Focus: FDCLEAR clears the record area also after a WRITE that failed with an invalid key | runtime-engineer | high | merged | 100% | T0978 |
| [T1073](tasks/done/T1073-copy-replacing-hash-name.md) | Micro Focus: COPY ... REPLACING pfx BY #pid is refused | grammar-engineer | high | merged | 100% | T1057 |
| [T1074](tasks/done/T1074-call-prefixed-literal-graph.md) | Graph and check: CALL of a literal with a prefix (c"SUB", X"..", Z"..") has no program name | runtime-engineer | high | merged | 100% | T0965 |
| [T1075](tasks/done/T1075-settled-points-c-empty-sort-use.md) | Micro Focus: two points settled by the web search - c"" is one space (UDT063), SORT goes on after a USE procedure (UFI043) | grammar-engineer | high | merged | 100% | T0965 |
| [T1076](tasks/done/T1076-java-program-id-lang-class.md) | Java: PROGRAM-ID SHORT, STRING and the like give Java that javac refuses | java-engineer | high | merged | 100% | T0942 |
| [T1077](tasks/done/T1077-check-method-header-parameter.md) | Micro Focus classes: check says that a parameter described in the header of a method or indexer is not defined | java-engineer | high | merged | 100% | T1027 |
| [T1078](tasks/done/T1078-java-subscript-in-argument.md) | Java: a subscript out of range in an argument of CALL that the called program does not use | grammar-engineer | high | merged | 100% | T1041 |
| [T1081](tasks/done/T1081-string-overlapping-target.md) | STRING whose sender overlaps the target takes bytes that were already changed (MF, NUM-422) | runtime-engineer | high | merged | 100% | T1045 |
| [T1084](tasks/done/T1084-inspect-format3-subscripts.md) | INSPECT TALLYING ... REPLACING evaluates its subscripts late | runtime-engineer | high | merged | 100% | T1054 |
| [T1087](tasks/done/T1087-mf-control-literal-program-names.md) | CALL does not find PROGRAM-ID z"SUB", PROGRAM-ID c"SUB" or ENTRY z"E1 | runtime-engineer | high | merged | 100% | T1074 |
| [T1088](tasks/done/T1088-procobol-host-table-in-and-out.md) | EXECUTE IMMEDIATE of a block with one host table for a parameter IN and one OUT is refused with a false message | procobol-engineer | high | merged | 100% | T0934 |
| [T1090](tasks/done/T1090-level88-signed-second-value.md) | Level 88 VALUE 1 -1 is read as a subtraction: valid code refused, and check says nothing | runtime-engineer | high | merged | 100% | T0916 |
| [T1091](tasks/done/T1091-procobol-execute-query-plsql-default.md) | Pro*COBOL - EXECUTE and EXECUTE IMMEDIATE of a query, which the guides forbid (point USQ130) | docs-writer | high | merged | 100% | T1040 |
| [T1094](tasks/done/T1094-flaky-test-folder-lock.md) | The test folders_of_ended_runs_are_removed fails now and then | runtime-engineer | high | merged | 100% |  |
| [T1096](tasks/done/T1096-mf-set-constant-parentheses.md) | $SET CONSTANT(N(3)) is refused though HRCDRHCDIR24 allows name and value in parentheses | grammar-engineer | high | merged | 100% | T1066 |
| [T1097](tasks/done/T1097-oo-operator-id-model.md) | check says the operands of OPERATOR-ID are not defined: an operator is no unit in the model | java-engineer | high | merged | 100% | T1077 |
| [T1099](tasks/done/T1099-mf-file-record-start-bytes.md) | Micro Focus - record areas of the FILE SECTION start with the byte of DEFAULTBYTE | grammar-engineer | high | merged | 100% | T1065 |
| [T1103](tasks/done/T1103-mf-bwzstar-default-external-names.md) | Micro Focus - NOBWZSTAR is the default of Object COBOL 4.1 and Server Express 1.0 to 5.1; external names of a program must differ | runtime-engineer | high | merged | 100% | T1061 |
| [T1104](tasks/done/T1104-mf-vsc2-remainder.md) | MF: DIVIDE REMAINDER with P under ARITHMETIC VSC2 is accepted without a word | runtime-engineer | high | merged | 100% | T0942 |
| [T1106](tasks/done/T1106-mf-varying-record-nooodoslide.md) | MF: length written of a RECORD VARYING record with an item behind an OCCURS DEPENDING ON table under NOODOSLIDE | runtime-engineer | high | merged | 100% |  |
| [T1107](tasks/done/T1107-mf-inherits-with-data.md) | MF: data of a class inherited WITH DATA is not found (picx.cbl, STORAGEREQUIREMENTS) | grammar-engineer | high | merged | 100% |  |
| [T1108](tasks/done/T1108-mf-data-valid-refused-rest.md) | MF: the rest of the valid data descriptions and program structure forms which are refused | runtime-engineer | high | merged | 100% | T1062, T1049, T0997 |
| [T1110](tasks/done/T1110-mf-sparse-key-points-web.md) | MF: web search for UFI057 and UFI058 (sparse keys) before they stay registered points | manual-researcher | high | merged | 100% | T0990 |
| [T1112](tasks/done/T1112-library-number-in-item-ebcdic.md) | MF: CALL of a routine number held in an item under CHARSET"EBCDIC" is read as a letter | runtime-engineer | high | merged | 100% | T1042 |
| [T1113](tasks/done/T1113-mf-exit-program-returning-table-element.md) | MF: EXIT PROGRAM RETURNING E(1 2) does not parse | grammar-engineer | high | merged | 100% | T1033 |
| [T1115](tasks/done/T1115-run-only-changed-cases.md) | Tests: run one case, or only the changed ones, of every case table and of three_ways | runtime-engineer | high | merged | 100% |  |
| [T1116](tasks/done/T1116-java-nobound-subscript-beyond.md) | Java: with NOBOUND NOBOUNDOPT a subscript beyond the table stops, run reaches the rest of the record | java-engineer | high | merged | 100% | T0994 |
| [T1118](tasks/done/T1118-java-first-program-without-parameters.md) | Java goes on with empty parameters where run ends: the first program has USING and is run without them | java-engineer | high | merged | 100% | T1126 |
| [T1119](tasks/done/T1119-external-redefines-longer-panic.md) | A record that redefines a shorter EXTERNAL record panics the interpreter | runtime-engineer | high | merged | 100% |  |
| [T1120](tasks/done/T1120-endless-recursion-abort.md) | Endless recursion of a program or function with LOCAL-STORAGE aborts with a core dump instead of a message | runtime-engineer | high | merged | 100% |  |
| [T1121](tasks/done/T1121-value-two-literals.md) | VALUE with two literals is read as the BS2000 form in other dialects and the item gets no value | runtime-engineer | high | merged | 100% | T1090 |
| [T1122](tasks/done/T1122-root-dialect-change-unseen.md) | Root 3: a change for one dialect or way changes others unseen; three_ways records a hash of each run result, precheck names every program that changed | runtime-engineer | high | merged | 100% | T1115 |
| [T1123](tasks/done/T1123-root-graph-reads-writes.md) | Root 2: the graph has its own table of reads and writes (access in semantics uses.rs, _ => Any); compare it with ir unknown::places | runtime-engineer | high | merged | 100% | T1132 |
| [T1124](tasks/done/T1124-root-odo-length.md) | Root 5: which length of a group with OCCURS DEPENDING ON counts is a required argument of one function, in ir and Java | runtime-engineer (a4fa61e1dd340653e) | high | merged | 100% | T1122, T1069, T1105, T1106 |
| [T1125](tasks/done/T1125-root-java-checks.md) | Root 1: one list of checks for each operation in ir, matched without _ by run, compiled and Java | runtime-engineer | high | merged | 100% | T1122, T0941, T0942 |
| [T1126](tasks/done/T1126-root-evaluate-when.md) | Root 4: subscripts and senders are found when the page says: each operation says once or late (held.rs of T1046) | runtime-engineer | high | merged | 100% | T1122, T1046 |
| [T1127](tasks/done/T1127-root-same-storage.md) | Root 6: the question whether two items share storage is answered in one place (ir shared.rs of T1045) | runtime-engineer | high | merged | 100% | T1045, T1126, T1017 |
| [T1128](tasks/done/T1128-mf-level78-in-condition-value.md) | Micro Focus: a level-78 constant in the VALUE of a condition-name is refused | runtime-engineer | high | merged | 100% |  |
| [T1129](tasks/done/T1129-windows-run-of-294.md) | Windows - 5 tests of batch 294 fail; Java does not see that an indexed file was removed and made anew | runtime-engineer | high | merged | 100% |  |
| [T1130](tasks/done/T1130-generate-report-one-detail.md) | GENERATE of a report with one DETAIL leaves out SUM UPON and the USE procedure of that DETAIL | runtime-engineer | high | merged | 100% |  |
| [T1132](tasks/done/T1132-graph-causes-left-in-known.md) | Graph - data flow causes which tests/flow/known.tsv still lists | runtime-engineer | high | merged | 100% | T0880, T1017, T0886 |
| [T1133](tasks/done/T1133-java-spare-half-byte.md) | Java: a COMP-3 item with an even number of digits has a spare half byte, which run reads as one more digit and Java stops at | java-engineer | high | merged | 100% |  |
| [T1134](tasks/done/T1134-mf-chain.md) | Micro Focus - CHAIN is refused | runtime-engineer | high | merged | 100% | T0886 |
| [T1135](tasks/done/T1135-java-linkage-with-address.md) | Java - a called program whose LINKAGE record gets an address (SET ADDRESS OF, memory routines) | java-engineer | high | merged | 100% | T1009, T1017 |
| [T1136](tasks/done/T1136-oldest-rust-check.md) | The check with the oldest Rust (1.91.1) is red on main; our full test does not run it | grammar-engineer | high | merged | 100% |  |
| [T1137](tasks/done/T1137-initialize-subscripts.md) | INITIALIZE whose subscript lies in what it changes: what the pages say, and the point | engineer (Claude) | high | merged | 100% | T1126 |
| [T1138](tasks/done/T1138-windows-two-tests.md) | Windows: two tests of batch 296 red | runtime-engineer | high | merged | 100% |  |
| [T1140](tasks/done/T1140-set-address-of-redefining-item.md) | SET ADDRESS OF an item of LINKAGE that has REDEFINES (IBM, Micro Focus) | runtime-engineer | high | merged | 100% | T0886 |
| [T1141](tasks/done/T1141-lengths-of-mq-dli-opentp1.md) | MQI, DL/I and OpenTP1: only the bytes a CALL names have to be known (BufferLength, segment length) | runtime-engineer | high | merged | 100% | T1009 |
| [T1142](tasks/done/T1142-mf-function-id-order.md) | MF user functions, slice 2: order of evaluation and points looked at in the run | runtime-engineer | high | merged | 95% | T0966 |
| [T1143](tasks/done/T1143-mf-function-id-forms.md) | MF user functions, slice 3: remaining forms | runtime-engineer | high | merged | 95% | T0966 |
| [T1144](tasks/done/T1144-mf-function-id-conditions-receivers.md) | MF user functions: conditions and EVALUATE without points (T1144 slices 1+2) | runtime-engineer | high | merged | 100% | T0966, T1126 |
| [T1145](tasks/done/T1145-mf-any-length.md) | Micro Focus: ANY LENGTH (valid, refused today) | runtime-engineer | high | merged | 100% | T0048 |
| [T1146](tasks/done/T1146-mf-external-floating-point.md) | Micro Focus: external floating-point items (valid, refused today) | runtime-engineer | high | merged | 100% |  |
| [T1149](tasks/done/T1149-mf-case-graph-lint.md) | Micro Focus CASE: check, graph and lint use the names as run does | runtime-engineer | high | merged | 100% | T0997 |
| [T1150](tasks/done/T1150-mf-case-default-by-level.md) | Micro Focus CASE: the default by level and platform, with the guide | runtime-engineer | high | merged | 100% | T0997, T1149, T1223 |
| [T1151](tasks/done/T1151-mf-external-as-case.md) | Micro Focus: EXTERNAL AS "rec" and AS "REC" share one record though the letters count | runtime-engineer | high | merged | 100% |  |
| [T1153](tasks/done/T1153-openesql-odbc-disconnect.md) | OpenESQL through ODBC: DISCONNECT is refused though the vendor's examples end with it | procobol-engineer | high | merged | 100% | T0913 |
| [T1155](tasks/done/T1155-mf-points-with-reach.md) | Registered points that reach most programs: UAR012 (SQRT, MEAN), UXJ001, USQ081 | runtime-engineer | high | merged | 100% |  |
| [T1156](tasks/done/T1156-shared-storage-rest.md) | One answer for shared storage: slices 3 to 8 of design/shared-storage.md | runtime-engineer | high | merged | 100% | T1127, T1126 |
| [T1157](tasks/done/T1157-blank-when-zero-panic.md) | MOVE to a signed or binary item with BLANK WHEN ZERO panics (PIC S99, PIC 99 COMP) | runtime-engineer | high | merged | 100% |  |
| [T1158](tasks/done/T1158-mf-forbidden-data-2.md) | MF data descriptions the pages forbid: tables and RENAMES, VALUE and level 88, clauses, version rows (slices 2 to 5) | runtime-engineer | high | merged | 100% | T1063 |
| [T1160](tasks/done/T1160-program-pointer-defects.md) | Program pointers: Java ends for a pointer to a separate program when the caller contains one of that name; SET P TO ENTRY of a library routine gives an address without a word | runtime-engineer | high | merged | 100% | T1108 |
| [T1161](tasks/done/T1161-graph-call-of-nested-elsewhere.md) | Graph: a CALL is joined to a program contained in another file, which only its container can call | runtime-engineer | high | merged | 100% |  |
| [T1163](tasks/done/T1163-copy-missing-inside-entry.md) | A COPY inside a data description whose copybook is missing is ignored and the program runs | grammar-engineer | high | merged | 100% |  |
| [T1164](tasks/done/T1164-openesql-odbc-current-connection.md) | OpenESQL through ODBC: the session follows the current connection | procobol-engineer | high | merged | 100% | T0913 |
| [T1165](tasks/done/T1165-procobol-entry-goes-on-in-copybook.md) | Pro*COBOL: a host variable whose entry begins in the program and goes on in a copybook is accepted | procobol-engineer | high | merged | 100% | T0964 |
| [T1166](tasks/done/T1166-separator-comma-after-picture.md) | PICTURE followed by the separator comma or semicolon: the comma is taken into the picture | runtime-engineer | high | merged | 100% | T1157 |
| [T1169](tasks/done/T1169-mf-class-control-first.md) | MF: a program with CLASS-CONTROL before IDENTIFICATION DIVISION is not executed and nothing tells it | grammar-engineer | high | merged | 100% |  |
| [T1170](tasks/done/T1170-mf-screen-group-blank-when-zero.md) | MF: clauses on a group of a screen: BLANK WHEN ZERO is refused, JUSTIFIED ignored without a word | runtime-engineer | high | merged | 100% |  |
| [T1171](tasks/done/T1171-check-of-fragment-copybooks.md) | check of a folder is red for a copybook that is only a part of an entry | grammar-engineer | high | merged | 100% |  |
| [T1172](tasks/done/T1172-mf-generate-qualified-by-report.md) | MF: GENERATE D1 OF R1 does not parse | grammar-engineer | high | merged | 100% |  |
| [T1173](tasks/done/T1173-java-report-sum-in-copybook.md) | Java: SUM of a report whose RD is in a copybook is 0 | runtime-engineer | high | merged | 100% | T1172 |
| [T1174](tasks/done/T1174-mf-directives-set-dbcs-dbspace.md) | Micro Focus: which directives set DBCS and DBSPACE, by version | runtime-engineer | high | merged | 100% | T0816 |
| [T1175](tasks/done/T1175-procobol-exec-sql-in-replacing.md) | Pro*COBOL: EXEC SQL in the text of COPY REPLACING or REPLACE is accepted | procobol-engineer | high | merged | 100% | T1165 |
| [T1176](tasks/done/T1176-exec-sql-lob-copy.md) | EXEC SQL with the word COPY in it (LOB COPY) is taken for a COPY statement | procobol-engineer | high | merged | 100% | T1175 |
| [T1177](tasks/done/T1177-tests-hollow-graph-and-selection.md) | Tests: graph yes without items compares nothing; three_ways with a selection is red for cases of tables | runtime-engineer | high | merged | 100% |  |
| [T1178](tasks/done/T1178-check-mistake-in-copied-entry.md) | check does not name a mistake in a data entry that comes from a copybook |  | high | merged | 100% | T1171 |
| [T1187](tasks/done/T1187-graph-more-reads.md) | Data flow graph: slices 4, 5, 6 and 9 of T1123, actual length of IBM groups |  | high | merged | 85% |  |
| [T1188](tasks/done/T1188-java-string-turn.md) | Java: STRING and UNSTRING use an operand when the statement comes to it |  | high | merged | 95% | T1127 |
| [T1189](tasks/done/T1189-coverage-search-all.md) | Coverage: SEARCH ALL runs |  | high | merged | 100% |  |
| [T1191](tasks/done/T1191-index-contained-scope.md) | Index: find and export follow the scope of contained programs |  | high | merged | 90% |  |
| [T1192](tasks/done/T1192-passwords-sqlserver-db2.md) | Passwords in statements of SQL Server and Db2 are hidden |  | high | merged | 100% |  |
| [T1193](tasks/done/T1193-mf-five-forms.md) | Micro Focus: five valid forms refused |  | high | merged | 100% |  |
| [T1194](tasks/done/T1194-procobol-null-plsql.md) | Pro*COBOL: a NULL host variable that a block only reads keeps its value |  | high | merged | 100% |  |
| [T1195](tasks/done/T1195-mf-set-between.md) | Micro Focus: $SET between statements, first SWITCH-TYPE, REMAINDER, RETRYLOCK |  | high | merged | 100% | T1149, T1150 |
| [T1196](tasks/done/T1196-check-lint-false.md) | check and lint: false findings on valid programs (DEPENDING ON N OF G first) |  | high | merged | 100% |  |
| [T1197](tasks/done/T1197-mf-screen-keys.md) | Micro Focus screens: keys of ACCEPT after the Adis key table (Up, Down, BackTab, Home, End, Undo, Right) |  | high | merged | 80% |  |
| [T1203](tasks/done/T1203-mf-contained-returning.md) | Micro Focus: a contained program with RETURNING is refused |  | high | merged | 100% |  |
| [T1205](tasks/done/T1205-mf-display-signs.md) | Micro Focus: DISPLAY of SIGN LEADING, of COMP-3 with a sign and of COMP-X |  | high | merged | 90% |  |
| [T1208](tasks/done/T1208-points-web-search.md) | Points no page settles: search the web again, with published run results as evidence |  | high | merged | 100% |  |
| [T1209](tasks/done/T1209-two-selects-one-file.md) | Two SELECTs of one run on an indexed file lose the first REWRITE without a word (IBM, ISO:1985; GC as cobc) |  | high | merged | 100% | T0702 |
| [T1211](tasks/done/T1211-coverage-graph-ids.md) | Coverage and graph give different ids to the statements of a SEARCH with AT END |  | high | merged | 100% | T1189 |
| [T1212](tasks/done/T1212-openesql-using-subscript.md) | OpenESQL drops the subscript of a host variable in USING | procobol-engineer | high | merged | 95% | T0739 |
| [T1213](tasks/done/T1213-debug-lines-analysis.md) | check, lint and analyze read debugging lines as comments even WITH DEBUGGING MODE (MF, IBM, GC) |  | high | merged | 100% |  |
| [T1215](tasks/done/T1215-java-returning-before-call.md) | Java, Micro Focus: CALL ... RETURNING an item without an address runs the called program first | java-engineer | high | merged | 100% |  |
| [T1217](tasks/done/T1217-mf-advancing-lf.md) | Micro Focus: a plain record sequential file with mixed WRITEs gets x"0A" before a record written without ADVANCING |  | high | merged | 100% |  |
| [T1221](tasks/done/T1221-jacoco-honest.md) | coverage jacoco tells branches, paragraphs and copies wrongly |  | high | merged | 100% | T1189 |
| [T1223](tasks/done/T1223-points-calls.md) | Points settled by the search: UCA082 (CASE, unquoted PROGRAM-ID as written), UCA052 (CBL_READ_FILE flags 128), UCA021 message |  | high | merged | 100% | T1149 |
| [T1226](tasks/done/T1226-into-justified.md) | READ INTO: a group into a JUSTIFIED item is aligned left, MOVE of the same group right |  | high | merged | 95% | T0948 |
| [T1227](tasks/done/T1227-return-code-mixed-dialects.md) | run panics when a GC program calls an IBM one, or the reverse (RETURN-CODE length, interp lib.rs:1796) |  | high | merged | 90% |  |
| [T1230](tasks/done/T1230-return-into-short.md) | RETURN INTO of a short record: SORT fills each record before ordering, no length is left (73961600, status 0) |  | high | merged | 95% | T0948 |
| [T1236](tasks/done/T1236-case-items-search.md) | Micro Focus CASE: names in items (slice 3); find, export, language server, SCP003, SCP004 (slice 4) |  | high | merged | 95% | T1149, T1223 |
| [T1242](tasks/done/T1242-modifier-in-subscript.md) | A reference modification inside a subscript is taken for the operand's own: 15 other places in semantics |  | high | merged | 100% | T1196 |
| [T1250](tasks/done/T1250-sqlda-byte-order.md) | OpenESQL SQLDA: an entry of SQLTYPE 500 (496, 492 by reading) is read and written big-endian |  | high | merged | 100% | T1212 |
| [T1251](tasks/done/T1251-hitachi-run-slices-7-13.md) | Hitachi: commits 7 to 13 of T0614 (file keys, display, HITACHI executes) |  | high | merged | 100% | T0614 |
| [T1254](tasks/done/T1254-write-from-as-move.md) | WRITE, REWRITE and RELEASE FROM go through the functions of a written MOVE (HOST-NUMMOVE, TRUNC"ACU", check_moved, cut_comp_5) |  | high | merged | 100% | T0948 |
| [T1256](tasks/done/T1256-usage-with-size.md) | Micro Focus: USAGE with a size, COMP (4), BINARY (4), COMP-5 (4): valid programs refused or treated otherwise |  | high | merged | 100% | T1205 |
| [T1257](tasks/done/T1257-java-minus-zero-group.md) | Java, Micro Focus: a zero with a minus sign from the VALUE of its group loses the sign |  | high | merged | 99% | T0614 |
| [T1258](tasks/done/T1258-java-short-record-area.md) | Java, Micro Focus: a fixed file without ADVANCING, RECORDING MODE F and OCCURS DEPENDING ON: spaces behind a short record where run writes the bytes of the area |  | high | merged | 99% | T1217 |
| [T1260](tasks/done/T1260-procobol-prepared-call-out.md) | Pro*COBOL: a prepared CALL P(:A) with OUT gives nothing back, SQLCODE 0 |  | high | merged | 100% |  |
| [T1261](tasks/done/T1261-rm-group-usage-size.md) | RM/COBOL and Micro Focus DIALECT"RM": the size of a group's USAGE also goes to items with a USAGE of their own: wrong layout |  | high | merged | 99% |  |
| [T1265](tasks/done/T1265-mf-which-programs-loaded.md) | Micro Focus: which programs are loaded: AA.cbl holding BB beside BB.cbl holding AA calls the wrong program; a copy of a file with the same PROGRAM-ID ends the run |  | high | merged | 100% | T1223 |
| [T1268](tasks/done/T1268-graph-open-places.md) | Graph: every place of the grammar without an answer is told as unknown: form (slice 4 of T1187) |  | high | merged | 100% | T1187 |
| [T1269](tasks/done/T1269-cbl-read-128-1024.md) | UCA052 retired (CBL_READ_FILE with flags 128 leaves the buffer), words of UCA021 only for 1024 |  | high | merged | 95  # unit returned once (semantics calls test log missing), re-submitted; precheck red only by base reds% | T1149 |
| [T1271](tasks/done/T1271-graph-moved-tables.md) | Data flow: tables which a count moves: before and after each single change of the count |  | high | merged | 85% | T1187 |
| [T1276](tasks/done/T1276-mf-redefinition-defaultbyte.md) | Micro Focus, level 01 with a longer redefinition: run has X'00' behind the first description where DEFAULTBYTE asks for spaces |  | high | merged | 100% | T1257 |
| [T1277](tasks/done/T1277-procobol-level49-justified.md) | Pro*COBOL: a VARCHAR of level 49 with JUSTIFIED at its text is refused (not supported: A), though 12.1 allows the clause |  | high | merged | 100% | T1190 |
| [T1278](tasks/done/T1278-mf-uca037-urr048.md) | UCA037 (a CALL with a literal is checked against the prototype of that name) and URR048 (intra_process_record_locking=FALSE on UNIX) |  | high | merged | 100% |  |
| [T1279](tasks/done/T1279-mf-exit-status-255.md) | Exit status of a program which the run-time system ends: 255 (Server Express, UNIX), ours 3 |  | high | merged | 100% |  |
| [T1280](tasks/done/T1280-mf-nobound-ssrange.md) | Docs: SSRANGE after NOBOUND checks again (Micro Focus); write NOBOUND after it |  | high | merged | 100% |  |
| [T1286](tasks/done/T1286-t1223-slice3-case-names.md) | T1223 slice 3: CASE-aware program names | runtime-engineer | high | merged | 100% | T1223 |
| [T1287](tasks/done/T1287-t1156-slice2a-shared-storage-rest.md) | T1156 slice 2a: shared-storage rest, first slice | runtime-engineer | high | merged | 100% | T1156 |
| [T1289](tasks/done/T1289-t0955-slice1-usq085-086.md) | T0955 slice 1: SELECT INTO host tables (USQ085, USQ086) | runtime-engineer | high | merged | 100% | T0955 |
| [T1290](tasks/done/T1290-t0918-slice1-threads.md) | T0918 slice 1: threads (THREAD-LOCAL-STORAGE, pointers, START/WAIT) | runtime-engineer | high | merged | 100% | T0918 |
| [T1291](tasks/done/T1291-t1251-java-sign-display.md) | T1251 S1j: Java signed DISPLAY sign-in-front under URR070 | java-engineer | high | merged | 100% | T1251 |
| [T1296](tasks/done/T1296-stale-thread-docs.md) | Docs: thread documents stale after T1290 audit (execution, oo-micro-focus, methods, compatibility README) | - | high | merged | 100% | T1290 |
| [T1298](tasks/done/T1298-lint-plain-write.md) | Lint (MF): WRITE without ADVANCING beside WRITE ... ADVANCING | - | high | merged | 100% |  |
| [T1304](tasks/done/T1304-join-check.md) | Join check: a script for each merge, and typed calls of native functions | - | high | merged | 100% |  |
| [T1305](tasks/done/T1305-check-for-chain-using.md) | MF: check --for tells no refusal of CHAIN USING whose parameter cannot be given | runtime-engineer | high | merged | 100% | T1369 |
| [T1309](tasks/done/T1309-mf-move-as-typedef.md) | MF: MOVE of a pointer AS typedef is refused (valid) | runtime-engineer | high | merged | 100% |  |
| [T1310](tasks/done/T1310-mf-oo-file-panic.md) | MF: run panics when methods use a file described in the OBJECT paragraph | runtime-engineer | high | merged | 100% |  |
| [T1316](tasks/done/T1316-copy-chain-of-include-in-ir-and-java.md) | Java refuses a program which includes the same member twice; wrong or empty copy of INCLUDE text in run --json | - | high | merged | 100% |  |
| [T1318](tasks/done/T1318-java-file-name-trailing.md) | Java keeps spaces and a null at the end of a file name | - | high | merged | 100% |  |
| [T1323](tasks/done/T1323-second-include-on-a-line.md) | A second REPLACE on one line is refused though valid; INCLUDE behind one not done is lost | grammar-engineer | high | merged | 100% |  |
| [T1331](tasks/done/T1331-mf-if-unix-defined-both-branches.md) | Micro Focus: >>IF __unix DEFINED leaves both branches in when no platform is given | grammar-engineer | high | merged | 100% | T1178 |
| [T1334](tasks/done/T1334-java-random-other-seeds.md) | Java differs from run in random programs of other seeds: keyed files and a cut number | java-engineer | high | merged | 100% |  |
| [T1336](tasks/done/T1336-java-read-cut-off-last-record.md) | Java ends with an error where READ of a cut-off last record gives 04 | java-engineer | high | merged | 100% |  |
| [T1369](tasks/done/T1369-mf-moves-chain-using.md) | Micro Focus: CHAIN USING moves with the rules of MOVE | runtime-engineer | high | merged | 100% |  |
| [T1385](tasks/done/T1385-java-varying-after-by-expression.md) | Java: PERFORM VARYING ... AFTER I FROM J + 1 BY O + 1 gets the step i = (j + 1) instead of i + (o + 1): Java loops for ever where run ends | java-engineer | high | merged | 100% |  |
| [T1386](tasks/done/T1386-precheck-case-ids-of-other-tables.md) | Tool: precheck and tests-for give the changed case ids to every table; a table without one of them ends red | runtime-engineer | high | merged | 100% |  |
| [T1396](tasks/done/T1396-compiled-looks-speed.md) | Speed of compiled programs with memory that has no value yet: 14.5 % slower since T1125 (delivery 308) | runtime-engineer | high | merged | 0% | T1125 |
| [T1401](tasks/done/T1401-mf-9-0-gaps.md) | Micro Focus 9.0: what a valid program of this release meets here - refused, misread or told as not known at this release | task-investigator | high | merged | 100% |  |
| [T1409](tasks/done/T1409-graph-forms-unknown-speed.md) | Graph: `analyze` is 24x slower on a large program since T1268's forms_unknown (in delivery 309) | runtime-engineer | high | merged | 0% |  |
| [T0044](tasks/done/T0044-mf-cics-commands.md) | CICS: what Enterprise Developer 11.0 supports and we refuse | runtime-engineer | high | dropped | 0% | T0054 |
| [T0105](tasks/done/T0105-ec2-pcw-in-merge.md) | EC2: run the PCW 1.1 tests in merge batches (sources on the box, COBALTITE_PCW) | ec2-runner | high | dropped | 0% |  |
| [T0464](tasks/done/T0464-mf-grammar-strict-gaps.md) | MF grammar gaps vs diagrams 3.0-8.0, BASIS, strict-mode gaps 3.0-12.0, ED 2.1-2.3 sub-items, SE 4.0 SP1 / OO COBOL 4.1 diagrams (split before dispatch) | grammar-engineer | high | dropped | 0% | claims: |
| [T0562](tasks/done/T0562-varchar-out-length-in-block.md) | VARCHAR output in a PL/SQL block: length field set to the maximum first (Pro*COBOL 10.2 6-8) | procobol-engineer | high | dropped | 0% | T0541 |
| [T0587](tasks/done/T0587-mf-functions-13-15-chm.md) | MF intrinsic functions of levels 13-15: find a complete Studio EE 6.0 SP1 CHM or the VC 1.0 Eclipse help jar | manual-researcher | high | dropped | 0% | claims: reference/micro-focus, docs/evidence/micro-focus.md |
| [T0717](tasks/done/T0717-docs-conclusions-only.md) | Docs - conclusions only, no history, no task ids: all docs but evidence and inventory (en, zh, ja) | docs-writer | high | dropped | 0% | T0663, T0676, T0677, T0685, T0686, T0689 |
| [T0718](tasks/done/T0718-docs-evidence-inventory-ids.md) | Docs - evidence records and unspecified inventory: shorten to question, places, result; no task ids; a test that keeps ids out | docs-writer | high | dropped | 0% | T0663, T0676, T0677, T0685, T0686, T0689 |
| [T0719](tasks/done/T0719-run-unsigned-16-byte-negative.md) | run gives a negative number for unsigned binary items of 16 bytes | runtime-engineer | high | dropped | 0% |  |
| [T0720](tasks/done/T0720-procobol-raw-host-tables.md) | Pro*COBOL - host tables of RAW in PL/SQL blocks and CALL | procobol-engineer | high | dropped | 0% | T0686 |
| [T0721](tasks/done/T0721-mf-printer-assignment-unix.md) | Micro Focus - ASSIGN TO PRINTER on UNIX: the default file and its mapping | runtime-engineer | high | dropped | 100% |  |
| [T0722](tasks/done/T0722-openesql-set-option-diagnostics.md) | OpenESQL - the remaining options of SET OPTION; ROW_NUMBER and COLUMN_NUMBER of GET DIAGNOSTICS | procobol-engineer | high | dropped | 0% | T0685 |
| [T0861](tasks/done/T0861-mf-hostfd-set-pointer-undefined.md) | Micro Focus - SET P TO Q does not check undefined bytes of Q | runtime-engineer | high | dropped | 0% | T0707 |
| [T0872](tasks/done/T0872-audit-plan.md) | Audit of finished work - plan of the other areas | pm | high | dropped | 0% |  |
| [T0944](tasks/done/T0944-compiled-segfault-under-load.md) | Compiled programs died with a segfault at address 0 once, in a two_runs test at high load | runtime-engineer | high | dropped | 0% | T0859 |
| [T0986](tasks/done/T0986-java-call-never-back.md) | Java: a statement after a CALL which never comes back | java-engineer | high | dropped | 0% | T0953 |
| [T1000](tasks/done/T1000-mf-odoosvs.md) | Micro Focus - ODOOSVS: the length after OCCURS DEPENDING ON is computed when the object changes | runtime-engineer | high | dropped | 25% | T0993 |
| [T1008](tasks/done/T1008-java-lock-test-under-load.md) | Java - the test lock_mode_and_sharing_…_ufi025 failed once under load | java-engineer | high | dropped | 0% |  |
| [T1047](tasks/done/T1047-mf-user-functions-b.md) | Micro Focus user functions part b: recursion (run, compiled), LOCAL-STORAGE, ALTER per activation | runtime-engineer | high | dropped | 20% | T0966 |
| [T1064](tasks/done/T1064-mf-advancing-line-sequential.md) | MF - WRITE ADVANCING on LINE SEQUENTIAL files | grammar-engineer | high | dropped | 0% | T0940 |
| [T1079](tasks/done/T1079-mf-advancing-line-sequential.md) | WRITE ADVANCING on a LINE SEQUENTIAL file is refused in Micro Focus programs | runtime-engineer | high | dropped | 0% | T0940 |
| [T1083](tasks/done/T1083-mf-subscript-expressions.md) | Micro Focus subscripts that are arithmetic expressions such as E(J * 2) are refused | runtime-engineer | high | dropped | 0% | T1046 |
| [T1098](tasks/done/T1098-oo-header-parameters-run.md) | run, compile and java: parameters described with AS in the header of a method are refused as not supported | java-engineer | high | dropped | 10% | T1077, T1097 |
| [T1114](tasks/done/T1114-cics-dli-into-depending-groups.md) | CICS and DL/I: INTO a group with OCCURS DEPENDING ON uses today's length of the group | runtime-engineer | high | dropped | 0% | T1069 |
| [T1117](tasks/done/T1117-java-number-check-left-out.md) | Java goes on with 0 where run stops because an item holds no valid number (the check Java leaves out) | runtime-engineer | high | dropped | 0% | T0941 |
| [T1148](tasks/done/T1148-mf-stop-run-returning-literal.md) | Micro Focus: STOP RUN RETURNING/GIVING an integer is refused; PERFORM FUNCTION ... TIMES runs though the page wants an item | runtime-engineer | high | dropped | 0% |  |
| [T1200](tasks/done/T1200-mf-functions-rest.md) | Micro Focus user functions: slices 2 to 10 |  | high | dropped | 0% | T1142 |
| [T1201](tasks/done/T1201-mf-function-forms-rest.md) | Micro Focus user functions, forms: slices 5 to 14 |  | high | dropped | 0% | T1143 |
| [T1202](tasks/done/T1202-mf-any-length-rest.md) | Micro Focus ANY LENGTH: slices 2 to 8 |  | high | dropped | 0% | T1145, T1203 |
| [T1264](tasks/done/T1264-check-group-name.md) | check: MOVE "XYZB" TO G, G a group of two items, makes check fail a valid program (all dialects) |  | high | dropped | 0% | T1236 |
| [T1322](tasks/done/T1322-set-sender-read-again.md) | MF and IBM: SET JX IX TO TI(JX) reads the sender again for each receiver | - | high | dropped | 0% |  |
| [T1394](tasks/done/T1394-mf-sticky-linkage-order-silent.md) | Micro Focus STICKY-LINKAGE\"2\": statements whose value depends on an order no page tells run without a message |  | high | dropped | 0% | T1144 |
| [T0004](tasks/T0004-dynamic-sql-practice.md) | cobaltite sql on programs from practice | procobol-engineer | medium | blocked | 0% |  |
| [T0918](tasks/T0918-audit-xml-json-threads-jvm.md) | Audit of finished work - XML and JSON, threads, JVM COBOL | runtime-engineer | medium | blocked | 100% | T0889 |
| [T1152](tasks/T1152-mf-exec-text-name.md) | Micro Focus: EXEC of a text-name (STR-197, 198) | runtime-engineer | medium | blocked | 25% |  |
| [T1168](tasks/T1168-gnucobol-small-counters.md) | GnuCOBOL: a counter of INSPECT, STRING, UNSTRING which is too small | runtime-engineer | medium | blocked | 0% | T1133 |
| [T1333](tasks/T1333-go-to-without-alter.md) | GO TO. without a name which no ALTER has set goes on without a word | - | medium | blocked | 0% |  |
| [T1373](tasks/T1373-mf-what-is-loaded.md) | Micro Focus: CALL when programs are loaded by file name, not linked (run option) | - | medium | blocked | 0% | T1265 |
| [T0062](tasks/T0062-db2-database.md) | Db2: run EXEC SQL against a real Db2 database | manual-researcher | medium | todo | 0% |  |
| [T0064](tasks/T0064-ims-tm.md) | IMS TM: message queues and MFS for programs that use DL/I | manual-researcher | medium | todo | 0% |  |
| [T0067](tasks/T0067-db2-sql-pl.md) | Db2 SQL PL: an interpreter of its own | manual-researcher | medium | todo | 0% | T0062 |
| [T0117](tasks/T0117-mq-interpreter.md) | MQ step 3: mode \"interpreter\": Cobaltite's own MQI after the IBM MQ manuals, checked against a real queue manager | runtime-engineer | medium | todo | 0% | T0115, T0116 |
| [T0296](tasks/T0296-java-sqlrowidget-default-context.md) | Java: SQLROWIDGET with the default runtime context | java-engineer | medium | todo | 0% | T0023 |
| [T0366](tasks/T0366-ub-national-data.md) | UB module: national and data (UNC, UDT) | runtime-engineer | medium | todo | 0% | T0359 |
| [T0367](tasks/T0367-ub-files-calls.md) | UB module: files, CALL, copybooks (UFI, UCA, UCB) | runtime-engineer | medium | todo | 0% | T0359 |
| [T0371](tasks/T0371-java-debugging.md) | Java translation of programs run with --debugging (End::Debug inside statements) | java-engineer | medium | todo | 0% | T0029 |
| [T0375](tasks/T0375-ub-run-accessors.md) | UB: RunRules fields behind accessors that ask the resolver; remove SELDOM_NEEDED | runtime-engineer | medium | todo | 0% | T0360 |
| [T0379](tasks/T0379-ub-objects-rest.md) | UB: inventory and migrate the remaining ~140 'no page tells' OO refusals | runtime-engineer | medium | todo | 0% | T0363 |
| [T0444](tasks/T0444-ub-sql-rest-2.md) | UB SQL follow-up 2: USQ012/014/015/048/050 and inventory siblings (rest of former T0380 scope) | procobol-engineer | medium | todo | 0% | T0380 |
| [T0494](tasks/T0494-ub-runtime-undefined-results.md) | UB: UAR009-011 run-time undefined results under the policy (Rust, Java, native) | runtime-engineer | medium | todo | 0% | T0361 |
| [T0502](tasks/T0502-java-mf32-file-mapping.md) | Java: MF 3.2 file-name mapping (now refused at translation) | java-engineer | medium | todo | 0% | T0243, T0499 |
| [T0514](tasks/T0514-java-openesql-jdbc.md) | Java: OpenESQL over JDBC (now refused as not in Java yet) | java-engineer | medium | todo | 0% | T0513 |
| [T0537](tasks/T0537-db2-sqlerrd-reads-policy.md) | Db2: SQLERRD(4)-(6) count as reads of (1)/(2); the Db2 SQLERRD(1) refusal does not go through the policy | procobol-engineer | medium | todo | 0% | T0473 |
| [T0560](tasks/T0560-targetdb-postgresql-point.md) | OpenESQL [NOPLAN] with TARGETDB=POSTGRESQL: pages disagree, register as a USQ point | procobol-engineer | medium | todo | 0% | T0540 T0545 |
| [T0572](tasks/T0572-java-extfh.md) | Java and EXTFH: does JVM COBOL read extfh.cfg? Research, then do it or refuse at the place | manual-researcher | medium | todo | 0% | T0461 |
| [T0573](tasks/T0573-java-communication-module.md) | Java: communication module programs (CM101M, DB205A refused at translation); ENTRY points and OO methods started from Java read the description first | java-engineer | medium | todo | 0% | T0461 |
| [T0583](tasks/T0583-publish-checklist.md) | Before publishing: decide the built-in copybooks and clean the git history | pm | medium | todo | 0% | claims: docs only, decision |
| [T0590](tasks/T0590-pin-java-nist-counts.md) | Pin the Java NIST counts quoted in the compatibility README by a test | java-engineer | medium | todo | 0% | T0578 |
| [T0591](tasks/T0591-java-plsql-interpreter-refusal-test.md) | Test that reaches the Java refusal of plsql = \"interpreter\" (CobolDatabase.java:452) | java-engineer | medium | todo | 0% | T0578 T0579 |
| [T0593](tasks/T0593-symbollist-iso2022-unescape.md) | CICS DOCUMENT SYMBOLLIST unescape at kanji bytes in ISO-2022-JP; compiled case for UCI001/UCI002 | runtime-engineer | medium | todo | 0% | T0581 |
| [T0600](tasks/T0600-mf-bs2000-chapter.md) | BS2000 syntax chapter HRLHLHDSNI01 (B1) | grammar-engineer | medium | todo | 0% | T0592 |
| [T0612](tasks/T0612-opentp1-java.md) | OpenTP1 in Java (pure Java, cross-checked) | java-engineer | medium | todo | 0% | T0589 |
| [T0617](tasks/T0617-mq-graph-mqpd-charv.md) | MQ graph: split PropDesc (MQPD) and the MQCHARV Name parameter; field-subpage IDs | runtime-engineer | medium | todo | 0% | T0602 |
| [T0625](tasks/T0625-occurs-sync-odd-length.md) | OCCURS with SYNC on an item of odd length: element stride apart from the item length (RM/COBOL LR 12 pp. 139-140) | runtime-engineer | medium | todo | 0% | T0596 |
| [T0630](tasks/T0630-fujitsu-strict-unit-after-item.md) | Fujitsu strict mode accepts UNIT directly after the item of ACCEPT/DISPLAY | grammar-engineer | medium | todo | 0% | T0620 |
| [T0642](tasks/T0642-mf-native-paragraph-raise.md) | Micro Focus native: a paragraph RAISE., END-TRY. or END-SYNC. as the only such name is read as the managed statement | grammar-engineer | medium | todo | 0% | T0619 |
| [T0654](tasks/T0654-java-callconv-1024.md) | Java - Micro Focus call convention 1024 (RETURNING as the first parameter) | java-engineer | medium | todo | 0% | T0595 |
| [T0664](tasks/T0664-numeric-returning-larger-than-system-area.md) | Micro Focus - numeric RETURNING items larger than the system area are accepted despite HRLHLHDPF602 | runtime-engineer | medium | todo | 0% | T0661 |
| [T0671](tasks/T0671-java-recursion-sharing-follow-up.md) | Java - INVOKE in find_sharing, keeps_given after an early return, speed of recursive programs | java-engineer | medium | todo | 0% | T0661 |
| [T0680](tasks/T0680-mf-prototypes-java-native.md) | Micro Focus - prototypes in compiled programs and Java (piece D) | java-engineer | medium | todo | 0% | T0679 |
| [T0699](tasks/T0699-rules-as-data-docs-lists.md) | Rules as data - lists in the docs generated from the data (step 14) | runtime-engineer | medium | todo | 0% | T0690 |
| [T0700](tasks/T0700-rules-as-data-other-vendors.md) | Rules as data - options of IBM and GnuCOBOL, Pro*COBOL releases in the same format (step 15) | runtime-engineer | medium | todo | 0% | T0690 |
| [T0714](tasks/T0714-uca018-compiled-java-warn.md) | Micro Focus - UCA018 at unguaranteed in compiled programs and Java, where the warning can be printed | runtime-engineer | medium | todo | 0% | T0663 |
| [T0726](tasks/T0726-java-intrinsic-functions-rest.md) | Java - mathematical functions for Micro Focus and the other intrinsic functions that run has | java-engineer | medium | todo | 0% |  |
| [T0727](tasks/T0727-java-odo-following-items.md) | Java - items after an OCCURS DEPENDING ON table, tables with one in them, signed counters | java-engineer | medium | todo | 0% |  |
| [T0728](tasks/T0728-java-exec-cics-dli.md) | Java - EXEC CICS and DL/I with a description of the input: size and split | java-engineer | medium | todo | 0% |  |
| [T0733](tasks/T0733-release-and-versions.md) | Releases of the command: version numbers, change list, packages for Windows and Linux | pm | medium | todo | 0% | T0703 |
| [T0734](tasks/T0734-ci-linux-and-alerts.md) | GitHub - full suite on Linux beside Windows; dependency alerts | runtime-engineer | medium | todo | 0% | T0703 |
| [T0738](tasks/T0738-java-ja16sjis-cursor-variables.md) | Java at a JA16SJIS database - cursor variables with CHAR beside other types, LONG columns, CALL with a text bind | java-engineer | medium | todo | 0% |  |
| [T0740](tasks/T0740-java-gen-sqlca-initialize.md) | Java - programs with GEN-SQLCA; INITIALIZE REPLACING BY an item of a table under FASTINIT | java-engineer | medium | todo | 0% |  |
| [T0742](tasks/T0742-small-checks-rest.md) | Three points to confirm: EXTERNAL length in Java, currency default of IBM and GnuCOBOL, reference modified STRING receiver | runtime-engineer | medium | todo | 0% |  |
| [T0747](tasks/T0747-mf-spzero-compiled-java.md) | Micro Focus - SPZERO in compiled programs and in Java | runtime-engineer | medium | todo | 0% |  |
| [T0748](tasks/T0748-java-mf-nchar.md) | Java - items of class NCHAR (PIC N, USAGE NCHAR, JAPANESE) under the directive NCHAR of Micro Focus | java-engineer | medium | todo | 0% |  |
| [T0750](tasks/T0750-java-xml-parse.md) | Java - XML PARSE | java-engineer | medium | todo | 0% | T0725 |
| [T0751](tasks/T0751-java-gc-display-not-on-exception.md) | Java - NOT ON EXCEPTION of DISPLAY for GnuCOBOL | java-engineer | medium | todo | 0% | T0725 |
| [T0771](tasks/T0771-platform-setting.md) | The platform and the folder of the build settable in cobaltite.toml and on the command line | runtime-engineer | medium | todo | 0% | T0761, T0768 |
| [T0787](tasks/T0787-group-usage-bit-hitachi-iso.md) | GROUP-USAGE BIT is ignored for Hitachi and ISO 2002 | runtime-engineer | medium | todo | 0% | T0774 |
| [T0790](tasks/T0790-mf-bit-java.md) | Micro Focus - USAGE BIT at level 14, part 4: Java | java-engineer | medium | todo | 0% | T0789 |
| [T0804](tasks/T0804-mf-bit-compile.md) | Micro Focus - USAGE BIT at level 14 in compiled programs | runtime-engineer | medium | todo | 0% | T0788, T0789 |
| [T0809](tasks/T0809-gc-assign-name-of-file.md) | GnuCOBOL - ASSIGN TO the name of another file of the program is accepted as a file name; cobc 3.2 refuses it (redefinition) | runtime-engineer | medium | todo | 0% | T0779 |
| [T0815](tasks/T0815-ibm-method-modifiers.md) | IBM - words of METHOD-ID which the program does not carry out are ignored in run (as T0814 for Micro Focus) | runtime-engineer | medium | todo | 0% | T0814 |
| [T0857](tasks/T0857-rm-accept-display-control.md) | RM/COBOL - ACCEPT, DISPLAY, CONTROL and pop-up windows, CRT STATUS conversion (R6b) | grammar-engineer | medium | todo | 0% | T0599 |
| [T0860](tasks/T0860-gc-stop-run-number.md) | GnuCOBOL - STOP RUN with a number is accepted by cobc and not executed here | runtime-engineer | medium | todo | 0% | T0599 |
| [T0898](tasks/T0898-audit-plsql.md) | Audit of finished work - PL/SQL interpreter | procobol-engineer | medium | todo | 0% |  |
| [T0902](tasks/T0902-audit-cics-dli.md) | Audit of finished work - CICS and DL/I | runtime-engineer | medium | todo | 60% |  |
| [T0904](tasks/T0904-audit-other-dialects.md) | Audit of finished work - Other dialects, objects and reports | runtime-engineer | medium | todo | 0% |  |
| [T0943](tasks/T0943-java-does-not-compile.md) | Java does not compile or stops where run goes on, names no item in messages, does not tell assumed rules | java-engineer | medium | todo | 0% | T0887 |
| [T1005](tasks/T1005-iso-ibm-use-for-sort-files.md) | ISO and IBM - USE procedures for the files of USING and GIVING | runtime-engineer | medium | todo | 0% | T0921 |
| [T1018](tasks/T1018-acu-hex-numeric-literals.md) | ACUCOBOL-GT: strict mode misses GOBACK GIVING H"nn"; H#nn and decimals after STOP RUN and EXIT PROGRAM do not parse | grammar-engineer | medium | todo | 0% | T0884 |
| [T1035](tasks/T1035-run-place-at-end-of-text.md) | run: the place 0:0 when a program ends at the end of its text and its RETURN-CODE does not fit RETURNING | runtime-engineer | medium | todo | 0% | T0953 |
| [T1050](tasks/T1050-java-sort-table-odoslide.md) | Java: SORT of a table, SORT-RETURN and some forms of ODOSLIDE and DEPENDING ON are refused | java-engineer | medium | todo | 0% | T0980 |
| [T1071](tasks/T1071-lint-float-to-decimal.md) | Lint: MOVE or COMPUTE without ROUNDED from floating point to an item with decimals | runtime-engineer | medium | todo | 0% | T1003 |
| [T1093](tasks/T1093-json-null-two-doubts.md) | JSON: WRITE ... ADVANCING JSON-STATUS after a null that is not ignored; Java offset of an indicator in a REDEFINES with another stride | runtime-engineer | medium | todo | 0% | T0962 |
| [T1100](tasks/T1100-ibm-external-start-bytes.md) | IBM - a program that reads an EXTERNAL record without a start value gets bytes 0 without a word | runtime-engineer | medium | todo | 0% | T1065 |
| [T1102](tasks/T1102-sql-connect-reset-disconnect-cursors.md) | OpenESQL - cursors after Db2 CONNECT RESET and RELEASE, and after HiRDB DISCONNECT | procobol-engineer | medium | todo | 0% | T1051 |
| [T1111](tasks/T1111-gc-set-false-class-of-binary.md) | GnuCOBOL: SET TO FALSE, WHEN NUMERIC and NUMERIC of a binary item are refused, cobc runs them | runtime-engineer | medium | todo | 0% | T0928 |
| [T1131](tasks/T1131-mf-odoosvs.md) | Micro Focus directive ODOOSVS - the count of a table changed by a statement | runtime-engineer | medium | todo | 0% | T1124 |
| [T1147](tasks/T1147-mf-data-forms-java-compiled.md) | Data descriptions valid in run, refused compiled or in Java (STR-088, 134, 201, DAT-284, 310 and rows without an owner) | java-engineer | medium | todo | 0% |  |
| [T1154](tasks/T1154-openesql-odbc-compiled.md) | OpenESQL through ODBC in compiled programs | procobol-engineer | medium | todo | 0% | T0739 |
| [T1159](tasks/T1159-mf-forbidden-structure.md) | MF program structure the pages forbid but which runs: the 31 STR rows found by T0917 | runtime-engineer | medium | todo | 0% |  |
| [T1162](tasks/T1162-mf-constant-by-reference.md) | Micro Focus: a CONSTANT passed BY REFERENCE | runtime-engineer | medium | todo | 0% | T1063 |
| [T1167](tasks/T1167-replace-trims-commas.md) | REPLACE and COPY REPLACING drop a comma at the ends of pseudo-text | grammar-engineer | medium | todo | 0% | T1166 |
| [T1179](tasks/T1179-opentp1-known-bytes.md) | OpenTP1: a call needs known bytes only where it reads them |  | medium | todo | 0% | T1141, T0614 |
| [T1180](tasks/T1180-mq-dli-lint-graph.md) | Lint and graph take the lengths of MQI and DL/I calls from the table of T1141 |  | medium | todo | 0% | T1141 |
| [T1183](tasks/T1183-cics-dli-rest.md) | CICS and DL/I: the rest of the audit (slices 3, 5 to 9) |  | medium | todo | 0% | T1182 |
| [T1199](tasks/T1199-mf-screen-rest.md) | Screens: the rest of the audit (slices 5 to 8) |  | medium | todo | 0% | T1198 |
| [T1206](tasks/T1206-dli-commit-short-area.md) | DL/I: GU, CHKP and ROLB into a too short area are refused after the commit or rollback; CHNG ignores an options list |  | medium | todo | 0% | T1141 |
| [T1210](tasks/T1210-java-assign-blank.md) | Java: ASSIGN TO " " makes a file named with a space, run refuses it (IBM, MF; GC: status 31) |  | medium | todo | 0% |  |
| [T1214](tasks/T1214-mf-xml-empty-attribute.md) | Micro Focus, XML PARSE with XMLSS: an empty attribute gives no ATTRIBUTE-CHARACTERS event |  | medium | todo | 0% |  |
| [T1216](tasks/T1216-points-objects.md) | Object COBOL: the 23 points settled by the search run or raise their exception |  | medium | todo | 0% |  |
| [T1218](tasks/T1218-points-files-screens.md) | Points settled by the search: function keys on at first on UNIX (H1), UFI055 (9/009), UFI027 (undeclared word in ASSIGN) |  | medium | todo | 0% |  |
| [T1219](tasks/T1219-mf-p-literal-compare.md) | Micro Focus: PIC 9P VALUE 10 compared with a literal gives the opposite of a published run |  | medium | todo | 0% |  |
| [T1220](tasks/T1220-mf-set-index-overlap.md) | Micro Focus: SET between indexes that overlap by a byte runs without URR061 and gives the opposite of three published runs |  | medium | todo | 0% | T1127 |
| [T1224](tasks/T1224-points-directives.md) | Points settled by the search: UDI035 INITCALL, UDI027 EARLY-RELEASE; narrowed UDI076, 077, 033, 068, 071; two wrong statements in option-effects.md |  | medium | todo | 0% |  |
| [T1225](tasks/T1225-points-evidence-docs.md) | The search records of the 609 points go to docs/evidence and to the `searched` text of each point |  | medium | todo | 0% |  |
| [T1229](tasks/T1229-hdam-order.md) | DL/I: HDAM roots are sorted by key on reading, the guide and IMS13 p. 15 say the order of the records |  | medium | todo | 0% | T1182 |
| [T1231](tasks/T1231-iso-move-table.md) | ISO:1985: MOVE and INTO between alphabetic and numeric are not refused |  | medium | todo | 0% | T0948 |
| [T1233](tasks/T1233-acu-tabs.md) | ACUCOBOL-GT, RM/COBOL and Hitachi: tab characters are converted into spaces |  | medium | todo | 0% | T1089 |
| [T1234](tasks/T1234-limited-division-decimals.md) | IBM: decimals of the product in DIVIDE ... REMAINDER where d > dmax |  | medium | todo | 0% | T1070 |
| [T1235](tasks/T1235-docs-stale-states.md) | design/shared-storage.md describes the state before slices 1a, 1b (State, sections 2 and 12); history in docs/using/formatter.md and lint.md |  | medium | todo | 0% | T1127 |
| [T1237](tasks/T1237-format-exec-include.md) | format leaves valid programs unformatted: EXEC SQL INCLUDE LOBM.cpy, REPLACE OFF. behind END-IF without a period |  | medium | todo | 0% |  |
| [T1238](tasks/T1238-graph-table-copy.md) | Graph: with OpenESQL and a missing copybook the graph has a table COPY |  | medium | todo | 0% |  |
| [T1239](tasks/T1239-ibm-remainder-unsigned-quotient.md) | IBM: the remainder for a negative quotient with an unsigned identifier-3 is a point |  | medium | todo | 0% | T0377 |
| [T1240](tasks/T1240-mf-forbidden-data-3.md) | Micro Focus: forbidden data forms, slices 5 to 17 |  | medium | todo | 0% | T1158 |
| [T1243](tasks/T1243-java-unused-parameter.md) | Java: a parameter never named: OCCURS UNBOUNDED (javac refuses), USING beyond the storage at its address (runs where run stops) |  | medium | todo | 0% | T1215,T1232 |
| [T1244](tasks/T1244-generate-count-moved.md) | XML/JSON GENERATE: COUNT IN with a subscript which the text itself moves is used unchecked; Java finds the item earlier |  | medium | todo | 0% | T1125 |
| [T1246](tasks/T1246-gc-in-turn-operands.md) | GnuCOBOL: operands of INSPECT, UNSTRING and STRING that an earlier one moves (in-turn) |  | medium | todo | 0% | T1125 |
| [T1247](tasks/T1247-refused-by-java-folder.md) | check --for: java is missing in refused_by when another file of the folder cannot be parsed |  | medium | todo | 0% |  |
| [T1248](tasks/T1248-jacoco-copies.md) | coverage jacoco: copies, contained programs and hash in the line map |  | medium | todo | 0% | T1221 |
| [T1249](tasks/T1249-jacoco-unknown.md) | coverage: unknown statements, branches and procedures in the file and all report formats |  | medium | todo | 0% | T1221 |
| [T1252](tasks/T1252-cics-xff-browse.md) | CICS: X'FF' put into RIDFLD during a browse runs without a word (CDL-146, CDL-175): register it as an unspecified point |  | medium | todo | 0% | T1182 |
| [T1255](tasks/T1255-java-dbcs-national-numbers.md) | Java: items of USAGE DISPLAY-1 and numbers of USAGE NATIONAL are refused |  | medium | todo | 0% | T0948 |
| [T1259](tasks/T1259-print-external-two-lengths.md) | Micro Focus: EXTERNAL file on a device, records of 4 and 8 bytes: a compiled program writes 4 bytes where run writes 8 (UFI052=unguaranteed) |  | medium | todo | 0% | T1217 |
| [T1266](tasks/T1266-gc-contained-letters.md) | GnuCOBOL: run does not find a contained program in other letters, the index does (IDX-032); check by Linker::find too |  | medium | todo | 0% | T1236 |
| [T1267](tasks/T1267-usage-level66-findings.md) | Findings and graph: level 66, BINARY-LONG, COMP-6 not known by their usage |  | medium | todo | 0% | T1256 |
| [T1274](tasks/T1274-cics-global-commarea.md) | IBM CICS program with a GLOBAL DFHCOMMAREA panics |  | medium | todo | 0% | T1203 |
| [T1275](tasks/T1275-mixed-returning-return-code.md) | Calls between dialects: RETURN-CODE after a program whose header has RETURNING, called without it |  | medium | todo | 0% | T1227 |
| [T1281](tasks/T1281-mf-published-data-results.md) | Undefined data with published results: size error without the phrase, a digit which is none, spaces in PIC 9 |  | medium | todo | 0% |  |
| [T1283](tasks/T1283-gc-not-on-size-error.md) | GnuCOBOL: NOT ON SIZE ERROR alone stores the cut result in every arithmetic statement (second slice of T1270) |  | medium | todo | 0% | T1270 |
| [T1284](tasks/T1284-hirdb-sqlda-codes.md) | HiRDB: an SQLDA has data codes of its own (INTEGER 240, SMALLINT 244, VARCHAR 192), not 500, 496, 448 |  | medium | todo | 0% | T1250 |
| [T1299](tasks/T1299-advancing-record-area.md) | MF: a record written with ADVANCING takes the whole record area (T1217 slice 3, D7) | - | medium | todo | 0% | T1217 |
| [T1300](tasks/T1300-rm-debug-line-place.md) | RM/COBOL: debugging lines before OBJECT-COMPUTER are comments | - | medium | todo | 0% | T1213 |
| [T1301](tasks/T1301-iso85-debug-copy-replace.md) | ISO 1985: debugging lines of COPY and REPLACE are comments only after the text manipulation | - | medium | todo | 0% | T1213 |
| [T1302](tasks/T1302-longer-record-alone.md) | Relative or indexed file opened alone with another record length (longer or shorter): 00 when it divides the size, and REWRITE spoils it | - | medium | todo | 0% | T0702 |
| [T1303](tasks/T1303-docs-history-rest.md) | Docs: history and task ids left in ai-loop.md and unspecified-inventory.tsv | - | medium | todo | 0% |  |
| [T1307](tasks/T1307-java-main-of-recursive.md) | Java: a program which calls itself and is started alone gets no main | - | medium | todo | 0% |  |
| [T1308](tasks/T1308-graph-exact-other-dialects.md) | Graph and check: exact answers for places left as unknown (ACUCOBOL-GT RECEIVE and WAIT, Hitachi REPLY) | - | medium | todo | 0% | T1268 |
| [T1311](tasks/T1311-java-class-before-program.md) | Java runs a source with a class before the first program, which run refuses | - | medium | todo | 0% | T1213 |
| [T1315](tasks/T1315-native-functions-one-table.md) | Native functions called from generated LLVM: one table of names and argument types | - | medium | todo | 0% | T1304 |
| [T1319](tasks/T1319-mf-chain-to-a-file.md) | Micro Focus: CHAIN to a program file by its name | - | medium | todo | 0% |  |
| [T1326](tasks/T1326-comp5-json-xml-by-dialect.md) | JSON and XML of COMP and COMP-5 past the picture: evidence per dialect | - | medium | todo | 0% |  |
| [T1327](tasks/T1327-docs-links-and-small-rows.md) | Test of links and anchors in the docs; rows and tests left by the docs check of 307 | - | medium | todo | 0% |  |
| [T1329](tasks/T1329-length-of-linkage-item-without-address.md) | LENGTH OF a LINKAGE item which has no address is refused | - | medium | todo | 0% |  |
| [T1335](tasks/T1335-notice-old-headed-files.md) | OPEN notices a file which an earlier Cobaltite wrote with headers | - | medium | todo | 0% | T1317 |
| [T1356](tasks/T1356-mf-any-length-check-lint-graph.md) | Micro Focus ANY LENGTH: what the pages forbid is told by check; lint and graph | - | medium | todo | 0% | T1144 |
| [T1357](tasks/T1357-mf-any-length-java.md) | Micro Focus ANY LENGTH in Java | - | medium | todo | 0% |  |
| [T1359](tasks/T1359-mf-function-names-and-forbidden.md) | MF user functions: names and REPOSITORY; what the pages forbid is an error with its page | - | medium | todo | 0% | T1144 |
| [T1361](tasks/T1361-mf-function-operand-compared.md) | MF user functions: an operand which the function can reach is compared in the run | - | medium | todo | 0% | T1144, T1338, T1339, T1341 |
| [T1362](tasks/T1362-mf-function-return-code.md) | MF user functions: RETURN-CODE in and after a function | - | medium | todo | 0% | T1144 |
| [T1367](tasks/T1367-mf-subclass-file-of-parent.md) | Micro Focus: a subclass which names a file of its parent class | - | medium | todo | 0% | T1310 |
| [T1370](tasks/T1370-mf-external-nulls-of-later-program.md) | Micro Focus: an EXTERNAL record gets its null bytes only from the first program which has it; run and Java differ | - | medium | todo | 0% | T1276 |
| [T1371](tasks/T1371-gc-minus-sign-of-zero.md) | GnuCOBOL: the minus sign of a zero is lost where digits in front are cut (HIT-176, HIT-177) | - | medium | todo | 0% |  |
| [T1372](tasks/T1372-if-unknown-constants-silent.md) | A condition of >>IF whose constant is not known takes a branch without a word: IBM IGY-ARCH, GnuCOBOL ENDIAN and CHARSET; an unknown $FOO line is ignored | - | medium | todo | 0% | T1331 |
| [T1375](tasks/T1375-gc-address-kept-after-cancel.md) | GnuCOBOL: the address of a BASED or LINKAGE item is kept after INITIAL and CANCEL (cobc 3.2) | - | medium | todo | 0% | T1321 |
| [T1376](tasks/T1376-constants-level-number-symbolic.md) | A constant as level number and in SYMBOLIC CHARACTERS | - | medium | todo | 0% | T1320 |
| [T1377](tasks/T1377-cics-link-name-in-two-files.md) | EXEC CICS LINK to a name which two files have runs the file given first, without a word | - | medium | todo | 0% | T1265 |
| [T1378](tasks/T1378-java-ibm-display-sign-of-group-bytes.md) | Java, IBM default DISPSIGN(COMPAT): field bytes 00p set through the group show 00{ where run shows 00}, without a message | - | medium | todo | 0% | T1291 |
| [T1380](tasks/T1380-ibm-set-record-address-in-same-set.md) | IBM: a record whose address the same SET changes is read after the change (SHS-223 to 226, slice 2b2 of T1156) | - | medium | todo | 0% | T1156 |
| [T1381](tasks/T1381-java-perform-again-goes-on.md) | Java and run end a program differently: random test control, seed 3001, program F3026: Java goes on to LIMIT, run ends | - | medium | todo | 0% |  |
| [T1382](tasks/T1382-graph-spaces-at-end-of-file-name.md) | Graph: spaces and X'00' at the end of a file name as the program opens it (slice c of T1318) | - | medium | todo | 0% | T1318 |
| [T1384](tasks/T1384-methods-address-java-and-returning.md) | Methods: address of LINKAGE items in Java (S3) and after RETURNING (S4 of T1328) | - | medium | todo | 0% | T1383 |
| [T1387](tasks/T1387-java-pointer-record.md) | Java: a file record that is one POINTER alone: javac refuses the class; READ INTO from it is refused |  | medium | planned | 0% | T1309, T1336 |
| [T1388](tasks/T1388-java-iso85-separate-sign.md) | Java, ISO 1985: DISPLAY of a separate sign that is neither + nor - shows +, run stops |  | medium | planned | 0% | T1291 |
| [T1389](tasks/T1389-java-initialize-index-item.md) | Java: INITIALIZE of a group puts x\"00\" into an index data item, run and compiled leave it alone |  | medium | planned | 0% | T1228 |
| [T1392](tasks/T1392-java-after-from-outside-table.md) | Java: PERFORM VARYING ... AFTER J FROM E(I) with I outside the table: run stops at the subscript, Java goes on |  | medium | planned | 0% | T1385 |
| [T0013](tasks/done/T0013-ibm-6-5.md) | Enterprise COBOL 6.5 manuals | manual-researcher | medium | merged | 100% |  |
| [T0017](tasks/done/T0017-fujitsu-literal-separator.md) | Separator required between a literal and the next word (.5E) | grammar-engineer | medium | merged | 100% |  |
| [T0018](tasks/done/T0018-diagrams-other-dialects.md) | Syntax diagrams as specs: IBM, Fujitsu, Hitachi, RM | grammar-engineer | medium | merged | 0% |  |
| [T0027](tasks/done/T0027-mfunit-extras.md) | MF Unit Testing Framework: reports of failed cases, metadata, data-driven, coverage | runtime-engineer | medium | merged | 100% |  |
| [T0029](tasks/done/T0029-java-statements.md) | Java: statements still refused and missing pieces | java-engineer | medium | merged | 100% |  |
| [T0034](tasks/done/T0034-mf-acu-window-syntax.md) | MF PREPROCESS\"window1\": source checks; ACU window characters | grammar-engineer | medium | merged | 100% |  |
| [T0035](tasks/done/T0035-mf-xml-limits.md) | MF XML syntax: limits of HRLHLHXMLS16; XML Extensions | grammar-engineer | medium | merged | 100% |  |
| [T0038](tasks/done/T0038-mf-functions-13-15.md) | MF intrinsic functions of levels 13 to 15 | manual-researcher | medium | merged | 100% |  |
| [T0040](tasks/done/T0040-rm-run-rules.md) | RM/COBOL group R: rules of execution | runtime-engineer | medium | merged | 100% |  |
| [T0049](tasks/done/T0049-gc-move-invalid-zoned.md) | GnuCOBOL: MOVE of non-digit DISPLAY numbers as cobc does | runtime-engineer | medium | merged | 100% |  |
| [T0051](tasks/done/T0051-native-oo.md) | Native compilation: object-oriented COBOL | runtime-engineer | medium | merged | 0% |  |
| [T0108](tasks/done/T0108-manual-pages-hitachi-ids.md) | manual_pages test: also check Hitachi page IDs (PCBL…, TCPI…) and other non-GUID/HR/BK citations | runtime-engineer | medium | merged | 100% | T0066 |
| [T0110](tasks/done/T0110-ibm-rest-of-area-followups.md) | IBM rest of record area: refusal names the search; RL207A use-check false positive; examine the other NIST stops | runtime-engineer | medium | merged | 100% | T0107 |
| [T0118](tasks/done/T0118-hitachi-fujitsu-no-communication.md) | Hitachi and Fujitsu run rules: no ISO communication module (Hitachi CD/SEND/RECEIVE belong to OpenTP1) | runtime-engineer | medium | merged | 100% |  |
| [T0124](tasks/done/T0124-sqlda-float-ibm-hex.md) | Method 4 FLOAT (4) buffers under IBM rules (COMP-1 hexadecimal?) | manual-researcher, then procobol-engineer | medium | merged | 100% | T0109 |
| [T0128](tasks/done/T0128-mf-arithmetic-osvs.md) | MF directive ARITHMETIC"OSVS" — implement from GC26-3857-3 Appendix D, or correct the refusal | runtime-engineer | medium | merged | 100% | T0106 |
| [T0134](tasks/done/T0134-undefined-marks-follow-move.md) | Undefined-byte marks follow a MOVE; only a later read is an error (all three back ends) | runtime-engineer | medium | merged | 100% | T0110 |
| [T0138](tasks/done/T0138-mq-call-parameters.md) | IBM MQ calls: parameter lists and directions from the 9.4.x pages, MQOD ObjectName | runtime-engineer | medium | merged | 100% | T0137 |
| [T0140](tasks/done/T0140-mq-real-queue-manager-tests.md) | IBM MQ: tests against a real queue manager on EC2 (pinned 9.4.5.1-r1 container) | runtime-engineer | medium | merged | 100% | T0130, T0138 |
| [T0141](tasks/done/T0141-ccsid-1201-1202-byte-order.md) | CCSID 1201 and 1202 byte order (CICS container conversion, 1200 family) | manual-researcher | medium | merged | 100% |  |
| [T0143](tasks/done/T0143-java-undefined-marks-group-move.md) | Java: undefined marks through WRITE/REWRITE FROM; group MOVE to a numeric item copies bytes | java-engineer | medium | merged | 100% | T0134 |
| [T0147](tasks/done/T0147-cics-utf16-family.md) | CICS containers: CCSID 1200/1201/1202 conversions | runtime-engineer | medium | merged | 100% | T0061, T0141 |
| [T0149](tasks/done/T0149-mq-structure-pages.md) | IBM MQ 9.4.x: MQCNO, MQCSP, MQMD, MQPMO, MQGMO, MQSD pages, the 7 unread calls, and MQENC_NATIVE | manual-researcher | medium | merged | 100% | T0137 |
| [T0150](tasks/done/T0150-mq-interpreter-mode.md) | IBM MQ: Rust client (feature mq) and interpreter mode \"ibm-mq\" for CALL 'MQ...' | runtime-engineer | medium | merged | 100% | T0140, T0149 |
| [T0152](tasks/done/T0152-java-initialize-replacing-occurs.md) | Java: INITIALIZE REPLACING of an OCCURS item translates to code javac rejects (no index) | java-engineer | medium | merged | 100% | T0143 |
| [T0155](tasks/done/T0155-undefined-call-release-holes.md) | IBM rest of area: undefined bytes passed by CALL USING, unchecked after CALL, RELEASE FROM (holes since T0110) | runtime-engineer | medium | merged | 100% | T0134 |
| [T0159](tasks/done/T0159-lsp-incremental-model.md) | LSP: rebuild the semantic model only for what changed | runtime-engineer | medium | merged | 100% | T0148 |
| [T0161](tasks/done/T0161-lsp-hover-completion.md) | LSP: hover and completion (now -32601) | runtime-engineer | medium | merged | 100% | T0148 |
| [T0173](tasks/done/T0173-mf-include-column-followup.md) | MF ++INCLUDE column conflict: fetch VC 12.0 pages; TRUNCINC first-line rule; pin BASIS in fixed format | grammar-engineer | medium | merged | 100% | T0167, T0122 |
| [T0177](tasks/done/T0177-variable-250-ibm-mb-continuation.md) | Variable format not cut at column 250; IBM 'literal with multibyte characters cannot be continued' not enforced | runtime-engineer | medium | merged | 100% | T0175 |
| [T0181](tasks/done/T0181-undefined-reads-through-pointer-global.md) | IBM rest of area: unchecked reads of marked bytes through a BY VALUE pointer in a callee and of a GLOBAL FD record in a nested program; RETURNING forget test | runtime-engineer | medium | merged | 100% | T0155 |
| [T0183](tasks/done/T0183-undefined-global-external-short-read.md) | IBM rest of area: short READ of a parent's GLOBAL file by a nested program, or of an EXTERNAL file, leaves no marks (unchecked later use) | runtime-engineer | medium | merged | 100% | T0181 |
| [T0184](tasks/done/T0184-undefined-invoke-cics-link-args.md) | IBM rest of area: INVOKE … USING and EXEC CICS LINK COMMAREA arguments are not checked at the call (call_uses handles only End::Call) | runtime-engineer | medium | merged | 100% | T0181 |
| [T0206](tasks/done/T0206-ibm-gc-esql-options-batch.md) | IBM/GnuCOBOL option defects - MDECK in PROCESS, CURRENCY(A), CBL DEFINE (cobc ignores), NUMCHECK reason, NOJAVAIOP default | runtime-engineer | medium | merged | 100% | T0204 |
| [T0213](tasks/done/T0213-sendmap-filler-overrefusal.md) | SEND MAP FROM without mapsets checks only the named fields, not FILLER | runtime-engineer | medium | merged | 100% | T0188 |
| [T0218](tasks/done/T0218-mf-columns-past-line-convspace-utf8.md) | MF byte columns: Position::column past line end, CONVSPACE U+3000 in UTF-8 | grammar-engineer | medium | merged | 100% | T0215 |
| [T0224](tasks/done/T0224-mf-nokeycheck-sort-message.md) | MF NOKEYCHECK - SORT USING refuses with a correct message; COMP directive tests for NOT ON SIZE ERROR alone and COMP-X | runtime-engineer | medium | merged | 100% | T0216 |
| [T0229](tasks/done/T0229-openesql-cics-options.md) | OpenESQL narrower refusals and GEN-SQLCA; CICS NOLENGTH/CICSECM per command | procobol-engineer | medium | merged | 100% | T0206 |
| [T0230](tasks/done/T0230-compat-mf-directive-counts.md) | compatibility.md MF directive counts - refused-whole 66 vs 33 + 35 listed (off by 2, since before batch 202) | docs-writer | medium | merged | 100% |  |
| [T0231](tasks/done/T0231-ibm-currency-case-and-gc-define-library.md) | IBM CURRENCY literal case and unquoted form; GC CBL DEFINE when the parser gets no dialect (library use) | runtime-engineer | medium | merged | 100% | T0206 |
| [T0233](tasks/done/T0233-triage-leftover-worktrees.md) | Triage the uncommitted changes in 6 leftover worktrees (keep as task/commit, or discard) | rules-reviewer | medium | merged | 100% |  |
| [T0234](tasks/done/T0234-openesql-remaining-options.md) | OpenESQL remaining options: BEHAVIOR=UNOPTIMIZED, AUTOCOMMIT, ESQLVERSION=2.0, TRANSACTION=AUTO (GEN-SQLCA split to T0237) | procobol-engineer | medium | merged | 100% | T0229, T0231 |
| [T0235](tasks/done/T0235-mf-no-version-reserved-words.md) | MF without a version: rules say 'the last level' but the reserved-word lists give none | grammar-engineer | medium | merged | 100% | T0161 |
| [T0236](tasks/done/T0236-uses-analyze-superlinear.md) | uses::analyze grows faster than the file (16/78/378 ms at 3k/10k/30k): walk the flow once, not per step | runtime-engineer | medium | merged | 100% | T0159 |
| [T0237](tasks/done/T0237-openesql-gen-sqlca.md) | OpenESQL GEN-SQLCA: a generated SQLCA in the data division | procobol-engineer | medium | merged | 100% | T0234 |
| [T0272](tasks/done/T0272-tag-replacing-evaluate-tests.md) | Tests: IBM (TAG) partial-word COPY REPLACING; interpreter EVALUATE WHEN data-name (HRLHLHPDF903) | grammar-engineer | medium | merged | 100% |  |
| [T0284](tasks/done/T0284-mcs-started-by-and-java-cd.md) | MCS names follow-up: --started-by / COBALTITE_STARTED_BY counted in the source encoding; Java CD names | runtime-engineer | medium | merged | 100% | T0267, T0268 |
| [T0294](tasks/done/T0294-java-messages-names.md) | Java class-library messages show non-ASCII method names garbled (does not understand, Callback q(c.message)); Windows env keys by characters | java-engineer | medium | merged | 100% | T0285 |
| [T0303](tasks/done/T0303-manual-pages-pending.md) | manual_pages: pin the 52 pending pages in tests; T0118 doc minors | runtime-engineer | medium | merged | 100% | T0108, T0118 |
| [T0307](tasks/done/T0307-literal-separator-rest.md) | Separator rule, the rest: level-number 05E, closing quote, + * / = < > and quote after a literal, what follows an exponent | grammar-engineer | medium | merged | 100% | T0017 |
| [T0310](tasks/done/T0310-goback-expression-width.md) | GOBACK GIVING/RETURNING: arithmeticExpression too wide (cobc 3.2 refuses 1 + 2); per-dialect rule | grammar-engineer | medium | merged | 100% | T0017, T0307 (both edit Cobol.kg) |
| [T0316](tasks/done/T0316-separator-operators-quotes.md) | Separator rule: literal followed by + * / = < > or a quote; closing quote without separator (GC exceptions) | grammar-engineer | medium | merged | 100% | T0307, T0310 (all edit Cobol.kg) |
| [T0317](tasks/done/T0317-java-give-differences.md) | Java description give: JUSTIFIED RIGHT, pointer/float items refused, 'initialized' zeroes numeric-edited (as Rust) | java-engineer | medium | merged | 100% | T0299, T0312 |
| [T0320](tasks/done/T0320-mf-adis-restore-buffer.md) | MF Adis: restore and overflow buffers for Backspace/Delete in replace and insert mode (screen.rs) | runtime-engineer | medium | merged | 100% | T0309 |
| [T0322](tasks/done/T0322-gen-sqlca-stdsql-research.md) | Research: GEN-SQLCA with the program's own SQLCODE/SQLSTATE (STDSQL(YES) semantics) | manual-researcher | medium | merged | 100% |  |
| [T0325](tasks/done/T0325-gen-sqlca-own-sqlcode.md) | OpenESQL GEN-SQLCA: copy SQLCODE/SQLSTATE into the program's own items (STDSQL(YES) semantics) | procobol-engineer | medium | merged | 100% | T0237, T0322 |
| [T0326](tasks/done/T0326-java-checkunknown-names.md) | Java: unknown SQL marks name the data item (checkUnknown redesign), oraca_groups test out of NOT_YET | java-engineer | medium | merged | 100% | T0317 |
| [T0330](tasks/done/T0330-mf-window-colours.md) | MF/ACU window colours in the interpreter (defaults for later statements, REVERSED) | runtime-engineer | medium | merged | 100% | T0034 |
| [T0347](tasks/done/T0347-dynamic-length-pic-x.md) | DYNAMIC LENGTH on PIC X: check whether it is silently ignored; refuse or execute | runtime-engineer | medium | merged | 100% |  |
| [T0360](tasks/done/T0360-ub-run-rules.md) | UB module: run-time rules: drop SELDOM_NEEDED, accessors ask the resolver; the 14 open/assumed rules | runtime-engineer | medium | merged | 100% | T0359, T0040 |
| [T0361](tasks/done/T0361-ub-arith-display.md) | UB module: arithmetic and DISPLAY (UAR, UDI) | runtime-engineer | medium | merged | 100% | T0359 |
| [T0362](tasks/done/T0362-ub-sql.md) | UB module: EXEC SQL (USQ), measured on Oracle Free where possible | procobol-engineer | medium | merged | 100% | T0359 |
| [T0363](tasks/done/T0363-ub-objects.md) | UB module: OO runtime (UOO) | runtime-engineer | medium | merged | 100% | T0359 |
| [T0364](tasks/done/T0364-ub-xml-json.md) | UB module: XML/JSON (UXJ) | runtime-engineer | medium | merged | 100% | T0359 |
| [T0365](tasks/done/T0365-ub-screens.md) | UB module: screens (USC); GC rows measured with cobc | runtime-engineer | medium | merged | 100% | T0359 |
| [T0368](tasks/done/T0368-ub-cics-dli.md) | UB module: CICS and DL/I (UCI, UDL) | runtime-engineer | medium | merged | 100% | T0359 |
| [T0370](tasks/done/T0370-ub-plsql.md) | UB module: PL/SQL refusals review (UPL) | procobol-engineer | medium | merged | 0% | T0359 |
| [T0372](tasks/done/T0372-java-mixed-files.md) | Java: translate files with different dialects, rules or encodings together (per-class runtime settings) | java-engineer | medium | merged | 85% | T0029 |
| [T0378](tasks/done/T0378-xml-parse-refusal-partial.md) | XML PARSE: refusal partway through a document after events already ran | runtime-engineer | medium | merged | 100% | T0364 |
| [T0380](tasks/done/T0380-ub-sql-rest.md) | UB SQL follow-up: measure USQ006/007/008 on Oracle Free | procobol-engineer | medium | merged | 100% | T0362 |
| [T0391](tasks/done/T0391-plsql-interp-charf-bytes.md) | PL/SQL interpreter: model CHARF host binds in blocks as CHAR(item bytes), like T0387 | procobol-engineer | medium | merged | 85% | T0387 |
| [T0393](tasks/done/T0393-mf-ja-30-50-diagram-claims.md) | MF diagrams: 3.0-5.0 claims that do not hold (about 45 rows) | grammar-engineer | medium | merged | 100% | T0386 merged; after T0392 (same files) |
| [T0394](tasks/done/T0394-mf-ja-2x-diagram-rows.md) | MF diagrams: 2.x rows (XMLS01/02/09/13, GUID-09861D8F) and noted rows review | grammar-engineer | medium | merged | 100% | after T0393 (same files) |
| [T0403](tasks/done/T0403-mf-dbspace-by-position.md) | MF: DBSPACE in a later $SET takes effect from that point (HHBUCHCOMP08), per statement | runtime-engineer | medium | merged | 90% | T0398 merged |
| [T0420](tasks/done/T0420-mf-pre16-dialect-lists.md) | MF levels below 16: DIALECT\"MF\"/\"ANS85\" sets per product (SE 4.0 SP2 cyadir etc.) | manual-researcher | medium | merged | 100% | T0401 |
| [T0422](tasks/done/T0422-paren-numeric-vs-alnum.md) | (N) compared with an alphanumeric item: refusal cites no page; GC accepts | manual-researcher | medium | merged | 100% | T0418 |
| [T0425](tasks/done/T0425-lsp-gui-storage-unchecked.md) | LSP hover and GUI inspector show layouts at versions whose storage rules are unchecked | runtime-engineer | medium | merged | 100% | T0415 |
| [T0426](tasks/done/T0426-mf-omitted-instance-of.md) | MF: implement IS OMITTED and INSTANCE OF conditions (now refused) | runtime-engineer | medium | merged | 100% | T0418, T0423 |
| [T0429](tasks/done/T0429-line-endings-followups.md) | Line endings: export test; accepted-point warnings in the analyze/export graph | runtime-engineer | medium | merged | 100% | T0411 |
| [T0430](tasks/done/T0430-idxformat-external-followups.md) | IDXFORMAT: EXTERNAL file across programs; compile case for GLOBAL/EXTERNAL propagation | runtime-engineer | medium | merged | 100% | T0416 |
| [T0432](tasks/done/T0432-zh-ja-broken-anchor.md) | Fix 4 broken zh/ja links to #points-of-exec-sql | docs-writer | medium | merged | 100% |  |
| [T0438](tasks/done/T0438-mf-ne30-ne40-diagrams.md) | MF NE 3.0 J diagrams: read every picture into a same/differs/absent table per family (split a of T0438) | grammar-engineer | medium | merged | 100% | T0434, T0437 |
| [T0440](tasks/done/T0440-mf-ne40-reading.md) | MF NE 4.0 J diagrams: read every rendered format into a same/differs/absent table per family (split b of T0438) | grammar-engineer | medium | merged | 100% |  |
| [T0447](tasks/done/T0447-cobsql-cstop.md) | COBSQL CSTOP (kzt1742952534548): allow once a test shows every path rolls back at an abnormal end | procobol-engineer | medium | merged | 100% | T0380 |
| [T0448](tasks/done/T0448-cobsql-value-constants.md) | COBSQL: 'Constants in a Value clause' of usv1742952511467 - search other COBSQL pages, Oracle guides, Server docs | manual-researcher | medium | merged | 100% |  |
| [T0449](tasks/done/T0449-mf-xml-extensions-copybooks.md) | MF XML Extensions (GUID-94C902E2): find the text of lixmlall.cpy, lixmlrpl.cpy and siblings | manual-researcher | medium | merged | 100% |  |
| [T0450](tasks/done/T0450-mf-invoked-as.md) | MF: INVOKED AS in a call prototype - find a manual page (accepted today because programs have it) | manual-researcher | medium | merged | 100% |  |
| [T0451](tasks/done/T0451-todo-cleanup.md) | docs/todo.md cleanup: move non-item sections into docs, fix duplicate numbering, tag every open item with its ledger task id | docs-writer | medium | merged | 100% |  |
| [T0453](tasks/done/T0453-sjis-lead-byte-trailing.md) | Pro*COBOL todo 43: JA16SJIS lead byte before sent trailing blanks | procobol-engineer | medium | merged | 100% | claims: |
| [T0454](tasks/done/T0454-decode-shown-java.md) | Pro*COBOL todo 44: decode_shown (Rust) vs decode (Java) shown text kept equal | java-engineer | medium | merged | 100% | updated: 2026-12-25 10:02 |
| [T0455](tasks/done/T0455-plsql-char-bytes-charsets.md) | Pro*COBOL todo 45: PL/SQL interpreter counts CHAR bytes in AL32UTF8 only; other database charsets | procobol-engineer | medium | merged | 100% | claims: crates/cobaltite-plsql (interpreter CHAR byte counting), its tests, docs using/input PL/SQL en/zh/ja |
| [T0456](tasks/done/T0456-cobsql-unsaved-text.md) | COBSQL: LSP/GUI take P(cobsql) from the editor text, not the saved file (test cobsql_of_unsaved_text) | runtime-engineer | medium | merged | 100% | commits: 848465a39, 08247a4b9, a65d83ae5 |
| [T0461](tasks/done/T0461-java-input-programs.md) | Java: --input programs (CM, DB205A), description read without EXEC SQL, STOP literal in separate translation, NC214M, EXTFH | java-engineer | medium | merged | 100% | claims: crates/cobaltite-java (not CobolSql/Jdbc/CobolDatabase), apps/cobaltite-cli/tests/nist.rs, apps/cobaltite-cli/tests/nist/communication/NC214M.toml, docs/translation/java.md, docs/todo.md, docs/dialects/compatibility (Java section) |
| [T0462](tasks/done/T0462-literal-separators-rest.md) | Separators of literals: the 4 remaining items | grammar-engineer | medium | merged | 100% | commits: aaa581dad |
| [T0471](tasks/done/T0471-lob-mock-differences.md) | LOB mock vs Oracle: FILECLOSEALL with no open file (ORA-22289) and LOADFROMFILE 0 on an opened BFILE (ORA-21560) | procobol-engineer | medium | merged | 100% | T0380 |
| [T0476](tasks/done/T0476-invoked-as-point.md) | MF: INVOKED AS in a call prototype as a registered unspecified point (default refuse, unguaranteed warns) | grammar-engineer | medium | merged | 100% | T0450 |
| [T0477](tasks/done/T0477-invoked-elsewhere-check.md) | MF check: INVOKED in an ordinary program, an IS PROTOTYPE prototype, or a method of a non-external class | grammar-engineer | medium | merged | 100% | T0476 |
| [T0478](tasks/done/T0478-iso2022-column-split.md) | ISO-2022-JP: a character split across columns 72/73 gives the wrong message (character_starts_with ignores escape sequences) | runtime-engineer | medium | merged | 100% | T0456 |
| [T0479](tasks/done/T0479-java-assign-unplaced.md) | Java: an ASSIGN file the description does not place is opened by name (run/compiled refuse); Java refuses a description with [files] | java-engineer | medium | merged | 100% | claims: crates/cobaltite-java (file open, description files), its tests |
| [T0480](tasks/done/T0480-gc-literal-separator-rest.md) | GC literal separators rest: 'A'- 'B', C- 2, 'A' & ZERO / 'A'-ZERO accepted, strict C=1 | grammar-engineer | medium | merged | 100% | T0462 |
| [T0481](tasks/done/T0481-lob-copy-amount-zero.md) | LOB COPY with amount 0: DBMS_LOB.COPY likely ORA-21560; mock copies nothing | procobol-engineer | medium | merged | 100% | T0471 |
| [T0482](tasks/done/T0482-mf-entry-901-coverage.md) | MF diagrams: HRLHLHPDF901IMG names 3.0-12.0 (ENTRY format 1 mnemonic-name), coverage/strict numbers | grammar-engineer | medium | merged | 100% | T0480, T0393 |
| [T0493](tasks/done/T0493-ub-runtime-tuners.md) | UB: UDI053-058 run-time tuners (configuration.rs, COBCONFIG in Java) | runtime-engineer | medium | merged | 0% | T0361 |
| [T0496](tasks/done/T0496-ub-inventory-gap-directives.md) | UB inventory gap: 'no page tells' directive refusals still plain Refused (PERFORMTYPE MVS, DBCS, OOCTRL -F/+G, DBSPACE after MIXED, PREXML, SYMBSTART, NUMPROC, SIGNFIXUP) | runtime-engineer | medium | merged | 100% | T0361 |
| [T0497](tasks/done/T0497-plsql-lpad-display-length.md) | PL/SQL interpreter: LPAD/RPAD count characters, SQL LR says n is the display length (CJK) | procobol-engineer | medium | merged | 100% | T0455 |
| [T0508](tasks/done/T0508-lob-readonly-unlocked-points.md) | LOB COPY/LOAD >0 into a READ ONLY LOB or an unlocked row: measured points (ORA-22294, ORA-22920) | procobol-engineer | medium | merged | 100% | T0481 |
| [T0515](tasks/done/T0515-decide-scanner-skip-tests.md) | UB scanner: count only decide(\"CODE\") at product places, not in tests | runtime-engineer | medium | merged | 100% | claims: crates/cobaltite-rules/tests/unspecified.rs |
| [T0528](tasks/done/T0528-register-udi053-058.md) | Register the manual-silent 11.0 cobconfig Default refusals (inventory UDI053-058) as points | runtime-engineer | medium | merged | 100% | T0503 |
| [T0534](tasks/done/T0534-java-same-set-text-local-size.md) | Java: in the same character set, PL/SQL text locals stay 8191 CHAR while OCI gives 32764 bytes | procobol-engineer | medium | merged | 100% | T0506 |
| [T0542](tasks/done/T0542-java-varraw-len0-bind.md) | Java fails a PL/SQL block whose VARRAW group has length 0 ('(1:0) is not within 4 characters'); Rust runs it | procobol-engineer | medium | merged | 100% | T0518 |
| [T0543](tasks/done/T0543-mf-tuners-plain-refusals.md) | MF 11.0 cobconfig: acu_library, ansi_input_mode, arguments_are_initial, screen_cols, screen_lines are plain refusals | runtime-engineer | medium | merged | 100% | T0527 |
| [T0547](tasks/done/T0547-usq071-web-search.md) | USQ071 (GET DESCRIPTOR RAW type differs): web search step of evidence.md not done | manual-researcher | medium | merged | 100% | T0525 |
| [T0565](tasks/done/T0565-iso2022-reader-columns.md) | Does the main source reader count byte columns right for ISO-2022-JP (escape sequences)? | grammar-engineer | medium | merged | 0% | T0478 |
| [T0566](tasks/done/T0566-guid-0b8bd1f7-mf9.md) | GUID-0B8BD1F7 claims MF 9.0, but the Japanese 9.0 page draws the 12.0 picture: move 9.0 to the @12.0 spec | grammar-engineer | medium | merged | 100% | T0394 |
| [T0567](tasks/done/T0567-iso2022-outside-cobsql.md) | ISO-2022-JP outside COBSQL: kanji X'2F' in UNIX file names, screen cursor on escape sequences, BMS LENGTH leaving ESC $ B open, BMS checks skipped on all-ASCII-byte lines | runtime-engineer | medium | merged | 100% | T0478 |
| [T0568](tasks/done/T0568-lpad-pad-message-cases.md) | PL/SQL LPAD/RPAD follow-ups: message when only the pad is non-ASCII; JA16SJIS unused non-ASCII pad case; CHR(0) case | procobol-engineer | medium | merged | 100% | T0497 |
| [T0581](tasks/done/T0581-bms-shown-iso2022.md) | BMS Screen::shown and web same_name treat ISO-2022-JP rows as plain ASCII (kanji shown as letters) | runtime-engineer | medium | merged | 100% | T0567 |
| [T0613](tasks/done/T0613-opentp1-native.md) | OpenTP1 in compiled programs | runtime-engineer | medium | merged | 100% | T0589 |
| [T0620](tasks/done/T0620-fujitsu-accept-phrase-order.md) | Fujitsu ACCEPT format 2: phrases in any order | grammar-engineer | medium | merged | 100% | T0564 |
| [T0644](tasks/done/T0644-oracle-sjis-national-descriptor-tests.md) | Permanent JA16SJIS tests for ansinchar and indminus2-ansi (T0561 ran them by hand) | procobol-engineer | medium | merged | 100% | T0561, T0623 |
| [T0646](tasks/done/T0646-strict-is-distinct-from.md) | Pro*COBOL strict mode: IS DISTINCT FROM before 23 is reported as a direct join in UPDATE/DELETE, and not at all in SELECT | grammar-engineer | medium | merged | 100% | T0633 |
| [T0684](tasks/done/T0684-object-references-given.md) | Micro Focus - object references after RETURNING and in the description of the input | runtime-engineer | medium | merged | 100% | T0661 |
| [T0702](tasks/done/T0702-other-dialects-two-runs.md) | Other dialects - two cobaltite runs that update one relative or indexed file lose updates silently | runtime-engineer | medium | merged | 100% | T0676 |
| [T0725](tasks/done/T0725-java-json-xml-statements.md) | Java - JSON and XML statements | java-engineer | medium | merged | 100% |  |
| [T0770](tasks/done/T0770-java-call-fewer-arguments.md) | Java - a CALL with fewer arguments than parameters is refused at translation, run executes it | runtime-engineer | medium | merged | 100% | T0682 |
| [T0776](tasks/done/T0776-hyphen-parenthesis-cics.md) | EXEC CICS and EXEC DLI - A-(B) in an argument may read the name "A- | procobol-engineer | medium | merged | 100% | T0769 |
| [T0779](tasks/done/T0779-cobdata-unset-assign-item.md) | Micro Focus - with COBDATA set, an ASSIGN item that was never set ends OPEN with 37 instead of the refusal "its name is only spaces | runtime-engineer | medium | merged | 100% | T0759 |
| [T0780](tasks/done/T0780-guide-quotes-by-shell.md) | User guide - directives with quotation marks on the command line, by shell (POSIX, cmd.exe, PowerShell 5.1 and 7) | docs-writer | medium | merged | 100% | T0777 |
| [T0783](tasks/done/T0783-plsql-overload-raw-table-element.md) | PL/SQL interpreter - a call of an overloaded procedure with an element of a RAW table gives a false PLS-00306 | procobol-engineer | medium | merged | 100% | T0752 |
| [T0791](tasks/done/T0791-file-bit-pages.md) | File the manual pages found for USAGE BIT in reference/ (README, SHA256SUMS, S3) | manual-researcher | medium | merged | 100% | T0774 |
| [T0792](tasks/done/T0792-mf-names-over-30.md) | Micro Focus - data names over 30 characters at levels 10 and 11 without a level directive are not refused, although the page cuts them | runtime-engineer | medium | merged | 100% | T0786 |
| [T0795](tasks/done/T0795-plsql-char-case-clob-arguments.md) | PL/SQL interpreter - CHAR parameters of length 1, CASE as an argument of an overloaded name, a text with CLOB and NUMBER overloads | procobol-engineer | medium | merged | 100% | T0783 |
| [T0797](tasks/done/T0797-odoslide-boolean-items.md) | Micro Focus - ODOSLIDE with boolean items: the forbidden orders are not refused | runtime-engineer | medium | merged | 100% | T0396 |
| [T0798](tasks/done/T0798-directive-values-by-version.md) | Micro Focus - values taken at every level although the pages name a version: SSRANGE 2 and 3, COMP-6 3, IDXFORMAT 16; two reasons in messages | runtime-engineer | medium | merged | 100% | T0396 |
| [T0799](tasks/done/T0799-udi007-dbcs-default.md) | Micro Focus - UDI007, default of DBCS: the English rhcdir2i of REUZE gives DBCS 3 (Dialect), new evidence | manual-researcher | medium | merged | 100% | T0396 |
| [T0801](tasks/done/T0801-oc41-diagram-census.md) | Object COBOL 4.1 - byte census of the 268 diagram pictures against the specs | manual-researcher | medium | merged | 100% | T0491 |
| [T0802](tasks/done/T0802-missing-syntax-pictures.md) | Micro Focus - fetch the syntax pictures which pages of older editions name but reference/ lacks (7,634 in 40 editions, 1,449 names) | manual-researcher | medium | merged | 100% | T0763 |
| [T0808](tasks/done/T0808-plsql-363-expression-text.md) | PL/SQL interpreter - PLS-00363 shows "?" for expressions such as a function call, CASE, NOT, a literal of DATE | procobol-engineer | medium | merged | 100% | T0783, T0795 |
| [T0813](tasks/done/T0813-udi007-windows-to-level-10.md) | Micro Focus - default of DBCS on Windows up to level 10 is taken as "3" with no page behind it; the pages of levels 9 and 10 give NODBCS | manual-researcher | medium | merged | 100% | T0799 |
| [T0819](tasks/done/T0819-plsql-sysdate.md) | PL/SQL interpreter - SYSDATE gives PLS-00201 (valid code) | procobol-engineer | medium | merged | 100% | T0795 |
| [T0820](tasks/done/T0820-usq051-too-wide.md) | Pro*COBOL - USQ051 refuses too much: USING ( and ANY_VALUE( count as calls that may give a host variable a value | procobol-engineer | medium | merged | 100% | T0767 |
| [T0825](tasks/done/T0825-plsql-date-literal-cast-integer.md) | PL/SQL interpreter - DATE ' 2020-01-02 ' (PLS-00166 here, Oracle takes it) and CAST(text AS PLS_INTEGER) (PLS-00382 here) | procobol-engineer | medium | merged | 100% |  |
| [T0826](tasks/done/T0826-procobol-strict-condition-versions.md) | Pro*COBOL strict mode - no version check for LIKEC, LIKE2, LIKE4, MEMBER, SUBMULTISET and IN (VALUES ...) | procobol-engineer | medium | merged | 100% | T0818 |
| [T0833](tasks/done/T0833-strict-null-as-column-name.md) | Pro*COBOL strict mode - NULL where a column is named (INSERT INTO T (NULL), CREATE TABLE T (NULL NUMBER)) is not reported | procobol-engineer | medium | merged | 100% | T0818 |
| [T0838](tasks/done/T0838-mf-11-12-later-syntax.md) | Micro Focus levels 11 and 12: later syntax which strict mode still takes there (XML PARSE phrases, level 78, expressions in CALL and INVOKE) | grammar-engineer | medium | merged | 100% | T0441 |
| [T0840](tasks/done/T0840-plsql-small-differences.md) | PL/SQL interpreter - small differences from Oracle measured in T0783 (ORA-06550 list of 20, SYSDATE.X, CAST AS BOOLEAN into a text, CAST(TZ_OFFSET), direct CASTs beside operators) | procobol-engineer | medium | merged | 100% | T0783 |
| [T0842](tasks/done/T0842-plsql-clob-functions-binary-math.md) | PL/SQL interpreter - LENGTH, INSTR and || of a CLOB, and math of binary numbers | procobol-engineer | medium | merged | 100% | T0840 |
| [T0852](tasks/done/T0852-tests-jvm-perfdata.md) | Tests start the JVM with -XX:-UsePerfData, and the full merge test survives a lost connection | java-engineer | medium | merged | 100% |  |
| [T0856](tasks/done/T0856-java-hostnummove-hostnumcompare.md) | Java - MOVE and comparisons under HOSTNUMMOVE and HOSTNUMCOMPARE (run does them, Java refuses all, valid numbers too) | java-engineer | medium | merged | 100% | T0704 |
| [T0900](tasks/done/T0900-audit-screens.md) | Audit of finished work - Screens, ACCEPT and DISPLAY | runtime-engineer | medium | merged | 100% |  |
| [T0932](tasks/done/T0932-help-text-outdated.md) | The help of the command says what runs now | runtime-engineer | medium | merged | 100% |  |
| [T0935](tasks/done/T0935-gnucobol-active-performs.md) | GnuCOBOL - a PERFORM left by GO TO stays active, as cobc does | procobol-engineer | medium | merged | 100% | T0927 |
| [T0946](tasks/done/T0946-plsql-negative-zero.md) | PL/SQL interpreter - Oracle has no negative zero in BINARY_DOUBLE arithmetic | procobol-engineer | medium | merged | 100% | T0938 |
| [T1013](tasks/done/T1013-acu-hex-after-giving.md) | ACUCOBOL-GT: may strict mode report H"nn" after GIVING | manual-researcher | medium | merged | 100% |  |
| [T1029](tasks/done/T1029-mf-odo-object-after-variable-table.md) | Micro Focus: a count item behind a variable table is accepted without a word | runtime-engineer | medium | merged | 100% | T0989 |
| [T1058](tasks/done/T1058-gc-move-several-sender.md) | GnuCOBOL - MOVE to several items reads a plain sender again for each | java-engineer | medium | merged | 100% | T1030 |
| [T1070](tasks/done/T1070-divide-remainder-ibm-long.md) | IBM: DIVIDE with REMAINDER where the quotient has more than 30 digits - run cuts, Java does not | java-engineer | medium | merged | 100% | T0942 |
| [T1082](tasks/done/T1082-gc-unstring-overlap.md) | GnuCOBOL: UNSTRING into an item that overlaps the sender (NUM-445) | runtime-engineer | medium | merged | 100% | T1045 |
| [T1086](tasks/done/T1086-string-rules-other-dialects.md) | What IBM, ISO, RM and GnuCOBOL say about fractional positions, UNSTRING phrases, commas of NUMVAL and operands of STRING | runtime-engineer | medium | merged | 100% | T0892 |
| [T1089](tasks/done/T1089-gc-tab-in-literal.md) | GnuCOBOL: a tab in an ordinary literal is kept, cobc 3.2 pads it | grammar-engineer | medium | merged | 100% | T1060 |
| [T1095](tasks/done/T1095-sql-answer-rows-and-error-notes.md) | Description answers with rows and an error: case row, sentence in the guide, statements with INTO a table that are let through | procobol-engineer | medium | merged | 100% | T0909 |
| [T1101](tasks/done/T1101-gc-ibm-mvs-active-performs.md) | GnuCOBOL - GC+IBM and GC+MVS come back at the end of any active PERFORM range, as cobc -std=ibm and -std=mvs do | runtime-engineer | medium | merged | 100% | T0935 |
| [T1105](tasks/done/T1105-mf-json-xml-odo-points.md) | MF JSON and XML: URR060 at unguaranteed, and what UXJ031 rests on | runtime-engineer | medium | merged | 100% | T1078 |
| [T1109](tasks/done/T1109-java-exit-section-last-paragraph.md) | Java - EXIT SECTION in a last paragraph that is itself performed comes back from that PERFORM, run goes on behind the section | java-engineer (a8859a99a48c79b8e) | medium | merged | 100% | T1101 |
| [T1182](tasks/done/T1182-cics-dli-first.md) | CICS and DL/I: long TS queue names stop, updates of DL/I give DJ, a generic browse loses records |  | medium | merged | 100% |  |
| [T1190](tasks/done/T1190-procobol-host-entry.md) | Pro*COBOL: what the precompiler reads of a host variable's entry |  | medium | merged | 100% | T1176 |
| [T1222](tasks/done/T1222-rocket-threads-slowly.md) | Read the listed threads of community.rocketsoftware.com slowly |  | medium | merged | 100% |  |
| [T1253](tasks/done/T1253-gc-comp5-corresponding.md) | GnuCOBOL: PIC X(n) COMP-5 is a number (cobc adds the pair of CORRESPONDING); we skip it |  | medium | merged | 100% | T1143, T1270 |
| [T1270](tasks/done/T1270-gc-comp5-below-zero.md) | GnuCOBOL: SUBTRACT, ADD, SET DOWN BY and SUBTRACT CORRESPONDING on an unsigned COMP-5 item which goes below zero |  | medium | merged | 100% |  |
| [T0005](tasks/done/T0005-c6-memory-real-size.md) | C6: measure parser memory on a program of real size | grammar-engineer | medium | dropped | 0% |  |
| [T0031](tasks/done/T0031-docs-translations.md) | Bring zh and ja docs up to the English | docs-writer | medium | dropped | 0% | T0001 |
| [T0065](tasks/done/T0065-ibm-mq.md) | IBM MQ: execute MQI calls | manual-researcher | medium | dropped | 0% |  |
| [T0115](tasks/done/T0115-mq-mock.md) | MQ step 2: [mq] mode \"mock\": MQI calls answered by the description | runtime-engineer | medium | dropped | 0% | T0114 |
| [T0116](tasks/done/T0116-mq-real-queue-manager-plan.md) | MQ: licence of IBM MQ Advanced for Developers in a container on EC2, and the setup plan (mode \"ibm-mq\") | manual-researcher | medium | dropped | 100% | T0130 |
| [T0135](tasks/done/T0135-procobol-include-format-check.md) | Pro*COBOL — check EXEC SQL INCLUDE file lines against FORMAT/IRECLEN | procobol-engineer | medium | dropped | 100% | T0123, T0163 |
| [T0369](tasks/done/T0369-ub-mq.md) | UB module: MQ (UMQ), measured on the MQ developer queue manager | runtime-engineer | medium | dropped | 0% | T0359, T0355 |
| [T0376](tasks/done/T0376-ub-arith-limits.md) | UB: split is_limited/is_exact reads outside arithmetic from run.arithmetic | runtime-engineer | medium | dropped | 0% | T0360, T0375 |
| [T0492](tasks/done/T0492-ub-strict-mode-policy.md) | UB: UDI002, grammar strict mode under the unspecified policy | grammar-engineer | medium | dropped | 0% | T0361 |
| [T0563](tasks/done/T0563-java-unknown-places-other-statements.md) | Java with parameters not known: screen, message, command-line, XML/JSON statements unchecked | java-engineer | medium | dropped | 0% | T0556 |
| [T0723](tasks/done/T0723-procobol-line-rules-copybooks.md) | Pro*COBOL - line rules for lines of copybooks and EXEC SQL INCLUDE members | procobol-engineer | medium | dropped | 0% |  |
| [T0729](tasks/done/T0729-java-small-rows.md) | Java - table SORT, CLASS, SORT-RETURN, STRING into DISPLAY numbers, IS OMITTED, SIGN/CHARSET"EBCDIC | java-engineer | medium | dropped | 0% |  |
| [T0731](tasks/done/T0731-cics-inventory-points.md) | UB module: CICS (UCI), 52 refusals without a registered point | runtime-engineer | medium | dropped | 0% |  |
| [T0749](tasks/done/T0749-java-tests-jvm-warning.md) | Java tests - a JVM warning about /tmp/hsperfdata is taken for the answer of the compiler, so a test fails now and then | java-engineer | medium | dropped | 0% |  |
| [T0772](tasks/done/T0772-json-parse-decimal-comma.md) | Enterprise COBOL - JSON PARSE and JSON GENERATE under DECIMAL-POINT IS COMMA | runtime-engineer | medium | dropped | 0% | T0763 |
| [T0778](tasks/done/T0778-java-reach-and-or.md) | Java - a parameter the first program did not get ends the run although AND/OR leaves its comparison out | runtime-engineer | medium | dropped | 0% | T0770 |
| [T0925](tasks/done/T0925-graph-groups-screens-rest.md) | Graph - groups with DEPENDING ON, INVOKE of intrinsic classes, ACCEPT on the screen, SORT and FILE STATUS | runtime-engineer | medium | dropped | 0% | T0924, T0880 |
| [T0982](tasks/done/T0982-gc-performs-left.md) | GnuCOBOL: PERFORMs left by GO TO stay active | runtime-engineer | medium | dropped | 0% | T0927 |
| [T0995](tasks/done/T0995-java-read-into-subscript.md) | Java, IBM rules - the subscript of READ INTO is not checked for undefined bytes | java-engineer | medium | dropped | 0% | T0794 |
| [T1080](tasks/done/T1080-external-start-bytes.md) | Start bytes of EXTERNAL records are our own choice and no registered point; Java does not warn about this in DECLARATIVES | grammar-engineer | medium | dropped | 90 (waits for a machine: the joined tree is not compiled and no test has run)% | T1034 |
| [T1085](tasks/done/T1085-inspect-gc-rm.md) | INSPECT: GnuCOBOL LEADING ... AFTER with another phrase counts one less; RM/COBOL 12 TRAILING missing | runtime-engineer | medium | dropped | 0% | T1054 |
| [T0003](tasks/T0003-sql-picture-in-window.md) | Desktop app: try the dynamic-SQL picture in the window | ec2-runner | low | blocked | 0% |  |
| [T0007](tasks/T0007-java-plsql-blocks.md) | Java: run the PL/SQL interpreter blocks (last NOT_YET of item 39) | java-engineer | low | blocked | 0% |  |
| [T0020](tasks/T0020-gc-32bit-layouts.md) | GnuCOBOL record layouts on 32-bit | runtime-engineer | low | blocked | 0% |  |
| [T0025](tasks/T0025-gui-run-verification.md) | Desktop application: bundle, macOS, options in the window, screens | ec2-runner | low | blocked | 0% |  |
| [T0039](tasks/T0039-functions-hitachi-iso.md) | Intrinsic functions of Hitachi COBOL2002 and ISO 2023/1985/2002/2014 | manual-researcher | low | blocked | 50% |  |
| [T0008](tasks/T0008-plsql-lower-priority.md) | PL/SQL interpreter: remaining lower-priority gaps (item 40) | procobol-engineer | low | todo | 58% | T0007 |
| [T0014](tasks/T0014-rm-versions-marks.md) | RM/COBOL: mark the diagrams by version (7.5 to 11) | grammar-engineer | low | todo | 0% |  |
| [T0019](tasks/T0019-acu-grammar-gaps.md) | ACUCOBOL-GT: what the grammar lacks by the diagrams | grammar-engineer | low | todo | 0% |  |
| [T0021](tasks/T0021-gc-std-rules-per-program.md) | GnuCOBOL -std=cobol85/acu/rm/gcos: check unknown rules only where needed | runtime-engineer | low | todo | 0% |  |
| [T0022](tasks/T0022-gc-testsuite-rest.md) | GnuCOBOL test suite: what is still reported | grammar-engineer | low | todo | 0% |  |
| [T0026](tasks/T0026-lsp-other-systems.md) | VS Code extension and LSP on Linux and macOS; memory of kept parse | ec2-runner | low | todo | 0% |  |
| [T0028](tasks/T0028-sql-balancers-decision.md) | Nested SQL parse speed: balancers past limiters / one %balancing | grammar-engineer | low | todo | 0% |  |
| [T0030](tasks/T0030-java-assigned-analysis.md) | Java: fewer numbers in Cobol.Area (set-before-use analysis) | java-engineer | low | todo | 0% | T0029 |
| [T0041](tasks/T0041-rm-statements.md) | RM/COBOL: statements lowering refuses (groups A–G) | runtime-engineer | low | todo | 0% | T0040 |
| [T0043](tasks/T0043-db2-sql-refusals.md) | EXEC SQL (Db2/HiRDB) still refused | procobol-engineer | low | todo | 0% |  |
| [T0045](tasks/T0045-oo-java-classes.md) | OO COBOL: Java classes, NEW USING, recursive programs with pointers | runtime-engineer | low | todo | 0% |  |
| [T0046](tasks/T0046-ibm-xml-dbcs.md) | IBM XML/JSON: DBCS characters and z/OS XML System Services codes | runtime-engineer | low | todo | 0% |  |
| [T0050](tasks/T0050-fuzz-cobc-files.md) | fuzz_cobc: random programs with files | runtime-engineer | low | todo | 0% |  |
| [T0052](tasks/T0052-native-windows.md) | Native on Windows: linker C runtime, .exe, NIST compiled on Windows | ec2-runner | low | todo | 0% |  |
| [T0053](tasks/T0053-native-speed.md) | Native speed: division and PERFORM in the code | runtime-engineer | low | todo | 0% |  |
| [T0055](tasks/T0055-java-call-objects.md) | Java: CALL passes objects, not copied text | java-engineer | low | todo | 0% |  |
| [T0136](tasks/T0136-cics-link-sysid-dpl.md) | CICS LINK SYSID as a DPL server (program runs on a described remote system) | runtime-engineer | low | todo | 0% | T0060 |
| [T0318](tasks/T0318-fujitsu-goback-strict.md) | Strict FUJITSU reports GOBACK (NetCOBOL has none); HITACHI GOBACK rules from the COBOL2002 standard volume | grammar-engineer | low | todo | 0% | T0310, T0316 (both edit Cobol.kg) |
| [T0329](tasks/T0329-java-unknown-marks-raw-area.md) | Java: unknown SQL marks as marker characters checked on the raw area (names the group, stops where the interpreter stops) | java-engineer | low | todo | 0% | T0326 |
| [T0331](tasks/T0331-ibm-6-5-grammar.md) | IBM Enterprise COBOL 6.5: dialect IBM:6.5 and grammar marks (TYPEDEF, ::, OPTIONAL/OMITTED, JSON COUNT BYTES, ULENGTH args) | grammar-engineer | low | todo | 0% | T0013 |
| [T0336](tasks/T0336-ibm-pic-u.md) | IBM PIC U (UTF-8, CCSID 1208): layout, the three forms, MOVE/compare, U functions in interpreter, native and Java | runtime-engineer | low | todo | 10% | T0333 |
| [T0355](tasks/T0355-mq-mock-code.md) | MQ mock mode: the 12 calls by the IBM MQ 9.4 pages (code part of T0345) | runtime-engineer | low | todo | 0% | T0345 |
| [T0381](tasks/T0381-gc-screens-measured-rest.md) | GC screens: run the remaining measured cases (ACCEPT OMITTED, numeric-edited typing, BLANK WHEN ZERO+UPDATE, Backspace/Delete without UPDATE) | runtime-engineer | low | todo | 0% | T0365 |
| [T0439](tasks/T0439-ibm-3x-acu-10-diagrams.md) | IBM Enterprise COBOL 3.1/3.3 and ACUCOBOL-GT 9.2.5-10.2 syntax diagrams | grammar-engineer | low | todo | 0% | T0437 |
| [T0442](tasks/T0442-gc-paren-expr-vs-alnum.md) | GC dialects: accept (expression) compared with characters as measured on cobc 3.2 | runtime-engineer | low | todo | 0% | T0422 |
| [T0452](tasks/T0452-pcw-refusals-by-cause.md) | PCW 1.1 class library: reduce the 98 refusals by cause (class init 25, REMAINDER 12, RETURNING address 15, ...) | runtime-engineer | low | todo | 0% | claims: |
| [T0457](tasks/T0457-gc-indented-directive.md) | GnuCOBOL: indented $ directive lines in free format (now refused) as cobc does | grammar-engineer | low | todo | 0% | claims: |
| [T0458](tasks/T0458-gc-string-receivers.md) | GnuCOBOL: STRING into edited/JUSTIFIED/binary receivers as measured on cobc | runtime-engineer | low | todo | 0% | claims: |
| [T0460](tasks/T0460-cics-container-own-channel.md) | CICS: container put into its own current channel; program linked to first that puts the container again | runtime-engineer | low | todo | 0% | claims: |
| [T0465](tasks/T0465-rm-group-r.md) | RM group R rules: arithmetic, comp-5, display numbers, accept, pointers, EXTERNAL fill, file rules, program names, storage | runtime-engineer | low | todo | 0% | claims: |
| [T0467](tasks/T0467-description-cics-rest.md) | Description answers depending on host variables; CICS refusals list (ED 11.0 commands, container CCSID conversion) | runtime-engineer | low | todo | 0% | claims: |
| [T0469](tasks/T0469-gc-move-nondigit.md) | GnuCOBOL MOVE of non-digit DISPLAY numbers, the rest | runtime-engineer | low | todo | 0% | claims: |
| [T0470](tasks/T0470-subsystems-rest.md) | Subsystems: DL/I abend DH to HANDLE ABEND, CBL XOPTS without CICS, EXEC CICS/DLI under CHARSET EBCDIC rest, OpenTP1 execution research (T-SQL stays shelved) | runtime-engineer | low | todo | 0% | claims: |
| [T0472](tasks/T0472-mq-structure-versions.md) | MQ: MQCNO versions 2-5, MQOD and MQPMO later versions | runtime-engineer | low | todo | 0% | claims: |
| [T0553](tasks/T0553-acu-reserved-words-as-names.md) | ACUCOBOL-GT: reserved and unreserved words as names, from Appendix B | grammar-engineer | low | todo | 0% | T0011 |
| [T0584](tasks/T0584-ile-gnucobol-versions.md) | ILE grammar marked by V6R1 next to 7.3; GnuCOBOL syntax versions by NEWS | grammar-engineer | low | todo | 0% | claims: ILE and GnuCOBOL version marks in grammars/specs |
| [T0585](tasks/T0585-zunit.md) | IBM zUnit as far as its manuals tell | manual-researcher | low | todo | 0% | claims: docs/execution/mfunit.md (zUnit part) |
| [T0586](tasks/T0586-oc41-strict.md) | MF strict mode before 3.0: Object COBOL 4.1 chapters after SE 4.0 SP1 | grammar-engineer | low | todo | 0% | T0491 |
| [T0615](tasks/T0615-opentp1-dml.md) | OpenTP1: DML | runtime-engineer | low | todo | 0% | T0589 |
| [T0696](tasks/T0696-mf-rm-indexed-read.md) | Micro Focus - read real RM/COBOL indexed files (split e) | runtime-engineer | low | todo | 0% | T0695 |
| [T0735](tasks/T0735-scale-regression.md) | Time and memory on large sources: a repeatable measurement with limits | runtime-engineer | low | todo | 0% |  |
| [T0741](tasks/T0741-small-refusals-rest.md) | Small refusals of valid settings: acu_library, ansi_input_mode, SRCFORMAT(EXTEND), currency symbols F and f, RM redefinition with SYNC RIGHT | runtime-engineer | low | todo | 0% |  |
| [T0949](tasks/T0949-written-files-rest.md) | Files a command writes - what the review of T0926 left | runtime-engineer | low | todo | 0% | T0926 |
| [T1092](tasks/T1092-windows-path-prefix-in-messages.md) | Windows: warnings on locks show paths with the prefix \\?\ | runtime-engineer | low | todo | 0% | T1037 |
| [T1204](tasks/T1204-rm-inspect-trailing.md) | RM/COBOL: INSPECT with TRAILING |  | low | todo | 0% |  |
| [T1241](tasks/T1241-zero-divide-in-subscript.md) | A division by zero in a subscript: run does ON SIZE ERROR, compiled and Java stop, cobc crashes |  | low | todo | 0% |  |
| [T1245](tasks/T1245-graph-section-in-perform.md) | Graph: the order of evaluation of a section used as a function in FROM, BY and UNTIL of PERFORM VARYING |  | low | todo | 0% | T1196 |
| [T1337](tasks/T1337-constant-items-implicit-writes.md) | CONSTANT items as targets of implicit writes: SORT/MERGE with RECORD VARYING DEPENDING ON, RELATIVE KEY | - | low | todo | 0% | T1268 |
| [T1355](tasks/T1355-mf-function-other-statements.md) | MF user functions: ACCEPT, STOP RUN n, CANCEL, DISPLAY UPON, GLOBAL items and DECLARATIVES in a function | - | low | todo | 0% | T1144, T1354 |
| [T1358](tasks/T1358-mf-function-other-kinds.md) | MF user functions: edited, national, SIGN, JUSTIFIED, COMP-1 and COMP-2 parameters and results | - | low | todo | 0% | T1144, T1338 |
| [T1360](tasks/T1360-mf-any-length-national-returning.md) | Micro Focus ANY LENGTH: PIC N, and the returning item of a contained program | - | low | todo | 0% |  |
| [T1363](tasks/T1363-mf-two-functions-kept-items.md) | MF user functions: two functions in one expression which keep or share items | - | low | todo | 0% | T1348, T1354, T1361 |
| [T1364](tasks/T1364-mf-two-functions-input-output.md) | MF user functions: two functions in one expression with input or output | - | low | todo | 0% | T1363, T1355 |
| [T1365](tasks/T1365-mf-any-length-entry-odo.md) | Micro Focus ANY LENGTH: the item after ENTRY, and an argument with OCCURS DEPENDING ON | - | low | todo | 0% |  |
| [T0002](tasks/done/T0002-analyze-format-fragments.md) | analyze: try the programs that tests build with format! | runtime-engineer | low | merged | 100% |  |
| [T0009](tasks/done/T0009-netcobol-v13.md) | NetCOBOL V13: reserved words and grammar marks | manual-researcher | low | merged | 100% |  |
| [T0010](tasks/done/T0010-iso-2023-words.md) | ISO 2023: reserved words and marks | manual-researcher | low | merged | 100% |  |
| [T0011](tasks/done/T0011-acu-hitachi-reserved.md) | ACUCOBOL-GT and Hitachi reserved words | manual-researcher | low | merged | 100% |  |
| [T0015](tasks/done/T0015-other-dialect-versions.md) | Versions of ILE, ACUCOBOL-GT, COBOL2002, NonStop | manual-researcher | low | merged | 100% |  |
| [T0024](tasks/done/T0024-calls-hitachi-channel.md) | Calls: Hitachi CALL constants research (25.4.5); implementation in T0339, ASSIGN CHANNEL in T0340 | manual-researcher | low | merged | 100% |  |
| [T0042](tasks/done/T0042-national-other-dialects.md) | National, DBCS and PIC U items for dialects other than IBM/GC/MF | manual-researcher | low | merged | 100% |  |
| [T0047](tasks/done/T0047-source-options-refused.md) | Options in the source still refused (NUMCHECK, ARITH(EXTEND), SSRANGE(ZLEN) in Java, CALLFH, REMOVE) | runtime-engineer | low | merged | 100% |  |
| [T0133](tasks/done/T0133-nist-java-gc-javac-flake.md) | NIST Java GC flake under load — "1 not compiled by javac", then "Could not find or load main class | java-engineer | low | merged | 100% |  |
| [T0142](tasks/done/T0142-java-comp1-comp2-sql-host.md) | Java runtime: COMP-1/COMP-2 SQL host variables (method 4 FLOAT included) | java-engineer | low | merged | 100% | T0124 |
| [T0151](tasks/done/T0151-mq-native-java-mock.md) | MQ: compiled programs and Java refusal (parts D, E); mock split to T0345 | runtime-engineer | low | merged | 100% | T0150 |
| [T0153](tasks/done/T0153-reference-registration-3.md) | reference/: register files saved after batch 191 (Unicode ch. 3, MQ structure pages, ...) | manual-researcher | low | merged | 100% |  |
| [T0160](tasks/done/T0160-lsp-adaptive-pause.md) | LSP: shorter or adaptive wait before analysis (PAUSE 250 ms) | runtime-engineer | low | merged | 100% | T0148 |
| [T0222](tasks/done/T0222-cleanup-merged-worktrees.md) | Remove worktrees (and local branches) of merged tasks after batch 201 | pm | low | merged | 100% | T0211, T0216, T0218, T0219, T0221, T0135, T0152, T0133 |
| [T0223](tasks/done/T0223-java-test-protocol-ids.md) | Java test helpers (cobaltite-java tests/common/mod.rs, tests/sql.rs) - same id-less JVM line protocol as the NIST driver had | java-engineer | low | merged | 100% | T0133 |
| [T0309](tasks/done/T0309-accept-backspace-overtype.md) | Research: what Backspace restores in overtype mode of an ACCEPT field (original value or the content before typing) | manual-researcher | low | merged | 100% | T0302 |
| [T0321](tasks/done/T0321-separator-open-cases.md) | Literal separators, remaining: GC `1+2`/`1 +2` (cobc reads +2 as a literal), closing quote + opening quote, `&` after a quote, DECIMAL-POINT IS COMMA in the grammar | grammar-engineer | low | merged | 100% | T0316 |
| [T0333](tasks/done/T0333-national-other-dialects-impl.md) | National items of other dialects: needs_national() names the dialect's rule (NetCOBOL ENCODE, COBOL2002 -UniObjGen, ILE NTLCCSID, ACU/RM none); IBM PIC U as UTF-8 | runtime-engineer | low | merged | 100% | T0042 |
| [T0339](tasks/done/T0339-hitachi-call-constants.md) | Hitachi COBOL2002: CALL constants by 拡張仕様編 25.4.5 (BY CONTENT/BY VALUE constants, NULL), replacing the 16.3.2 reading | runtime-engineer | low | merged | 100% | T0024 |
| [T0340](tasks/done/T0340-cics-assign-channel-containers.md) | CICS: compare containers with the programs they are passed to when the channel name comes from ASSIGN CHANNEL | runtime-engineer | low | merged | 100% | T0024 |
| [T0341](tasks/done/T0341-decimal-point-comma-separators.md) | Literal separators under DECIMAL-POINT IS COMMA: parser reads each program's clause before parsing (case 4 of T0321) | grammar-engineer | low | merged | 100% | T0321 |
| [T0345](tasks/done/T0345-mq-mock-mode.md) | MQ mode mock: execute MQ calls without a queue manager, from the IBM MQ pages | manual-researcher, then runtime-engineer | low | merged | 100% | T0151 |
| [T0555](tasks/done/T0555-versions-iso-followups.md) | Use the T0009/T0015 sources: dialect-versions.md and todo, ISO 1985/2014 function lists, version tests | docs-writer | low | merged | 100% | T0011 T0015 |
| [T0557](tasks/done/T0557-version-claims-tests.md) | Tests pinning the T0555 version claims (ACU 10.1.1/10.2.1, Hitachi editions, ISO 1985/2014 functions) | runtime-engineer | low | merged | 100% | T0555 |
| [T0012](tasks/done/T0012-gnucobol-unreserved-words.md) | GnuCOBOL: unreserved DISPLAY/ACCEPT words beyond 23 statements | grammar-engineer | low | dropped | 0% |  |
| [T0016](tasks/done/T0016-gc-numeric-sign.md) | GnuCOBOL NUMERIC SIGN: only TRAILING SEPARATE | grammar-engineer | low | dropped | 0% |  |
| [T0056](tasks/done/T0056-java-used-accessors.md) | Java: generate only the accessors that are used | java-engineer | low | dropped | 0% |  |
| [T0057](tasks/done/T0057-java-constants-and-spaces.md) | Java: keep constant names; readable initial values of spaces | java-engineer | low | dropped | 0% |  |
| [T0297](tasks/done/T0297-omitted-fujitsu-hitachi.md) | CALL ... OMITTED accepted for Fujitsu and Hitachi without manual support | grammar-engineer | low | dropped | 0% | T0023 |
| [T0397](tasks/done/T0397-mf-vs-books-decision.md) | MF Visual Studio books: .NET-only text, decide if relevant | manual-researcher | low | dropped | 0% | T0386 merged |
| [T0459](tasks/done/T0459-hitachi-by-value-receiving.md) | Calls: Hitachi BY VALUE receiving items (no run.by-value rule yet) | runtime-engineer | low | dropped | 0% | claims: |
| [T0468](tasks/done/T0468-ibm-record-area.md) | IBM record area: bytes a called program puts there | runtime-engineer | low | dropped | 0% | claims: |
| [T0474](tasks/done/T0474-gc-testsuite-data.md) | GnuCOBOL test suite data: the first two open bullets | runtime-engineer | low | dropped | 0% | claims: |
| [T0475](tasks/done/T0475-plsql-q-quote.md) | PL/SQL interpreter: q'...' quoted literals (now not_yet at plsql parser.rs:1663) | procobol-engineer | low | dropped | 0% | claims: |

## Round 2026-12-21 22:55

Running: T0001, T0006, T0032, T0033, T0037, T0054. EC2 approved by the user for this round. C: was full (19 MB); the local target/ (16 GB) was deleted with the user's approval.

## Batches

| Batch | Tasks | State | Merge test | Pushed |
| --- | --- | --- | --- | --- |
| 189 | T0109 T0063 T0121 T0125 T0126 + ledger | merged, green on 2nd run (javac flake → T0133), main 32e6d1643 pushed 2026-12-22 01:43 |
| 188 | T0037 T0059(+T0058 T0054) T0100 T0066 T0069 T0070 T0107 T0006 + main a2b88e7af | merged, green, main 947c9d18e pushed 2026-12-22 01:00 |
| 187 | T0001, T0032, T0033 (+ main 0ad6a5386, 7f4cba125, 6313490be) | merged | green: check 0 warnings, 166 binaries 2262 passed 0 failed, golden full 3/3, NIST Java 4/4 0 different, NIST compile 4/4 | 2026-12-21 23:53, main 4887141e7 |
| 186 (merged by the coordinator before the ledger was used) | T0006, T0008, T0029 in part, and 7 other commits | merged | green (coordinator) | 2026-12-21 22:13, main 2bd51970e |

## Decisions waiting for the user

Deferred (not waiting): VS Code publisher name (T0026), decided near publishing after the TMview/J-PlatPat checks.

(answered 2026-12-22: NIST data/copybooks licence → T0111 research, T0112 fetch at test time; red-green tree → measure (T0113); NIST IBM rest of area → research T0107; T0008 ORA-01405 → interpreter gives it too, pinned by tests/oracle/hosttab; T0028 → try both on a branch, adopt only without unexplained tree differences; CICS CCSID → description; SHA256SUMS size → 9.6 MB. The other session is presenting the rest to the user.)


## Not tasks

- DAP debugger (todo.md "Coverage and debugging"): only if the user asks.
- Debug window and log levels of the Java version: judged not worth adding (gui-features.md).
