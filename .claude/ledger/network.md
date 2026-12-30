# AOV 和 AOE（2026-12-30 14:30）

由 `rebuild-board.js` 从任务文件生成，不要手改。范围：未完成的高优先级任务，以及它们等待的任务。

- **关键路径：** 日立执行规则（6 h） → 日立执行规则：其余 10 片（17 h），共 **23 h**。
- 未完成 77 个，剩余估计 246 h；有先后关系的 48 个，独立的 29 个。
- 工时是估计值，进度 100% 而在审查或修改中的任务按 0 计。时间按「谁都不用等机器和人手」计算，所以是最短时间。

## AOV

![AOV](network-aov.svg)

## AOE

![AOE](network-aoe.svg)

## 有先后关系的任务

| 任务 | 名称 | 状态 | 剩余 | 最早开始 | 最早完成 | 最迟开始 | 最迟完成 | 余量 | 等待 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| [T0614](tasks/T0614-hitachi-execution-rules.md) | 日立执行规则 | 进行中 | 6 h | 0 h | 6 h | 0 h | 6 h | **0** |  |
| [T1181](tasks/T1181-hitachi-rest.md) | 日立执行规则：其余 10 片 | open | 17 h | 6 h | 23 h | 6 h | 23 h | **0** | T0614 |
| [T1201](tasks/T1201-mf-function-forms-rest.md) | Micro Focus 用户函数写法：其余 10 片 | open | 14 h | 3.6 h | 17.6 h | 9 h | 23 h | 5.4 h | T1143 |
| [T1143](tasks/T1143-mf-function-id-forms.md) | MF 自定义函数：其余写法 | 进行中 | 3.6 h | 0 h | 3.6 h | 5.4 h | 9 h | 5.4 h |  |
| [T1142](tasks/T1142-mf-function-id-order.md) | MF 自定义函数：求值顺序 | 进行中 | 1.2 h | 0 h | 1.2 h | 7.8 h | 9 h | 7.8 h |  |
| [T1200](tasks/T1200-mf-functions-rest.md) | Micro Focus 用户函数：其余 9 片 | open | 14 h | 1.2 h | 15.2 h | 9 h | 23 h | 7.8 h | T1142 |
| [T0048](tasks/T0048-ibm-record-area-rest.md) | IBM: rest of the record area through pointers, and after a failed READ | 进行中 | 2 h | 0 h | 2 h | 10.1 h | 12.1 h | 10.1 h |  |
| [T1145](tasks/T1145-mf-any-length.md) | MF：ANY LENGTH | waiting | 1.4 h | 2 h | 3.4 h | 12.1 h | 13.5 h | 10.1 h | T0048 |
| [T1202](tasks/T1202-mf-any-length-rest.md) | Micro Focus ANY LENGTH：其余 7 片 | open | 9.5 h | 3.4 h | 12.9 h | 13.5 h | 23 h | 10.1 h | T1145, T1203 |
| [T1203](tasks/T1203-mf-contained-returning.md) | Micro Focus：内含程序带 RETURNING 被拒绝 | open | 2 h | 0 h | 2 h | 11.5 h | 13.5 h | 11.5 h |  |
| [T1047](tasks/T1047-mf-user-functions-b.md) | MF 自定义函数：递归与 Java | 未开始 | 5 h | 0 h | 5 h | 13 h | 18 h | 13 h |  |
| [T1048](tasks/T1048-mf-user-functions-c.md) | MF 自定义函数：原型与 REPOSITORY | 未开始 | 5 h | 5 h | 10 h | 18 h | 23 h | 13 h | T1047 |
| [T1149](tasks/T1149-mf-case-graph-lint.md) | MF CASE：检查与数据流用同一规则 | 待合并 | 0 h | 0 h | 0 h | 14.5 h | 14.5 h | 14.5 h |  |
| [T1223](tasks/T1223-points-calls.md) | Micro Focus CASE：不加引号的程序名按原样保留；库例程读文件 | open | 2.5 h | 0 h | 2.5 h | 14.5 h | 17 h | 14.5 h | T1149 |
| [T1150](tasks/T1150-mf-case-default-by-level.md) | MF CASE：按级别与平台的默认值 | 未开始 | 3 h | 2.5 h | 5.5 h | 17 h | 20 h | 14.5 h | T1149, T1223 |
| [T1195](tasks/T1195-mf-set-between.md) | Micro Focus：语句之间的 $SET 被拒绝 | open | 3 h | 5.5 h | 8.5 h | 20 h | 23 h | 14.5 h | T1149, T1150 |
| [T0375](tasks/T0375-ub-run-accessors.md) | UB: RunRules fields behind accessors that ask the resolver; remove SELDOM_NEEDED | 未开始 | 8 h | 0 h | 8 h | 14.8 h | 22.8 h | 14.8 h |  |
| [T0377](tasks/T0377-ub-assumed-rules-refused.md) | UB: the 14 open/assumed run rules refused by default, tests and harnesses get explicit overrides | 审查或修改 | 0.2 h | 8 h | 8.2 h | 22.8 h | 23 h | 14.8 h | T0375 |
| [T1184](tasks/T1184-kept-address-read.md) | IBM：READ 后保留地址里的未定义字节 | open | 2 h | 2 h | 4 h | 17.5 h | 19.5 h | 15.5 h | T0048 |
| [T1186](tasks/T1186-area-after-failed-read.md) | READ 失败后使用记录区 | open | 3.5 h | 4 h | 7.5 h | 19.5 h | 23 h | 15.5 h | T1184, T1197 |
| [T1197](tasks/T1197-mf-screen-keys.md) | Micro Focus 屏幕：按键后输入落到别处 | 进行中 | 2.3 h | 0 h | 2.3 h | 15.8 h | 18 h | 15.8 h |  |
| [T1198](tasks/T1198-mf-screen-places.md) | Micro Focus 屏幕：越界字段停止、光标、$SET RM/XOPEN | open | 5 h | 2.3 h | 7.3 h | 18 h | 23 h | 15.8 h | T1197 |
| [T1127](tasks/T1127-root-same-storage.md) | 根源：重叠判断分散在 8 处 | 待合并 | 0 h | 0 h | 0 h | 17 h | 17 h | 17 h |  |
| [T1156](tasks/T1156-shared-storage-rest.md) | 根源：重叠判断统一（其余步骤） | 未开始 | 6 h | 0 h | 6 h | 17 h | 23 h | 17 h | T1127 |
| [T0702](tasks/T0702-other-dialects-two-runs.md) | Other dialects - two cobaltite runs that update one relative or indexed file lose updates silently | 进行中 | 3.5 h | 0 h | 3.5 h | 17.5 h | 21 h | 17.5 h |  |
| [T1236](tasks/T1236-case-items-search.md) | Micro Focus CASE：变量里的程序名与查找命令 | open | 3 h | 2.5 h | 5.5 h | 20 h | 23 h | 17.5 h | T1149, T1223 |
| [T1209](tasks/T1209-two-selects-one-file.md) | 同一程序用两个 SELECT 打开同一索引文件丢更新 | 进行中 | 2 h | 3.5 h | 5.5 h | 21 h | 23 h | 17.5 h | T0702 |
| [T1185](tasks/T1185-short-record-one-length.md) | IBM：定长记录读短时，剩余字节未定义 | open | 1.5 h | 4 h | 5.5 h | 21.5 h | 23 h | 17.5 h | T1184 |
| [T1188](tasks/T1188-java-string-turn.md) | Java：STRING/UNSTRING 过早取用操作数而误停 | open | 5 h | 0 h | 5 h | 18 h | 23 h | 18 h | T1127 |
| [T1141](tasks/T1141-lengths-of-mq-dli-opentp1.md) | DL/I：只检查实际用到的字节 | 审查或修改 | 0.5 h | 0 h | 0.5 h | 19 h | 19.5 h | 19 h |  |
| [T1207](tasks/T1207-mqi-known-bytes.md) | MQ：只检查实际用到的字节 | open | 3.5 h | 0.5 h | 4 h | 19.5 h | 23 h | 19 h | T1141 |
| [T1228](tasks/T1228-marks-lost.md) | 未定义字节的标记丢失：CANCEL 后、RETURNING 后 | open | 2 h | 2 h | 4 h | 21 h | 23 h | 19 h | T0048 |
| [T1232](tasks/T1232-java-call-reach.md) | Java：CALL 只用到的字节（IBM 短记录） | open | 2 h | 2 h | 4 h | 21 h | 23 h | 19 h | T0048 |
| [T0948](tasks/T0948-ibm-read-into-types.md) | IBM READ INTO 的类型转换 | 进行中 | 2.1 h | 0 h | 2.1 h | 19.4 h | 21.5 h | 19.4 h |  |
| [T1230](tasks/T1230-return-into-short.md) | IBM：SORT 后 RETURN INTO 短记录用了未定义字节 | open | 1.5 h | 2.1 h | 3.6 h | 21.5 h | 23 h | 19.4 h | T0948 |
| [T1226](tasks/T1226-into-justified.md) | READ INTO：组项目送入 JUSTIFIED 字段对齐方向错 | open | 1 h | 2.1 h | 3.1 h | 22 h | 23 h | 19.9 h | T0948 |
| [T1175](tasks/T1175-procobol-exec-sql-in-replacing.md) | Pro*COBOL：REPLACING 文本里的 EXEC SQL 未报错 | 待合并 | 0 h | 0 h | 0 h | 20 h | 20 h | 20 h |  |
| [T1176](tasks/T1176-exec-sql-lob-copy.md) | Pro*COBOL：EXEC SQL LOB COPY 被误当成 COPY | 待合并 | 0 h | 0 h | 0 h | 20 h | 20 h | 20 h | T1175 |
| [T1190](tasks/T1190-procobol-host-entry.md) | Pro*COBOL：宿主变量条目里 REPLACE、JUSTIFIED 误收 | open | 3 h | 0 h | 3 h | 20 h | 23 h | 20 h | T1176 |
| [T1189](tasks/T1189-coverage-search-all.md) | 覆盖率：SEARCH ALL 被误拒，重复 COPY 统计不对 | 审查或修改 | 0.1 h | 0 h | 0.1 h | 20.5 h | 20.6 h | 20.5 h |  |
| [T1221](tasks/T1221-jacoco-honest.md) | JaCoCo 覆盖率：已执行的分支、段落被报成未执行 | 进行中 | 2.4 h | 0.1 h | 2.5 h | 20.6 h | 23 h | 20.5 h | T1189 |
| [T0739](tasks/T0739-openesql-odbc-rest.md) | ODBC 其余写法 | 进行中 | 0.4 h | 0 h | 0.4 h | 20.6 h | 21 h | 20.6 h |  |
| [T1212](tasks/T1212-openesql-using-subscript.md) | OpenESQL：EXECUTE USING 丢掉下标，用错数据 | 进行中 | 2 h | 0.4 h | 2.4 h | 21 h | 23 h | 20.6 h | T0739 |
| [T1196](tasks/T1196-check-lint-false.md) | check/lint：合法程序被误报 | 审查或修改 | 0.1 h | 0 h | 0.1 h | 20.9 h | 21 h | 20.9 h |  |
| [T1242](tasks/T1242-modifier-in-subscript.md) | 下标里的部分引用被当成字段本身的：另外 15 处 | open | 2 h | 0.1 h | 2.1 h | 21 h | 23 h | 20.9 h | T1196 |
| [T1171](tasks/T1171-check-of-fragment-copybooks.md) | check：只有半条描述的 COPY 文件报错 | 待合并 | 0 h | 0 h | 0 h | 21 h | 21 h | 21 h |  |
| [T1178](tasks/T1178-check-mistake-in-copied-entry.md) | check：COPY 进来的条目写错只报“不确定” | open | 2 h | 0 h | 2 h | 21 h | 23 h | 21 h | T1171 |
| [T1211](tasks/T1211-coverage-graph-ids.md) | 覆盖率与流程图：SEARCH AT END 的语句编号不一致 | 审查或修改 | 0.1 h | 0.1 h | 0.2 h | 22.9 h | 23 h | 22.8 h | T1189 |

## 独立的任务

| 任务 | 名称 | 状态 | 剩余 | 最早开始 | 最早完成 | 最迟开始 | 最迟完成 | 余量 | 等待 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| [T0466](tasks/T0466-cobol2002-national.md) | COBOL2002 national space, EUC PIC N, DYNAMIC LENGTH execution | 未开始 | 10 h | 0 h | 10 h | 13 h | 23 h | 13 h |  |
| [T1134](tasks/T1134-mf-chain.md) | MF：CHAIN 语句 | 未开始 | 8 h | 0 h | 8 h | 15 h | 23 h | 15 h |  |
| [T0504](tasks/T0504-mf-file-mapping-points.md) | 文件名映射 | 未开始 | 7 h | 0 h | 7 h | 16 h | 23 h | 16 h |  |
| [T1125](tasks/T1125-root-java-checks.md) | 根源：Java 的检查靠手写重复 | 进行中 | 6.3 h | 0 h | 6.3 h | 16.7 h | 23 h | 16.7 h |  |
| [T1146](tasks/T1146-mf-external-floating-point.md) | MF：外部浮点数据 | 未开始 | 6 h | 0 h | 6 h | 17 h | 23 h | 17 h |  |
| [T1187](tasks/T1187-graph-more-reads.md) | 数据流图：表移动、RETURNING、SORT 等漏读写 | open | 6 h | 0 h | 6 h | 17 h | 23 h | 17 h |  |
| [T0874](tasks/T0874-docs-reorganised.md) | 文档整理 | 未开始 | 5 h | 0 h | 5 h | 18 h | 23 h | 18 h |  |
| [T1139](tasks/T1139-storage-given-away.md) | 分析：交出去的存储跟踪到底 | 未开始 | 5 h | 0 h | 5 h | 18 h | 23 h | 18 h |  |
| [T0955](tasks/T0955-points-settled-by-examples.md) | 示例定论的 SQL 未定点 | 未开始 | 4 h | 0 h | 4 h | 19 h | 23 h | 19 h |  |
| [T1135](tasks/T1135-java-linkage-with-address.md) | Java：被调用程序中的地址项 | 未开始 | 4 h | 0 h | 4 h | 19 h | 23 h | 19 h |  |
| [T1144](tasks/T1144-mf-function-id-conditions-receivers.md) | MF 自定义函数：条件与接收方下标 | 未开始 | 4 h | 0 h | 4 h | 19 h | 23 h | 19 h |  |
| [T1155](tasks/T1155-mf-points-with-reach.md) | 影响面大的未定点 | 未开始 | 4 h | 0 h | 4 h | 19 h | 23 h | 19 h |  |
| [T1193](tasks/T1193-mf-five-forms.md) | Micro Focus：5 种合法写法被拒绝 | open | 4 h | 0 h | 4 h | 19 h | 23 h | 19 h |  |
| [T1152](tasks/T1152-mf-exec-text-name.md) | MF：EXEC 文本名 | 未开始 | 3 h | 0 h | 3 h | 20 h | 23 h | 20 h |  |
| [T1140](tasks/T1140-set-address-of-redefining-item.md) | SET ADDRESS OF 带 REDEFINES 的项 | 未开始 | 2 h | 0 h | 2 h | 21 h | 23 h | 21 h |  |
| [T1191](tasks/T1191-index-contained-scope.md) | 索引：把够不到的内含程序记成已知调用 | open | 2 h | 0 h | 2 h | 21 h | 23 h | 21 h |  |
| [T1194](tasks/T1194-procobol-null-plsql.md) | Pro*COBOL：块只读的 NULL 变量被填空格 | open | 2 h | 0 h | 2 h | 21 h | 23 h | 21 h |  |
| [T1213](tasks/T1213-debug-lines-analysis.md) | check/lint/流程图：WITH DEBUGGING MODE 时调试行被当注释 | 进行中 | 2 h | 0 h | 2 h | 21 h | 23 h | 21 h |  |
| [T1217](tasks/T1217-mf-advancing-lf.md) | Micro Focus：顺序文件混用 WRITE 时多写一个换行字节 | 进行中 | 2 h | 0 h | 2 h | 21 h | 23 h | 21 h |  |
| [T1205](tasks/T1205-mf-display-signs.md) | Micro Focus：DISPLAY 带符号 COMP-3 等被拒绝 | 进行中 | 1.9 h | 0 h | 1.9 h | 21.1 h | 23 h | 21.1 h |  |
| [T1227](tasks/T1227-return-code-mixed-dialects.md) | GC 程序调用 IBM 程序时 run 崩溃 | open | 1 h | 0 h | 1 h | 22 h | 23 h | 22 h |  |
| [T0683](tasks/T0683-mf-cblproto-cpy.md) | cblproto.cpy | 未开始 | 0.5 h | 0 h | 0.5 h | 22.5 h | 23 h | 22.5 h |  |
| [T0931](tasks/T0931-pool-shared-builds.md) | 机器池：减少重复编译 | 进行中 | 0.2 h | 0 h | 0.2 h | 22.8 h | 23 h | 22.8 h |  |
| [T1160](tasks/T1160-program-pointer-defects.md) | 程序指针：Java 找错同名程序、库例程地址不报 | 进行中 | 0.1 h | 0 h | 0.1 h | 22.9 h | 23 h | 22.9 h |  |
| [T1215](tasks/T1215-java-returning-before-call.md) | Java：RETURNING 目标无地址时先跑了子程序才停 | 进行中 | 0.1 h | 0 h | 0.1 h | 22.9 h | 23 h | 22.9 h |  |
| [T1123](tasks/T1123-root-graph-reads-writes.md) | 根源：流程图自带一份读写表 | 待合并 | 0 h | 0 h | 0 h | 23 h | 23 h | 23 h |  |
| [T1158](tasks/T1158-mf-forbidden-data-2.md) | MF 手册禁止的数据写法：其余步骤 | 待合并 | 0 h | 0 h | 0 h | 23 h | 23 h | 23 h |  |
| [T1177](tasks/T1177-tests-hollow-graph-and-selection.md) | 测试：图的比较是空的；选部分比对时误红 | 待合并 | 0 h | 0 h | 0 h | 23 h | 23 h | 23 h |  |
| [T1192](tasks/T1192-passwords-sqlserver-db2.md) | SQL Server/Db2 语句里的密码会显示出来 | 进行中 | 0 h | 0 h | 0 h | 23 h | 23 h | 23 h |  |
