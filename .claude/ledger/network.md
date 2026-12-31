# AOV 和 AOE（2026-12-31 13:16）

由 `rebuild-board.js` 从任务文件生成，不要手改。范围：未完成的高优先级任务，以及它们等待的任务。

- **关键路径：** 日立执行规则：其余提交（7–13）（0.4 h） → 日立执行规则：T1251 后的 9 片（19.5 h），共 **19.8 h**。
- 未完成 66 个，剩余估计 195.5 h；有先后关系的 40 个，独立的 26 个。
- 工时是估计值，进度 100% 而在审查或修改中的任务按 0 计。时间按「谁都不用等机器和人手」计算，所以是最短时间。

## AOV

![AOV](network-aov.svg)

## AOE

![AOE](network-aoe.svg)

## 有先后关系的任务

| 任务 | 名称 | 状态 | 剩余 | 最早开始 | 最早完成 | 最迟开始 | 最迟完成 | 余量 | 等待 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| [T1181](tasks/T1181-hitachi-rest.md) | 日立执行规则：T1251 后的 9 片 | 卡住 | 19.5 h | 0.4 h | 19.8 h | 0.4 h | 19.8 h | **0** | T1251 |
| [T1251](tasks/T1251-hitachi-run-slices-7-13.md) | 日立执行规则：其余提交（7–13） | merge-queue | 0.4 h | 0 h | 0.4 h | 0 h | 0.4 h | **0** |  |
| [T1294](tasks/T1294-mf-function-id-java.md) | Java：MF 自定义函数（递归与调用） | todo | 9 h | 7.6 h | 16.6 h | 10.8 h | 19.8 h | 3.2 h | T1047 |
| [T1047](tasks/T1047-mf-user-functions-b.md) | MF 自定义函数：递归与 Java | doing | 7.6 h | 0 h | 7.6 h | 3.2 h | 10.8 h | 3.2 h |  |
| [T1048](tasks/T1048-mf-user-functions-c.md) | MF 自定义函数：原型与 REPOSITORY | todo | 5 h | 7.6 h | 12.6 h | 14.8 h | 19.8 h | 7.2 h | T1047 |
| [T1203](tasks/T1203-mf-contained-returning.md) | Micro Focus：内含程序带 RETURNING 被拒绝 | doing | 0.9 h | 0 h | 0.9 h | 9.5 h | 10.3 h | 9.5 h |  |
| [T1202](tasks/T1202-mf-any-length-rest.md) | Micro Focus ANY LENGTH：其余 7 片 | todo | 9.5 h | 0.9 h | 10.4 h | 10.3 h | 19.8 h | 9.5 h | T1145, T1203 |
| [T1145](tasks/T1145-mf-any-length.md) | MF：ANY LENGTH | merge-queue | 0 h | 0 h | 0 h | 10.3 h | 10.3 h | 10.3 h |  |
| [T1268](tasks/T1268-graph-open-places.md) | 流程图：没分析到的位置一律标明未知 | doing | 4.6 h | 0 h | 4.6 h | 11.2 h | 15.7 h | 11.2 h |  |
| [T1139](tasks/T1139-storage-given-away.md) | 分析：交出去的存储跟踪到底 | 卡住 | 4.1 h | 4.6 h | 8.6 h | 15.7 h | 19.8 h | 11.2 h | T1268 |
| [T1144](tasks/T1144-mf-function-id-conditions-receivers.md) | MF 自定义函数：条件与 EVALUATE 定点（切片 1+2） | doing | 3.4 h | 0 h | 3.4 h | 12.5 h | 15.8 h | 12.5 h |  |
| [T1292](tasks/T1292-mf-function-id-evaluate-receivers.md) | MF 自定义函数：EVALUATE 与 MOVE/算术接收方 | todo | 4 h | 3.4 h | 7.4 h | 15.8 h | 19.8 h | 12.5 h | T1144 |
| [T1223](tasks/T1223-points-calls.md) | Micro Focus CASE：不加引号的程序名按原样保留；库例程读文件 | doing | 1.1 h | 0 h | 1.1 h | 13.2 h | 14.3 h | 13.2 h |  |
| [T1150](tasks/T1150-mf-case-default-by-level.md) | MF CASE：按级别与平台的默认值 | doing | 2.6 h | 1.1 h | 3.6 h | 14.3 h | 16.8 h | 13.2 h | T1223 |
| [T1195](tasks/T1195-mf-set-between.md) | Micro Focus：语句之间的 $SET 被拒绝 | doing | 1 h | 3.6 h | 4.6 h | 16.8 h | 17.8 h | 13.2 h | T1150 |
| [T1282](tasks/T1282-mf-retrylock-by-statement.md) | Micro Focus：RETRYLOCK 按语句生效 | todo | 2 h | 4.6 h | 6.6 h | 17.8 h | 19.8 h | 13.2 h | T1195 |
| [T1228](tasks/T1228-marks-lost.md) | 未定义字节的标记丢失：CANCEL 后、RETURNING 后 | todo | 4 h | 0 h | 4 h | 13.3 h | 17.3 h | 13.3 h |  |
| [T1263](tasks/T1263-return-several-lengths.md) | SORT 文件多种记录长度时 RETURN 读到未定义字节 | todo | 2.5 h | 4 h | 6.5 h | 17.3 h | 19.8 h | 13.3 h | T1228 |
| [T1293](tasks/T1293-mf-function-id-evaluate-points.md) | MF 自定义函数：EVALUATE 定点（287） | todo | 2.5 h | 3.4 h | 5.9 h | 17.3 h | 19.8 h | 14 h | T1144 |
| [T1184](tasks/T1184-kept-address-read.md) | IBM：READ 后保留地址里的未定义字节 | todo | 2 h | 0 h | 2 h | 14.3 h | 16.3 h | 14.3 h |  |
| [T1186](tasks/T1186-area-after-failed-read.md) | READ 失败后使用记录区 | todo | 3.5 h | 2 h | 5.5 h | 16.3 h | 19.8 h | 14.3 h | T1184 |
| [T1125](tasks/T1125-root-java-checks.md) | 根源：Java 的检查靠手写重复 | 卡住 | 1.4 h | 0 h | 1.4 h | 14.4 h | 15.8 h | 14.4 h |  |
| [T1273](tasks/T1273-record-area-undefined-bytes.md) | 短记录后面写出未赋值的字节，没有提示 | todo | 4 h | 1.4 h | 5.4 h | 15.8 h | 19.8 h | 14.4 h | T1217, T1125 |
| [T1155](tasks/T1155-mf-points-with-reach.md) | 影响面大的未定点 | merge-queue | 0 h | 0 h | 0 h | 14.8 h | 14.8 h | 14.8 h |  |
| [T1288](tasks/T1288-uar-exact-functions-39-digits.md) | 39 位精确函数（UAR012 后续） | todo | 5 h | 0 h | 5 h | 14.8 h | 19.8 h | 14.8 h | T1155 |
| [T1156](tasks/T1156-shared-storage-rest.md) | 根源：重叠判断统一（其余步骤） | 卡住 | 4.8 h | 0 h | 4.8 h | 15 h | 19.8 h | 15 h |  |
| [T1287](tasks/T1287-t1156-slice2a-shared-storage-rest.md) | 共享存储重叠判定：第 2a 片 | merge-queue | 0 h | 4.8 h | 4.8 h | 19.8 h | 19.8 h | 15 h | T1156 |
| [T1254](tasks/T1254-write-from-as-move.md) | Micro Focus：WRITE FROM 与普通 MOVE 不一致 | doing | 0.6 h | 0 h | 0.6 h | 15.2 h | 15.8 h | 15.2 h |  |
| [T1272](tasks/T1272-trunc-acu-implicit-moves.md) | Micro Focus：TRUNC"ACU"、HOST-NUMMOVE 对隐式传送不生效 | todo | 4 h | 0.6 h | 4.6 h | 15.8 h | 19.8 h | 15.2 h | T1254 |
| [T1217](tasks/T1217-mf-advancing-lf.md) | Micro Focus：顺序文件混用 WRITE 时多写一个换行字节 | doing | 0.5 h | 0 h | 0.5 h | 15.3 h | 15.8 h | 15.3 h |  |
| [T1265](tasks/T1265-mf-which-programs-loaded.md) | Micro Focus：多文件时调用到错误的程序 | todo | 3 h | 1.1 h | 4.1 h | 16.8 h | 19.8 h | 15.8 h | T1223 |
| [T1185](tasks/T1185-short-record-one-length.md) | IBM：定长记录读短时，剩余字节未定义 | todo | 1.5 h | 2 h | 3.5 h | 18.3 h | 19.8 h | 16.3 h | T1184 |
| [T0955](tasks/T0955-points-settled-by-examples.md) | 示例定论的 SQL 未定点 | 卡住 | 3.2 h | 0 h | 3.2 h | 16.5 h | 19.7 h | 16.5 h |  |
| [T1289](tasks/T1289-t0955-slice1-usq085-086.md) | SQL 未定点第 1 片：SELECT INTO 宿主表 | merge-queue | 0.1 h | 3.2 h | 3.3 h | 19.7 h | 19.8 h | 16.5 h | T0955 |
| [T1291](tasks/T1291-t1251-java-sign-display.md) | Java：URR070 带符号 DISPLAY 符号在前 | todo | 2 h | 0.4 h | 2.4 h | 17.8 h | 19.8 h | 17.5 h | T1251 |
| [T1286](tasks/T1286-t1223-slice3-case-names.md) | MF CASE：程序名大小写余下部分 | doing | 0 h | 1.1 h | 1.1 h | 19.8 h | 19.8 h | 18.8 h | T1223 |
| [T0702](tasks/T0702-other-dialects-two-runs.md) | Other dialects - two cobaltite runs that update one relative or indexed file lose updates silently | doing | 0.5 h | 0 h | 0.5 h | 19.1 h | 19.6 h | 19.1 h |  |
| [T1209](tasks/T1209-two-selects-one-file.md) | 同一程序用两个 SELECT 打开同一索引文件丢更新 | doing | 0.2 h | 0.5 h | 0.7 h | 19.6 h | 19.8 h | 19.1 h | T0702 |
| [T0918](tasks/T0918-audit-xml-json-threads-jvm.md) | 补查：XML/JSON、线程、JVM | 卡住 | 0 h | 0 h | 0 h | 19.8 h | 19.8 h | 19.8 h |  |
| [T1290](tasks/T1290-t0918-slice1-threads.md) | 线程审计第 1 片：线程本地存储与指针 | merge-queue | 0 h | 0 h | 0 h | 19.8 h | 19.8 h | 19.8 h | T0918 |

## 独立的任务

| 任务 | 名称 | 状态 | 剩余 | 最早开始 | 最早完成 | 最迟开始 | 最迟完成 | 余量 | 等待 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| [T1200](tasks/T1200-mf-functions-rest.md) | Micro Focus 用户函数：其余 9 片 | todo | 14 h | 0 h | 14 h | 5.8 h | 19.8 h | 5.8 h |  |
| [T1201](tasks/T1201-mf-function-forms-rest.md) | Micro Focus 用户函数写法：其余 10 片 | todo | 14 h | 0 h | 14 h | 5.8 h | 19.8 h | 5.8 h |  |
| [T0466](tasks/T0466-cobol2002-national.md) | COBOL2002 national space, EUC PIC N, DYNAMIC LENGTH execution | todo | 10 h | 0 h | 10 h | 9.8 h | 19.8 h | 9.8 h |  |
| [T0874](tasks/T0874-docs-reorganised.md) | 文档整理 | todo | 5 h | 0 h | 5 h | 14.8 h | 19.8 h | 14.8 h |  |
| [T1198](tasks/T1198-mf-screen-places.md) | Micro Focus 屏幕：越界字段停止、光标、$SET RM/XOPEN | todo | 5 h | 0 h | 5 h | 14.8 h | 19.8 h | 14.8 h |  |
| [T1207](tasks/T1207-mqi-known-bytes.md) | MQ：只检查实际用到的字节 | todo | 3.5 h | 0 h | 3.5 h | 16.3 h | 19.8 h | 16.3 h |  |
| [T1135](tasks/T1135-java-linkage-with-address.md) | Java：被调用程序中的地址项 | doing | 3 h | 0 h | 3 h | 16.8 h | 19.8 h | 16.8 h |  |
| [T1278](tasks/T1278-mf-uca037-urr048.md) | Micro Focus：带原型的 CALL 检查；同进程记录锁关闭时的状态 | todo | 3 h | 0 h | 3 h | 16.8 h | 19.8 h | 16.8 h |  |
| [T1152](tasks/T1152-mf-exec-text-name.md) | MF：EXEC 文本名 | doing | 2.3 h | 0 h | 2.3 h | 17.6 h | 19.8 h | 17.6 h |  |
| [T1178](tasks/T1178-check-mistake-in-copied-entry.md) | check：COPY 进来的条目写错只报“不确定” | todo | 2 h | 0 h | 2 h | 17.8 h | 19.8 h | 17.8 h |  |
| [T1232](tasks/T1232-java-call-reach.md) | Java：CALL 只用到的字节（IBM 短记录） | todo | 2 h | 0 h | 2 h | 17.8 h | 19.8 h | 17.8 h |  |
| [T1279](tasks/T1279-mf-exit-status-255.md) | Micro Focus：运行错误后的退出状态应为 255 | todo | 2 h | 0 h | 2 h | 17.8 h | 19.8 h | 17.8 h |  |
| [T1140](tasks/T1140-set-address-of-redefining-item.md) | SET ADDRESS OF 带 REDEFINES 的项 | doing | 1.6 h | 0 h | 1.6 h | 18.2 h | 19.8 h | 18.2 h |  |
| [T1262](tasks/T1262-dat001-behind-table.md) | check：可变长表的字节改由后面项目显示时误报未使用 | todo | 1.5 h | 0 h | 1.5 h | 18.3 h | 19.8 h | 18.3 h |  |
| [T1276](tasks/T1276-mf-redefinition-defaultbyte.md) | Micro Focus：较长的重定义尾部填成 X"00" 而不是空格 | todo | 1.5 h | 0 h | 1.5 h | 18.3 h | 19.8 h | 18.3 h |  |
| [T1277](tasks/T1277-procobol-level49-justified.md) | Pro*COBOL：level 49 的 VARCHAR 文本带 JUSTIFIED 被误拒 | todo | 1.5 h | 0 h | 1.5 h | 18.3 h | 19.8 h | 18.3 h |  |
| [T1280](tasks/T1280-mf-nobound-ssrange.md) | Micro Focus：NOBOUND 后写 SSRANGE，6.0 及以前应照常运行 | todo | 1.5 h | 0 h | 1.5 h | 18.3 h | 19.8 h | 18.3 h |  |
| [T1285](tasks/T1285-graph-read-file-flags-128.md) | 流程图：标志 128 的 CBL_READ_FILE 被当成写了缓冲区 | todo | 1 h | 0 h | 1 h | 18.8 h | 19.8 h | 18.8 h |  |
| [T1242](tasks/T1242-modifier-in-subscript.md) | 下标里的部分引用被当成字段本身的：另外 15 处 | doing | 0.9 h | 0 h | 0.9 h | 18.9 h | 19.8 h | 18.9 h |  |
| [T1213](tasks/T1213-debug-lines-analysis.md) | check/lint/流程图：WITH DEBUGGING MODE 时调试行被当注释 | doing | 0.5 h | 0 h | 0.5 h | 19.3 h | 19.8 h | 19.3 h |  |
| [T1221](tasks/T1221-jacoco-honest.md) | JaCoCo 覆盖率：已执行的分支、段落被报成未执行 | merge-queue | 0.1 h | 0 h | 0.1 h | 19.8 h | 19.8 h | 19.8 h |  |
| [T0504](tasks/T0504-mf-file-mapping-points.md) | 文件名映射 | merge-queue | 0 h | 0 h | 0 h | 19.8 h | 19.8 h | 19.8 h |  |
| [T0683](tasks/T0683-mf-cblproto-cpy.md) | cblproto.cpy | merge-queue | 0 h | 0 h | 0 h | 19.8 h | 19.8 h | 19.8 h |  |
| [T1134](tasks/T1134-mf-chain.md) | MF：CHAIN 语句 | merge-queue | 0 h | 0 h | 0 h | 19.8 h | 19.8 h | 19.8 h |  |
| [T1146](tasks/T1146-mf-external-floating-point.md) | MF：外部浮点数据 | doing | 0 h | 0 h | 0 h | 19.8 h | 19.8 h | 19.8 h |  |
| [T1193](tasks/T1193-mf-five-forms.md) | Micro Focus：5 种合法写法被拒绝 | merge-queue | 0 h | 0 h | 0 h | 19.8 h | 19.8 h | 19.8 h |  |
