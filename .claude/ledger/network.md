# AOV 和 AOE（2027-01-01 06:33）

由 `rebuild-board.js` 从任务文件生成，不要手改。范围：未完成的高优先级任务，以及它们等待的任务。

- **关键路径：** MF 自定义函数：函数内可写 P (1:N)，参数可带更长的重定义（3 h） → MF 自定义函数：含 SORT 的程序、单元测试和覆盖率中可用（4 h） → MF 自定义函数：参数可写 ANY LENGTH（3 h） → MF 自定义函数：函数内可用 LOCAL-STORAGE（3 h） → MF 自定义函数：可用在 STRING、UNSTRING、INSPECT、WRITE FROM 中（3 h） → MF 自定义函数：接收项在函数之后取值；可写 ON SIZE ERROR（4 h） → MF 自定义函数：函数的参数里可再写函数（3.5 h） → MF 自定义函数：可用在下标、部分引用和内部函数参数中（3 h） → MF 自定义函数：递归（运行+编译）（5.5 h） → Java：MF 自定义函数（递归与调用）（9 h），共 **41 h**。
- 未完成 93 个，剩余估计 270.4 h；有先后关系的 63 个，独立的 30 个。
- 工时是估计值，进度 100% 而在审查或修改中的任务按 0 计。时间按「谁都不用等机器和人手」计算，所以是最短时间。

## AOV

![AOV](network-aov.svg)

## AOE

![AOE](network-aoe.svg)

## 有先后关系的任务

| 任务 | 名称 | 状态 | 剩余 | 最早开始 | 最早完成 | 最迟开始 | 最迟完成 | 余量 | 等待 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| [T1339](tasks/T1339-mf-function-computes-only-beside.md) | MF 自定义函数：纯计算函数可与同一数据项或另一函数同句使用 | merge-queue | 0 h | 0 h | 0 h | 0 h | 0 h | **0** |  |
| [T1341](tasks/T1341-mf-function-part-of-parameter.md) | MF 自定义函数：函数内可写 P (1:N)，参数可带更长的重定义 | todo | 3 h | 0 h | 3 h | 0 h | 3 h | **0** | T1339（排队） |
| [T1342](tasks/T1342-mf-function-with-sort-test-coverage.md) | MF 自定义函数：含 SORT 的程序、单元测试和覆盖率中可用 | todo | 4 h | 3 h | 7 h | 3 h | 7 h | **0** | T1341（排队） |
| [T1343](tasks/T1343-mf-function-any-length.md) | MF 自定义函数：参数可写 ANY LENGTH | todo | 3 h | 7 h | 10 h | 7 h | 10 h | **0** | T1342（排队） |
| [T1344](tasks/T1344-mf-function-local-storage.md) | MF 自定义函数：函数内可用 LOCAL-STORAGE | todo | 3 h | 10 h | 13 h | 10 h | 13 h | **0** | T1340, T1343（排队） |
| [T1345](tasks/T1345-mf-function-in-string-inspect-write.md) | MF 自定义函数：可用在 STRING、UNSTRING、INSPECT、WRITE FROM 中 | todo | 3 h | 13 h | 16 h | 13 h | 16 h | **0** | T1344（排队） |
| [T1346](tasks/T1346-mf-function-receiver-afterwards.md) | MF 自定义函数：接收项在函数之后取值；可写 ON SIZE ERROR | todo | 4 h | 16 h | 20 h | 16 h | 20 h | **0** | T1339, T1345（排队） |
| [T1348](tasks/T1348-mf-function-in-argument.md) | MF 自定义函数：函数的参数里可再写函数 | todo | 3.5 h | 20 h | 23.5 h | 20 h | 23.5 h | **0** | T1339, T1346（排队） |
| [T1349](tasks/T1349-mf-function-in-subscript.md) | MF 自定义函数：可用在下标、部分引用和内部函数参数中 | todo | 3 h | 23.5 h | 26.5 h | 23.5 h | 26.5 h | **0** | T1348（排队） |
| [T1352](tasks/T1352-mf-function-recursion.md) | MF 自定义函数：递归（运行+编译） | todo | 5.5 h | 26.5 h | 32 h | 26.5 h | 32 h | **0** | T1339, T1344, T1350, T1351, T1349（排队） |
| [T1294](tasks/T1294-mf-function-id-java.md) | Java：MF 自定义函数（递归与调用） | todo | 9 h | 32 h | 41 h | 32 h | 41 h | **0** | T1352 |
| [T1353](tasks/T1353-mf-function-part-and-by-value.md) | MF 自定义函数：参数可写 X (2:3)，可用 BY VALUE | todo | 4.5 h | 32 h | 36.5 h | 32.5 h | 37 h | 0.5 h | T1338, T1352（排队） |
| [T1354](tasks/T1354-mf-function-files-external.md) | MF 自定义函数：函数内可用文件和 EXTERNAL 项 | todo | 4 h | 36.5 h | 40.5 h | 37 h | 41 h | 0.5 h | T1339, T1353（排队） |
| [T1228](tasks/T1228-marks-lost.md) | 未定义字节的标记丢失：CANCEL 后、RETURNING 后 | doing | 2.5 h | 0 h | 2.5 h | 3.5 h | 6 h | 3.5 h |  |
| [T1340](tasks/T1340-mf-local-storage-without-value.md) | Micro Focus：LOCAL-STORAGE 项未赋值就使用时悄悄当成空格 | 卡住 | 4 h | 2.5 h | 6.5 h | 6 h | 10 h | 3.5 h | T1228 |
| [T1048](tasks/T1048-mf-user-functions-c.md) | MF 自定义函数：原型与 REPOSITORY | todo | 5 h | 32 h | 37 h | 36 h | 41 h | 4 h | T1352 |
| [T1350](tasks/T1350-mf-index-of-each-activation.md) | Micro Focus、IBM：递归程序中表的索引、PERFORM TIMES 的计数、节函数的结果被各层共用 | 进行中 | 4 h | 0 h | 4 h | 18.5 h | 22.5 h | 18.5 h |  |
| [T1351](tasks/T1351-mf-alter-of-each-activation.md) | Micro Focus：递归程序中 ALTER 影响到内层调用，跳错段落 | 进行中 | 4 h | 4 h | 8 h | 22.5 h | 26.5 h | 18.5 h | T1350（排队）, T1333（排队） |
| [T1333](tasks/T1333-go-to-without-alter.md) | GO TO. 没有 ALTER 设置目标时悄悄继续 | 卡住 | 2.5 h | 0 h | 2.5 h | 20 h | 22.5 h | 20 h |  |
| [T1338](tasks/T1338-mf-function-argument-places.md) | MF 自定义函数：参数可取自 LINKAGE、文件记录等，也可是组项 | 进行中 | 6 h | 0 h | 6 h | 26.5 h | 32.5 h | 26.5 h | T1339（排队） |
| [T1397](tasks/T1397-mf-section-as-function-order.md) | Micro Focus 9.0：条件里把节当函数用时，先后顺序不对，结果错 | 进行中 | 5 h | 4 h | 9 h | 31 h | 36 h | 27 h | T1339, T1350（排队） |
| [T1399](tasks/T1399-mf-section-as-function-operands.md) | Micro Focus 9.0：把节当函数用、又改了旁边的项时，结果取决于先后顺序，没有提示 | 未开始 | 5 h | 9 h | 14 h | 36 h | 41 h | 27 h | T1339, T1397 |
| [T1400](tasks/T1400-mf-section-as-function-until-search.md) | Micro Focus 9.0：UNTIL、SEARCH、EVALUATE 里把节当函数用 | 未开始 | 2 h | 9 h | 11 h | 39 h | 41 h | 30 h | T1397 |
| [T1379](tasks/T1379-openesql-null-without-indicator-compiled.md) | OpenESQL：取到 NULL 且无指示变量时，编译程序中止 | 进行中 | 3.4 h | 0 h | 3.4 h | 34.6 h | 38 h | 34.6 h |  |
| [T1398](tasks/T1398-openesql-null-select-into-and-call.md) | OpenESQL：SELECT INTO 和 CALL 取到 NULL 且无指示变量时被误拒，提示也不对 | 未开始 | 3 h | 3.4 h | 6.4 h | 38 h | 41 h | 34.6 h | T1379 |
| [T1282](tasks/T1282-mf-retrylock-by-statement.md) | Micro Focus：RETRYLOCK 按语句生效 | 进行中 | 1.7 h | 0 h | 1.7 h | 35.4 h | 37 h | 35.4 h |  |
| [T1374](tasks/T1374-mf-same-file-twice-unix.md) | MF（UNIX）：同一文件被两个 SELECT 打开时误拒 | todo | 4 h | 1.7 h | 5.7 h | 37 h | 41 h | 35.4 h | T1282 |
| [T1178](tasks/T1178-check-mistake-in-copied-entry.md) | check：COPY 进来的条目写错只报“不确定” | merge-queue | 0 h | 0 h | 0 h | 35.4 h | 35.4 h | 35.4 h |  |
| [T1306](tasks/T1306-graph-sql-include.md) | 流程图缺少 EXEC SQL INCLUDE 引入的 copybook | doing | 0.6 h | 0 h | 0.6 h | 35.4 h | 36 h | 35.4 h | T1178, T1316 |
| [T1316](tasks/T1316-copy-chain-of-include-in-ir-and-java.md) | Java：同一成员 INCLUDE 两次被误拒；run 的位置缺 copy | merge-queue | 0 h | 0 h | 0 h | 35.4 h | 35.4 h | 35.4 h |  |
| [T1390](tasks/T1390-mf-procedure-division-on-line.md) | Micro Focus：PROCEDURE DIVISION 与 PROGRAM-ID 写在同一行时整段程序悄悄不执行 | 卡住 | 5 h | 0.6 h | 5.6 h | 36 h | 41 h | 35.4 h | T1323, T1306 |
| [T1232](tasks/T1232-java-call-reach.md) | Java：CALL 只用到的字节（IBM 短记录） | 卡住 | 1.5 h | 0 h | 1.5 h | 36 h | 37.5 h | 36 h |  |
| [T1323](tasks/T1323-second-include-on-a-line.md) | 同一行第二个 REPLACE 被误拒 | 待合并 | 0 h | 0 h | 0 h | 36 h | 36 h | 36 h |  |
| [T1184](tasks/T1184-kept-address-read.md) | IBM：READ 后保留地址里的未定义字节 | 卡住 | 0 h | 1.5 h | 1.5 h | 37.5 h | 37.5 h | 36 h | T1232 |
| [T1186](tasks/T1186-area-after-failed-read.md) | READ 失败后使用记录区 | todo | 3.5 h | 1.5 h | 5 h | 37.5 h | 41 h | 36 h | T1184 |
| [T1295](tasks/T1295-java-longer-parameter-area.md) | Java：被调程序参数比实参长（Area 越界措辞） | todo | 3.5 h | 1.5 h | 5 h | 37.5 h | 41 h | 36 h | T1232 |
| [T1263](tasks/T1263-return-several-lengths.md) | SORT 文件多种记录长度时 RETURN 读到未定义字节 | todo | 2.5 h | 2.5 h | 5 h | 38.5 h | 41 h | 36 h | T1228 |
| [T1317](tasks/T1317-mf-record-contains-constant.md) | MF：RECORD CONTAINS 写常量名时文件格式错，数据多出头部 | 进行中 | 2 h | 0 h | 2 h | 36.3 h | 38.3 h | 36.3 h |  |
| [T1320](tasks/T1320-mf-constants-in-other-clauses.md) | MF：LINAGE、报表等处写常量名被误拒 | 卡住 | 2.7 h | 2 h | 4.7 h | 38.3 h | 41 h | 36.3 h | T1317 |
| [T1272](tasks/T1272-trunc-acu-implicit-moves.md) | Micro Focus：TRUNC"ACU"、HOST-NUMMOVE 对隐式传送不生效 | 进行中 | 1.9 h | 0 h | 1.9 h | 36.6 h | 38.5 h | 36.6 h |  |
| [T1368](tasks/T1368-mf-moves-unstring-screen-to.md) | MF：UNSTRING、屏幕输入按 MOVE 规则 | todo | 2.5 h | 1.9 h | 4.4 h | 38.5 h | 41 h | 36.6 h | T1272 |
| [T1139](tasks/T1139-storage-given-away.md) | 分析：交出去的存储跟踪到底 | 卡住 | 4.1 h | 0 h | 4.1 h | 36.9 h | 41 h | 36.9 h | T1268 |
| [T1268](tasks/T1268-graph-open-places.md) | 流程图：没分析到的位置一律标明未知 | 待合并 | 0 h | 0 h | 0 h | 36.9 h | 36.9 h | 36.9 h |  |
| [T1309](tasks/T1309-mf-move-as-typedef.md) | MF：MOVE 指针 AS 类型 被拒绝（合法写法） | 待合并 | 0 h | 0 h | 0 h | 37 h | 37 h | 37 h |  |
| [T1347](tasks/T1347-mf-function-graph-lint.md) | MF 自定义函数：调用关系、数据流和 lint 可见 | todo | 4 h | 0 h | 4 h | 37 h | 41 h | 37 h | T1268 |
| [T1366](tasks/T1366-mf-move-object-reference.md) | MF：MOVE 对象引用 被拒绝 | todo | 4 h | 0 h | 4 h | 37 h | 41 h | 37 h | T1309 |
| [T1328](tasks/T1328-set-address-returning-and-method-parameter.md) | IBM 方法：用到传值参数的地址时改写了别的数据 | 进行中 | 1.5 h | 0 h | 1.5 h | 37.5 h | 39 h | 37.5 h |  |
| [T1383](tasks/T1383-mf-methods-address-as-programs.md) | MF 方法：地址和重定义参数按程序的规则 | todo | 2 h | 1.5 h | 3.5 h | 39 h | 41 h | 37.5 h | T1328, T1135 |
| [T1150](tasks/T1150-mf-case-default-by-level.md) | MF CASE：按级别与平台的默认值 | 待合并 | 0 h | 0 h | 0 h | 38 h | 38 h | 38 h |  |
| [T1286](tasks/T1286-t1223-slice3-case-names.md) | MF CASE：程序名大小写余下部分 | 待合并 | 0 h | 0 h | 0 h | 38 h | 38 h | 38 h |  |
| [T1393](tasks/T1393-names-of-programs-by-case-in-search.md) | Micro Focus：查找、导出、检查和编辑器查程序名时还不分大小写 | 未开始 | 3 h | 0 h | 3 h | 38 h | 41 h | 38 h | T1150, T1286 |
| [T1185](tasks/T1185-short-record-one-length.md) | IBM：定长记录读短时，剩余字节未定义 | todo | 1.5 h | 1.5 h | 3 h | 39.5 h | 41 h | 38 h | T1184 |
| [T1395](tasks/T1395-graph-id-of-program-with-missing-books.md) | 流程图：两个程序之间的 copybook 缺失时，后一个程序的编号会变 | 未开始 | 2 h | 0.6 h | 2.6 h | 39 h | 41 h | 38.4 h | T1306 |
| [T1135](tasks/T1135-java-linkage-with-address.md) | Java：被调用程序中的地址项 | 待合并 | 0 h | 0 h | 0 h | 39 h | 39 h | 39 h |  |
| [T1321](tasks/T1321-ibm-recursive-linkage-address.md) | IBM：RECURSIVE 程序再次被调用时保留了旧地址 | 卡住 | 2 h | 0 h | 2 h | 39 h | 41 h | 39 h | T1135 |
| [T1324](tasks/T1324-java-replace-writes-statement-twice.md) | Java：REPLACE 把语句写两遍时被误拒 | todo | 2 h | 0 h | 2 h | 39 h | 41 h | 39 h | T1316 |
| [T1369](tasks/T1369-mf-moves-chain-using.md) | MF：CHAIN USING 按 MOVE 规则 | 待合并 | 0 h | 0 h | 0 h | 39 h | 39 h | 39 h |  |
| [T1391](tasks/T1391-mf-chain-using-longer-redefinition.md) | Micro Focus：CHAIN USING 的数值参数被更长的记录重定义时，得到 000 | merge-queue | 2 h | 0 h | 2 h | 39 h | 41 h | 39 h | T1369 |
| [T1313](tasks/T1313-find-copybooks-inclusions.md) | find copybooks：漏报部分引入 | todo | 1 h | 0.6 h | 1.6 h | 40 h | 41 h | 39.4 h | T1306 |
| [T1279](tasks/T1279-mf-exit-status-255.md) | Micro Focus：运行错误后的退出状态应为 255 | 待合并 | 0 h | 0 h | 0 h | 39.5 h | 39.5 h | 39.5 h |  |
| [T1330](tasks/T1330-java-display-lost-on-full-device.md) | Java：磁盘满时 DISPLAY 输出丢失且不提示 | todo | 1.5 h | 0 h | 1.5 h | 39.5 h | 41 h | 39.5 h | T1279 |
| [T1305](tasks/T1305-check-for-chain-using.md) | MF：check 应提前说明 CHAIN USING 无法传参 | 待合并 | 0.3 h | 0 h | 0.3 h | 40.7 h | 41 h | 40.7 h | T1369 |
| [T1331](tasks/T1331-mf-if-unix-defined-both-branches.md) | MF：>>IF __unix DEFINED 两个分支都执行，且不提示 | 待合并 | 0 h | 0 h | 0 h | 41 h | 41 h | 41 h | T1178 |

## 独立的任务

| 任务 | 名称 | 状态 | 剩余 | 最早开始 | 最早完成 | 最迟开始 | 最迟完成 | 余量 | 等待 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| [T1297](tasks/T1297-pm-service.md) | 任务管理服务：画面和 API | doing | 39 h | 0 h | 39 h | 2 h | 41 h | 2 h |  |
| [T1181](tasks/T1181-hitachi-rest.md) | 日立执行规则：T1251 后的 9 片 | 卡住 | 19.5 h | 0 h | 19.5 h | 21.5 h | 41 h | 21.5 h |  |
| [T0466](tasks/T0466-cobol2002-national.md) | COBOL2002 national space, EUC PIC N, DYNAMIC LENGTH execution | todo | 10 h | 0 h | 10 h | 31 h | 41 h | 31 h |  |
| [T0874](tasks/T0874-docs-reorganised.md) | 文档整理 | todo | 5 h | 0 h | 5 h | 36 h | 41 h | 36 h |  |
| [T1198](tasks/T1198-mf-screen-places.md) | Micro Focus 屏幕：越界字段停止、光标、$SET RM/XOPEN | todo | 5 h | 0 h | 5 h | 36 h | 41 h | 36 h |  |
| [T1288](tasks/T1288-uar-exact-functions-39-digits.md) | 39 位精确函数（UAR012 后续） | todo | 5 h | 0 h | 5 h | 36 h | 41 h | 36 h |  |
| [T1292](tasks/T1292-mf-function-id-evaluate-receivers.md) | MF 自定义函数：EVALUATE 与 MOVE/算术接收方 | todo | 4 h | 0 h | 4 h | 37 h | 41 h | 37 h |  |
| [T0955](tasks/T0955-points-settled-by-examples.md) | 示例定论的 SQL 未定点 | 卡住 | 3.2 h | 0 h | 3.2 h | 37.8 h | 41 h | 37.8 h |  |
| [T1312](tasks/T1312-java-checks-defects.md) | Java：统一检查时查出的错误结果 | todo | 3 h | 0 h | 3 h | 38 h | 41 h | 38 h |  |
| [T1332](tasks/T1332-windows-run-in-parts.md) | GitHub 的 Windows 测试拆成多份并行，能跑完 | 卡住 | 3 h | 0 h | 3 h | 38 h | 41 h | 38 h |  |
| [T1401](tasks/T1401-mf-9-0-gaps.md) | Micro Focus 9.0：清点这一版的合法程序在这里会被拒绝或算错的地方 | 进行中 | 3 h | 0 h | 3 h | 38 h | 41 h | 38 h |  |
| [T1273](tasks/T1273-record-area-undefined-bytes.md) | 短记录后面写出未赋值的字节，没有提示 | 卡住 | 3 h | 0 h | 3 h | 38 h | 41 h | 38 h |  |
| [T1293](tasks/T1293-mf-function-id-evaluate-points.md) | MF 自定义函数：EVALUATE 定点（287） | todo | 2.5 h | 0 h | 2.5 h | 38.5 h | 41 h | 38.5 h |  |
| [T1325](tasks/T1325-java-mf-method-address-of-own-item.md) | Java：MF 方法取自身项地址时，生成的类编译不过 | todo | 2 h | 0 h | 2 h | 39 h | 41 h | 39 h |  |
| [T1207](tasks/T1207-mqi-known-bytes.md) | MQ：只检查实际用到的字节 | doing | 1.9 h | 0 h | 1.9 h | 39.1 h | 41 h | 39.1 h |  |
| [T1262](tasks/T1262-dat001-behind-table.md) | check：可变长表的字节改由后面项目显示时误报未使用 | 卡住 | 1.9 h | 0 h | 1.9 h | 39.1 h | 41 h | 39.1 h |  |
| [T1314](tasks/T1314-yes-rows-without-a-test.md) | 用例表写着已测、其实没有测试的行 | doing | 0.8 h | 0 h | 0.8 h | 40.3 h | 41 h | 40.3 h |  |
| [T1285](tasks/T1285-graph-read-file-flags-128.md) | 流程图：标志 128 的 CBL_READ_FILE 被当成写了缓冲区 | 卡住 | 0.6 h | 0 h | 0.6 h | 40.4 h | 41 h | 40.4 h |  |
| [T1156](tasks/T1156-shared-storage-rest.md) | 根源：重叠判断统一（其余步骤） | merge-queue | 0 h | 0 h | 0 h | 41 h | 41 h | 41 h |  |
| [T1265](tasks/T1265-mf-which-programs-loaded.md) | Micro Focus：多文件时调用到错误的程序 | 待合并 | 0 h | 0 h | 0 h | 41 h | 41 h | 41 h |  |
| [T1276](tasks/T1276-mf-redefinition-defaultbyte.md) | Micro Focus：较长的重定义尾部填成 X"00" 而不是空格 | merge-queue | 0 h | 0 h | 0 h | 41 h | 41 h | 41 h |  |
| [T1277](tasks/T1277-procobol-level49-justified.md) | Pro*COBOL：level 49 的 VARCHAR 文本带 JUSTIFIED 被误拒 | merge-queue | 0 h | 0 h | 0 h | 41 h | 41 h | 41 h |  |
| [T1278](tasks/T1278-mf-uca037-urr048.md) | Micro Focus：带原型的 CALL 检查；同进程记录锁关闭时的状态 | 待合并 | 0 h | 0 h | 0 h | 41 h | 41 h | 41 h |  |
| [T1291](tasks/T1291-t1251-java-sign-display.md) | Java：URR070 带符号 DISPLAY 符号在前 | 待合并 | 0 h | 0 h | 0 h | 41 h | 41 h | 41 h |  |
| [T1310](tasks/T1310-mf-oo-file-panic.md) | MF 面向对象：方法使用 OBJECT 段里的文件时崩溃 | 待合并 | 0 h | 0 h | 0 h | 41 h | 41 h | 41 h |  |
| [T1318](tasks/T1318-java-file-name-trailing.md) | Java：文件名末尾的空格和空字符没去掉 | merge-queue | 0 h | 0 h | 0 h | 41 h | 41 h | 41 h |  |
| [T1334](tasks/T1334-java-random-other-seeds.md) | Java：换随机数后发现的两处结果不同 | 待合并 | 0 h | 0 h | 0 h | 41 h | 41 h | 41 h |  |
| [T1336](tasks/T1336-java-read-cut-off-last-record.md) | Java：读到被截断的最后一条记录时报错退出 | 待合并 | 0 h | 0 h | 0 h | 41 h | 41 h | 41 h |  |
| [T1385](tasks/T1385-java-varying-after-by-expression.md) | Java：PERFORM VARYING 的 AFTER 步长算错，死循环 | 待合并 | 0 h | 0 h | 0 h | 41 h | 41 h | 41 h |  |
| [T1386](tasks/T1386-precheck-case-ids-of-other-tables.md) | 工具：precheck 把用例编号发给没有它们的表，误报红 | 待合并 | 0 h | 0 h | 0 h | 41 h | 41 h | 41 h |  |
