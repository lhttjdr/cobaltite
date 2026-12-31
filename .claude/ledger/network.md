# AOV 和 AOE（2026-12-31 21:05）

由 `rebuild-board.js` 从任务文件生成，不要手改。范围：未完成的高优先级任务，以及它们等待的任务。

- **关键路径：** 任务管理服务：画面和 API（39 h），共 **39 h**。
- 未完成 70 个，剩余估计 257.4 h；有先后关系的 33 个，独立的 37 个。
- 工时是估计值，进度 100% 而在审查或修改中的任务按 0 计。时间按「谁都不用等机器和人手」计算，所以是最短时间。

## AOV

![AOV](network-aov.svg)

## AOE

![AOE](network-aoe.svg)

## 有先后关系的任务

| 任务 | 名称 | 状态 | 剩余 | 最早开始 | 最早完成 | 最迟开始 | 最迟完成 | 余量 | 等待 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| [T1047](tasks/T1047-mf-user-functions-b.md) | MF 自定义函数：递归（运行+编译） | 卡住 | 7.6 h | 0 h | 7.6 h | 22.4 h | 30 h | 22.4 h |  |
| [T1294](tasks/T1294-mf-function-id-java.md) | Java：MF 自定义函数（递归与调用） | todo | 9 h | 7.6 h | 16.6 h | 30 h | 39 h | 22.4 h | T1047 |
| [T1048](tasks/T1048-mf-user-functions-c.md) | MF 自定义函数：原型与 REPOSITORY | todo | 5 h | 7.6 h | 12.6 h | 34 h | 39 h | 26.4 h | T1047 |
| [T1316](tasks/T1316-copy-chain-of-include-in-ir-and-java.md) | Java：同一成员 INCLUDE 两次被误拒；run 的位置缺 copy | doing | 0.3 h | 0 h | 0.3 h | 31.7 h | 32 h | 31.7 h |  |
| [T1306](tasks/T1306-graph-sql-include.md) | 流程图缺少 EXEC SQL INCLUDE 引入的 copybook | 卡住 | 6 h | 0.3 h | 6.3 h | 32 h | 38 h | 31.7 h | T1178, T1316 |
| [T1313](tasks/T1313-find-copybooks-inclusions.md) | find copybooks：漏报部分引入 | todo | 1 h | 6.3 h | 7.3 h | 38 h | 39 h | 31.7 h | T1306 |
| [T1178](tasks/T1178-check-mistake-in-copied-entry.md) | check：COPY 进来的条目写错只报“不确定” | doing | 0.2 h | 0 h | 0.2 h | 31.8 h | 32 h | 31.8 h |  |
| [T1228](tasks/T1228-marks-lost.md) | 未定义字节的标记丢失：CANCEL 后、RETURNING 后 | todo | 4 h | 0 h | 4 h | 32.5 h | 36.5 h | 32.5 h |  |
| [T1263](tasks/T1263-return-several-lengths.md) | SORT 文件多种记录长度时 RETURN 读到未定义字节 | todo | 2.5 h | 4 h | 6.5 h | 36.5 h | 39 h | 32.5 h | T1228 |
| [T1279](tasks/T1279-mf-exit-status-255.md) | Micro Focus：运行错误后的退出状态应为 255 | todo | 4 h | 0 h | 4 h | 33.5 h | 37.5 h | 33.5 h |  |
| [T1330](tasks/T1330-java-display-lost-on-full-device.md) | Java：磁盘满时 DISPLAY 输出丢失且不提示 | todo | 1.5 h | 4 h | 5.5 h | 37.5 h | 39 h | 33.5 h | T1279 |
| [T1125](tasks/T1125-root-java-checks.md) | 根源：Java 的检查靠手写重复 | doing | 1.4 h | 0 h | 1.4 h | 33.6 h | 35 h | 33.6 h |  |
| [T1273](tasks/T1273-record-area-undefined-bytes.md) | 短记录后面写出未赋值的字节，没有提示 | todo | 4 h | 1.4 h | 5.4 h | 35 h | 39 h | 33.6 h | T1217, T1125 |
| [T1232](tasks/T1232-java-call-reach.md) | Java：CALL 只用到的字节（IBM 短记录） | 卡住 | 1.5 h | 0 h | 1.5 h | 34 h | 35.5 h | 34 h |  |
| [T1317](tasks/T1317-mf-record-contains-constant.md) | MF：RECORD CONTAINS 写常量名时文件格式错，数据多出头部 | doing | 2 h | 0 h | 2 h | 34 h | 36 h | 34 h |  |
| [T1184](tasks/T1184-kept-address-read.md) | IBM：READ 后保留地址里的未定义字节 | 卡住 | 0 h | 1.5 h | 1.5 h | 35.5 h | 35.5 h | 34 h | T1125, T1232 |
| [T1186](tasks/T1186-area-after-failed-read.md) | READ 失败后使用记录区 | todo | 3.5 h | 1.5 h | 5 h | 35.5 h | 39 h | 34 h | T1184 |
| [T1295](tasks/T1295-java-longer-parameter-area.md) | Java：被调程序参数比实参长（Area 越界措辞） | todo | 3.5 h | 1.5 h | 5 h | 35.5 h | 39 h | 34 h | T1232 |
| [T1320](tasks/T1320-mf-constants-in-other-clauses.md) | MF：LINAGE、报表等处写常量名被误拒 | todo | 3 h | 2 h | 5 h | 36 h | 39 h | 34 h | T1317 |
| [T1268](tasks/T1268-graph-open-places.md) | 流程图：没分析到的位置一律标明未知 | 审查或修改 | 0.7 h | 0 h | 0.7 h | 34.2 h | 34.9 h | 34.2 h |  |
| [T1139](tasks/T1139-storage-given-away.md) | 分析：交出去的存储跟踪到底 | 卡住 | 4.1 h | 0.7 h | 4.8 h | 34.9 h | 39 h | 34.2 h | T1268 |
| [T1312](tasks/T1312-java-checks-defects.md) | Java：统一检查时查出的错误结果 | todo | 3 h | 1.4 h | 4.4 h | 36 h | 39 h | 34.6 h | T1125 |
| [T1140](tasks/T1140-set-address-of-redefining-item.md) | SET ADDRESS OF 带 REDEFINES 的项 | merge-queue | 0 h | 0 h | 0 h | 35 h | 35 h | 35 h |  |
| [T1144](tasks/T1144-mf-function-id-conditions-receivers.md) | MF 自定义函数：条件与 EVALUATE 定点（切片 1+2） | merge-queue | 0 h | 0 h | 0 h | 35 h | 35 h | 35 h |  |
| [T1217](tasks/T1217-mf-advancing-lf.md) | Micro Focus：顺序文件混用 WRITE 时多写一个换行字节 | merge-queue | 0 h | 0 h | 0 h | 35 h | 35 h | 35 h |  |
| [T1292](tasks/T1292-mf-function-id-evaluate-receivers.md) | MF 自定义函数：EVALUATE 与 MOVE/算术接收方 | todo | 4 h | 0 h | 4 h | 35 h | 39 h | 35 h | T1144 |
| [T1321](tasks/T1321-ibm-recursive-linkage-address.md) | IBM：RECURSIVE 程序再次被调用时保留了旧地址 | todo | 4 h | 0 h | 4 h | 35 h | 39 h | 35 h | T1140 |
| [T1185](tasks/T1185-short-record-one-length.md) | IBM：定长记录读短时，剩余字节未定义 | todo | 1.5 h | 1.5 h | 3 h | 37.5 h | 39 h | 36 h | T1184 |
| [T1293](tasks/T1293-mf-function-id-evaluate-points.md) | MF 自定义函数：EVALUATE 定点（287） | todo | 2.5 h | 0 h | 2.5 h | 36.5 h | 39 h | 36.5 h | T1144 |
| [T1324](tasks/T1324-java-replace-writes-statement-twice.md) | Java：REPLACE 把语句写两遍时被误拒 | todo | 2 h | 0.3 h | 2.3 h | 37 h | 39 h | 36.7 h | T1316 |
| [T1325](tasks/T1325-java-mf-method-address-of-own-item.md) | Java：MF 方法取自身项地址时，生成的类编译不过 | todo | 2 h | 0 h | 2 h | 37 h | 39 h | 37 h | T1140 |
| [T0702](tasks/T0702-other-dialects-two-runs.md) | Other dialects - two cobaltite runs that update one relative or indexed file lose updates silently | merge-queue | 0 h | 0 h | 0 h | 39 h | 39 h | 39 h |  |
| [T1209](tasks/T1209-two-selects-one-file.md) | 同一程序用两个 SELECT 打开同一索引文件丢更新 | merge-queue | 0 h | 0 h | 0 h | 39 h | 39 h | 39 h | T0702 |

## 独立的任务

| 任务 | 名称 | 状态 | 剩余 | 最早开始 | 最早完成 | 最迟开始 | 最迟完成 | 余量 | 等待 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| [T1297](tasks/T1297-pm-service.md) | 任务管理服务：画面和 API | doing | 39 h | 0 h | 39 h | 0 h | 39 h | **0** |  |
| [T1181](tasks/T1181-hitachi-rest.md) | 日立执行规则：T1251 后的 9 片 | 卡住 | 19.5 h | 0 h | 19.5 h | 19.5 h | 39 h | 19.5 h |  |
| [T1200](tasks/T1200-mf-functions-rest.md) | Micro Focus 用户函数：其余 9 片 | todo | 14 h | 0 h | 14 h | 25 h | 39 h | 25 h |  |
| [T1201](tasks/T1201-mf-function-forms-rest.md) | Micro Focus 用户函数写法：其余 10 片 | todo | 14 h | 0 h | 14 h | 25 h | 39 h | 25 h |  |
| [T0466](tasks/T0466-cobol2002-national.md) | COBOL2002 national space, EUC PIC N, DYNAMIC LENGTH execution | todo | 10 h | 0 h | 10 h | 29 h | 39 h | 29 h |  |
| [T1202](tasks/T1202-mf-any-length-rest.md) | Micro Focus ANY LENGTH：其余 7 片 | todo | 9.5 h | 0 h | 9.5 h | 29.5 h | 39 h | 29.5 h |  |
| [T0874](tasks/T0874-docs-reorganised.md) | 文档整理 | todo | 5 h | 0 h | 5 h | 34 h | 39 h | 34 h |  |
| [T1198](tasks/T1198-mf-screen-places.md) | Micro Focus 屏幕：越界字段停止、光标、$SET RM/XOPEN | todo | 5 h | 0 h | 5 h | 34 h | 39 h | 34 h |  |
| [T1288](tasks/T1288-uar-exact-functions-39-digits.md) | 39 位精确函数（UAR012 后续） | todo | 5 h | 0 h | 5 h | 34 h | 39 h | 34 h |  |
| [T1314](tasks/T1314-yes-rows-without-a-test.md) | 用例表写着已测、其实没有测试的行 | todo | 5 h | 0 h | 5 h | 34 h | 39 h | 34 h |  |
| [T1272](tasks/T1272-trunc-acu-implicit-moves.md) | Micro Focus：TRUNC"ACU"、HOST-NUMMOVE 对隐式传送不生效 | todo | 4 h | 0 h | 4 h | 35 h | 39 h | 35 h |  |
| [T1207](tasks/T1207-mqi-known-bytes.md) | MQ：只检查实际用到的字节 | todo | 3.5 h | 0 h | 3.5 h | 35.5 h | 39 h | 35.5 h |  |
| [T0955](tasks/T0955-points-settled-by-examples.md) | 示例定论的 SQL 未定点 | 卡住 | 3.2 h | 0 h | 3.2 h | 35.8 h | 39 h | 35.8 h |  |
| [T1265](tasks/T1265-mf-which-programs-loaded.md) | Micro Focus：多文件时调用到错误的程序 | todo | 3 h | 0 h | 3 h | 36 h | 39 h | 36 h |  |
| [T1278](tasks/T1278-mf-uca037-urr048.md) | Micro Focus：带原型的 CALL 检查；同进程记录锁关闭时的状态 | todo | 3 h | 0 h | 3 h | 36 h | 39 h | 36 h |  |
| [T1332](tasks/T1332-windows-run-in-parts.md) | GitHub 的 Windows 测试拆成多份并行，能跑完 | 卡住 | 3 h | 0 h | 3 h | 36 h | 39 h | 36 h |  |
| [T1156](tasks/T1156-shared-storage-rest.md) | 根源：重叠判断统一（其余步骤） | doing | 2 h | 0 h | 2 h | 37 h | 39 h | 37 h |  |
| [T1282](tasks/T1282-mf-retrylock-by-statement.md) | Micro Focus：RETRYLOCK 按语句生效 | todo | 2 h | 0 h | 2 h | 37 h | 39 h | 37 h |  |
| [T1291](tasks/T1291-t1251-java-sign-display.md) | Java：URR070 带符号 DISPLAY 符号在前 | todo | 2 h | 0 h | 2 h | 37 h | 39 h | 37 h |  |
| [T1305](tasks/T1305-check-for-chain-using.md) | MF：check 应提前说明 CHAIN USING 无法传参 | todo | 2 h | 0 h | 2 h | 37 h | 39 h | 37 h |  |
| [T1309](tasks/T1309-mf-move-as-typedef.md) | MF：MOVE 指针 AS 类型 被拒绝（合法写法） | todo | 2 h | 0 h | 2 h | 37 h | 39 h | 37 h |  |
| [T1310](tasks/T1310-mf-oo-file-panic.md) | MF 面向对象：方法使用 OBJECT 段里的文件时崩溃 | todo | 2 h | 0 h | 2 h | 37 h | 39 h | 37 h |  |
| [T1323](tasks/T1323-second-include-on-a-line.md) | 同一行第二个 EXEC SQL INCLUDE 不被处理 | todo | 2 h | 0 h | 2 h | 37 h | 39 h | 37 h |  |
| [T1334](tasks/T1334-java-random-other-seeds.md) | Java：换随机数后发现的两处结果不同 | todo | 2 h | 0 h | 2 h | 37 h | 39 h | 37 h |  |
| [T1262](tasks/T1262-dat001-behind-table.md) | check：可变长表的字节改由后面项目显示时误报未使用 | 卡住 | 1.9 h | 0 h | 1.9 h | 37.1 h | 39 h | 37.1 h |  |
| [T1150](tasks/T1150-mf-case-default-by-level.md) | MF CASE：按级别与平台的默认值 | 卡住 | 1.6 h | 0 h | 1.6 h | 37.4 h | 39 h | 37.4 h |  |
| [T1318](tasks/T1318-java-file-name-trailing.md) | Java：文件名末尾的空格和空字符没去掉 | doing | 1.5 h | 0 h | 1.5 h | 37.5 h | 39 h | 37.5 h |  |
| [T1331](tasks/T1331-mf-if-unix-defined-both-branches.md) | MF：>>IF __unix DEFINED 两个分支都执行，且不提示 | todo | 1.5 h | 0 h | 1.5 h | 37.5 h | 39 h | 37.5 h |  |
| [T1333](tasks/T1333-go-to-without-alter.md) | GO TO. 没有 ALTER 设置目标时悄悄继续 | todo | 1.5 h | 0 h | 1.5 h | 37.5 h | 39 h | 37.5 h |  |
| [T1336](tasks/T1336-java-read-cut-off-last-record.md) | Java：读到被截断的最后一条记录时报错退出 | todo | 1.5 h | 0 h | 1.5 h | 37.5 h | 39 h | 37.5 h |  |
| [T1277](tasks/T1277-procobol-level49-justified.md) | Pro*COBOL：level 49 的 VARCHAR 文本带 JUSTIFIED 被误拒 | todo | 1.4 h | 0 h | 1.4 h | 37.7 h | 39 h | 37.7 h |  |
| [T1285](tasks/T1285-graph-read-file-flags-128.md) | 流程图：标志 128 的 CBL_READ_FILE 被当成写了缓冲区 | 卡住 | 0.6 h | 0 h | 0.6 h | 38.4 h | 39 h | 38.4 h |  |
| [T1135](tasks/T1135-java-linkage-with-address.md) | Java：被调用程序中的地址项 | doing | 0.2 h | 0 h | 0.2 h | 38.8 h | 39 h | 38.8 h |  |
| [T1276](tasks/T1276-mf-redefinition-defaultbyte.md) | Micro Focus：较长的重定义尾部填成 X"00" 而不是空格 | doing | 0.2 h | 0 h | 0.2 h | 38.8 h | 39 h | 38.8 h |  |
| [T1286](tasks/T1286-t1223-slice3-case-names.md) | MF CASE：程序名大小写余下部分 | 卡住 | 0.2 h | 0 h | 0.2 h | 38.8 h | 39 h | 38.8 h |  |
| [T1280](tasks/T1280-mf-nobound-ssrange.md) | 指南：NOBOUND 后写 SSRANGE 会重新检查越界 | merge-queue | 0 h | 0 h | 0 h | 39 h | 39 h | 39 h |  |
| [T1298](tasks/T1298-lint-plain-write.md) | 提醒：MF 报表中不带 ADVANCING 的 WRITE 会连成一行 | merge-queue | 0 h | 0 h | 0 h | 39 h | 39 h | 39 h |  |
