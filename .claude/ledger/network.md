# AOV 和 AOE（2026-12-29 12:35）

由 `rebuild-board.js` 从任务文件生成，不要手改。范围：未完成的高优先级任务，以及它们等待的任务。

- **关键路径：** 补查：宿主变量（0.2 h） → Pro*COBOL 状态区与行内错误（0.2 h） → Pro*COBOL 变量取值与转换（0.6 h） → Pro*COBOL 变量写法（4.5 h） → MF 自定义函数 FUNCTION-ID（8 h） → MF 自定义函数：递归与 Java（5 h） → MF 自定义函数：原型与 REPOSITORY（5 h），共 **23.5 h**。
- 未完成 202 个，剩余估计 206.9 h；有先后关系的 157 个，独立的 45 个。
- 工时是估计值，进度 100% 而在审查或修改中的任务按 0 计。时间按「谁都不用等机器和人手」计算，所以是最短时间。

## AOV

![AOV](network-aov.svg)

## AOE

![AOE](network-aoe.svg)

## 有先后关系的任务

| 任务 | 名称 | 状态 | 剩余 | 最早开始 | 最早完成 | 最迟开始 | 最迟完成 | 余量 | 等待 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| [T0870](tasks/T0870-audit-procobol-host-variables.md) | 补查：宿主变量 | 进行中 | 0.2 h | 0 h | 0.2 h | 0 h | 0.2 h | **0** |  |
| [T0911](tasks/T0911-procobol-sqlca-row-errors.md) | Pro*COBOL 状态区与行内错误 | 卡住 | 0.2 h | 0.2 h | 0.4 h | 0.2 h | 0.4 h | **0** | T0870 |
| [T0912](tasks/T0912-procobol-host-values.md) | Pro*COBOL 变量取值与转换 | 进行中 | 0.6 h | 0.4 h | 1 h | 0.4 h | 1 h | **0** | T0870, T0911 |
| [T0913](tasks/T0913-procobol-bind-forms.md) | Pro*COBOL 变量写法 | 卡住 | 4.5 h | 1 h | 5.5 h | 1 h | 5.5 h | **0** | T0870, T0912 |
| [T0966](tasks/T0966-mf-function-id.md) | MF 自定义函数 FUNCTION-ID | 进行中 | 8 h | 5.5 h | 13.5 h | 5.5 h | 13.5 h | **0** | T0913 |
| [T1047](tasks/T1047-mf-user-functions-b.md) | MF 自定义函数：递归与 Java | 未开始 | 5 h | 13.5 h | 18.5 h | 13.5 h | 18.5 h | **0** | T0966 |
| [T1048](tasks/T1048-mf-user-functions-c.md) | MF 自定义函数：原型与 REPOSITORY | 未开始 | 5 h | 18.5 h | 23.5 h | 18.5 h | 23.5 h | **0** | T1047 |
| [T1115](tasks/T1115-run-only-changed-cases.md) | 测试只跑改动的 case | 进行中 | 3 h | 0 h | 3 h | 2.5 h | 5.5 h | 2.5 h |  |
| [T1122](tasks/T1122-root-dialect-change-unseen.md) | 根源：改一个方言影响了别的却没发现 | 未开始 | 4 h | 3 h | 7 h | 5.5 h | 9.5 h | 2.5 h | T1115 |
| [T1125](tasks/T1125-root-java-checks.md) | 根源：Java 的检查靠手写重复 | 未开始 | 14 h | 7 h | 21 h | 9.5 h | 23.5 h | 2.5 h | T1122, T0941, T0942 |
| [T0941](tasks/T0941-java-start-and-checks.md) | Java 该拒绝而没拒绝 | 审查或修改 | 1.8 h | 0 h | 1.8 h | 7.8 h | 9.5 h | 7.8 h |  |
| [T0942](tasks/T0942-java-other-values.md) | Java 结果不同 | 卡住 | 0.2 h | 0 h | 0.2 h | 9.3 h | 9.5 h | 9.3 h |  |
| [T1123](tasks/T1123-root-graph-reads-writes.md) | 根源：流程图自带一份读写表 | 未开始 | 7 h | 7 h | 14 h | 16.5 h | 23.5 h | 9.5 h | T1122, T0880, T1059, T1031 |
| [T1124](tasks/T1124-root-odo-length.md) | 根源：变长表长度各处各选 | 未开始 | 6 h | 7 h | 13 h | 17.5 h | 23.5 h | 10.5 h | T1122, T1069, T1105, T1106 |
| [T1126](tasks/T1126-root-evaluate-when.md) | 根源：下标求值时机不统一 | 未开始 | 6 h | 7 h | 13 h | 17.5 h | 23.5 h | 10.5 h | T1122, T1046 |
| [T0893](tasks/T0893-audit-tables-sort.md) | 补查：表和排序 | 卡住 | 0.2 h | 0 h | 0.2 h | 12.5 h | 12.7 h | 12.5 h |  |
| [T0979](tasks/T0979-tables-silent-results.md) | 表：3 处静默错误结果 | 卡住 | 0.3 h | 0.2 h | 0.5 h | 12.7 h | 13 h | 12.5 h | T0893 |
| [T0980](tasks/T0980-tables-valid-refused.md) | 表和排序：正确写法被拒绝 | 进行中 | 2.4 h | 0.5 h | 2.9 h | 13 h | 15.4 h | 12.5 h | T0979 |
| [T1049](tasks/T1049-tables-sort-open-rows.md) | 表与 SORT：余下的缺陷 | 进行中 | 1.5 h | 2.9 h | 4.4 h | 15.4 h | 16.9 h | 12.5 h | T0980 |
| [T1069](tasks/T1069-mf-occurs-unbounded.md) | OCCURS UNBOUNDED | 审查或修改 | 0.6 h | 4.4 h | 5 h | 16.9 h | 17.5 h | 12.5 h | T1049 |
| [T1108](tasks/T1108-mf-data-valid-refused-rest.md) | 数据描述：合法写法被拒（其余） | 未开始 | 6 h | 4.4 h | 10.4 h | 17.5 h | 23.5 h | 13.1 h | T1062, T1049 |
| [T0940](tasks/T0940-compiled-defects-of-t0887.md) | 编译版与运行不一致 6 项 | 卡住 | 1.5 h | 0 h | 1.5 h | 15.2 h | 16.7 h | 15.2 h |  |
| [T1041](tasks/T1041-java-record-without-address.md) | Java：传递无地址的记录 | 审查或修改 | 0.3 h | 1.5 h | 1.8 h | 16.7 h | 17 h | 15.2 h | T0940 |
| [T1078](tasks/T1078-java-subscript-in-argument.md) | Java：CALL 参数下标越界未检查 | 卡住 | 0.1 h | 1.8 h | 2 h | 17 h | 17.1 h | 15.2 h | T1041 |
| [T1105](tasks/T1105-mf-json-xml-odo-points.md) | JSON/XML 与可变表的未定点 | 进行中 | 0.4 h | 2 h | 2.3 h | 17.1 h | 17.5 h | 15.2 h | T1078 |
| [T0717](tasks/T0717-docs-conclusions-only.md) | 文档只写结论 | 未开始 | 3 h | 0 h | 3 h | 15.5 h | 18.5 h | 15.5 h |  |
| [T0880](tasks/T0880-graph-places-and-index-names.md) | 数据流：重叠、INITIALIZE | 进行中 | 1 h | 0 h | 1 h | 15.5 h | 16.5 h | 15.5 h |  |
| [T0874](tasks/T0874-docs-reorganised.md) | 文档整理 | 未开始 | 5 h | 3 h | 8 h | 18.5 h | 23.5 h | 15.5 h | T0717, T0718 |
| [T1020](tasks/T1020-mf-library-routines-told.md) | MF 库例程缺失时未提示 | 待合并 | 0 h | 0 h | 0 h | 16 h | 16 h | 16 h |  |
| [T1021](tasks/T1021-mf-library-logic-case.md) | MF 库例程：大小写与位运算 | 进行中 | 0 h | 0 h | 0 h | 16 h | 16 h | 16 h | T1020 |
| [T1059](tasks/T1059-graph-return-code-of-call.md) | 数据流：CALL 设置 RETURN-CODE | 进行中 | 0.5 h | 0 h | 0.5 h | 16 h | 16.5 h | 16 h | T1021 |
| [T0974](tasks/T0974-json-name-with-hash.md) | JSON/XML：带 # 的数据名结果错 | 待合并 | 0 h | 0 h | 0 h | 16.1 h | 16.1 h | 16.1 h |  |
| [T0989](tasks/T0989-mf-json-after-odo.md) | MF：JSON 中变长表之后的项目 | 审查或修改 | 0.2 h | 0 h | 0.2 h | 16.1 h | 16.3 h | 16.1 h | T0974 |
| [T1031](tasks/T1031-graph-count-item-of-markup.md) | 图：JSON/XML 未记录计数项读取 | 审查或修改 | 0.3 h | 0.2 h | 0.4 h | 16.3 h | 16.5 h | 16.1 h | T0989 |
| [T1062](tasks/T1062-mf-data-valid-refused.md) | 数据描述：合法写法被拒 | 进行中 | 0.9 h | 0.5 h | 1.4 h | 16.6 h | 17.5 h | 16.2 h | T0917 |
| [T0917](tasks/T0917-audit-data-program-structure.md) | 补查：数据定义和程序结构 | 审查或修改 | 0.5 h | 0 h | 0.5 h | 16.2 h | 16.6 h | 16.2 h |  |
| [T0718](tasks/T0718-docs-evidence-inventory-ids.md) | 证据记录精简 | 未开始 | 2 h | 0 h | 2 h | 16.5 h | 18.5 h | 16.5 h |  |
| [T1046](tasks/T1046-string-subscripts-once.md) | STRING/UNSTRING：下标取值时机 | 审查或修改 | 0.5 h | 0 h | 0.5 h | 17.1 h | 17.5 h | 17.1 h |  |
| [T1063](tasks/T1063-mf-data-invalid-accepted.md) | 数据描述：非法写法未报 | 未开始 | 6 h | 0.5 h | 6.5 h | 17.5 h | 23.5 h | 17.1 h | T0917 |
| [T1106](tasks/T1106-mf-varying-record-nooodoslide.md) | 变长记录写出的长度 | 审查或修改 | 0.3 h | 0 h | 0.3 h | 17.2 h | 17.5 h | 17.2 h |  |
| [T0984](tasks/T0984-mf-value-of-file-id.md) | MF：VALUE OF FILE-ID 被忽略，写错文件 | 进行中 | 0.6 h | 0.5 h | 1.1 h | 17.9 h | 18.5 h | 17.4 h | T0979 |
| [T0988](tasks/T0988-mf-valid-statements.md) | MF 有效语句被拒绝 | 进行中 | 1 h | 1.1 h | 2.1 h | 18.5 h | 19.5 h | 17.4 h | T0989, T0965, T0708, T0957, T0984, T0916, T0884 |
| [T1009](tasks/T1009-mf-cbl-alloc-mem.md) | MF：内存分配库例程 | 未开始 | 4 h | 2.1 h | 6.1 h | 19.5 h | 23.5 h | 17.4 h | T0988 |
| [T0884](tasks/T0884-native-goback-giving.md) | 编译版 GOBACK GIVING | 卡住 | 0.3 h | 0 h | 0.3 h | 18.2 h | 18.5 h | 18.2 h |  |
| [T0709](tasks/T0709-mf-outdd.md) | DISPLAY 写外部文件 | 卡住 | 0.2 h | 0.1 h | 0.2 h | 18.3 h | 18.4 h | 18.2 h | T0708 |
| [T0957](tasks/T0957-ready-trace-alone.md) | MF READY TRACE 单独一行被丢掉 | 审查或修改 | 0.1 h | 0.2 h | 0.3 h | 18.4 h | 18.5 h | 18.2 h | T0709 |
| [T0708](tasks/T0708-mf-indd.md) | ACCEPT 读外部文件 | 卡住 | 0.1 h | 0 h | 0.1 h | 18.2 h | 18.3 h | 18.2 h |  |
| [T0916](tasks/T0916-mf-move-literals-edited.md) | MF 编辑项与 MOVE 字面值 | 待合并 | 0.2 h | 0 h | 0.2 h | 18.3 h | 18.5 h | 18.3 h |  |
| [T0921](tasks/T0921-mf-files-use-advancing-open.md) | MF 文件声明部分与写入 | 审查或修改 | 0.6 h | 0 h | 0.6 h | 18.3 h | 19 h | 18.3 h |  |
| [T0922](tasks/T0922-mf-files-refused-forms.md) | MF 被拒绝的文件写法 | 进行中 | 4.6 h | 0.6 h | 5.1 h | 19 h | 23.5 h | 18.4 h | T0919, T0921 |
| [T0919](tasks/T0919-mf-keys-of-indexed-file.md) | MF 索引文件键不一致时应报 39 | 卡住 | 0.5 h | 0 h | 0.5 h | 18.5 h | 19 h | 18.5 h |  |
| [T0965](tasks/T0965-mf-valid-forms-refused.md) | MF 有效的字面量和运算符被拒绝 | 待合并 | 0 h | 0 h | 0 h | 18.5 h | 18.5 h | 18.5 h |  |
| [T0896](tasks/T0896-audit-mf-directives.md) | 补查：MF 指令 | 卡住 | 0.1 h | 0 h | 0.1 h | 18.6 h | 18.7 h | 18.6 h |  |
| [T0967](tasks/T0967-mf-directives-wrong-results.md) | MF 指令：悄悄出错的结果 | 卡住 | 0.6 h | 0.1 h | 0.7 h | 18.7 h | 19.3 h | 18.6 h | T0896 |
| [T0987](tasks/T0987-mf-p64-implement.md) | MF：UNIX 上按 64 位处理指针和 RETURN-CODE | 审查或修改 | 1.2 h | 0.7 h | 1.9 h | 19.3 h | 20.5 h | 18.6 h | T0967, T0968 |
| [T0997](tasks/T0997-mf-case-default-unix.md) | MF：UNIX 上程序名区分大小写 | 未开始 | 3 h | 1.9 h | 4.9 h | 20.5 h | 23.5 h | 18.6 h | T0967, T0987 |
| [T0968](tasks/T0968-mf-directives-valid-refused.md) | MF 指令：有效代码被拒绝 | 审查或修改 | 0.2 h | 0.1 h | 0.3 h | 18.9 h | 19.1 h | 18.8 h | T0896 |
| [T0993](tasks/T0993-mf-directives-registered-again.md) | MF：FP-ROUNDING、DE-EDIT 与案例表 | 进行中 | 1.4 h | 0.3 h | 1.7 h | 19.1 h | 20.5 h | 18.8 h | T0968 |
| [T1001](tasks/T1001-mf-native-ebcdic.md) | MF：NATIVE EBCDIC 比较顺序 | 进行中 | 3 h | 1.7 h | 4.7 h | 20.5 h | 23.5 h | 18.8 h | T0993 |
| [T0883](tasks/T0883-java-arguments-by-reference.md) | Java 参数共用内存 | 卡住 | 0.2 h | 0 h | 0.2 h | 18.8 h | 19 h | 18.8 h |  |
| [T1011](tasks/T1011-java-global-linkage-address.md) | Java：GLOBAL 连接项与 SET ADDRESS 出错 | 卡住 | 0.6 h | 0.2 h | 0.8 h | 19 h | 19.7 h | 18.8 h | T0883 |
| [T1030](tasks/T1030-java-overlapping-records-at-address.md) | Java：同址重叠记录的 STRING 与 MOVE | 审查或修改 | 0.4 h | 0.8 h | 1.2 h | 19.7 h | 20 h | 18.9 h | T1011 |
| [T1045](tasks/T1045-overlap-points.md) | 重叠存储：结果未定义的语句 | 卡住 | 0.5 h | 1.2 h | 1.7 h | 20 h | 20.5 h | 18.9 h | T1030, T1046 |
| [T1127](tasks/T1127-root-same-storage.md) | 根源：重叠判断分散在 8 处 | 未开始 | 3 h | 1.7 h | 4.7 h | 20.5 h | 23.5 h | 18.9 h | T1045 |
| [T0955](tasks/T0955-points-settled-by-examples.md) | 示例定论的 SQL 未定点 | 未开始 | 4 h | 0.4 h | 4.4 h | 19.5 h | 23.5 h | 19.1 h | T0911 |
| [T0881](tasks/T0881-graph-cics-and-reports.md) | 数据流：CICS、报表 | 未开始 | 3 h | 1 h | 4 h | 20.5 h | 23.5 h | 19.5 h | T0880（排队） |
| [T1007](tasks/T1007-procobol-ref-data-address.md) | Pro*COBOL：REF DATA 参数地址 | 进行中 | 3 h | 0.2 h | 3.2 h | 20.5 h | 23.5 h | 20.3 h | T0883, T0933 |
| [T0924](tasks/T0924-graph-special-registers.md) | 图：特殊寄存器等缺失 | 卡住 | 2.2 h | 1 h | 3.2 h | 21.3 h | 23.5 h | 20.3 h | T0880, T1059 |
| [T0933](tasks/T0933-procobol-statements-wrong-results.md) | Pro*COBOL 语句静默错误 | 卡住 | 0.2 h | 0 h | 0.2 h | 20.4 h | 20.5 h | 20.4 h |  |
| [T0869](tasks/T0869-audit-calls.md) | 补查：CALL | 进行中 | 0.2 h | 0 h | 0.2 h | 20.6 h | 20.8 h | 20.6 h |  |
| [T0885](tasks/T0885-call-valid-code-refused.md) | CALL 正确写法被拒绝 | 卡住 | 0.2 h | 0.2 h | 0.4 h | 20.8 h | 21 h | 20.6 h | T0869 |
| [T0886](tasks/T0886-call-unsettled-and-forms.md) | CALL 同名参数、CHAIN | 进行中 | 2.6 h | 0.4 h | 3 h | 21 h | 23.5 h | 20.6 h | T0885 |
| [T1054](tasks/T1054-mf-inspect-subscripts.md) | INSPECT 下标求值与 TRAILING | 审查或修改 | 1.5 h | 0.5 h | 2 h | 21.4 h | 22.9 h | 21 h | T0892, T1046 |
| [T1084](tasks/T1084-inspect-format3-subscripts.md) | INSPECT 第三格式下标求值过晚 | 审查或修改 | 0.6 h | 2 h | 2.6 h | 22.9 h | 23.5 h | 21 h | T1054 |
| [T1002](tasks/T1002-mf-identifierlen-30.md) | MF：IDENTIFIERLEN 名字截断 | 审查或修改 | 0.5 h | 1.7 h | 2.2 h | 23.1 h | 23.5 h | 21.4 h | T0993 |
| [T1003](tasks/T1003-mf-move-from-floating.md) | MF：浮点项 MOVE 到定点项 | 审查或修改 | 0.5 h | 1.7 h | 2.2 h | 23.1 h | 23.5 h | 21.4 h | T0993 |
| [T0892](tasks/T0892-audit-strings-functions.md) | 补查：字符串和函数 | 审查或修改 | 0 h | 0 h | 0 h | 21.4 h | 21.4 h | 21.4 h |  |
| [T0994](tasks/T0994-java-directive-messages.md) | Java 报错文字与 run 一致 | 审查或修改 | 0.2 h | 0.3 h | 0.5 h | 21.8 h | 22 h | 21.5 h | T0968 |
| [T1116](tasks/T1116-java-nobound-subscript-beyond.md) | Java：NOBOUND 时下标越界处理与 run 不同 | 进行中 | 1.5 h | 0.5 h | 2 h | 22 h | 23.5 h | 21.5 h | T0994 |
| [T1081](tasks/T1081-string-overlapping-target.md) | MF：STRING 源与目标重叠时结果错 | 卡住 | 0.2 h | 1.7 h | 1.9 h | 23.3 h | 23.5 h | 21.7 h | T1045 |
| [T0947](tasks/T0947-mf-file-status-more.md) | MF 文件状态遗留 | 审查或修改 | 1 h | 0.6 h | 1.6 h | 22.5 h | 23.5 h | 21.9 h | T0921 |
| [T1014](tasks/T1014-occurs-count-below-minimum.md) | 变长表：计数低于下限未提示 | 进行中 | 1 h | 0.5 h | 1.5 h | 22.5 h | 23.5 h | 22 h | T0979 |
| [T1006](tasks/T1006-mf-binlit-acusync-current-date.md) | MF：3 个指令的结果未实现 | 进行中 | 0.8 h | 0.7 h | 1.5 h | 22.8 h | 23.5 h | 22.1 h | T0967, T0968 |
| [T1090](tasks/T1090-level88-signed-second-value.md) | 条件名 VALUE 1 -1 被读成减法 | 审查或修改 | 0.2 h | 0.2 h | 0.4 h | 22.3 h | 22.5 h | 22.1 h | T0916 |
| [T1121](tasks/T1121-value-two-literals.md) | VALUE 1 1 被静默丢掉初值 | 进行中 | 1 h | 0.4 h | 1.4 h | 22.5 h | 23.5 h | 22.1 h | T1090 |
| [T1103](tasks/T1103-mf-bwzstar-default-external-names.md) | MF：BWZSTAR 旧版本默认值 | 审查或修改 | 0.5 h | 0.9 h | 1.4 h | 23.1 h | 23.5 h | 22.2 h | T1061 |
| [T1061](tasks/T1061-mf-data-wrong-results.md) | 数据描述：无提示的错误结果 | 审查或修改 | 0.5 h | 0.5 h | 0.9 h | 22.6 h | 23.1 h | 22.2 h | T0917 |
| [T0895](tasks/T0895-audit-copy-replace.md) | 补查：COPY、REPLACE | 进行中 | 0.1 h | 0 h | 0.1 h | 22.2 h | 22.3 h | 22.2 h |  |
| [T1068](tasks/T1068-mf-source-invalid-accepted.md) | COPY/REPLACE：非法写法未报 | 进行中 | 1.2 h | 0.1 h | 1.3 h | 22.3 h | 23.5 h | 22.2 h | T0895 |
| [T1088](tasks/T1088-procobol-host-table-in-and-out.md) | Pro*COBOL：数组同时作 IN/OUT 参数被拒绝 | 卡住 | 0.1 h | 1.2 h | 1.3 h | 23.4 h | 23.5 h | 22.2 h | T0934 |
| [T0934](tasks/T0934-procobol-statements-refused-accepted.md) | Pro*COBOL 语句误拒和误收 | 进行中 | 1 h | 0.2 h | 1.2 h | 22.4 h | 23.4 h | 22.2 h | T0933 |
| [T0936](tasks/T0936-returning-reference-modified.md) | RETURNING 部分引用被拒绝 | 卡住 | 0.5 h | 0.3 h | 0.8 h | 22.6 h | 23.1 h | 22.3 h | T0884 |
| [T1025](tasks/T1025-mf-returning-part-invoke-length.md) | MF：INVOKE RETURNING 部分引用 | 卡住 | 0.5 h | 0.8 h | 1.2 h | 23.1 h | 23.5 h | 22.3 h | T0936 |
| [T0954](tasks/T0954-open-of-prepared-dml.md) | OPEN 动态 INSERT 等被拒绝 | 卡住 | 0.1 h | 0.2 h | 0.3 h | 22.6 h | 22.7 h | 22.5 h | T0933 |
| [T0971](tasks/T0971-procobol-forms-of-examples.md) | Pro*COBOL 示例写法被拒绝 | 审查或修改 | 0.8 h | 0.3 h | 1.1 h | 22.7 h | 23.5 h | 22.5 h | T0954 |
| [T0990](tasks/T0990-mf-suppress-when-all.md) | MF：SUPPRESS WHEN ALL | 审查或修改 | 0.4 h | 0.6 h | 1 h | 23.1 h | 23.5 h | 22.5 h | T0921 |
| [T1113](tasks/T1113-mf-exit-program-returning-table-element.md) | EXIT PROGRAM RETURNING 表元素无法解析 | 审查或修改 | 0.1 h | 0.9 h | 1.1 h | 23.4 h | 23.5 h | 22.5 h | T1033 |
| [T1110](tasks/T1110-mf-sparse-key-points-web.md) | 稀疏键两点：联网查证 | 待合并 | 0.1 h | 1 h | 1 h | 23.5 h | 23.5 h | 22.5 h | T0990 |
| [T1033](tasks/T1033-oo-setter-and-member-operands.md) | MF：SETTER 与成员操作数不能解析 | 审查或修改 | 0.9 h | 0 h | 0.9 h | 22.5 h | 23.4 h | 22.5 h | T0965 |
| [T1022](tasks/T1022-mf-library-byte-files.md) | MF 库例程：字节流文件 | 审查或修改 | 0.9 h | 0 h | 0.9 h | 22.6 h | 23.5 h | 22.6 h | T1020 |
| [T0959](tasks/T0959-graph-handler-paths.md) | 图：XML PARSE、HANDLE CONDITION 路径 | 卡住 | 0.3 h | 0 h | 0.3 h | 22.8 h | 23.1 h | 22.8 h |  |
| [T1023](tasks/T1023-mf-library-file-system.md) | MF 库例程：文件与目录 | 审查或修改 | 0.8 h | 0 h | 0.8 h | 22.8 h | 23.5 h | 22.8 h | T1020 |
| [T0977](tasks/T0977-graph-pointer-of-qualifier.md) | 数据流：P1::F1 的指针没算作读取 | 卡住 | 0.2 h | 0.3 h | 0.5 h | 23.1 h | 23.3 h | 22.8 h | T0959 |
| [T0978](tasks/T0978-graph-fdclear.md) | 数据流：FDCLEAR 时 WRITE 清空记录 | 进行中 | 0.2 h | 0.5 h | 0.7 h | 23.3 h | 23.5 h | 22.8 h | T0977 |
| [T1072](tasks/T1072-fdclear-invalid-key.md) | MF：FDCLEAR 在写入失败后仍清空记录 | 审查或修改 | 0.1 h | 0.7 h | 0.7 h | 23.5 h | 23.5 h | 22.8 h | T0978 |
| [T1034](tasks/T1034-java-external-numeric-without-value.md) | Java：无初值 EXTERNAL 数值项 DISPLAY 停止 | 审查或修改 | 0.3 h | 0 h | 0.3 h | 22.8 h | 23.1 h | 22.8 h |  |
| [T1065](tasks/T1065-external-start-bytes.md) | EXTERNAL 初值未定义 | 审查或修改 | 0.2 h | 0.3 h | 0.5 h | 23.1 h | 23.3 h | 22.8 h | T1034 |
| [T0939](tasks/T0939-compiled-sqlca-not-known.md) | 编译版 SQLCA 其余字段 | 进行中 | 0.3 h | 0.4 h | 0.7 h | 23.2 h | 23.5 h | 22.8 h | T0909, T0911 |
| [T1099](tasks/T1099-mf-file-record-start-bytes.md) | MF 文件记录区初始值 | 审查或修改 | 0.2 h | 0.5 h | 0.7 h | 23.3 h | 23.5 h | 22.8 h | T1065 |
| [T0998](tasks/T0998-mf-binary-sequential.md) | MF：BINARY SEQUENTIAL 等文件写法 | 审查或修改 | 0.1 h | 0.6 h | 0.7 h | 23.4 h | 23.5 h | 22.8 h | T0958, T0921 |
| [T0909](tasks/T0909-undefined-taken-as-known.md) | 手册说未定义却给了值 | 卡住 | 0 h | 0 h | 0 h | 22.8 h | 22.8 h | 22.8 h |  |
| [T1028](tasks/T1028-procobol-current-of-array-fetch.md) | Pro*COBOL：CURRENT OF 批量取数出错 | 卡住 | 0.4 h | 0 h | 0.4 h | 22.8 h | 23.2 h | 22.8 h | T0909 |
| [T1040](tasks/T1040-current-of-per-context.md) | Pro*COBOL：多个上下文时的 CURRENT OF | 卡住 | 0.1 h | 0.4 h | 0.5 h | 23.2 h | 23.3 h | 22.8 h | T1028 |
| [T1091](tasks/T1091-procobol-execute-query-plsql-default.md) | Pro*COBOL：EXECUTE 查询语句 | 审查或修改 | 0.2 h | 0.5 h | 0.7 h | 23.3 h | 23.5 h | 22.8 h | T1040 |
| [T1038](tasks/T1038-oo-type-static-item.md) | MF 类：带 TYPE 或下标的静态项 | 审查或修改 | 0.2 h | 0.5 h | 0.7 h | 23.4 h | 23.5 h | 22.8 h | T1032 |
| [T1043](tasks/T1043-static-in-object.md) | MF 类：OBJECT 段中的 STATIC | 审查或修改 | 0 h | 0.7 h | 0.7 h | 23.5 h | 23.5 h | 22.8 h | T1038 |
| [T0981](tasks/T0981-graph-object-data.md) | 数据流：对象数据跨方法 | 审查或修改 | 0.2 h | 0 h | 0.2 h | 22.9 h | 23 h | 22.9 h |  |
| [T1019](tasks/T1019-inherits-class-name-digits.md) | analyze：带数字的类名被截断 | 审查或修改 | 0.1 h | 0.2 h | 0.3 h | 23 h | 23.1 h | 22.9 h | T0981 |
| [T1026](tasks/T1026-graph-property-uses.md) | 图：属性读写遗漏与多报 | 审查或修改 | 0.2 h | 0.3 h | 0.4 h | 23.1 h | 23.3 h | 22.9 h | T1019 |
| [T1032](tasks/T1032-oo-static-item-by-class.md) | MF：C::N 静态项 check 误报 | 审查或修改 | 0.1 h | 0.4 h | 0.5 h | 23.3 h | 23.4 h | 22.9 h | T1026 |
| [T0992](tasks/T0992-mf-names-with-hash-inside.md) | MF：名字中间有 # 的数据项 | 审查或修改 | 0.6 h | 0 h | 0.6 h | 22.9 h | 23.5 h | 22.9 h | T0974 |
| [T1074](tasks/T1074-call-prefixed-literal-graph.md) | 图：带前缀字面量的 CALL 没有程序名 | 待合并 | 0.1 h | 0 h | 0.1 h | 22.9 h | 23 h | 22.9 h | T0965 |
| [T1087](tasks/T1087-mf-control-literal-program-names.md) | MF：带前缀字面量的程序名找不到 | 审查或修改 | 0.5 h | 0.1 h | 0.6 h | 23 h | 23.5 h | 22.9 h | T1074 |
| [T1027](tasks/T1027-oo-getter-check-java-with-data.md) | MF 类：check 与 Java 误拒 | 审查或修改 | 0 h | 0.3 h | 0.3 h | 23.2 h | 23.2 h | 23 h | T1019 |
| [T1077](tasks/T1077-check-method-header-parameter.md) | MF 类：方法头里的参数被报未定义 | 审查或修改 | 0.1 h | 0.3 h | 0.4 h | 23.2 h | 23.3 h | 23 h | T1027 |
| [T1097](tasks/T1097-oo-operator-id-model.md) | MF 类：OPERATOR-ID 的操作数误报未定义 | 审查或修改 | 0.2 h | 0.4 h | 0.6 h | 23.3 h | 23.5 h | 23 h | T1077 |
| [T1036](tasks/T1036-for-n-current-of.md) | Pro*COBOL：FOR 与 CURRENT OF 并用 | 卡住 | 0.1 h | 0.4 h | 0.5 h | 23.4 h | 23.5 h | 23 h | T1028 |
| [T1016](tasks/T1016-guide-samples-test-passes-empty.md) | 指南示例测试空跑也算通过 | 卡住 | 0.3 h | 0.2 h | 0.5 h | 23.2 h | 23.5 h | 23.1 h | T0933 |
| [T1024](tasks/T1024-procobol-execute-other-connection.md) | Pro*COBOL：换连接执行已准备语句 | 卡住 | 0.2 h | 0.2 h | 0.3 h | 23.2 h | 23.4 h | 23.1 h | T0933 |
| [T1004](tasks/T1004-mf-value-zero-edited.md) | MF：编辑项的 VALUE ZERO | 审查或修改 | 0.3 h | 0.2 h | 0.5 h | 23.3 h | 23.5 h | 23.1 h | T0916 |
| [T1039](tasks/T1039-release-cursor-yes.md) | Pro*COBOL：RELEASE_CURSOR=YES | 审查或修改 | 0.2 h | 0.3 h | 0.5 h | 23.4 h | 23.5 h | 23.1 h | T1024 |
| [T1104](tasks/T1104-mf-vsc2-remainder.md) | VSC2 remainder not told | 审查或修改 | 0.2 h | 0.2 h | 0.4 h | 23.3 h | 23.5 h | 23.1 h | T0942 |
| [T0958](tasks/T0958-organization-record-sequential.md) | MF ORGANIZATION RECORD SEQUENTIAL | 审查或修改 | 0.1 h | 0.2 h | 0.3 h | 23.3 h | 23.4 h | 23.1 h | T0709 |
| [T1057](tasks/T1057-mf-hash-name-digit.md) | JSON/XML 名字 #1st | 待合并 | 0 h | 0 h | 0 h | 23.1 h | 23.1 h | 23.1 h | T0974 |
| [T1073](tasks/T1073-copy-replacing-hash-name.md) | MF：COPY REPLACING 换成 #名字被拒 | 审查或修改 | 0.4 h | 0 h | 0.4 h | 23.1 h | 23.5 h | 23.1 h | T1057 |
| [T1067](tasks/T1067-mf-replace-wrong.md) | REPLACE/COPY：无提示的错误结果 | 审查或修改 | 0.3 h | 0.1 h | 0.4 h | 23.3 h | 23.5 h | 23.2 h | T0895, T0996 |
| [T1060](tasks/T1060-exec-after-tab-columns.md) | 制表符后的 EXEC SQL 可能漏掉 | 审查或修改 | 0.1 h | 0.3 h | 0.4 h | 23.5 h | 23.5 h | 23.2 h | T0957 |
| [T1042](tasks/T1042-library-set-entry-ebcdic.md) | MF 库例程：SET TO ENTRY 与 EBCDIC | 审查或修改 | 0.3 h | 0 h | 0.3 h | 23.2 h | 23.5 h | 23.2 h | T1020 |
| [T1066](tasks/T1066-mf-conditional-compilation-wrong.md) | 条件编译：无提示的错误结果 | 审查或修改 | 0 h | 0.1 h | 0.1 h | 23.3 h | 23.3 h | 23.2 h | T0895, T0996 |
| [T1096](tasks/T1096-mf-set-constant-parentheses.md) | MF：$SET CONSTANT 括号写法被拒绝 | 审查或修改 | 0.2 h | 0.1 h | 0.3 h | 23.3 h | 23.5 h | 23.2 h | T1066 |
| [T1053](tasks/T1053-openesql-valid-refused.md) | OpenESQL：有结果却被拒绝的写法 | 审查或修改 | 0.2 h | 0.2 h | 0.3 h | 23.4 h | 23.5 h | 23.2 h | T1051 |
| [T1112](tasks/T1112-library-number-in-item-ebcdic.md) | EBCDIC 下按编号调用库例程取错 | 卡住 | 0 h | 0.3 h | 0.3 h | 23.5 h | 23.5 h | 23.2 h | T1042 |
| [T1051](tasks/T1051-openesql-cursors-after-disconnect.md) | OpenESQL：断开连接后游标仍可取数 | 审查或修改 | 0.2 h | 0 h | 0.2 h | 23.2 h | 23.4 h | 23.2 h |  |
| [T1076](tasks/T1076-java-program-id-lang-class.md) | Java：程序名与 java.lang 类同名 | 卡住 | 0 h | 0.2 h | 0.3 h | 23.5 h | 23.5 h | 23.2 h | T0942 |
| [T0996](tasks/T0996-reader-panics-on-null-line.md) | 读取含空字节的行时崩溃 | 待合并 | 0 h | 0 h | 0 h | 23.3 h | 23.3 h | 23.3 h |  |
| [T1044](tasks/T1044-java-extfh-cfg-entries.md) | Java：extfh.cfg 的两个设置被忽略 | 审查或修改 | 0 h | 0.2 h | 0.2 h | 23.5 h | 23.5 h | 23.3 h | T1015 |
| [T0695](tasks/T0695-mf-idxformat-21-own-format.md) | IDXFORMAT"21 | 审查或修改 | 0.2 h | 0 h | 0.2 h | 23.3 h | 23.4 h | 23.3 h |  |
| [T1015](tasks/T1015-extfh-idxformat-wins.md) | extfh.cfg 的 IDXFORMAT 优先于指令 | 审查或修改 | 0 h | 0.2 h | 0.2 h | 23.4 h | 23.5 h | 23.3 h | T0695 |
| [T0849](tasks/T0849-mf-bit-operator-names-before-12.md) | B-AND 等作数据名 | 未开始 | 0.2 h | 0 h | 0.2 h | 23.3 h | 23.5 h | 23.3 h | T0963 |
| [T0963](tasks/T0963-mf-bitwise.md) | MF 位运算 B-AND 等 | 进行中 | 0 h | 0 h | 0 h | 23.3 h | 23.3 h | 23.3 h |  |
| [T0999](tasks/T0999-graph-passes-on-warnings.md) | 图：清单里缺少读取源码的警告 | 卡住 | 0.2 h | 0 h | 0.2 h | 23.3 h | 23.5 h | 23.3 h | T0996 |
| [T1075](tasks/T1075-settled-points-c-empty-sort-use.md) | MF：两处已查明的行为 | 审查或修改 | 0.2 h | 0 h | 0.2 h | 23.3 h | 23.5 h | 23.3 h | T0965 |
| [T0903](tasks/T0903-audit-format-lint.md) | 补查：格式化和 lint | 待合并 | 0 h | 0 h | 0 h | 23.5 h | 23.5 h | 23.5 h |  |
| [T0975](tasks/T0975-formatter-changes-meaning.md) | 格式化工具改变程序含义的 4 处 | 待合并 | 0 h | 0 h | 0 h | 23.5 h | 23.5 h | 23.5 h | T0903 |
| [T0976](tasks/T0976-lint-wrong-findings.md) | lint 误报与漏报 | 待合并 | 0 h | 0 h | 0 h | 23.5 h | 23.5 h | 23.5 h | T0903, T0975 |
| [T1055](tasks/T1055-mf-strings-valid-refused.md) | 字符串与函数：合法写法被拒 | 审查或修改 | 0 h | 0 h | 0 h | 23.5 h | 23.5 h | 23.5 h | T0892 |
| [T1056](tasks/T1056-mf-strings-invalid-accepted.md) | 字符串与函数：非法写法未报 | 审查或修改 | 0 h | 0 h | 0 h | 23.5 h | 23.5 h | 23.5 h | T0892 |

## 独立的任务

| 任务 | 名称 | 状态 | 剩余 | 最早开始 | 最早完成 | 最迟开始 | 最迟完成 | 余量 | 等待 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| [T0614](tasks/T0614-hitachi-execution-rules.md) | 日立执行规则 | 未开始 | 8 h | 0 h | 8 h | 15.5 h | 23.5 h | 15.5 h |  |
| [T1118](tasks/T1118-java-first-program-without-parameters.md) | Java：首个程序缺少参数时应停止 | 进行中 | 4 h | 0 h | 4 h | 19.5 h | 23.5 h | 19.5 h |  |
| [T0504](tasks/T0504-mf-file-mapping-points.md) | 文件名映射 | 未开始 | 2.5 h | 0 h | 2.5 h | 21 h | 23.5 h | 21 h |  |
| [T0964](tasks/T0964-mf-points-settled-by-examples.md) | MF 示例已说明的未定点 | 进行中 | 2.4 h | 0 h | 2.4 h | 21.1 h | 23.5 h | 21.1 h |  |
| [T0587](tasks/T0587-mf-functions-13-15-chm.md) | 13～15 级内部函数 | 未开始 | 2 h | 0 h | 2 h | 21.5 h | 23.5 h | 21.5 h |  |
| [T0872](tasks/T0872-audit-plan.md) | 补查总计划 | 进行中 | 2 h | 0 h | 2 h | 21.5 h | 23.5 h | 21.5 h |  |
| [T0598](tasks/T0598-mf-rm-files.md) | RM 状态码和锁 | 进行中 | 1.9 h | 0 h | 1.9 h | 21.6 h | 23.5 h | 21.6 h |  |
| [T1017](tasks/T1017-mf-refmod-behind-linkage-item.md) | MF：LINKAGE 项之后的部分引用被拒绝 | 进行中 | 1.5 h | 0 h | 1.5 h | 22 h | 23.5 h | 22 h |  |
| [T1119](tasks/T1119-external-redefines-longer-panic.md) | EXTERNAL 记录被更长的 REDEFINES 时崩溃 | 进行中 | 1.5 h | 0 h | 1.5 h | 22 h | 23.5 h | 22 h |  |
| [T1120](tasks/T1120-endless-recursion-abort.md) | 无限递归时崩溃而不是报错 | 进行中 | 1.5 h | 0 h | 1.5 h | 22 h | 23.5 h | 22 h |  |
| [T1107](tasks/T1107-mf-inherits-with-data.md) | INHERITS WITH DATA 找不到数据 | 进行中 | 1.4 h | 0 h | 1.4 h | 22.1 h | 23.5 h | 22.1 h |  |
| [T0739](tasks/T0739-openesql-odbc-rest.md) | ODBC 其余写法 | 未开始 | 1.4 h | 0 h | 1.4 h | 22.2 h | 23.5 h | 22.2 h |  |
| [T0928](tasks/T0928-mf-class-conditions-refused.md) | MF 被拒绝的条件写法 | 进行中 | 1 h | 0 h | 1 h | 22.5 h | 23.5 h | 22.5 h |  |
| [T0694](tasks/T0694-mf-interop-rm-sequential.md) | INTEROP=RM | 未开始 | 0.9 h | 0 h | 0.9 h | 22.6 h | 23.5 h | 22.6 h |  |
| [T0945](tasks/T0945-mf-numeric-more.md) | MF 数值遗留 4 项 | 审查或修改 | 0.8 h | 0 h | 0.8 h | 22.8 h | 23.5 h | 22.8 h |  |
| [T0627](tasks/T0627-oracle-insert-set-by-name.md) | INSERT ... SET | 审查或修改 | 0.6 h | 0 h | 0.6 h | 22.9 h | 23.5 h | 22.9 h |  |
| [T0961](tasks/T0961-run-position-after-class-library.md) | run：类库回调后错误位置不对 | 卡住 | 0.6 h | 0 h | 0.6 h | 22.9 h | 23.5 h | 22.9 h |  |
| [T0970](tasks/T0970-openesql-sql-type-forms.md) | OpenESQL 的 SQL TYPE 各形式 | 卡住 | 0.6 h | 0 h | 0.6 h | 22.9 h | 23.5 h | 22.9 h |  |
| [T0991](tasks/T0991-mf-accept-time-out.md) | MF：ACCEPT 的 TIME-OUT | 进行中 | 0.6 h | 0 h | 0.6 h | 22.9 h | 23.5 h | 22.9 h |  |
| [T0651](tasks/T0651-mf-input-twice-exclusive.md) | 同一文件打开两次 | 未开始 | 0.5 h | 0 h | 0.5 h | 23 h | 23.5 h | 23 h |  |
| [T0683](tasks/T0683-mf-cblproto-cpy.md) | cblproto.cpy | 未开始 | 0.5 h | 0 h | 0.5 h | 23 h | 23.5 h | 23 h |  |
| [T0972](tasks/T0972-openesql-forms-of-examples.md) | OpenESQL 示例写法被拒绝 | 审查或修改 | 0.5 h | 0 h | 0.5 h | 23.1 h | 23.5 h | 23.1 h |  |
| [T1052](tasks/T1052-opentp1-tx-calls-forbidden.md) | OpenTP1：不允许的 TX 调用返回成功 | 进行中 | 0.5 h | 0 h | 0.5 h | 23.1 h | 23.5 h | 23.1 h |  |
| [T0665](tasks/T0665-mask-passwords-other-sql.md) | SQL 里的密码遮盖 | 进行中 | 0.4 h | 0 h | 0.4 h | 23.1 h | 23.5 h | 23.1 h |  |
| [T0914](tasks/T0914-call-argument-way-into-sub.md) | CALL 参数数据流遗漏 | 卡住 | 0.4 h | 0 h | 0.4 h | 23.1 h | 23.5 h | 23.1 h |  |
| [T0931](tasks/T0931-pool-shared-builds.md) | 机器池：减少重复编译 | 进行中 | 0.4 h | 0 h | 0.4 h | 23.1 h | 23.5 h | 23.1 h |  |
| [T0691](tasks/T0691-rules-as-data-no-dialect-names.md) | 方言判断改成规则 | 进行中 | 0.3 h | 0 h | 0.3 h | 23.2 h | 23.5 h | 23.2 h |  |
| [T0789](tasks/T0789-mf-bit-expressions.md) | USAGE BIT 其余部分 | 进行中 | 0.3 h | 0 h | 0.3 h | 23.2 h | 23.5 h | 23.2 h |  |
| [T0816](tasks/T0816-dbspace-level-8.md) | DBSPACE | 未开始 | 0.3 h | 0 h | 0.3 h | 23.2 h | 23.5 h | 23.2 h |  |
| [T0937](tasks/T0937-char-host-tables-over-2000.md) | CHAR 宿主表超 2000 字符 | 审查或修改 | 0.3 h | 0 h | 0.3 h | 23.2 h | 23.5 h | 23.2 h |  |
| [T0960](tasks/T0960-java-position-of-errors.md) | Java 错误位置与 run 不同 | 审查或修改 | 0.3 h | 0 h | 0.3 h | 23.2 h | 23.5 h | 23.2 h |  |
| [T0901](tasks/T0901-audit-opentp1-openesql.md) | 补查：OpenTP1、OpenESQL | 卡住 | 0.2 h | 0 h | 0.2 h | 23.3 h | 23.5 h | 23.3 h |  |
| [T0907](tasks/T0907-plsql-interpreter-with-connect.md) | PL/SQL 解释器连数据库 | 卡住 | 0.2 h | 0 h | 0.2 h | 23.3 h | 23.5 h | 23.3 h |  |
| [T0962](tasks/T0962-mf-json-null.md) | MF JSON NULL | 进行中 | 0.2 h | 0 h | 0.2 h | 23.3 h | 23.5 h | 23.3 h |  |
| [T1010](tasks/T1010-graph-five-silent-losses.md) | 图：5 处读写遗漏未提示 | 审查或修改 | 0.2 h | 0 h | 0.2 h | 23.3 h | 23.5 h | 23.3 h |  |
| [T0758](tasks/T0758-java-long-sql-literals.md) | 超长 SQL 的 Java 翻译 | 审查或修改 | 0.2 h | 0 h | 0.2 h | 23.4 h | 23.5 h | 23.4 h |  |
| [T0908](tasks/T0908-picx-varchar2-last-bytes.md) | 最长字符变量的末尾字节 | 卡住 | 0.2 h | 0 h | 0.2 h | 23.4 h | 23.5 h | 23.4 h |  |
| [T0910](tasks/T0910-opentp1-two-runs-rest.md) | OpenTP1 双进程文件收尾 | 审查或修改 | 0.1 h | 0 h | 0.1 h | 23.4 h | 23.5 h | 23.4 h |  |
| [T0669](tasks/T0669-binary-sizes-follow-up.md) | 二进制大小 | 审查或修改 | 0.1 h | 0 h | 0.1 h | 23.4 h | 23.5 h | 23.4 h |  |
| [T0876](tasks/T0876-foreign-or-unreadable-side-file.md) | 外来或读不了的记录文件 | 审查或修改 | 0.1 h | 0 h | 0.1 h | 23.4 h | 23.5 h | 23.4 h |  |
| [T0952](tasks/T0952-pipe-left-open.md) | 未关闭的管道丢失提示 | 审查或修改 | 0.1 h | 0 h | 0.1 h | 23.4 h | 23.5 h | 23.4 h |  |
| [T0794](tasks/T0794-relative-key-after-lock-narrower.md) | 相对键的疑点 | 审查或修改 | 0 h | 0 h | 0 h | 23.5 h | 23.5 h | 23.5 h |  |
| [T0929](tasks/T0929-mf-perform-type-section-end.md) | MF PERFORM-TYPE 节末尾规则 | 审查或修改 | 0 h | 0 h | 0 h | 23.5 h | 23.5 h | 23.5 h |  |
| [T0983](tasks/T0983-cics-handle-abend-reset.md) | CICS：HANDLE ABEND RESET | 待合并 | 0 h | 0 h | 0 h | 23.5 h | 23.5 h | 23.5 h |  |
| [T1037](tasks/T1037-windows-run-292.md) | Windows 上另外 5 个测试失败 | 审查或修改 | 0 h | 0 h | 0 h | 23.5 h | 23.5 h | 23.5 h |  |
