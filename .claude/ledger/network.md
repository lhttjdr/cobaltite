# AOV 和 AOE（2026-12-30 17:10）

由 `rebuild-board.js` 从任务文件生成，不要手改。范围：未完成的高优先级任务，以及它们等待的任务。

- **关键路径：** 日立执行规则（1.1 h） → 日立执行规则：其余 10 片（17 h），共 **18.1 h**。
- 未完成 74 个，剩余估计 226.7 h；有先后关系的 43 个，独立的 31 个。
- 工时是估计值，进度 100% 而在审查或修改中的任务按 0 计。时间按「谁都不用等机器和人手」计算，所以是最短时间。

## AOV

![AOV](network-aov.svg)

## AOE

![AOE](network-aoe.svg)

## 有先后关系的任务

| 任务 | 名称 | 状态 | 剩余 | 最早开始 | 最早完成 | 最迟开始 | 最迟完成 | 余量 | 等待 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| [T0614](tasks/T0614-hitachi-execution-rules.md) | 日立执行规则 | 卡住 | 1.1 h | 0 h | 1.1 h | 0 h | 1.1 h | **0** |  |
| [T1181](tasks/T1181-hitachi-rest.md) | 日立执行规则：其余 10 片 | open | 17 h | 1.1 h | 18.1 h | 1.1 h | 18.1 h | **0** | T0614 |
| [T1143](tasks/T1143-mf-function-id-forms.md) | MF 自定义函数：其余写法 | 卡住 | 1.5 h | 0 h | 1.5 h | 2.6 h | 4.1 h | 2.6 h |  |
| [T1201](tasks/T1201-mf-function-forms-rest.md) | Micro Focus 用户函数写法：其余 10 片 | open | 14 h | 1.5 h | 15.5 h | 4.1 h | 18.1 h | 2.6 h | T1143 |
| [T1200](tasks/T1200-mf-functions-rest.md) | Micro Focus 用户函数：其余 9 片 | open | 14 h | 0.3 h | 14.3 h | 4.1 h | 18.1 h | 3.8 h | T1142 |
| [T1142](tasks/T1142-mf-function-id-order.md) | MF 自定义函数：求值顺序 | 卡住 | 0.3 h | 0 h | 0.3 h | 3.8 h | 4.1 h | 3.8 h |  |
| [T1203](tasks/T1203-mf-contained-returning.md) | Micro Focus：内含程序带 RETURNING 被拒绝 | 进行中 | 1.8 h | 0 h | 1.8 h | 6.9 h | 8.6 h | 6.9 h |  |
| [T1202](tasks/T1202-mf-any-length-rest.md) | Micro Focus ANY LENGTH：其余 7 片 | open | 9.5 h | 1.8 h | 11.3 h | 8.6 h | 18.1 h | 6.9 h | T1145, T1203 |
| [T0048](tasks/T0048-ibm-record-area-rest.md) | IBM: rest of the record area through pointers, and after a failed READ | 卡住 | 0.3 h | 0 h | 0.3 h | 6.9 h | 7.2 h | 6.9 h |  |
| [T1145](tasks/T1145-mf-any-length.md) | MF：ANY LENGTH | waiting | 1.4 h | 0.3 h | 1.7 h | 7.2 h | 8.6 h | 6.9 h | T0048 |
| [T1047](tasks/T1047-mf-user-functions-b.md) | MF 自定义函数：递归与 Java | 未开始 | 5 h | 0 h | 5 h | 8.1 h | 13.1 h | 8.1 h |  |
| [T1048](tasks/T1048-mf-user-functions-c.md) | MF 自定义函数：原型与 REPOSITORY | 未开始 | 5 h | 5 h | 10 h | 13.1 h | 18.1 h | 8.1 h | T1047 |
| [T1149](tasks/T1149-mf-case-graph-lint.md) | MF CASE：检查与数据流用同一规则 | 待合并 | 0 h | 0 h | 0 h | 9.6 h | 9.6 h | 9.6 h |  |
| [T1223](tasks/T1223-points-calls.md) | Micro Focus CASE：不加引号的程序名按原样保留；库例程读文件 | open | 2.5 h | 0 h | 2.5 h | 9.6 h | 12.1 h | 9.6 h | T1149 |
| [T1150](tasks/T1150-mf-case-default-by-level.md) | MF CASE：按级别与平台的默认值 | 未开始 | 3 h | 2.5 h | 5.5 h | 12.1 h | 15.1 h | 9.6 h | T1149, T1223 |
| [T1195](tasks/T1195-mf-set-between.md) | Micro Focus：语句之间的 $SET 被拒绝 | open | 3 h | 5.5 h | 8.5 h | 15.1 h | 18.1 h | 9.6 h | T1149, T1150 |
| [T0375](tasks/T0375-ub-run-accessors.md) | UB: RunRules fields behind accessors that ask the resolver; remove SELDOM_NEEDED | 未开始 | 8 h | 0 h | 8 h | 9.9 h | 17.9 h | 9.9 h |  |
| [T0377](tasks/T0377-ub-assumed-rules-refused.md) | UB: the 14 open/assumed run rules refused by default, tests and harnesses get explicit overrides | 审查或修改 | 0.2 h | 8 h | 8.2 h | 17.9 h | 18.1 h | 9.9 h | T0375 |
| [T1251](tasks/T1251-hitachi-run-slices-7-13.md) | 日立执行规则：其余提交（7–13） | open | 7 h | 1.1 h | 8.1 h | 11.1 h | 18.1 h | 10 h | T0614 |
| [T1184](tasks/T1184-kept-address-read.md) | IBM：READ 后保留地址里的未定义字节 | open | 2 h | 0.3 h | 2.3 h | 12.6 h | 14.6 h | 12.3 h | T0048 |
| [T1186](tasks/T1186-area-after-failed-read.md) | READ 失败后使用记录区 | open | 3.5 h | 2.3 h | 5.8 h | 14.6 h | 18.1 h | 12.3 h | T1184, T1197 |
| [T1197](tasks/T1197-mf-screen-keys.md) | Micro Focus 屏幕：按键后输入落到别处 | 审查或修改 | 0.6 h | 0 h | 0.6 h | 12.5 h | 13.1 h | 12.5 h |  |
| [T1198](tasks/T1198-mf-screen-places.md) | Micro Focus 屏幕：越界字段停止、光标、$SET RM/XOPEN | open | 5 h | 0.6 h | 5.6 h | 13.1 h | 18.1 h | 12.5 h | T1197 |
| [T1236](tasks/T1236-case-items-search.md) | Micro Focus CASE：变量里的程序名与查找命令 | open | 3 h | 2.5 h | 5.5 h | 15.1 h | 18.1 h | 12.6 h | T1149, T1223 |
| [T1185](tasks/T1185-short-record-one-length.md) | IBM：定长记录读短时，剩余字节未定义 | open | 1.5 h | 2.3 h | 3.8 h | 16.6 h | 18.1 h | 14.3 h | T1184 |
| [T1141](tasks/T1141-lengths-of-mq-dli-opentp1.md) | DL/I：只检查实际用到的字节 | 待合并 | 0 h | 0 h | 0 h | 14.6 h | 14.6 h | 14.6 h |  |
| [T1207](tasks/T1207-mqi-known-bytes.md) | MQ：只检查实际用到的字节 | open | 3.5 h | 0 h | 3.5 h | 14.6 h | 18.1 h | 14.6 h | T1141 |
| [T0948](tasks/T0948-ibm-read-into-types.md) | IBM READ INTO 的类型转换 | 卡住 | 0.5 h | 0 h | 0.5 h | 15.7 h | 16.1 h | 15.7 h |  |
| [T1254](tasks/T1254-write-from-as-move.md) | Micro Focus：WRITE FROM 与普通 MOVE 不一致 | open | 2 h | 0.5 h | 2.5 h | 16.1 h | 18.1 h | 15.7 h | T0948 |
| [T1228](tasks/T1228-marks-lost.md) | 未定义字节的标记丢失：CANCEL 后、RETURNING 后 | open | 2 h | 0.3 h | 2.3 h | 16.1 h | 18.1 h | 15.8 h | T0048 |
| [T1232](tasks/T1232-java-call-reach.md) | Java：CALL 只用到的字节（IBM 短记录） | open | 2 h | 0.3 h | 2.3 h | 16.1 h | 18.1 h | 15.8 h | T0048 |
| [T0739](tasks/T0739-openesql-odbc-rest.md) | ODBC 其余写法 | 待合并 | 0 h | 0 h | 0 h | 15.9 h | 15.9 h | 15.9 h |  |
| [T1212](tasks/T1212-openesql-using-subscript.md) | OpenESQL：EXECUTE USING 丢掉下标，用错数据 | 审查或修改 | 0.2 h | 0 h | 0.2 h | 15.9 h | 16.1 h | 15.9 h | T0739 |
| [T1250](tasks/T1250-sqlda-byte-order.md) | OpenESQL：SQLDA 整数项字节序错误 | open | 2 h | 0.2 h | 2.2 h | 16.1 h | 18.1 h | 15.9 h | T1212 |
| [T1196](tasks/T1196-check-lint-false.md) | check/lint：合法程序被误报 | 待合并 | 0 h | 0 h | 0 h | 16 h | 16 h | 16 h |  |
| [T1242](tasks/T1242-modifier-in-subscript.md) | 下标里的部分引用被当成字段本身的：另外 15 处 | 进行中 | 2.1 h | 0 h | 2.1 h | 16 h | 18.1 h | 16 h | T1196 |
| [T1230](tasks/T1230-return-into-short.md) | IBM：SORT 后 RETURN INTO 短记录用了未定义字节 | open | 1.5 h | 0.5 h | 2 h | 16.6 h | 18.1 h | 16.2 h | T0948 |
| [T1226](tasks/T1226-into-justified.md) | READ INTO：组项目送入 JUSTIFIED 字段对齐方向错 | open | 1 h | 0.5 h | 1.5 h | 17.1 h | 18.1 h | 16.7 h | T0948 |
| [T1189](tasks/T1189-coverage-search-all.md) | 覆盖率：SEARCH ALL 被误拒，重复 COPY 统计不对 | 待合并 | 0 h | 0 h | 0 h | 17.4 h | 17.4 h | 17.4 h |  |
| [T1221](tasks/T1221-jacoco-honest.md) | JaCoCo 覆盖率：已执行的分支、段落被报成未执行 | 卡住 | 0.8 h | 0 h | 0.8 h | 17.4 h | 18.1 h | 17.4 h | T1189 |
| [T0702](tasks/T0702-other-dialects-two-runs.md) | Other dialects - two cobaltite runs that update one relative or indexed file lose updates silently | 卡住 | 0.5 h | 0 h | 0.5 h | 17.4 h | 17.9 h | 17.4 h |  |
| [T1209](tasks/T1209-two-selects-one-file.md) | 同一程序用两个 SELECT 打开同一索引文件丢更新 | 卡住 | 0.2 h | 0.5 h | 0.7 h | 17.9 h | 18.1 h | 17.4 h | T0702 |
| [T1211](tasks/T1211-coverage-graph-ids.md) | 覆盖率与流程图：SEARCH AT END 的语句编号不一致 | 待合并 | 0 h | 0 h | 0 h | 18.1 h | 18.1 h | 18.1 h | T1189 |

## 独立的任务

| 任务 | 名称 | 状态 | 剩余 | 最早开始 | 最早完成 | 最迟开始 | 最迟完成 | 余量 | 等待 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| [T0466](tasks/T0466-cobol2002-national.md) | COBOL2002 national space, EUC PIC N, DYNAMIC LENGTH execution | 未开始 | 10 h | 0 h | 10 h | 8.1 h | 18.1 h | 8.1 h |  |
| [T1134](tasks/T1134-mf-chain.md) | MF：CHAIN 语句 | 未开始 | 8 h | 0 h | 8 h | 10.1 h | 18.1 h | 10.1 h |  |
| [T0504](tasks/T0504-mf-file-mapping-points.md) | 文件名映射 | 未开始 | 7 h | 0 h | 7 h | 11.1 h | 18.1 h | 11.1 h |  |
| [T1146](tasks/T1146-mf-external-floating-point.md) | MF：外部浮点数据 | 未开始 | 6 h | 0 h | 6 h | 12.1 h | 18.1 h | 12.1 h |  |
| [T1156](tasks/T1156-shared-storage-rest.md) | 根源：重叠判断统一（其余步骤） | 未开始 | 6 h | 0 h | 6 h | 12.1 h | 18.1 h | 12.1 h |  |
| [T1187](tasks/T1187-graph-more-reads.md) | 数据流图：表移动、RETURNING、SORT 等漏读写 | open | 6 h | 0 h | 6 h | 12.1 h | 18.1 h | 12.1 h |  |
| [T0874](tasks/T0874-docs-reorganised.md) | 文档整理 | 未开始 | 5 h | 0 h | 5 h | 13.1 h | 18.1 h | 13.1 h |  |
| [T1139](tasks/T1139-storage-given-away.md) | 分析：交出去的存储跟踪到底 | 未开始 | 5 h | 0 h | 5 h | 13.1 h | 18.1 h | 13.1 h |  |
| [T1188](tasks/T1188-java-string-turn.md) | Java：STRING/UNSTRING 过早取用操作数而误停 | open | 5 h | 0 h | 5 h | 13.1 h | 18.1 h | 13.1 h |  |
| [T0955](tasks/T0955-points-settled-by-examples.md) | 示例定论的 SQL 未定点 | 未开始 | 4 h | 0 h | 4 h | 14.1 h | 18.1 h | 14.1 h |  |
| [T1135](tasks/T1135-java-linkage-with-address.md) | Java：被调用程序中的地址项 | 未开始 | 4 h | 0 h | 4 h | 14.1 h | 18.1 h | 14.1 h |  |
| [T1144](tasks/T1144-mf-function-id-conditions-receivers.md) | MF 自定义函数：条件与接收方下标 | 未开始 | 4 h | 0 h | 4 h | 14.1 h | 18.1 h | 14.1 h |  |
| [T1155](tasks/T1155-mf-points-with-reach.md) | 影响面大的未定点 | 未开始 | 4 h | 0 h | 4 h | 14.1 h | 18.1 h | 14.1 h |  |
| [T1193](tasks/T1193-mf-five-forms.md) | Micro Focus：5 种合法写法被拒绝 | open | 4 h | 0 h | 4 h | 14.1 h | 18.1 h | 14.1 h |  |
| [T1152](tasks/T1152-mf-exec-text-name.md) | MF：EXEC 文本名 | 未开始 | 3 h | 0 h | 3 h | 15.1 h | 18.1 h | 15.1 h |  |
| [T1190](tasks/T1190-procobol-host-entry.md) | Pro*COBOL：宿主变量条目里 REPLACE、JUSTIFIED 误收 | open | 3 h | 0 h | 3 h | 15.1 h | 18.1 h | 15.1 h |  |
| [T1140](tasks/T1140-set-address-of-redefining-item.md) | SET ADDRESS OF 带 REDEFINES 的项 | 未开始 | 2 h | 0 h | 2 h | 16.1 h | 18.1 h | 16.1 h |  |
| [T1178](tasks/T1178-check-mistake-in-copied-entry.md) | check：COPY 进来的条目写错只报“不确定” | open | 2 h | 0 h | 2 h | 16.1 h | 18.1 h | 16.1 h |  |
| [T1191](tasks/T1191-index-contained-scope.md) | 索引：把够不到的内含程序记成已知调用 | open | 2 h | 0 h | 2 h | 16.1 h | 18.1 h | 16.1 h |  |
| [T1194](tasks/T1194-procobol-null-plsql.md) | Pro*COBOL：块只读的 NULL 变量被填空格 | open | 2 h | 0 h | 2 h | 16.1 h | 18.1 h | 16.1 h |  |
| [T1125](tasks/T1125-root-java-checks.md) | 根源：Java 的检查靠手写重复 | 进行中 | 1.4 h | 0 h | 1.4 h | 16.7 h | 18.1 h | 16.7 h |  |
| [T1213](tasks/T1213-debug-lines-analysis.md) | check/lint/流程图：WITH DEBUGGING MODE 时调试行被当注释 | 进行中 | 1.4 h | 0 h | 1.4 h | 16.7 h | 18.1 h | 16.7 h |  |
| [T1217](tasks/T1217-mf-advancing-lf.md) | Micro Focus：顺序文件混用 WRITE 时多写一个换行字节 | 进行中 | 1.4 h | 0 h | 1.4 h | 16.7 h | 18.1 h | 16.7 h |  |
| [T1227](tasks/T1227-return-code-mixed-dialects.md) | GC 程序调用 IBM 程序时 run 崩溃 | open | 1 h | 0 h | 1 h | 17.1 h | 18.1 h | 17.1 h |  |
| [T0683](tasks/T0683-mf-cblproto-cpy.md) | cblproto.cpy | 未开始 | 0.5 h | 0 h | 0.5 h | 17.6 h | 18.1 h | 17.6 h |  |
| [T1205](tasks/T1205-mf-display-signs.md) | Micro Focus：DISPLAY 带符号 COMP-3 等被拒绝 | 卡住 | 0.2 h | 0 h | 0.2 h | 17.9 h | 18.1 h | 17.9 h |  |
| [T0931](tasks/T0931-pool-shared-builds.md) | 机器池：减少重复编译 | 进行中 | 0.2 h | 0 h | 0.2 h | 17.9 h | 18.1 h | 17.9 h |  |
| [T1192](tasks/T1192-passwords-sqlserver-db2.md) | SQL Server/Db2 语句里的密码会显示出来 | 进行中 | 0.1 h | 0 h | 0.1 h | 18 h | 18.1 h | 18 h |  |
| [T1158](tasks/T1158-mf-forbidden-data-2.md) | MF 手册禁止的数据写法：其余步骤 | 待合并 | 0 h | 0 h | 0 h | 18.1 h | 18.1 h | 18.1 h |  |
| [T1160](tasks/T1160-program-pointer-defects.md) | 程序指针：Java 找错同名程序、库例程地址不报 | 待合并 | 0 h | 0 h | 0 h | 18.1 h | 18.1 h | 18.1 h |  |
| [T1215](tasks/T1215-java-returning-before-call.md) | Java：RETURNING 目标无地址时先跑了子程序才停 | 审查或修改 | 0 h | 0 h | 0 h | 18.1 h | 18.1 h | 18.1 h |  |
