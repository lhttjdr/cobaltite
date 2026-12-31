# AOV 和 AOE（2026-12-31 07:22）

由 `rebuild-board.js` 从任务文件生成，不要手改。范围：未完成的高优先级任务，以及它们等待的任务。

- **关键路径：** 日立执行规则：其余 10 片（17 h），共 **17 h**。
- 未完成 75 个，剩余估计 208.4 h；有先后关系的 38 个，独立的 37 个。
- 工时是估计值，进度 100% 而在审查或修改中的任务按 0 计。时间按「谁都不用等机器和人手」计算，所以是最短时间。

## AOV

![AOV](network-aov.svg)

## AOE

![AOE](network-aoe.svg)

## 有先后关系的任务

| 任务 | 名称 | 状态 | 剩余 | 最早开始 | 最早完成 | 最迟开始 | 最迟完成 | 余量 | 等待 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| [T1145](tasks/T1145-mf-any-length.md) | MF：ANY LENGTH | 进行中 | 1.4 h | 0 h | 1.4 h | 6.1 h | 7.5 h | 6.1 h |  |
| [T1202](tasks/T1202-mf-any-length-rest.md) | Micro Focus ANY LENGTH：其余 7 片 | open | 9.5 h | 1.4 h | 10.9 h | 7.5 h | 17 h | 6.1 h | T1145, T1203 |
| [T1203](tasks/T1203-mf-contained-returning.md) | Micro Focus：内含程序带 RETURNING 被拒绝 | 审查或修改 | 0.9 h | 0 h | 0.9 h | 6.6 h | 7.5 h | 6.6 h |  |
| [T1047](tasks/T1047-mf-user-functions-b.md) | MF 自定义函数：递归与 Java | 未开始 | 5 h | 0 h | 5 h | 7 h | 12 h | 7 h |  |
| [T1048](tasks/T1048-mf-user-functions-c.md) | MF 自定义函数：原型与 REPOSITORY | 未开始 | 5 h | 5 h | 10 h | 12 h | 17 h | 7 h | T1047 |
| [T1156](tasks/T1156-shared-storage-rest.md) | 根源：重叠判断统一（其余步骤） | 进行中 | 4.8 h | 0 h | 4.8 h | 7.7 h | 12.5 h | 7.7 h |  |
| [T1287](tasks/T1287-t1156-slice2a-shared-storage-rest.md) | 共享存储重叠判定：第 2a 片 | 进行中 | 4.5 h | 4.8 h | 9.3 h | 12.5 h | 17 h | 7.7 h | T1156 |
| [T1223](tasks/T1223-points-calls.md) | Micro Focus CASE：不加引号的程序名按原样保留；库例程读文件 | 审查或修改 | 1.1 h | 0 h | 1.1 h | 10.4 h | 11.5 h | 10.4 h |  |
| [T1150](tasks/T1150-mf-case-default-by-level.md) | MF CASE：按级别与平台的默认值 | 审查或修改 | 2.6 h | 1.1 h | 3.6 h | 11.5 h | 14 h | 10.4 h | T1223 |
| [T1195](tasks/T1195-mf-set-between.md) | Micro Focus：语句之间的 $SET 被拒绝 | 审查或修改 | 1 h | 3.6 h | 4.6 h | 14 h | 15 h | 10.4 h | T1150 |
| [T1282](tasks/T1282-mf-retrylock-by-statement.md) | Micro Focus：RETRYLOCK 按语句生效 | open | 2 h | 4.6 h | 6.6 h | 15 h | 17 h | 10.4 h | T1195 |
| [T1228](tasks/T1228-marks-lost.md) | 未定义字节的标记丢失：CANCEL 后、RETURNING 后 | open | 4 h | 0 h | 4 h | 10.5 h | 14.5 h | 10.5 h |  |
| [T1263](tasks/T1263-return-several-lengths.md) | SORT 文件多种记录长度时 RETURN 读到未定义字节 | open | 2.5 h | 4 h | 6.5 h | 14.5 h | 17 h | 10.5 h | T1228, T1230 |
| [T1184](tasks/T1184-kept-address-read.md) | IBM：READ 后保留地址里的未定义字节 | open | 2 h | 0 h | 2 h | 11.5 h | 13.5 h | 11.5 h |  |
| [T1186](tasks/T1186-area-after-failed-read.md) | READ 失败后使用记录区 | open | 3.5 h | 2 h | 5.5 h | 13.5 h | 17 h | 11.5 h | T1184 |
| [T1125](tasks/T1125-root-java-checks.md) | 根源：Java 的检查靠手写重复 | 进行中 | 1.4 h | 0 h | 1.4 h | 11.6 h | 13 h | 11.6 h |  |
| [T1273](tasks/T1273-record-area-undefined-bytes.md) | 短记录后面写出未赋值的字节，没有提示 | open | 4 h | 1.4 h | 5.4 h | 13 h | 17 h | 11.6 h | T1217, T1125 |
| [T1187](tasks/T1187-graph-more-reads.md) | 数据流图：表移动、RETURNING、SORT 等漏读写 | 审查或修改 | 0.2 h | 0 h | 0.2 h | 12.2 h | 12.5 h | 12.2 h |  |
| [T1268](tasks/T1268-graph-open-places.md) | 流程图：没分析到的位置一律标明未知 | 进行中 | 4.6 h | 0.2 h | 4.8 h | 12.5 h | 17 h | 12.2 h | T1187 |
| [T1254](tasks/T1254-write-from-as-move.md) | Micro Focus：WRITE FROM 与普通 MOVE 不一致 | 审查或修改 | 0.8 h | 0 h | 0.8 h | 12.3 h | 13 h | 12.3 h |  |
| [T1272](tasks/T1272-trunc-acu-implicit-moves.md) | Micro Focus：TRUNC"ACU"、HOST-NUMMOVE 对隐式传送不生效 | open | 4 h | 0.8 h | 4.8 h | 13 h | 17 h | 12.3 h | T1254 |
| [T1217](tasks/T1217-mf-advancing-lf.md) | Micro Focus：顺序文件混用 WRITE 时多写一个换行字节 | 审查或修改 | 0.6 h | 0 h | 0.6 h | 12.4 h | 13 h | 12.4 h |  |
| [T1265](tasks/T1265-mf-which-programs-loaded.md) | Micro Focus：多文件时调用到错误的程序 | open | 3 h | 1.1 h | 4.1 h | 14 h | 17 h | 13 h | T1223 |
| [T1185](tasks/T1185-short-record-one-length.md) | IBM：定长记录读短时，剩余字节未定义 | open | 1.5 h | 2 h | 3.5 h | 15.5 h | 17 h | 13.5 h | T1184 |
| [T1230](tasks/T1230-return-into-short.md) | IBM：SORT 后 RETURN INTO 短记录用了未定义字节 | 审查或修改 | 0 h | 0 h | 0 h | 14.5 h | 14.5 h | 14.5 h |  |
| [T1236](tasks/T1236-case-items-search.md) | Micro Focus CASE：变量里的程序名与查找命令 | 审查或修改 | 0.4 h | 1.1 h | 1.4 h | 15.6 h | 16 h | 14.6 h | T1223 |
| [T1285](tasks/T1285-graph-read-file-flags-128.md) | 流程图：标志 128 的 CBL_READ_FILE 被当成写了缓冲区 | open | 1 h | 1.4 h | 2.4 h | 16 h | 17 h | 14.6 h | T1269, T1236 |
| [T1262](tasks/T1262-dat001-behind-table.md) | check：可变长表的字节改由后面项目显示时误报未使用 | open | 1.5 h | 0.2 h | 1.7 h | 15.5 h | 17 h | 15.3 h | T1187 |
| [T1257](tasks/T1257-java-minus-zero-group.md) | Java：组的初值带负零时丢掉负号 | 审查或修改 | 0 h | 0 h | 0 h | 15.5 h | 15.5 h | 15.5 h |  |
| [T1276](tasks/T1276-mf-redefinition-defaultbyte.md) | Micro Focus：较长的重定义尾部填成 X"00" 而不是空格 | open | 1.5 h | 0 h | 1.5 h | 15.5 h | 17 h | 15.5 h | T1257 |
| [T1190](tasks/T1190-procobol-host-entry.md) | Pro*COBOL：宿主变量条目里 REPLACE、JUSTIFIED 误收 | 审查或修改 | 0 h | 0 h | 0 h | 15.5 h | 15.5 h | 15.5 h |  |
| [T1277](tasks/T1277-procobol-level49-justified.md) | Pro*COBOL：level 49 的 VARCHAR 文本带 JUSTIFIED 被误拒 | open | 1.5 h | 0 h | 1.5 h | 15.5 h | 17 h | 15.5 h | T1190 |
| [T1269](tasks/T1269-cbl-read-128-1024.md) | Micro Focus：CBL_READ_FILE 标志 128 后缓冲区；1024 拒绝的措辞 | 审查或修改 | 0.1 h | 0 h | 0.1 h | 15.9 h | 16 h | 15.9 h |  |
| [T1286](tasks/T1286-t1223-slice3-case-names.md) | MF CASE：程序名大小写余下部分 | 审查或修改 | 0 h | 1.1 h | 1.1 h | 17 h | 17 h | 16 h | T1223 |
| [T0702](tasks/T0702-other-dialects-two-runs.md) | Other dialects - two cobaltite runs that update one relative or indexed file lose updates silently | 卡住 | 0.5 h | 0 h | 0.5 h | 16.3 h | 16.8 h | 16.3 h |  |
| [T1209](tasks/T1209-two-selects-one-file.md) | 同一程序用两个 SELECT 打开同一索引文件丢更新 | 卡住 | 0.2 h | 0.5 h | 0.7 h | 16.8 h | 17 h | 16.3 h | T0702 |
| [T1271](tasks/T1271-graph-moved-tables.md) | 数据流图：表里项目位移后读写配对 | 审查或修改 | 0.5 h | 0.2 h | 0.7 h | 16.6 h | 17 h | 16.3 h | T1187 |
| [T1258](tasks/T1258-java-short-record-area.md) | Java：定长文件短记录补空格而非记录区内容 | 审查或修改 | 0 h | 0.6 h | 0.6 h | 17 h | 17 h | 16.4 h | T1217 |

## 独立的任务

| 任务 | 名称 | 状态 | 剩余 | 最早开始 | 最早完成 | 最迟开始 | 最迟完成 | 余量 | 等待 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| [T1181](tasks/T1181-hitachi-rest.md) | 日立执行规则：其余 10 片 | open | 17 h | 0 h | 17 h | 0 h | 17 h | **0** |  |
| [T1200](tasks/T1200-mf-functions-rest.md) | Micro Focus 用户函数：其余 9 片 | open | 14 h | 0 h | 14 h | 3 h | 17 h | 3 h |  |
| [T1201](tasks/T1201-mf-function-forms-rest.md) | Micro Focus 用户函数写法：其余 10 片 | open | 14 h | 0 h | 14 h | 3 h | 17 h | 3 h |  |
| [T0466](tasks/T0466-cobol2002-national.md) | COBOL2002 national space, EUC PIC N, DYNAMIC LENGTH execution | 未开始 | 10 h | 0 h | 10 h | 7 h | 17 h | 7 h |  |
| [T1134](tasks/T1134-mf-chain.md) | MF：CHAIN 语句 | 未开始 | 8 h | 0 h | 8 h | 9 h | 17 h | 9 h |  |
| [T0504](tasks/T0504-mf-file-mapping-points.md) | 文件名映射 | 未开始 | 7 h | 0 h | 7 h | 10 h | 17 h | 10 h |  |
| [T1251](tasks/T1251-hitachi-run-slices-7-13.md) | 日立执行规则：其余提交（7–13） | open | 7 h | 0 h | 7 h | 10 h | 17 h | 10 h |  |
| [T1146](tasks/T1146-mf-external-floating-point.md) | MF：外部浮点数据 | 未开始 | 6 h | 0 h | 6 h | 11 h | 17 h | 11 h |  |
| [T0874](tasks/T0874-docs-reorganised.md) | 文档整理 | 未开始 | 5 h | 0 h | 5 h | 12 h | 17 h | 12 h |  |
| [T1139](tasks/T1139-storage-given-away.md) | 分析：交出去的存储跟踪到底 | 未开始 | 5 h | 0 h | 5 h | 12 h | 17 h | 12 h |  |
| [T1198](tasks/T1198-mf-screen-places.md) | Micro Focus 屏幕：越界字段停止、光标、$SET RM/XOPEN | open | 5 h | 0 h | 5 h | 12 h | 17 h | 12 h |  |
| [T1135](tasks/T1135-java-linkage-with-address.md) | Java：被调用程序中的地址项 | 未开始 | 4 h | 0 h | 4 h | 13 h | 17 h | 13 h |  |
| [T1144](tasks/T1144-mf-function-id-conditions-receivers.md) | MF 自定义函数：条件与接收方下标 | 未开始 | 4 h | 0 h | 4 h | 13 h | 17 h | 13 h |  |
| [T1207](tasks/T1207-mqi-known-bytes.md) | MQ：只检查实际用到的字节 | open | 3.5 h | 0 h | 3.5 h | 13.5 h | 17 h | 13.5 h |  |
| [T0955](tasks/T0955-points-settled-by-examples.md) | 示例定论的 SQL 未定点 | 进行中 | 3.4 h | 0 h | 3.4 h | 13.6 h | 17 h | 13.6 h |  |
| [T1152](tasks/T1152-mf-exec-text-name.md) | MF：EXEC 文本名 | 未开始 | 3 h | 0 h | 3 h | 14 h | 17 h | 14 h |  |
| [T1278](tasks/T1278-mf-uca037-urr048.md) | Micro Focus：带原型的 CALL 检查；同进程记录锁关闭时的状态 | open | 3 h | 0 h | 3 h | 14 h | 17 h | 14 h |  |
| [T1140](tasks/T1140-set-address-of-redefining-item.md) | SET ADDRESS OF 带 REDEFINES 的项 | 未开始 | 2 h | 0 h | 2 h | 15 h | 17 h | 15 h |  |
| [T1178](tasks/T1178-check-mistake-in-copied-entry.md) | check：COPY 进来的条目写错只报“不确定” | open | 2 h | 0 h | 2 h | 15 h | 17 h | 15 h |  |
| [T1232](tasks/T1232-java-call-reach.md) | Java：CALL 只用到的字节（IBM 短记录） | open | 2 h | 0 h | 2 h | 15 h | 17 h | 15 h |  |
| [T1279](tasks/T1279-mf-exit-status-255.md) | Micro Focus：运行错误后的退出状态应为 255 | open | 2 h | 0 h | 2 h | 15 h | 17 h | 15 h |  |
| [T1280](tasks/T1280-mf-nobound-ssrange.md) | Micro Focus：NOBOUND 后写 SSRANGE，6.0 及以前应照常运行 | open | 1.5 h | 0 h | 1.5 h | 15.5 h | 17 h | 15.5 h |  |
| [T1242](tasks/T1242-modifier-in-subscript.md) | 下标里的部分引用被当成字段本身的：另外 15 处 | 审查或修改 | 0.9 h | 0 h | 0.9 h | 16.1 h | 17 h | 16.1 h |  |
| [T0683](tasks/T0683-mf-cblproto-cpy.md) | cblproto.cpy | 未开始 | 0.5 h | 0 h | 0.5 h | 16.5 h | 17 h | 16.5 h |  |
| [T1213](tasks/T1213-debug-lines-analysis.md) | check/lint/流程图：WITH DEBUGGING MODE 时调试行被当注释 | 进行中 | 0.5 h | 0 h | 0.5 h | 16.5 h | 17 h | 16.5 h |  |
| [T1193](tasks/T1193-mf-five-forms.md) | Micro Focus：5 种合法写法被拒绝 | 进行中 | 0.3 h | 0 h | 0.3 h | 16.7 h | 17 h | 16.7 h |  |
| [T1191](tasks/T1191-index-contained-scope.md) | 索引：把够不到的内含程序记成已知调用 | 审查或修改 | 0.2 h | 0 h | 0.2 h | 16.8 h | 17 h | 16.8 h |  |
| [T1227](tasks/T1227-return-code-mixed-dialects.md) | GC 程序调用 IBM 程序时 run 崩溃 | 进行中 | 0.2 h | 0 h | 0.2 h | 16.8 h | 17 h | 16.8 h |  |
| [T1188](tasks/T1188-java-string-turn.md) | Java：STRING/UNSTRING 过早取用操作数而误停 | 审查或修改 | 0.2 h | 0 h | 0.2 h | 16.8 h | 17 h | 16.8 h |  |
| [T1226](tasks/T1226-into-justified.md) | READ INTO：组项目送入 JUSTIFIED 字段对齐方向错 | 审查或修改 | 0.1 h | 0 h | 0.1 h | 16.9 h | 17 h | 16.9 h |  |
| [T1221](tasks/T1221-jacoco-honest.md) | JaCoCo 覆盖率：已执行的分支、段落被报成未执行 | 审查或修改 | 0.1 h | 0 h | 0.1 h | 16.9 h | 17 h | 16.9 h |  |
| [T1261](tasks/T1261-rm-group-usage-size.md) | RM 与 DIALECT"RM"：组的 USAGE 长度误用到有自己 USAGE 的项目 | 审查或修改 | 0 h | 0 h | 0 h | 17 h | 17 h | 17 h |  |
| [T1155](tasks/T1155-mf-points-with-reach.md) | 影响面大的未定点 | 审查或修改 | 0 h | 0 h | 0 h | 17 h | 17 h | 17 h |  |
| [T1194](tasks/T1194-procobol-null-plsql.md) | Pro*COBOL：块只读的 NULL 变量被填空格 | 审查或修改 | 0 h | 0 h | 0 h | 17 h | 17 h | 17 h |  |
| [T1250](tasks/T1250-sqlda-byte-order.md) | OpenESQL：SQLDA 整数项字节序错误 | 审查或修改 | 0 h | 0 h | 0 h | 17 h | 17 h | 17 h |  |
| [T1256](tasks/T1256-usage-with-size.md) | Micro Focus：COMP (4)、BINARY (4) 等带长度写法漏处理 | 审查或修改 | 0 h | 0 h | 0 h | 17 h | 17 h | 17 h |  |
| [T1260](tasks/T1260-procobol-prepared-call-out.md) | Pro*COBOL：预编译的 CALL 取不回 OUT 参数 | 审查或修改 | 0 h | 0 h | 0 h | 17 h | 17 h | 17 h |  |
